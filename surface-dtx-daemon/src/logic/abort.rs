const KEY_REASON: &str = "abort-reason=";
const KEY_DETAIL: &str = "abort-detail=";

const REASON_UNSPECIFIED: &str = "unspecified";

const MAX_REASON_LEN: usize = 64;
const MAX_DETAIL_LEN: usize = 120;
const MAX_DETAILS: usize = 10;


/// Information provided by the detachment handler when it aborts a detachment.
///
/// The handler can describe why it aborted by writing the following lines to
/// its standard output:
///
/// - `abort-reason=<code>`: A language-neutral code, consisting of lower-case
///   ASCII letters, digits, and dashes.
/// - `abort-detail=<text>`: Additional information, e.g. the name of a process
///   blocking detachment. May be given multiple times.
///
/// This is passed on as-is. The daemon itself does not interpret it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerAbort {
    pub reason: String,
    pub details: Vec<String>,
}

impl HandlerAbort {
    pub fn from_output(stdout: &[u8]) -> Self {
        let stdout = String::from_utf8_lossy(stdout);

        let reason = stdout.lines()
            .filter_map(|line| line.strip_prefix(KEY_REASON))
            .map(str::trim)
            .rfind(|code| is_valid_reason(code))
            .unwrap_or(REASON_UNSPECIFIED)
            .to_owned();

        let details = stdout.lines()
            .filter_map(|line| line.strip_prefix(KEY_DETAIL))
            .map(sanitize_detail)
            .filter(|detail| !detail.is_empty())
            .take(MAX_DETAILS)
            .collect();

        Self { reason, details }
    }
}

fn is_valid_reason(code: &str) -> bool {
    !code.is_empty()
        && code.len() <= MAX_REASON_LEN
        && code.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// Details may contain text controlled by unprivileged users (e.g. process
// names). Drop control characters (note: D-Bus strings must not contain NUL)
// and limit the length.
fn sanitize_detail(detail: &str) -> String {
    detail.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_DETAIL_LEN)
        .collect()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_information() {
        for out in [&b""[..], b"some log output\n", b"abort-reason=\n", b"abort-reason=Not Valid\n"] {
            let abort = HandlerAbort::from_output(out);

            assert_eq!(abort.reason, "unspecified");
            assert!(abort.details.is_empty());
        }
    }

    #[test]
    fn reason_and_details() {
        let abort = HandlerAbort::from_output(
            b"checking...\nabort-reason=dgpu-in-use\nabort-detail=a (1)\nabort-detail=b=c (2)\ndone\n"
        );

        assert_eq!(abort.reason, "dgpu-in-use");
        assert_eq!(abort.details, ["a (1)", "b=c (2)"]);
    }

    #[test]
    fn untrusted_details() {
        let mut out = b"abort-detail=a\0b\x1b[1m\xff\nabort-detail= \n".to_vec();
        out.extend(format!("abort-detail={}\n", "\u{e4}".repeat(500)).bytes());
        out.extend(b"abort-detail=x\n".repeat(50));

        let abort = HandlerAbort::from_output(&out);

        assert_eq!(abort.details[0], "ab[1m\u{fffd}");
        assert_eq!(abort.details[1].chars().count(), MAX_DETAIL_LEN);
        assert_eq!(abort.details.len(), MAX_DETAILS);
    }
}

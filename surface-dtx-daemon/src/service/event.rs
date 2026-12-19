use crate::logic::{CancelReason, HandlerAbort};
use crate::service::arg::DbusArg;

use dbus::arg::{Append, Dict, RefArg, Variant};


#[derive(Debug, Clone)]
pub enum Event {
    DetachmentInhibited { reason: CancelReason },
    DetachmentStart,
    DetachmentReady,
    DetachmentComplete,
    DetachmentAborted { abort: HandlerAbort },
    DetachmentCancel { reason: CancelReason },
    DetachmentCancelStart,
    DetachmentCancelComplete,
    DetachmentCancelTimeout,
    DetachmentUnexpected,
    AttachmentStart,
    AttachmentComplete,
    AttachmentTimeout,
}

impl dbus::arg::AppendAll for Event {
    fn append(&self, ia: &mut dbus::arg::IterAppend) {
        match self {
            Self::DetachmentInhibited { reason }   => append1(ia, "detachment:inhibited", "reason", reason),
            Self::DetachmentStart                  => append0(ia, "detachment:start"),
            Self::DetachmentReady                  => append0(ia, "detachment:ready"),
            Self::DetachmentComplete               => append0(ia, "detachment:complete"),
            Self::DetachmentAborted { abort }      => append_aborted(ia, abort),
            Self::DetachmentCancel { reason }      => append1(ia, "detachment:cancel", "reason", reason),
            Self::DetachmentCancelStart            => append0(ia, "detachment:cancel:start"),
            Self::DetachmentCancelComplete         => append0(ia, "detachment:cancel:complete"),
            Self::DetachmentCancelTimeout          => append0(ia, "detachment:cancel:timeout"),
            Self::DetachmentUnexpected             => append0(ia, "detachment:unexpected"),
            Self::AttachmentStart                  => append0(ia, "attachment:start"),
            Self::AttachmentComplete               => append0(ia, "attachment:complete"),
            Self::AttachmentTimeout                => append0(ia, "attachment:timeout"),
        }
    }
}

fn append0(ia: &mut dbus::arg::IterAppend, ty: &'static str) {
    let values: Dict<String, Variant<Box<dyn RefArg>>, _> = Dict::new(std::iter::empty());

    ty.append(ia);
    values.append(ia);
}

fn append1<T>(ia: &mut dbus::arg::IterAppend, ty: &'static str, name: &'static str, value: &T)
where
    T: DbusArg,
{
    ty.append(ia);

    ia.append_dict(&"s".into(), &"v".into(), |ia| {
        ia.append_dict_entry(|ia| {
            ia.append(name.to_owned());
            ia.append(value.as_variant());
        })
    });
}

// An abort by the handler is a cancellation with additional values. The reason
// has to be one already known to clients, as existing versions of the user
// daemon exit when they receive an unknown one, but ignore unknown values.
fn append_aborted(ia: &mut dbus::arg::IterAppend, abort: &HandlerAbort) {
    "detachment:cancel".append(ia);

    ia.append_dict(&"s".into(), &"v".into(), |ia| {
        ia.append_dict_entry(|ia| {
            ia.append("reason");
            ia.append(CancelReason::UserRequest.as_variant());
        });
        ia.append_dict_entry(|ia| {
            ia.append("handler-reason");
            ia.append(Variant(abort.reason.as_str()));
        });
        ia.append_dict_entry(|ia| {
            ia.append("handler-details");
            ia.append(Variant(&abort.details));
        });
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    use dbus::Message;
    use std::collections::HashMap;

    type Values = HashMap<String, Variant<Box<dyn RefArg>>>;

    #[test]
    fn aborted_is_compatible_cancel() {
        let abort = HandlerAbort {
            reason: "some-reason".into(),
            details: vec!["a (1)".into(), "b (2)".into()],
        };

        let mut msg = Message::new_signal("/org/surface/dtx", "org.surface.dtx", "Event").unwrap();
        msg.append_all(Event::DetachmentAborted { abort });

        let (ty, values): (String, Values) = msg.read2().unwrap();
        assert_eq!(ty, "detachment:cancel");
        assert_eq!(values["reason"].as_str(), Some("request"));
        assert_eq!(values["handler-reason"].as_str(), Some("some-reason"));

        let details: Vec<_> = values["handler-details"].0.as_iter().unwrap()
            .map(|x| x.as_str().unwrap().to_owned())
            .collect();
        assert_eq!(details, ["a (1)", "b (2)"]);
    }
}

Name:       surface-dtx-daemon
Version:    0.3.12
Release:    1%{?dist}
Summary:    Surface Detachment System (DTX) Daemon

License:    MIT
URL:        https://github.com/linux-surface/surface-dtx-daemon

Requires:       dbus libgcc
Requires:       coreutils findutils grep sed
%{?systemd_requires}
BuildRequires:  rust cargo dbus-devel systemd-rpm-macros

%global debug_package %{nil}

%description
Linux User-Space Detachment System (DTX) Daemon for the Surface ACPI Driver
(and Surface Books). Currently only the Surface Book 2 is supported, due to
lack of driver-support on the Surface Book 1. This may change in the future.

%prep

%build
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_INCREMENTAL=0

cargo build --release --locked
strip --strip-all "target/release/surface-dtx-daemon"
strip --strip-all "target/release/surface-dtx-userd"

%install

# binary files
install -D -m755 "target/release/surface-dtx-daemon" "%{buildroot}/usr/bin/surface-dtx-daemon"
install -D -m755 "target/release/surface-dtx-userd" "%{buildroot}/usr/bin/surface-dtx-userd"

# application files
install -D -m644 "target/etc/dtx/surface-dtx-daemon.conf" "%{buildroot}/etc/surface-dtx/surface-dtx-daemon.conf"
install -D -m644 "target/etc/dtx/surface-dtx-userd.conf" "%{buildroot}/etc/surface-dtx/surface-dtx-userd.conf"
install -D -m755 "target/etc/dtx/attach.sh" "%{buildroot}/etc/surface-dtx/attach.sh"
install -D -m755 "target/etc/dtx/detach.sh" "%{buildroot}/etc/surface-dtx/detach.sh"
install -D -m755 "target/lib/check-dgpu" "%{buildroot}/usr/lib/surface-dtx/check-dgpu"
install -D -m644 "target/etc/systemd/surface-dtx-daemon.service" "%{buildroot}/usr/lib/systemd/system/surface-dtx-daemon.service"
install -D -m644 "target/etc/systemd/surface-dtx-userd.service" "%{buildroot}/usr/lib/systemd/user/surface-dtx-userd.service"
install -D -m644 "target/etc/dbus/org.surface.dtx.conf" "%{buildroot}/etc/dbus-1/system.d/org.surface.dtx.conf"
install -D -m644 "target/etc/udev/40-surface_dtx.rules" "%{buildroot}/etc/udev/rules.d/40-surface_dtx.rules"

# completion files
install -D -m644 "target/surface-dtx-daemon.bash" "%{buildroot}/usr/share/bash-completion/completions/surface-dtx-daemon"
install -D -m644 "target/surface-dtx-userd.bash" "%{buildroot}/usr/share/bash-completion/completions/surface-dtx-userd"
install -D -m644 "target/_surface-dtx-daemon" "%{buildroot}/usr/share/zsh/site-functions/_surface-dtx-daemon"
install -D -m644 "target/_surface-dtx-userd" "%{buildroot}/usr/share/zsh/site-functions/_surface-dtx-userd"
install -D -m644 "target/surface-dtx-daemon.fish" "%{buildroot}/usr/share/fish/vendor_completions.d/surface-dtx-daemon.fish"
install -D -m644 "target/surface-dtx-userd.fish" "%{buildroot}/usr/share/fish/vendor_completions.d/surface-dtx-userd.fish"

%post
%systemd_post surface-dtx-daemon.service
%systemd_user_post surface-dtx-userd.service

%preun
%systemd_preun surface-dtx-daemon.service
%systemd_user_preun surface-dtx-userd.service

%postun
%systemd_postun_with_restart surface-dtx-daemon.service
%systemd_user_postun_with_restart surface-dtx-userd.service

%files
%config /etc/dbus-1/system.d/org.surface.dtx.conf
%config /etc/udev/rules.d/40-surface_dtx.rules
%config(noreplace) /etc/surface-dtx/*
/usr/bin/surface-dtx-daemon
/usr/bin/surface-dtx-userd
/usr/lib/surface-dtx/
/usr/lib/systemd/system/surface-dtx-daemon.service
/usr/lib/systemd/user/surface-dtx-userd.service
/usr/share/bash-completion/completions/surface-dtx-daemon
/usr/share/bash-completion/completions/surface-dtx-userd
/usr/share/zsh/site-functions/_surface-dtx-daemon
/usr/share/zsh/site-functions/_surface-dtx-userd
/usr/share/fish/vendor_completions.d/surface-dtx-daemon.fish
/usr/share/fish/vendor_completions.d/surface-dtx-userd.fish

%changelog
* Sun Oct 18 2026 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.12-1
- Update dependencies

* Tue Dec 30 2025 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.11-1
- Update dependencies

* Fri Oct 10 2025 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.10-1
- Update dependencies

* Thu Oct 02 2025 Owen Zimmerman <owen@fyralabs.com> - 0.3.9-2
- Add systemd macros

* Sat Apr 19 2025 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.9-1
- Update dependencies

* Sat Sep 14 2024 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.8-1
- Update dependencies

* Thu Mar 14 2024 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.7-1
- Update dependencies

* Tue Oct 03 2023 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.6-2
- Bump release for Fedora 39 build

* Tue Oct 03 2023 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.6-1
- Update dependencies

* Tue Jul 11 2023 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.5-1
- Update dependencies

* Wed Apr 19 2023 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.4-1
- Update dependencies

* Thu Apr 28 2022 Dorian Stoll <dorian.stoll@tmsp.io> - 0.3.2-1
- Update dependencies

* Wed Apr 27 2022 Dorian Stoll <dorian.stoll@tmsp.io> - 0.3.1-3
- Bump release to build for Fedora 36

* Wed Nov 03 2021 Dorian Stoll <dorian.stoll@tmsp.io> - 0.3.1-2
- Bump release to build for Fedora 35

* Mon Aug 23 2021 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.1-1
- Fix typo causing the user-daemon to crash on latch error
- Update dependencies

* Wed Apr 07 2021 Maximilian Luz <luzmaximilian@gmail.com> - 0.3.0-1
- Properly forward hardware-errors, runtime-errors, and other notifications to user
- Support DTX heartbeat commend
- Support handler script timeouts
- Various stability improvements

* Fri Mar 19 2021 Dorian Stoll <dorian.stoll@tmsp.io> - 0.2.0-2
- Bump release to build for Fedora 34

* Tue Sep 29 2020 Dorian Stoll <dorian.stoll@tmsp.io> - 0.1.5-2
- Bump release to build for Fedora 33

* Sat Jul 04 2020 Maximilian Luz <luzmaximilian@gmail.com> 0.1.5-1
- Update dependencies

* Tue Mar 31 2020 Dorian Stoll <dorian.stoll@tmsp.io> 0.1.4-3
- Bump pkgrel

* Fri Sep 27 2019 Dorian Stoll <dorian.stoll@tmsp.io>
- Update packaging

* Sat Sep 14 2019 Dorian Stoll <dorian.stoll@tmsp.io>
- Update to 0.1.4

* Fri May 17 2019 Dorian Stoll <dorian.stoll@tmsp.io>
- Initial version

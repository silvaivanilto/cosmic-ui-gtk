%global debug_package %{nil}

%{!?pkg_version:%define pkg_version 0.1.0}

Name:           cosmic-ui-gtk
Version:        %{pkg_version}
Release:        1%{?dist}
Summary:        Make GTK windows follow the COSMIC appearance settings

License:        LGPL-3.0-or-later
URL:            https://github.com/silvaivanilto/cosmic-ui-gtk

Requires:       glibc
Requires:       libwayland-client

%description
A GIO module that lets GTK 3 and GTK 4 applications pick up the COSMIC
desktop appearance: frosted glass when enabled, the live theme palette,
accent colour on window decorations, corner radii, spacing, and libcosmic
widget styling.

%prep
# Built from the checked-out workspace in CI or local source tree.

%build
cd %{_sourcedir}
cargo build --release --locked

%install
cd %{_sourcedir}
install -D -m 0644 target/release/libcosmic_ui_gtk.so %{buildroot}%{_libdir}/gio/modules/libcosmic_ui_gtk.so
install -D -m 0644 README.md %{buildroot}%{_docdir}/%{name}/README.md
install -D -m 0644 LICENSE %{buildroot}%{_docdir}/%{name}/LICENSE
install -d -m 0755 %{buildroot}%{_datadir}/%{name}/examples
for sheet in examples/*.css; do
    install -D -m 0644 "$sheet" "%{buildroot}%{_datadir}/%{name}/examples/$(basename "$sheet")"
done

%files
%{_libdir}/gio/modules/libcosmic_ui_gtk.so
%{_docdir}/%{name}/README.md
%{_docdir}/%{name}/LICENSE
%{_datadir}/%{name}/examples/*.css

%changelog
* Sun Dec 13 2026 Ivanilton Santos <silvaivanilto@outlook.com> - 0.2.0-1
- Initial cosmic-ui-gtk RPM package

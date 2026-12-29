%global appid io.github.ice.CosmicAppletHomeAssistant

Name:           cosmic-applet-homeassistant
Version:        0.1.0
Release:        1%{?dist}
Summary:        Native COSMIC panel applet to monitor and control Home Assistant entities

License:        GPL-3.0-only
URL:            https://github.com/Ice447/cosmic-applet-homeassistant
Source0:        %{name}-%{version}.tar.gz
Source1:        %{name}-%{version}-vendor.tar.gz

BuildRequires:  cargo >= 1.93
BuildRequires:  rust >= 1.93
BuildRequires:  just
BuildRequires:  gcc
BuildRequires:  pkgconf-pkg-config
BuildRequires:  pkgconfig(dbus-1)
BuildRequires:  pkgconfig(expat)
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(freetype2)
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  desktop-file-utils
BuildRequires:  appstream

Requires:       hicolor-icon-theme

%description
A native panel applet for the COSMIC desktop environment built with Rust and
libcosmic. It allows you to browse, search, pin favorites, and control Home
Assistant entities such as lights (including brightness), switches, scenes,
scripts, buttons, covers, locks, climate devices, and media players.

%prep
%autosetup -p1 -a 1
mkdir -p .cargo
cp .cargo/vendor-config.toml .cargo/config.toml

%build
cargo build --release --frozen --offline

%install
PREFIX=%{_prefix} DESTDIR=%{buildroot} just install-files

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/%{appid}.desktop
appstreamcli validate --no-net %{buildroot}%{_datadir}/metainfo/%{appid}.metainfo.xml
cargo test --release --frozen --offline

%files
%license LICENSE
%doc README.md
%{_bindir}/%{name}
%{_datadir}/applications/%{appid}.desktop
%{_datadir}/metainfo/%{appid}.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/%{appid}.svg
%{_datadir}/icons/hicolor/symbolic/apps/%{appid}-symbolic.svg

%changelog
* Tue Dec 29 2026 Ice447 <Ice447@noreply.com> - 0.1.0-1
- Initial package for Home Assistant COSMIC panel applet

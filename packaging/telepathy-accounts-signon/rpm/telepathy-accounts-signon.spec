%global commit 6d1ba0e3d5759ddf7d259fe29ce76f61ccd9373e

Name:       telepathy-accounts-signon
Summary:    Telepathy providers for libaccounts/libsignon
Version:    0.1.30
# Above Jolla's 0.1.30-1.8.4.jolla so it replaces the installed build.
Release:    1.8.4.5
License:    GPLv2+ and LGPLv2+
URL:        https://github.com/sailfishos/telepathy-accounts-signon
# Sailfish OS upstream, tag 0.1.30.
Source0:    https://github.com/sailfishos/telepathy-accounts-signon/archive/%{commit}.tar.gz
# Sailfish fork (~/code/projects/telepathy-accounts-signon, branch sailfish).
Patch0:     0001-Tell-sign-in-failures-from-other-account-changes.patch
Patch1:     0002-Ask-the-user-to-sign-in-again-when-an-account-s-sign-in-fails.patch
Patch2:     0003-Tell-a-service-when-one-of-its-accounts-is-deleted.patch
BuildRequires:  qt5-qmake
BuildRequires:  pkgconfig(glib-2.0)
BuildRequires:  pkgconfig(gio-2.0)
BuildRequires:  pkgconfig(gobject-2.0)
BuildRequires:  pkgconfig(libsignon-glib)
BuildRequires:  pkgconfig(telepathy-glib)
BuildRequires:  pkgconfig(libaccounts-glib)
BuildRequires:  pkgconfig(mission-control-plugins)
BuildRequires:  pkgconfig(libsailfishkeyprovider)
Requires:   mapplauncherd

%description
%{summary}.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
%qmake5
%make_build

%check
./tests/tst_sign_in_failure
./tests/tst_account_cleanup

%install
%qmake5_install
mkdir -p %{buildroot}%{_datadir}/mapplauncherd/privileges.d
install -m 644 -p rpm/%{name}.privileges %{buildroot}%{_datadir}/mapplauncherd/privileges.d/


%post
# Mission Control loads the account plugin when it starts: restart it, as
# Jolla's packages restart services with systemctl-user. Without a user
# session (an image build) there is nothing to restart.
systemctl-user try-restart mission-control-5.service || :

%files
%license COPYING COPYING.LGPL
%{_libexecdir}/telepathy-sasl-signon
%{_datadir}/dbus-1/services/org.freedesktop.Telepathy.Client.SaslSignonAuth.service
%{_datadir}/telepathy/clients/SaslSignonAuth.client
%{_datadir}/mapplauncherd/privileges.d/*
%{_libdir}/mission-control-plugins.0/mcp-account-manager-uoa.so

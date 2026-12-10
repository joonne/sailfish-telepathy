Name:       telegram-tdlib-login
Summary:    D-Bus login service for the telegram-tdlib libpurple plugin
Version:    0.1.0
Release:    1
License:    GPL-2.0-or-later
Source0:    %{name}-%{version}.tar.gz
BuildRequires:  pkgconfig(gio-2.0)
BuildRequires:  pkgconfig(purple)
Requires:   tdlib-purple

%description
Logs in to Telegram through the telegram-tdlib libpurple plugin and stores the
session where telepathy-haze finds it. Used by the Telegram account in Settings.

%prep
%setup -q -n %{name}-%{version}

%build
make clean
%make_build telegram-tdlib-login

%check
make check

%install
%make_install PREFIX=%{_prefix} LIBEXECDIR=%{_libexecdir}

%files
%license LICENSE
%{_libexecdir}/telegram-tdlib-login
%{_datadir}/dbus-1/services/io.github.sailfish_telepathy.TelegramLogin.service

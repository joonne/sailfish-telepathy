# Meta-packages for the release: each requires the exact builds it was
# released with, so an OS upgrade that puts Jolla's packages back shows up
# as a conflict instead of things running unpatched. The pins are written by
# meta/pins.sh from the component specs; do not edit them by hand.

Name:       sailfish-telepathy
Version:    0.1.0
Release:    111
Summary:    Telegram and Signal in the Sailfish OS Messages app
License:    GPL-2.0-or-later
URL:        https://github.com/joonne/sailfish-telepathy
BuildArch:  noarch
Source0:    %{name}-%{version}.tar.gz

%description
Telegram and Signal in the stock Sailfish OS Messages app, through Telepathy.

%package messages
Summary:    Messages app support for Telegram and Signal accounts
# pins messages
Requires:   libcommhistory-qt5 = 1.13.1-1.22.2.7
Requires:   libcommhistory-qt5-declarative = 1.13.1-1.22.2.7
Requires:   libcommhistory-qt5-tools = 1.13.1-1.22.2.7
Requires:   commhistory-daemon = 0.9.6-1.17.4.22
Requires:   nemo-qml-plugin-messages-internal-qt5 = 0.1.32-1.8.1.12
Requires:   telepathy-accounts-signon = 0.1.30-1.8.4.5
Requires:   sailfish-components-accounts-qt5 = 0.4.9-1.4.3
Requires:   sailfish-components-accounts-qt5-tools = 0.4.9-1.4.3
Requires:   contactsd = 1.5.0-1.19.1.6
# end pins
# The Messages patch draws what Messages has no view for (reactions,
# quotes, edits); plain messaging works without it.
# pins patch
Requires:   sailfish-telepathy-messages-patch = 0.2.0-22
# end pins

%description messages
Rebuilt Sailfish OS packages that let the Messages app show and send chats of
Telepathy accounts other than SMS, and let Settings ask to sign in again.
devel-su sailfish-telepathy-uninstall puts Jolla's packages back and removes
Sailfish Telepathy, keeping accounts and messages.

%package telegram
Summary:    Telegram in the Messages app
Requires:   %{name}-messages = %{version}-%{release}
# pins telegram
Requires:   libpurple = 2.14.14-2
Requires:   tdlib-purple = 0.8.1+git20250517-36
Requires:   telepathy-haze = 0.8.1-30
Requires:   telegram-tdlib-login = 0.1.0-1
Requires:   sailfish-account-telegram = 0.1.0-8
# end pins

%description telegram
Telegram in the Messages app, through the Telegram API; not an official
Telegram app. Add the account in Settings, Accounts.

%package signal
Summary:    Signal in the Messages app
Requires:   %{name}-messages = %{version}-%{release}
# pins signal
Requires:   telepathy-signal = 0.1.0-100
Requires:   signal-register = 0.1.0-18
Requires:   sailfish-account-signal = 0.1.0-28
Requires:   sailfish-share-signal = 0.1.0-3
# end pins

%description signal
Signal in the Messages app; not an official Signal app. Add the account in
Settings, Accounts.

%prep
%setup -q -n %{name}-%{version}

%build

%check
sh tests/test-uninstall.sh

%install
install -D -m 755 sailfish-telepathy-uninstall %{buildroot}%{_bindir}/sailfish-telepathy-uninstall

%files messages
%license LICENSE
%{_bindir}/sailfish-telepathy-uninstall

%files telegram

%files signal

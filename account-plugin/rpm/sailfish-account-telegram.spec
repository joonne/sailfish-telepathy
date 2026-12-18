Name:       sailfish-account-telegram
Summary:    Telegram account for Sailfish OS Settings and Messages
Version:    0.1.0
Release:    8
License:    GPL-2.0-or-later
BuildArch:  noarch
# For running the QML tests
BuildRequires:  qt5-qtdeclarative-devel-tools
BuildRequires:  qt5-qtdeclarative-import-qttest
BuildRequires:  qt5-plugin-platform-minimal
Source0:    %{name}-%{version}.tar.gz
Requires:   jolla-settings-accounts
Requires:   nemo-qml-plugin-dbus-qt5
Requires:   telepathy-haze
Requires:   tdlib-purple
Requires:   telegram-tdlib-login
Requires(post): /usr/libexec/manage-groups
Requires(postun): /usr/libexec/manage-groups

%description
Adds Telegram to Settings > Accounts. Signing in there makes Telegram chats
appear in the Messages app through Telepathy.

Restart the device after installing: apps get access to the account through
the account-telegram group, which running processes do not pick up.

%prep
%setup -q -n %{name}-%{version}

%build

%check
make check

%install
install -D -m 644 -t %{buildroot}%{_datadir}/accounts/providers providers/telegram.provider
install -D -m 644 -t %{buildroot}%{_datadir}/accounts/services services/telegram.service
install -D -m 644 -t %{buildroot}%{_datadir}/accounts/ui ui/telegram*.qml ui/Telegram*.qml ui/Telegram*.js ui/GalleryMedia.js

%post
/usr/libexec/manage-groups add account-telegram || :

%postun
if [ "$1" -eq 0 ]; then
    /usr/libexec/manage-groups remove account-telegram || :
fi

%files
%license LICENSE
%{_datadir}/accounts/providers/telegram.provider
%{_datadir}/accounts/services/telegram.service
%{_datadir}/accounts/ui/telegram.qml
%{_datadir}/accounts/ui/telegram-settings.qml
%{_datadir}/accounts/ui/telegram-update.qml
%{_datadir}/accounts/ui/TelegramBusyPage.qml
%{_datadir}/accounts/ui/TelegramInputDialog.qml
%{_datadir}/accounts/ui/TelegramLogin.qml
%{_datadir}/accounts/ui/TelegramGroups.js
%{_datadir}/accounts/ui/GalleryMedia.js
%{_datadir}/accounts/ui/TelegramAccount.js
%{_datadir}/accounts/ui/TelegramSignIn.js
%{_datadir}/accounts/ui/TelegramSignIn.qml

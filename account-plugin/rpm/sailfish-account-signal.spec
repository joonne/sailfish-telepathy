Name:       sailfish-account-signal
Summary:    Signal account for Sailfish OS Settings and Messages
Version:    0.1.0
Release:    27
License:    GPL-2.0-or-later
BuildArch:  noarch
# For running the QML tests
BuildRequires:  qt5-qtdeclarative-devel-tools
BuildRequires:  qt5-qtdeclarative-import-qttest
BuildRequires:  qt5-plugin-platform-minimal
Source0:    %{name}-%{version}.tar.gz
Requires:   jolla-settings-accounts
Requires:   nemo-qml-plugin-dbus-qt5
# The camera and QR filter that link a device by its QR code.
Requires:   qt5-qtdeclarative-import-multimedia
Requires:   qr-filter-qml-plugin
Requires:   sailfish-components-webview-qt5
Requires:   signal-register
Requires(post): /usr/libexec/manage-groups
Requires(postun): /usr/libexec/manage-groups

%description
Adds Signal to Settings > Accounts. Registering there makes this device the
primary Signal device, or linking there makes it a linked device of Signal on
another phone, and Signal chats appear in the Messages app through Telepathy.

Restart the device after installing: apps get access to the account through
the account-signal group, which running processes do not pick up.

%prep
%setup -q -n %{name}-%{version}

%build

%check
make check

%install
install -D -m 644 -t %{buildroot}%{_datadir}/accounts/providers providers/signal.provider
install -D -m 644 -t %{buildroot}%{_datadir}/accounts/services services/signal.service
install -D -m 644 -t %{buildroot}%{_datadir}/accounts/ui ui/signal*.qml ui/Signal*.qml ui/Signal*.js ui/GalleryMedia.js

%post
/usr/libexec/manage-groups add account-signal || :

%postun
if [ "$1" -eq 0 ]; then
    /usr/libexec/manage-groups remove account-signal || :
fi

%files
%license LICENSE
%{_datadir}/accounts/providers/signal.provider
%{_datadir}/accounts/services/signal.service
%{_datadir}/accounts/ui/signal.qml
%{_datadir}/accounts/ui/signal-settings.qml
%{_datadir}/accounts/ui/signal-update.qml
%{_datadir}/accounts/ui/SignalBusyPage.qml
%{_datadir}/accounts/ui/SignalCaptchaPage.qml
%{_datadir}/accounts/ui/SignalCodeDialog.qml
%{_datadir}/accounts/ui/SignalRegister.qml
%{_datadir}/accounts/ui/SignalRegistration.js
%{_datadir}/accounts/ui/SignalGroups.js
%{_datadir}/accounts/ui/SignalGroups.qml
%{_datadir}/accounts/ui/SignalDevices.js
%{_datadir}/accounts/ui/SignalDevices.qml
%{_datadir}/accounts/ui/SignalLinkCodePage.qml
%{_datadir}/accounts/ui/SignalLinkDevicePage.qml
%{_datadir}/accounts/ui/SignalPin.js
%{_datadir}/accounts/ui/GalleryMedia.js
%{_datadir}/accounts/ui/SignalPinDialog.qml
%{_datadir}/accounts/ui/SignalRemovePinDialog.qml
%{_datadir}/accounts/ui/SignalUnlockDialog.qml

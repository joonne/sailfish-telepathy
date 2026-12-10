Name:       sailfish-share-signal
Version:    0.1.0
Release:    3
Summary:    Share files to Signal and Telegram chats from Gallery, Camera and Files
License:    LGPL-2.1-or-later
Source0:    %{name}-%{version}.tar.bz2
BuildRequires:  cmake
BuildRequires:  pkgconfig(Qt5Core)
BuildRequires:  pkgconfig(Qt5Test)
BuildRequires:  pkgconfig(nemotransferengine-qt5)
BuildRequires:  pkgconfig(accounts-qt5)
Requires:   telepathy-signal
Requires:   nemo-qml-plugin-dbus-qt5
Requires:   libcommhistory-qt5-declarative

%description
A "Signal" or "Telegram" method in the share menu for each such account. It
picks one of the account's conversations and hands the files to
telepathy-signal or, for Telegram, to telepathy-haze.

%prep
%setup -q -n %{name}-%{version}

%build
%cmake -B build
%make_build -C build

%check
ctest --test-dir build --output-on-failure

%install
DESTDIR=%{buildroot} %make_install -C build

%files
%license LICENSE
%{_libdir}/nemo-transferengine/plugins/sharing/libsignalshareplugin.so
%{_datadir}/nemo-transferengine/plugins/sharing/ChatShare.qml
%{_datadir}/nemo-transferengine/plugins/sharing/ChatShare.js

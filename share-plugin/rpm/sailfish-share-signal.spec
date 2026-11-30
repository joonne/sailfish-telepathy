Name:       sailfish-share-signal
Version:    0.1.0
Release:    2
Summary:    Share files to Signal chats from Gallery, Camera and Files
License:    LGPLv2+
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
A "Signal" method in the share menu for each Signal account. It picks one of
the account's conversations and hands the files to telepathy-signal.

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
%{_libdir}/nemo-transferengine/plugins/sharing/libsignalshareplugin.so
%{_datadir}/nemo-transferengine/plugins/sharing/SignalShare.qml
%{_datadir}/nemo-transferengine/plugins/sharing/SignalShare.js

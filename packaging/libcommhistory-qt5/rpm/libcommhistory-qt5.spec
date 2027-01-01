%global commit 4d709a112d8247214d3253173b665c7ce4d794cf

Name:       libcommhistory-qt5
Summary:    Communications event history database API
Version:    1.13.1
# Above Jolla's 1.13.1-1.22.2.jolla so it replaces the installed build.
Release:    1.22.2.9
License:    LGPLv2
URL:        https://github.com/sailfishos/libcommhistory
# Sailfish OS upstream, tag 1.13.1.
Source0:    https://github.com/sailfishos/libcommhistory/archive/%{commit}.tar.gz
# Sailfish fork (~/code/projects/libcommhistory, branch sailfish).
Patch0:     0001-Keep-a-room-s-recipients-to-the-room-itself.patch
Patch1:     0002-Expose-an-event-s-extra-properties-to-views.patch
Patch2:     0003-Name-chat-rooms-in-the-conversation-list.patch
Patch3:     0004-Name-chat-rooms-by-their-title-in-the-names-of-a-gro.patch
Patch4:     0005-Find-a-loaded-event-by-its-message-token-for-views.patch
Patch5:     0006-Find-the-row-of-a-loaded-event-by-its-message-token.patch
Patch6:     0007-Date-a-conversation-without-events-by-when-it-was-made.patch
BuildRequires:  pkgconfig(Qt5Core)
BuildRequires:  pkgconfig(Qt5Contacts)
BuildRequires:  pkgconfig(Qt5Qml)
BuildRequires:  pkgconfig(Qt5DBus)
BuildRequires:  pkgconfig(Qt5Test)
BuildRequires:  pkgconfig(qtcontacts-sqlite-qt5-extensions) >= 0.3.0
BuildRequires:  pkgconfig(contactcache-qt5) >= 0.3.0
BuildRequires:  libphonenumber-devel
# dbus-daemon, for a private bus in the tests
BuildRequires:  dbus

%description
Library for accessing the communications (IM, SMS and call) history database.

%package tests
Summary: Test files for libcommhistory
Requires: blts-tools

%description tests
Test files for libcommhistory

%package tools
Summary: Command line tools for libcommhistory
Requires: %{name} = %{version}-%{release}
Conflicts: libcommhistory-tools

%description tools
Command line tools for the commhistory library.

%package declarative
Summary: QML plugin for libcommhistory
License: BSD and LGPLv2
Requires: %{name} = %{version}-%{release}

%description declarative
QML plugin for libcommhistory

%package devel
Summary: Development files for libcommhistory
Requires: %{name} = %{version}-%{release}

%description devel
Headers and static libraries for the commhistory library.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
%qmake5 "PROJECT_VERSION=%{version}" "PKGCONFIG_LIB=%{_lib}"
%make_build

%check
LD_LIBRARY_PATH=src ./tests/ut_grouprecipients/ut_grouprecipients
# The model tests need a session bus, which the build has not; this one reads
# back from the test database only.
LD_LIBRARY_PATH=src ./tests/ut_eventmodel/ut_eventmodel testExtraPropertiesRole testEventByToken testFindEventByToken
# This one needs a bus: a private one, with no user lookups.
conf=$(mktemp)
cat > "$conf" <<'BUSCONF'
<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=/tmp</listen>
  <auth>ANONYMOUS</auth>
  <allow_anonymous/>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
BUSCONF
set -- $(dbus-daemon --config-file="$conf" --print-address --print-pid --fork)
DBUS_SESSION_BUS_ADDRESS=$1 LD_LIBRARY_PATH=src ./tests/ut_groupmodel/ut_groupmodel contactGroupChatName; result=$?
kill $2; rm -f "$conf"
[ $result -eq 0 ]

%install
%qmake_install

mkdir -p %{buildroot}%{_datadir}/mapplauncherd/privileges.d
install -m 644 -p rpm/%{name}.privileges %{buildroot}%{_datadir}/mapplauncherd/privileges.d

%post
/sbin/ldconfig
# Running processes keep the old code: restart the user session's services
# that load it, as Jolla's packages do with systemctl-user. Without a user
# session (an image build) there is nothing to restart.
systemctl-user try-restart commhistoryd.service jolla-messages.service || :

%postun -p /sbin/ldconfig

%files
%{_libdir}/libcommhistory-qt5.so.*
%license COPYING

%files tools
%{_bindir}/commhistory-tool
%{_datadir}/mapplauncherd/privileges.d/*

%post declarative
# Running processes keep the old code: restart the user session's services
# that load it, as Jolla's packages do with systemctl-user. Without a user
# session (an image build) there is nothing to restart.
systemctl-user try-restart jolla-messages.service || :

%files declarative
%{_libdir}/qt5/qml/org/nemomobile/commhistory

%files tests
/opt/tests/libcommhistory-qt5

%files devel
%{_libdir}/libcommhistory-qt5.so
%{_libdir}/pkgconfig/commhistory-qt5.pc
%{_includedir}/commhistory-qt5

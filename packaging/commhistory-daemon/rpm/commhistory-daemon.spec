%global commit 4c30b373d4ae4799b136787997b6d15e7adc37db

Name:       commhistory-daemon
Summary:    Communications event history database daemon
Version:    0.9.6
# Above Jolla's 0.9.6-1.17.4.jolla so it replaces the installed build.
Release:    1.17.4.23
License:    LGPLv2
URL:        https://github.com/sailfishos/commhistory-daemon
# Sailfish OS upstream, tag 0.9.6.
Source0:    https://github.com/sailfishos/commhistory-daemon/archive/%{commit}.tar.gz
# Sailfish fork (~/code/projects/commhistory-daemon, branch sailfish).
Patch0:     0001-Keep-room-messages-in-one-conversation.patch
Patch1:     0002-Announce-when-the-user-read-an-instant-messaging-con.patch
Patch2:     0003-Mark-a-chat-read-here-when-it-was-read-on-another-de.patch
Patch3:     0004-Keep-an-edited-message-in-place.patch
Patch4:     0005-Remove-messages-deleted-for-everyone-from-the-histor.patch
Patch5:     0006-Let-account-pages-open-a-room-before-anyone-wrote-th.patch
Patch6:     0007-Use-a-conversation-added-elsewhere-moments-before.patch
Patch7:     0008-Keep-the-name-a-message-s-sender-wrote-under.patch
Patch8:     0009-Mark-edited-messages.patch
Patch9:     0010-Keep-the-files-sent-with-instant-messages.patch
Patch10:    0011-Keep-reactions-on-the-message-they-react-to.patch
Patch11:    0012-Keep-our-own-reactions-under-the-account-s-own-ID.patch
Patch12:    0013-Mark-a-chat-read-when-any-connection-manager-says-it.patch
Patch13:    0014-Tell-of-a-reaction-in-our-own-words-and-only-when-wa.patch
Patch14:    0015-Quote-nothing-of-the-message-a-reaction-s-line-tells.patch
Patch15:    0016-Keep-our-sent-reactions-on-the-message-they-react-to.patch
Patch16:    0017-Keep-our-sent-edits-in-place-of-the-message-they-edi.patch
Patch17:    0018-Rename-our-sent-message-to-the-token-its-network-gav.patch
Patch18:    0019-Keep-the-quote-of-our-reply-when-we-edit-it.patch
Patch19:    0020-Keep-what-a-received-reply-replies-to.patch
Patch20:    0021-Keep-an-edit-of-our-reply-as-its-own-text.patch
Patch21:    0022-Delete-an-account-s-message-by-its-token-over-D-Bus.patch
Patch22:    0023-Remove-our-message-when-we-delete-it-for-everyone.patch
Patch23:    0024-Leave-our-message-until-its-network-deletes-it.patch
Patch24:    0025-Keep-a-connection-manager-s-notices-in-the-conversation.patch
BuildRequires:  pkgconfig(Qt5Core)
BuildRequires:  pkgconfig(Qt5DBus)
BuildRequires:  pkgconfig(Qt5Contacts)
BuildRequires:  pkgconfig(Qt5Versit)
BuildRequires:  pkgconfig(Qt5Test)
BuildRequires:  pkgconfig(commhistory-qt5) >= 1.12.6
BuildRequires:  pkgconfig(TelepathyQt5) >= 0.9.8
BuildRequires:  pkgconfig(mlite5)
BuildRequires:  pkgconfig(mlocale5)
BuildRequires:  pkgconfig(mce)
BuildRequires:  pkgconfig(ngf-qt5)
BuildRequires:  pkgconfig(qt5-boostable)
BuildRequires:  pkgconfig(nemonotifications-qt5) >= 1.2.2
BuildRequires:  qt5-qttools
BuildRequires:  qt5-qttools-linguist
BuildRequires:  libqofono-qt5-devel >= 0.89
BuildRequires:  libqofonoext-devel
BuildRequires:  pkgconfig(systemd)
BuildRequires:  python3-base
Requires:  libcommhistory-qt5 >= 1.9.33
Requires:  libqofono-qt5 >= 0.66
Requires:  mapplauncherd-qt5
Requires:  nemo-qml-plugin-notifications-qt5 >= 1.2.2

Obsoletes: smshistory <= 0.1.8
Provides: smshistory > 0.1.8
Obsoletes: voicecallhistory <= 0.1.5
Provides: voicecallhistory > 0.1.5

%package tests
Summary: Unit tests for %{name}

%description tests
Unit tests for %{name}

%package ts-devel
Summary: Translation source for %{name}

%description ts-devel
Translation source for %{name}

%description
Daemon for logging communications (IM, SMS and call) in history database.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
%qmake5
%make_build

%check
./tests/bin/ut_groupmatch
./tests/bin/ut_readannouncement
./tests/bin/ut_supersede
./tests/bin/ut_sendernickname
./tests/bin/ut_attachments
./tests/bin/ut_reactions
./tests/bin/ut_deletes
./tests/bin/ut_replies

%install
%qmake5_install

mkdir -p %{buildroot}%{_userunitdir}/user-session.target.wants
ln -s ../commhistoryd.service %{buildroot}%{_userunitdir}/user-session.target.wants/

mkdir -p %{buildroot}%{_datadir}/mapplauncherd/privileges.d
install -m 644 -p rpm/%{name}.privileges %{buildroot}%{_datadir}/mapplauncherd/privileges.d

%post
# Running processes keep the old code: restart the user session's services
# that load it, as Jolla's packages do with systemctl-user. Without a user
# session (an image build) there is nothing to restart.
systemctl-user try-restart commhistoryd.service || :

%files
%license LICENSE
%{_bindir}/commhistoryd
%{_userunitdir}/commhistoryd.service
%{_userunitdir}/user-session.target.wants/commhistoryd.service
%{_datadir}/translations/*.qm
%{_datadir}/lipstick/notificationcategories/*
%{_datadir}/telepathy/clients/CommHistory.client
%{_sysconfdir}/dbus-1/system.d/*.conf
%{_datadir}/mapplauncherd/privileges.d/*

%files tests
/opt/tests/%{name}

%files ts-devel
%{_datadir}/translations/source/*.ts

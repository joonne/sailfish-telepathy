%global commit a6eca1b23ec4a0b3d38bb4f53abc0131c5308390

Name:       nemo-qml-plugin-messages-internal-qt5
Summary:    QML plugin for internal messages functionality
Version:    0.1.32
# Above Jolla's 0.1.32-1.8.1.jolla so it replaces the installed build.
Release:    1.8.1.12
License:    BSD
URL:        https://github.com/sailfishos/nemo-qml-plugin-messages
# Sailfish OS upstream, tag 0.1.32.
Source0:    https://github.com/sailfishos/nemo-qml-plugin-messages/archive/%{commit}.tar.gz
# Sailfish fork (~/code/projects/nemo-qml-plugin-messages, branch sailfish).
Patch0:     0001-Reply-to-chat-rooms-through-room-channels.patch
Patch1:     0002-Tell-who-is-typing-in-a-conversation-and-let-it-tell.patch
Patch2:     0003-Tell-our-own-chat-state-apart-by-the-self-handle.patch
Patch3:     0004-Ask-for-the-conversation-s-channel-when-we-start-typ.patch
Patch4:     0005-Let-a-conversation-send-our-reaction-to-a-message.patch
Patch5:     0006-Let-a-conversation-send-our-reply-to-a-message.patch
Patch6:     0007-Let-a-conversation-send-our-edit-of-a-message.patch
Patch7:     0008-Let-an-edit-of-our-reply-reply-again.patch
Patch8:     0009-Let-a-conversation-delete-our-message-for-everyone.patch
Patch9:     0010-List-a-room-s-members-on-its-conversation-channel.patch
Patch10:    0011-Give-a-room-s-description-on-its-conversation-channel.patch
Patch11:    0012-Give-a-room-s-picture-on-its-conversation-channel.patch
Patch12:    0013-Give-a-room-s-members-their-roles-and-titles.patch
BuildRequires:  pkgconfig(Qt5Core)
BuildRequires:  pkgconfig(Qt5Qml)
BuildRequires:  pkgconfig(Qt5Contacts)
BuildRequires:  pkgconfig(Qt5Test)
BuildRequires:  pkgconfig(TelepathyQt5)
BuildRequires:  pkgconfig(commhistory-qt5)
BuildRequires:  pkgconfig(qtcontacts-sqlite-qt5-extensions)

%description
QML plugin for internal messages functionality in Nemo

%package tests
Summary:    QML plugin for internal messages functionality tests
Requires:   %{name} = %{version}-%{release}

%description tests
%{summary}.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
%qmake5
%make_build

%check
./tests/tst_roomtarget/tst_roomtarget
./tests/tst_typingcontacts/tst_typingcontacts
./tests/tst_reactionparts/tst_reactionparts
./tests/tst_replyparts/tst_replyparts
./tests/tst_editparts/tst_editparts
./tests/tst_deleteparts/tst_deleteparts
./tests/tst_roommembers/tst_roommembers
./tests/tst_roomdescription/tst_roomdescription
./tests/tst_roompicture/tst_roompicture

%install
%qmake_install

%post
# Running processes keep the old code: restart the user session's services
# that load it, as Jolla's packages do with systemctl-user. Without a user
# session (an image build) there is nothing to restart.
systemctl-user try-restart jolla-messages.service || :

%files
%license LICENSE.BSD
%{_libdir}/qt5/qml/org/nemomobile/messages/internal/*

%files tests
/opt/tests/nemo-qml-plugin-messages/*

%global commit 42cdc70e3c72f960b8f99d492bdbc85586ac0d5e

Name:       telepathy-haze
Summary:    A multi-protocol libpurple connection manager for Telepathy
Version:    0.8.1
Release:    32
License:    GPLv2+
URL:        https://github.com/maemo-leste-upstream-forks/telepathy-haze
# Maemo Leste fork (branch maemo/excalibur): 0.8.1 plus multi-user chats.
Source0:    https://github.com/maemo-leste-upstream-forks/telepathy-haze/archive/%{commit}.tar.gz
# Sailfish fork (~/code/projects/telepathy-haze, branch sailfish-maemo).
Patch0:     0001-HazeIMChannel-emit-own-messages-sent-from-other-devi.patch
Patch1:     0002-Keep-message-text-and-login-codes-out-of-debug-outpu.patch
Patch2:     0003-Keep-libpurple-state-in-a-persistent-user-dir.patch
Patch3:     0004-Add-clang-tidy-lint-for-the-pure-helpers.patch
Patch4:     0005-HazeIMChannel-deliver-prpl-notices-as-silent-message.patch
Patch5:     0006-HazeIMChannel-show-a-placeholder-for-inline-images.patch
Patch6:     0007-Set-message-token-from-the-prpl-s-message-token-sign.patch
Patch7:     0008-HazeMUChannel-keep-message-text-out-of-the-ignoring-.patch
Patch8:     0009-HazeMUChannel-publish-the-chat-title-as-RoomConfig1..patch
Patch9:     0010-HazeMuChannelManager-resolve-requested-rooms-in-the-.patch
Patch10:    0011-HazeMUChannel-join-requested-rooms-through-the-prpl.patch
Patch11:    0012-Route-chat-messages-like-IM-messages.patch
Patch12:    0013-Save-received-media-where-the-phone-s-apps-look.patch
Patch13:    0014-Send-files-from-the-Share-menu.patch
Patch14:    0015-Keep-shared-documents-until-tdlib-has-sent-them.patch
Patch15:    0016-Tell-the-protocol-when-the-user-read-a-conversation.patch
Patch16:    0017-Show-when-the-peer-has-read-the-messages-we-sent.patch
Patch17:    0018-Pass-on-chats-read-on-another-device.patch
Patch18:    0019-Edit-and-delete-Telegram-messages-in-place.patch
Patch19:    0020-Send-our-own-edits-as-ours.patch
Patch20:    0021-List-the-account-s-group-chats-for-the-account-page.patch
Patch21:    0022-Keep-group-notices-quiet.patch
Patch22:    0023-Name-the-sender-of-group-messages.patch
Patch23:    0024-Send-received-media-with-its-message.patch
Patch24:    0025-Keep-reactions-on-the-message-they-react-to.patch
Patch25:    0026-Send-our-own-reactions-from-the-self-handle.patch
Patch26:    0027-Send-a-reaction-as-its-header-alone.patch
Patch27:    0028-Let-an-account-keep-received-media-out-of-the-galler.patch
Patch28:    0029-Send-reactions-edits-and-replies-through-the-protoco.patch
Patch29:    0030-Link-a-received-reply-to-the-message-it-replies-to.patch
Patch30:    0031-Tell-the-prpl-that-replies-show-what-they-reply-to.patch
Patch31:    0032-Ask-the-protocol-to-delete-our-message-for-everyone.patch
Patch32:    0033-Name-a-room-s-members-by-the-prpl-s-real-name-for-them.patch
Patch33:    0034-Give-a-room-s-topic-as-its-description.patch
Patch34:    0035-Give-a-room-the-prpl-s-picture-for-its-chat.patch
Patch35:    0036-Give-a-room-its-members-roles-and-titles.patch
Patch36:    0037-Send-a-prpl-s-notices-as-Notice-messages.patch
Patch37:    0038-Mark-properties-that-emit-PropertiesChanged-as-their-spec-says.patch
BuildRequires:  pkgconfig(purple) >= 2.10.12
BuildRequires:  pkgconfig(telepathy-glib)
BuildRequires:  pkgconfig(dbus-glib-1)
BuildRequires:  pkgconfig(glib-2.0)
BuildRequires:  libxslt
BuildRequires:  python3-base

%description
telepathy-haze is a Telepathy connection manager built around libpurple. It
exposes libpurple protocol plugins, such as telegram-tdlib, to Telepathy
Mission Control and its clients.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
# Text only: Haze call code predates the libpurple 2.10+ media API.
# The code generators need Python 3; the SDK's "python" is Python 2.
%reconfigure --disable-static --disable-media PYTHON=%{__python3}
%make_build

%check
make -C tests check

%install
%make_install

%post
if [ "$1" -eq 1 ]; then
    # Mission Control reads the managers only when it starts, and skips
    # accounts of a manager it does not know. D-Bus starts it again.
    pkill -f "^/usr/libexec/mission-control-5" || :
else
    # A running Haze keeps the old code; Mission Control starts the new one
    # and reconnects at once.
    pkill -f "^/usr/libexec/telepathy-haze$" || :
fi

%files
%license COPYING
%{_libexecdir}/telepathy-haze
%{_datadir}/dbus-1/services/*.haze.service
%{_mandir}/man8/telepathy-haze.8*

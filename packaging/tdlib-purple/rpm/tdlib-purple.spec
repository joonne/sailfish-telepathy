%global commit 2681f09490cf55554ce6010ceb24e60d0ab9c2a7
# Our own Telegram API credentials (my.telegram.org); the built-in default
# is the public TDLib example, which Telegram rejects with API_ID_PUBLISHED_FLOOD.
# Kept out of git: packaging/build.sh defines them from tdlib-purple/defines.local.

Name:       tdlib-purple
Summary:    Telegram protocol plugin for libpurple
Version:    0.8.1+git20250517
Release:    40
License:    GPLv2+
URL:        https://github.com/maemo-leste-upstream-forks/tdlib-purple
# Maemo Leste fork (branch maemo/excalibur), version 20250517.
Source0:    https://github.com/maemo-leste-upstream-forks/tdlib-purple/archive/%{commit}.tar.gz
# Sailfish fork (~/code/projects/tdlib-purple, branch sailfish).
Patch0:     0001-Emit-a-message-token-signal-around-shown-messages.patch
Patch1:     0002-Treat-group-administrators-as-members.patch
Patch2:     0003-Show-messages-deleted-for-everyone-as-a-notice.patch
Patch3:     0004-Show-edited-messages-as-a-notice-with-the-new-text.patch
Patch4:     0005-Show-reactions-to-messages-as-notices.patch
Patch5:     0006-Mark-chats-read-when-the-UI-says-the-user-read-them.patch
Patch6:     0007-Tell-the-UI-when-the-peer-has-read-our-messages.patch
Patch7:     0008-Tell-the-UI-when-a-chat-was-read-here-or-on-another-.patch
Patch8:     0009-Give-group-messages-tokens-and-hand-edits-to-the-UI.patch
Patch9:     0010-Hand-deletions-for-everyone-to-the-UI.patch
Patch10:    0011-Name-our-own-messages-as-the-UI-knows-them-in-edits-.patch
Patch11:    0012-Fail-sign-in-when-the-UI-cannot-ask-the-user.patch
Patch12:    0013-Fail-sign-in-when-the-session-ends-elsewhere.patch
Patch13:    0014-Tell-Telegram-the-device-and-system-the-plugin-runs-on.patch
Patch14:    0015-Read-reaction-lines-with-the-chat.patch
Patch15:    0016-Read-reaction-lines-when-the-reactions-are-seen.patch
Patch16:    0017-Stop-fetching-skipped-messages-at-the-last-one-seen-.patch
Patch17:    0018-Hand-reactions-and-their-removal-to-the-UI.patch
Patch18:    0019-Hand-our-own-reactions-to-the-UI.patch
Patch19:    0020-Send-reactions-replies-and-edits-the-UI-asks-for.patch
Patch20:    0021-Tell-the-UI-what-a-shown-reply-replies-to.patch
Patch21:    0022-Leave-the-quote-line-out-when-the-UI-shows-replies.patch
Patch22:    0023-Delete-our-message-for-everyone-when-the-UI-asks.patch
Patch23:    0024-Give-a-group-member-s-real-name-for-their-display-name.patch
Patch24:    0025-Know-ourselves-in-a-group-s-members-by-our-user-ID.patch
Patch25:    0026-Name-a-deleted-account-s-buddy-as-Telegram-s-apps-do.patch
Patch26:    0027-Tell-TDLib-which-group-chats-are-open.patch
Patch27:    0028-Give-each-chat-member-their-title-in-the-group.patch
Patch28:    0029-Write-group-events-as-notices.patch
Patch29:    0030-Update-a-chat-s-members-in-place.patch
Patch30:    0031-Give-a-group-chat-its-photo-once-downloaded.patch
Patch31:    0032-Give-a-chat-its-new-photo-when-it-changes.patch
BuildRequires:  cmake
BuildRequires:  gettext
BuildRequires:  tdlib-devel = 1.8.35
BuildRequires:  pkgconfig(purple)
BuildRequires:  pkgconfig(libwebp)
BuildRequires:  pkgconfig(libpng)
# GoogleTest, for the tests
BuildRequires:  gmock-devel

%description
tdlib-purple adds the telegram-tdlib protocol to libpurple. With
telepathy-haze it provides Telegram accounts to Telepathy.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
test -n "%{?tg_api_id}" -a -n "%{?tg_api_hash}" || {
    echo "error: define tg_api_id and tg_api_hash in packaging/tdlib-purple/defines.local" >&2; exit 1; }
mkdir -p build
cd build
cmake .. \
    -DCMAKE_INSTALL_PREFIX=%{_prefix} \
    -DCMAKE_BUILD_TYPE=Release \
    -DNoVoip=TRUE \
    -DAPI_ID=%{tg_api_id} \
    -DAPI_HASH=%{tg_api_hash}
%make_build

%check
cd build
# Our unit tests. Upstream's whole-plugin suite ("run-tests") is written for
# TDLib 1.7 and no longer compiles.
make run-unit-tests

%install
cd build
%make_install
%find_lang %{name}

%post
# Haze loads its plugins and libpurple when it starts: stop it so Mission
# Control starts the new code and reconnects. Busybox pkill -x sees only the
# first 15 characters of the name.
pkill -f "^/usr/libexec/telepathy-haze$" || :

%files -f build/%{name}.lang
%license LICENSE
%{_libdir}/purple-2/libtelegram-tdlib.so
%{_datadir}/pixmaps/pidgin/protocols/*/telegram.png
%{_datadir}/metainfo/tdlib-purple.metainfo.xml

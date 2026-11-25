Name:       telepathy-haze
Summary:    A multi-protocol libpurple connection manager for Telepathy
Version:    0.8.0
Release:    4
License:    GPLv2+
URL:        https://github.com/TelepathyIM/telepathy-haze
Source0:    https://telepathy.freedesktop.org/releases/telepathy-haze/%{name}-%{version}.tar.gz
# From sailfishos/telepathy-haze (Jolla), needed for current GCC. Its other
# patch (deprecated-declarations warning) is already in the 0.8.0 tarball.
Patch0:     0001-telepathy-haze-Reword-comment-for-Wimplicit-fallthro.patch
# Sailfish fork (~/code/projects/telepathy-haze, branch sailfish).
Patch1:     0002-HazeIMChannel-emit-own-messages-sent-from-other-devi.patch
Patch2:     0003-Keep-message-text-and-login-codes-out-of-debug-outpu.patch
Patch3:     0004-Keep-libpurple-state-in-a-persistent-user-dir.patch
Patch4:     0005-Add-clang-tidy-lint-for-the-pure-helpers.patch
Patch5:     0006-HazeIMChannel-deliver-prpl-notices-as-silent-message.patch
BuildRequires:  pkgconfig(purple) >= 2.7
BuildRequires:  pkgconfig(telepathy-glib)
BuildRequires:  pkgconfig(dbus-glib-1)
BuildRequires:  pkgconfig(glib-2.0)
BuildRequires:  libxslt
BuildRequires:  python

%description
telepathy-haze is a Telepathy connection manager built around libpurple. It
exposes libpurple protocol plugins, such as telegram-tdlib, to Telepathy
Mission Control and its clients.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
# Text only: Haze 0.8.0 call code predates the libpurple 2.10+ media API.
%reconfigure --disable-static --disable-media
%make_build

%check
make -C tests check

%install
%make_install

%files
%license COPYING
%{_libexecdir}/telepathy-haze
%{_datadir}/dbus-1/services/*.haze.service
%{_mandir}/man8/telepathy-haze.8*

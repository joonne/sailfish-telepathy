Name:       libpurple
Summary:    libpurple library for IM clients like Pidgin and Finch
Version:    2.14.14
Release:    3
License:    GPLv2+ and GPLv2 and MIT
URL:        https://pidgin.im/
Source0:    https://downloads.sourceforge.net/project/pidgin/Pidgin/%{version}/pidgin-%{version}.tar.bz2
Patch0:     0001-Tell-an-aliased-chat-s-conversation-about-its-new-custom-icon.patch
Requires(post): /sbin/ldconfig
Requires(postun): /sbin/ldconfig
BuildRequires:  pkgconfig(glib-2.0)
BuildRequires:  pkgconfig(libxml-2.0)
BuildRequires:  pkgconfig(nss)
BuildRequires:  intltool
BuildRequires:  gettext-devel
BuildRequires:  libtool
BuildRequires:  automake
BuildRequires:  autoconf

%description
libpurple contains the core IM support for IM clients such as Pidgin and
Finch. This build carries no protocol plugins of its own; protocols such as
telegram-tdlib are packaged separately and loaded by telepathy-haze.

%package devel
Summary:    Development headers and libraries for libpurple
Requires:   %{name} = %{version}-%{release}

%description devel
Header files and libraries required to build libpurple protocol plugins and
libpurple-based clients such as telepathy-haze.

%prep
%autosetup -p1 -n %{name}-%{version}/upstream

%build
# The patches change Makefile.am files
autoreconf -fi
%configure --disable-static \
    --disable-gtkui \
    --disable-consoleui \
    --disable-gstreamer \
    --disable-vv \
    --disable-idn \
    --disable-dbus \
    --disable-nm \
    --disable-avahi \
    --disable-meanwhile \
    --disable-perl \
    --disable-tcl \
    --disable-doxygen \
    --disable-cyrus-sasl \
    --enable-gnutls=no \
    --enable-nss=yes \
    --with-dynamic-prpls=,
%make_build

%install
%make_install
find %{buildroot} -name '*.la' -delete
rm -rf %{buildroot}%{_datadir}/locale

%post
/sbin/ldconfig
# Haze loads its plugins and libpurple when it starts: stop it so Mission
# Control starts the new code and reconnects. Busybox pkill -x sees only the
# first 15 characters of the name.
pkill -f "^/usr/libexec/telepathy-haze$" || :

%postun -p /sbin/ldconfig

%files
%license COPYING
%{_libdir}/libpurple.so.*
%{_libdir}/purple-2/
%{_datadir}/purple/
%{_datadir}/sounds/purple/

%files devel
%{_includedir}/libpurple/
%{_libdir}/libpurple.so
%{_libdir}/pkgconfig/purple.pc
%{_datadir}/aclocal/purple.m4

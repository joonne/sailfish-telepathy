%global commit 2681f09490cf55554ce6010ceb24e60d0ab9c2a7

Name:       tdlib-purple
Summary:    Telegram protocol plugin for libpurple
Version:    0.8.1+git20250517
Release:    1
License:    GPLv2+
URL:        https://github.com/maemo-leste-upstream-forks/tdlib-purple
# Maemo Leste fork (branch maemo/excalibur), version 20250517.
Source0:    https://github.com/maemo-leste-upstream-forks/tdlib-purple/archive/%{commit}.tar.gz
BuildRequires:  cmake
BuildRequires:  gettext
BuildRequires:  tdlib-devel = 1.8.35
BuildRequires:  pkgconfig(purple)
BuildRequires:  pkgconfig(libwebp)
BuildRequires:  pkgconfig(libpng)

%description
tdlib-purple adds the telegram-tdlib protocol to libpurple. With
telepathy-haze it provides Telegram accounts to Telepathy.

%prep
%autosetup -n %{name}-%{version}/upstream

%build
mkdir -p build
cd build
cmake .. \
    -DCMAKE_INSTALL_PREFIX=%{_prefix} \
    -DCMAKE_BUILD_TYPE=Release \
    -DNoVoip=TRUE
%make_build

%install
cd build
%make_install
%find_lang %{name}

%files -f build/%{name}.lang
%license LICENSE
%{_libdir}/purple-2/libtelegram-tdlib.so
%{_datadir}/pixmaps/pidgin/protocols/*/telegram.png
%{_datadir}/metainfo/tdlib-purple.metainfo.xml

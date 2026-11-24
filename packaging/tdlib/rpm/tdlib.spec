%global commit 8d08b34e22a08e58db8341839c4e18ee06c516c5

Name:       tdlib
Summary:    Telegram Database library
Version:    1.8.35
Release:    1
License:    BSL-1.0
URL:        https://github.com/tdlib/td
# The TDLib commit pinned by maemo-leste-upstream-forks/tdlib-purple.
Source0:    https://github.com/tdlib/td/archive/%{commit}.tar.gz
BuildRequires:  cmake
BuildRequires:  gperf
BuildRequires:  openssl-devel
BuildRequires:  zlib-devel

%description
TDLib is a cross-platform library for building Telegram clients.

%package devel
Summary:    Static TDLib libraries and headers
Requires:   openssl-devel
Requires:   zlib-devel

%description devel
Static TDLib libraries, headers and CMake files for linking Telegram clients
such as tdlib-purple.

%prep
%autosetup -n %{name}-%{version}/upstream

%build
# The SDK engine has no swap and a 32-bit compiler, and TDLib's largest
# sources need several GB each: no debug info, eager GC, two jobs.
export CFLAGS="%{optflags} -g0"
export CXXFLAGS="%{optflags} -g0 --param ggc-min-expand=20 --param ggc-min-heapsize=32768"
mkdir -p build
cd build
cmake .. \
    -DCMAKE_INSTALL_PREFIX=%{_prefix} \
    -DCMAKE_INSTALL_LIBDIR=%{_lib} \
    -DCMAKE_BUILD_TYPE=Release
make -j2

%install
cd build
%make_install

%files devel
%license LICENSE_1_0.txt
%{_includedir}/td
%{_libdir}/libtd*
%{_libdir}/cmake/Td
%{_libdir}/pkgconfig/td*.pc

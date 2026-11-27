# Jolla's aarch64 glibc and kernel headers, unpacked into the sysroot of
# cross-aarch64-gcc. Jolla builds these cross packages internally but does
# not publish them; rust.spec needs them to build the aarch64 std.
%define sysroot /opt/cross/aarch64-meego-linux-gnu/sys-root

# The payload is aarch64: don't strip it or derive host dependencies from it.
%global debug_package %{nil}
%global __os_install_post %{nil}
AutoReqProv:    no

Name:           cross-aarch64-glibc
Version:        2.41+git5
Release:        1
Summary:        aarch64 glibc and kernel headers for cross-aarch64-gcc
License:        LGPL-2.1-or-later AND GPL-2.0-only
URL:            https://github.com/sailfishos/glibc
Source0:        glibc-2.41+git5-1.11.2.jolla.aarch64.rpm
Source1:        glibc-devel-2.41+git5-1.11.2.jolla.aarch64.rpm
Source2:        glibc-headers-2.41+git5-1.11.2.jolla.aarch64.rpm
Source3:        linux-glibc-devel-4.4.302-1.8.1.jolla.aarch64.rpm
BuildRequires:  cpio
Requires:       cross-aarch64-sysroot
Provides:       cross-aarch64-glibc-devel = %{version}-%{release}
Provides:       cross-aarch64-glibc-headers = %{version}-%{release}
Provides:       cross-aarch64-kernel-headers = 4.4.302

%description
The aarch64 glibc, glibc-devel, glibc-headers and linux-glibc-devel RPMs of
Sailfish OS 5.1.0.11, unpacked into %{sysroot}.

%prep
%setup -q -T -c -n %{name}-%{version}/upstream

%build

%install
mkdir -p %{buildroot}%{sysroot}
cd %{buildroot}%{sysroot}
for rpm in %{SOURCE0} %{SOURCE1} %{SOURCE2} %{SOURCE3}; do
    rpm2cpio "$rpm" | cpio -idm --quiet
done

%files
%{sysroot}/*

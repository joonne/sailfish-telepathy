Name:       signal-register
Summary:    D-Bus service that registers or links Sailfish OS as a Signal device
Version:    0.1.0
Release:    14
License:    AGPL-3.0-or-later
Source0:    %{name}-%{version}.tar.gz
# vendor/, vendor-config.toml and THIRD-PARTY-LICENSES come from ./vendor.sh,
# run before sfdk build.
BuildRequires:  cmake
BuildRequires:  rust >= 1.95
BuildRequires:  rust-std-static
BuildRequires:  cargo >= 1.95
BuildRequires:  protobuf-compiler
# The well-known types (google/protobuf/*.proto) that libsignal imports.
BuildRequires:  protobuf-devel
BuildRequires:  pkgconfig(openssl)

# Cargo builds for the compiler's own host unless told the target.
%ifarch aarch64
%define cargo_triple aarch64-unknown-linux-gnu
%endif
%define cargo_out target-rpm/%{?cargo_triple}%{!?cargo_triple:.}/release

%description
Registers this device with Signal as the primary device for a phone number:
captcha, SMS code and confirmation, driven over D-Bus by the Signal account in
Settings. Or links it to Signal on another phone, which scans a QR code. Stores the registration with Presage for the Signal connection
manager. Sets the account's PIN: backs the account key up to Signal and turns
on registration lock.

%prep
%setup -q -n %{name}-%{version}

%build
test -f vendor-config.toml || { echo "run ./vendor.sh before building" >&2; exit 1; }
test -f THIRD-PARTY-LICENSES || { echo "run ./vendor.sh before building" >&2; exit 1; }
# Keep cargo's cache, configuration and output apart from host builds in the tree.
export CARGO_HOME="$PWD/.cargo-rpm"
export CARGO_TARGET_DIR="$PWD/target-rpm"
mkdir -p "$CARGO_HOME"
sed "s|directory = \"vendor\"|directory = \"$PWD/vendor\"|" vendor-config.toml > "$CARGO_HOME/config.toml"
export PROTOC=/usr/bin/protoc
%ifarch aarch64
export SB2_RUST_TARGET_TRIPLE=%{cargo_triple}
export CARGO_BUILD_TARGET=%{cargo_triple}
export CFLAGS_aarch64_unknown_linux_gnu="$CFLAGS"
export CXXFLAGS_aarch64_unknown_linux_gnu="$CXXFLAGS"
# sb2 maps cc to the target compiler; host code (build scripts, and the SQLite
# that sqlx-macros links) needs host-gcc. cc-rs adds the generic CFLAGS to
# every compile, so rpm's target flags must only reach the target's.
unset CFLAGS CXXFLAGS
export HOST_CC=host-gcc
export CC_i686_unknown_linux_gnu=host-gcc
export CFLAGS_i686_unknown_linux_gnu=-O2
export CXXFLAGS_i686_unknown_linux_gnu=-O2
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-meego-linux-gnu-gcc
export CC_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-gcc
export CXX_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-g++
export AR_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-ar
export PKG_CONFIG_ALLOW_CROSS_aarch64_unknown_linux_gnu=1
# No libclang for boring-sys's bindgen here: bindings made on a PC
# (boring-bindings/README.md).
export BORING_BSSL_PREGENERATED_BINDINGS="$PWD/boring-bindings/%{cargo_triple}.rs"
%endif
cargo build --release --offline --locked --bin signal-register

# The tests need a dbus-daemon and run on the host: cargo test.

%install
install -D -m 755 %{cargo_out}/signal-register %{buildroot}%{_libexecdir}/signal-register
install -D -m 644 -t %{buildroot}%{_datadir}/dbus-1/services data/io.github.sailfish_telepathy.SignalRegister.service

%files
%license LICENSE THIRD-PARTY-LICENSES
%{_libexecdir}/signal-register
%{_datadir}/dbus-1/services/io.github.sailfish_telepathy.SignalRegister.service

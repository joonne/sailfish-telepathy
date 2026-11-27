Name:       signal-register
Summary:    D-Bus service that registers Sailfish OS as the primary Signal device
Version:    0.1.0
Release:    1
License:    AGPL-3.0-or-later
Source0:    %{name}-%{version}.tar.gz
# vendor/ and vendor-config.toml come from ./vendor.sh, run before sfdk build.
BuildRequires:  rust >= 1.95
BuildRequires:  rust-std-static
BuildRequires:  cargo >= 1.95
BuildRequires:  protobuf-compiler
BuildRequires:  pkgconfig(openssl)

%description
Registers this device with Signal as the primary device for a phone number:
captcha, SMS code and confirmation, driven over D-Bus by the Signal account in
Settings. Stores the registration with Presage for the Signal connection
manager.

%prep
%setup -q -n %{name}-%{version}

%build
test -f vendor-config.toml || { echo "run ./vendor.sh before building" >&2; exit 1; }
# Keep cargo's cache, configuration and output apart from host builds in the tree.
export CARGO_HOME="$PWD/.cargo-rpm"
export CARGO_TARGET_DIR="$PWD/target-rpm"
mkdir -p "$CARGO_HOME"
sed "s|directory = \"vendor\"|directory = \"$PWD/vendor\"|" vendor-config.toml > "$CARGO_HOME/config.toml"
export PROTOC=/usr/bin/protoc
%ifarch aarch64
export SB2_RUST_TARGET_TRIPLE=aarch64-unknown-linux-gnu
export CFLAGS_aarch64_unknown_linux_gnu="$CFLAGS"
export CXXFLAGS_aarch64_unknown_linux_gnu="$CXXFLAGS"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-meego-linux-gnu-gcc
export CC_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-gcc
export CXX_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-g++
export AR_aarch64_unknown_linux_gnu=aarch64-meego-linux-gnu-ar
export PKG_CONFIG_ALLOW_CROSS_aarch64_unknown_linux_gnu=1
%endif
cargo build --release --offline --locked --bin signal-register

# The tests need a dbus-daemon and run on the host: cargo test.

%install
install -D -m 755 target-rpm/release/signal-register %{buildroot}%{_libexecdir}/signal-register
install -D -m 644 -t %{buildroot}%{_datadir}/dbus-1/services data/io.github.sailfish_telepathy.SignalRegister.service

%files
%{_libexecdir}/signal-register
%{_datadir}/dbus-1/services/io.github.sailfish_telepathy.SignalRegister.service

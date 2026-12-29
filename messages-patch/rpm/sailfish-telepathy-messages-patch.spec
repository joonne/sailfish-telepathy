Name:       sailfish-telepathy-messages-patch
Summary:    Patchmanager patch showing Telegram and Signal features in Messages
Version:    0.2.0
Release:    15
License:    BSD-3-Clause
BuildArch:  noarch
BuildRequires:  python3-base
Source0:    %{name}-%{version}.tar.gz
Requires:   patchmanager
Requires:   jolla-messages
Requires:   sailfish-telepathy-messages
Requires(postun): dconf

%description
A patch for Patchmanager to Messages' QML, showing what sailfish-telepathy's
Telegram and Signal accounts provide: group names and sender names, sent,
delivered and read marks, reactions, edited messages, photos and files under
their message, and typing. Enable it in Settings > Patchmanager, then let
Patchmanager restart Messages: until it restarts, Messages is only partly
patched.

Unapply it before an OS upgrade.

%define patchdir %{_datadir}/patchmanager/patches/sailfish-telepathy-messages

%prep
%setup -q -n %{name}-%{version}

%build

%check
make check

%install
install -D -m 644 -t %{buildroot}%{patchdir} patch.json unified_diff.patch

%postun
# Gone, the patched Messages no longer shows reactions under their message:
# commhistoryd writes its reaction lines again, for each signed-in user.
if [ "$1" -eq 0 ]; then
    for bus in /run/user/*/dbus/user_bus_socket; do
        [ -S "$bus" ] || continue
        uid=$(basename "$(dirname "$(dirname "$bus")")")
        user=$(getent passwd "$uid" | cut -d: -f1)
        [ -n "$user" ] || continue
        su "$user" -s /bin/sh -c \
            "DBUS_SESSION_BUS_ADDRESS=unix:path=$bus dconf reset /apps/commhistoryd/reaction-lines" || :
    done
fi

%files
%license LICENSE
%dir %{patchdir}
%{patchdir}/patch.json
%{patchdir}/unified_diff.patch

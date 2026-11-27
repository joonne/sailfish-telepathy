#!/bin/sh

# Run rpmbuild for packaging/<package>/ in a plain chroot of an SDK target
# snapshot, without scratchbox2. Runs inside the SDK build engine; build.sh
# calls it when CHROOT=1. For packages whose tools break under sb2: the
# upstream bootstrap rustc deadlocks in libsb2 while jemalloc initialises.
#
# Build dependencies must already be installed in the snapshot, for example
# with `sfdk -c target=<target> build-shell --maintain zypper in ...`.
#
# Usage: chroot-rpmbuild.sh <package> <sfdk-target> [rpmbuild-arg...]

set -eu

package=$1
target=$2
shift 2
here=$(cd "$(dirname "$0")" && pwd)
dir="$here/$package"
root=/srv/mer/targets/$target.default
arch=${target##*-}

[ -d "$root" ] || { printf 'error: no such target snapshot: %s\n' "$root" >&2; exit 1; }

mounts="/proc /dev /home"
cleanup() {
    for m in $mounts; do sudo umount -R -l "$root$m" 2>/dev/null || true; done
}
trap cleanup EXIT INT TERM HUP
for m in $mounts; do
    sudo mkdir -p "$root$m"
    sudo mount --rbind "$m" "$root$m"
    # Keep the binds out of the engine's shared mount propagation.
    sudo mount --make-rslave "$root$m"
done

# As mb2 does: build in place from the spec's setup directory.
sudo chroot --userspec="$(id -u):$(id -g)" "$root" /usr/bin/env -i \
    HOME=/tmp PATH=/usr/bin:/bin:/usr/sbin:/sbin LANG=C \
    /bin/sh -c 'cd "$1" && shift && exec rpmbuild "$@"' sh "$dir/upstream" \
    --build-in-place --target="$arch" \
    --define "_smp_mflags -j$(nproc)" \
    --define "_rpmdir $here/RPMS" \
    --define "_sourcedir $dir/rpm" \
    --define "_rpmfilename %%{name}-%%{version}-%%{release}.%%{arch}.rpm" \
    "$@" \
    -bb "$dir/rpm/$package.spec"

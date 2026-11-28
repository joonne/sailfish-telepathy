# Rust 1.95 in the Sailfish SDK

**Why:** Presage needs Rust ≥ 1.85 (edition 2024); the 5.2.0.22 SDK target ships 1.75. We build Jolla's own rust 1.95 packaging (sailfishos/rust `1.95.0+git1`) once and install it into the SDK. Only needed again for a newer Rust or a new SDK tooling.

All sources are pinned in `packaging/sources.txt` (upstream tarballs, signatures checked). RPMs land in `packaging/RPMS/`, which is git-ignored: keep a copy.

## How the SDK runs Rust

- The aarch64 target `SailfishOS-5.2.0.22-aarch64` uses the i486 tooling `SailfishOS-5.1.0.11`. Under scratchbox2, `rustc` and `cargo` run natively from the **tooling**; the **target** only holds stub `rust`/`cargo` packages and the standard libraries.
- So the real compiler is built for i486, and the aarch64 standard library is cross-built in the same build with Jolla's cross gcc.

## Build (in this order)

| Step | Command | Output | Notes |
| --- | --- | --- | --- |
| 1. LLVM 20.1.8 | `packaging/build.sh llvm SailfishOS-5.1.0.11-i486` | `llvm`, `llvm-libs`, `llvm-devel` (i486) | rust 1.95 needs `llvm-devel >= 20.1.7`; the SDK has 15. ~7 h. |
| 2. Cross sysroot | `packaging/build.sh cross-aarch64-glibc SailfishOS-5.1.0.11-i486` | `cross-aarch64-glibc` (i486) | Jolla does not publish `cross-aarch64-glibc*`/`-kernel-headers`; this unpacks Jolla's aarch64 glibc and kernel-header RPMs into `/opt/cross/aarch64-meego-linux-gnu/sys-root`. |
| 3. Prepare the i486 snapshot | see below | | |
| 4. Rust 1.95 | `CHROOT=1 packaging/build.sh rust SailfishOS-5.1.0.11-i486` | `rust`, `cargo`, `rust-std-static-{i686,aarch64}-unknown-linux-gnu` (i486), … | About 6 hours on the engine. |
| 5. Target stubs | `packaging/build.sh rust SailfishOS-5.2.0.22-aarch64` | stub `rust`, `cargo` (aarch64) | The spec's non-x86 half. |
| 6. rust-cross | `packaging/build.sh rust-cross SailfishOS-5.1.0.11-i486` | `rust-std-static-*` as aarch64 RPMs | Repackages the std RPMs from step 4. |

Step 3, once, in the i486 build snapshot (not the base target):

```sh
cd packaging/rust
sfdk -c target=SailfishOS-5.1.0.11-i486 build-shell --maintain \
    zypper --non-interactive rm clang clang-tools-extra clang-libs
sfdk -c target=SailfishOS-5.1.0.11-i486 build-shell --maintain \
    zypper --non-interactive in --allow-vendor-change --allow-unsigned-rpm \
    ../RPMS/llvm-20.1.8-1.i486.rpm ../RPMS/llvm-libs-20.1.8-1.i486.rpm \
    ../RPMS/llvm-devel-20.1.8-1.i486.rpm ../RPMS/cross-aarch64-glibc-*.i486.rpm \
    xz-devel libcurl-devel
```

Then let sfdk install the remaining build requirements, for example by starting a normal `packaging/build.sh rust SailfishOS-5.1.0.11-i486` and stopping it once `%build` starts (or install them with `zypper in` as above).

## Pitfalls found

- **Clang 15 blocks LLVM 20.** An earlier build left clang 15 in the snapshot; it needs `libLLVM-15.so`, so zypper refuses to replace `llvm-libs`. Our LLVM also has a different vendor, so it needs `--allow-vendor-change`.
- **The upstream bootstrap rustc deadlocks under scratchbox2.** It uses jemalloc; libsb2 calls back into `malloc` while jemalloc initialises. Hence `CHROOT=1`: `packaging/chroot-rpmbuild.sh` runs rpmbuild in a plain chroot of the target snapshot inside the engine.
- **The engine has a 32-bit kernel:** about 3.5 GB RAM and ~3 GB address space per process, whatever the VM is given. Compiling cargo with parallel jobs runs LLVM out of memory, so the spec's `%build` retries with one job (`-j 1` throughout would take far longer). There is also no swap; a 4 GB `/swapfile` (`sudo swapon /swapfile` after each engine restart) is a safety margin.
- **Chroot mounts are shared.** `/home` is a shared mount in the engine; unmounting a bind of it without `--make-rslave` also unmounts the engine's own `/home/joonne` (restart the engine to recover).
- **Don't edit `build.sh` while it runs;** sh reads scripts incrementally.
- **Hard links fail on the engine's `/home`** (a VirtualBox shared folder). Each x.py run then copies the unchanged compiler with a new modification time, and bootstrap throws away the standard library built with it, and so everything after it. The spec moves the standard library's `.stamp` files forward before each x.py run (`keep_std_stamps`).
- **rpm expands macros in spec comments:** write `%%build`, not `%build`.
- **Re-running only `%build`** (`--noprep`): move `upstream/bootstrap.toml` aside first, or configure refuses to run.

## Install

Into a cloned tooling and a second copy of the 5.2.0.22 target, so the stock ones stay intact. sfdk can only clone a target onto its own tooling, so the target is reinstalled from a tarball of its base root filesystem, pointed at the cloned tooling.

```sh
R=$PWD/packaging/RPMS
yes | sfdk tools tooling clone SailfishOS-5.1.0.11 SailfishOS-5.1.0.11-rust
sfdk tools tooling exec SailfishOS-5.1.0.11-rust zypper --non-interactive rm clang clang-libs
# tooling exec is a chroot: copy the RPMs into the tooling first.
sfdk engine exec sh -c "sudo mkdir -p /srv/mer/toolings/SailfishOS-5.1.0.11-rust/tmp/rust && sudo cp \
    $R/llvm-libs-20.1.8-1.i486.rpm $R/rust-1.95.0+git1-1.i486.rpm $R/cargo-1.95.0+git1-1.i486.rpm \
    $R/rust-std-static-i686-unknown-linux-gnu-1.95.0+git1-1.i486.rpm /srv/mer/toolings/SailfishOS-5.1.0.11-rust/tmp/rust/"
sfdk tools tooling exec SailfishOS-5.1.0.11-rust sh -c \
    'zypper --non-interactive in --allow-vendor-change --allow-unsigned-rpm /tmp/rust/*.rpm && rm -rf /tmp/rust'

sfdk engine exec sh -c 'sudo tar -C /srv/mer/targets/SailfishOS-5.2.0.22-aarch64 --numeric-owner \
    -cjf ~/SailfishOS/images/SailfishOS-5.2.0.22-aarch64-rust.tar.bz2 .'
yes | sfdk tools target install-custom SailfishOS-5.2.0.22-aarch64-rust \
    ~/SailfishOS/images/SailfishOS-5.2.0.22-aarch64-rust.tar.bz2 \
    --tooling SailfishOS-5.1.0.11-rust --no-snapshot
# target exec runs under sb2, which sees /home but maps /tmp to the engine's.
sfdk tools target exec SailfishOS-5.2.0.22-aarch64-rust zypper --non-interactive in \
    --allow-vendor-change --allow-unsigned-rpm \
    $R/rust-1.95.0+git1-1.aarch64.rpm $R/cargo-1.95.0+git1-1.aarch64.rpm \
    $R/rust-std-static-aarch64-unknown-linux-gnu-1.0+git3-1.aarch64.rpm \
    $R/rust-std-static-i686-unknown-linux-gnu-1.0+git3-1.aarch64.rpm
```

Build Rust packages with `sfdk -c target=SailfishOS-5.2.0.22-aarch64-rust -c no-snapshot build`. The engine disk is too small for a snapshot of this target as well; grow it with `sfdk engine set vm.storage-size=<MB>` to use snapshots.

- **Answer sfdk's prompts.** Without `yes |`, `tools clone` reads end-of-file and repeats "Please answer yes or no." forever.
- **The rust-cross packages are versioned `1.0+git3`** (Jolla's design); they carry the 1.95 standard library and provide the unversioned `rust-std-static` the stub `rust` requires.
- **Cargo needs the target named** (`CARGO_BUILD_TARGET`), or it builds for the i686 compiler host. Host C code (build scripts, the SQLite `sqlx-macros` links) needs `HOST_CC=host-gcc`, and rpm's `CFLAGS` must be moved into `CFLAGS_aarch64_unknown_linux_gnu`: cc-rs adds the generic `CFLAGS` to host compiles too. See `signal-register/rpm/signal-register.spec`.

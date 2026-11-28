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

## Install (planned, to verify)

1. Clone the tooling and the target, so the stock ones stay intact (`sfdk tools clone`).
2. Into the tooling clone: `llvm-libs`, `rust`, `cargo`, `rust-std-static-i686-unknown-linux-gnu` and `rust-std-static-aarch64-unknown-linux-gnu` (i486), replacing rust 1.75.
3. Into the target clone: the stub `rust` and `cargo` (step 5) and the rust-cross std packages (step 6).
4. Check: `rustc --version` inside the target reports 1.95.0, then build `signal-register`.

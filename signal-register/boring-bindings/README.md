# BoringSSL bindings for the device build

The SVR2 backup of the account key (Presage's `cdsi` feature) needs
libsignal-net, which uses BoringSSL through `boring-sys`. Its build script runs
bindgen, which needs libclang, and the Sailfish OS SDK has none. So
`boring-sys` (fork: github.com/joonne/boring, branch `sailfish`) takes bindings
generated on a PC from `BORING_BSSL_PREGENERATED_BINDINGS`, which the RPM spec
sets. Host builds (`cargo test`) run bindgen as usual.

`aarch64-unknown-linux-gnu.rs` is a copy of telepathy-signal's
`backend/boring-bindings/aarch64-unknown-linux-gnu.rs`, for the same
boring-sys. Keep the two in step; that README says how to regenerate it.

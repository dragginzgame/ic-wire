# Installed IC instruction runner

The native driver uses IC Testkit’s managed PocketIC server. It verifies the
prepared executable, starts the server with time and output limits, and installs
a disposable canister for each measured profile. After the queries it deletes
the canisters, closes the instance, checks its deletion status, and stops the
server. The run retains the server logs and process cleanup report.

The [qualification lockfile](../Cargo.lock) selects Testkit, PocketIC and the
guest’s Platform Runtime. The instruction-counter guest uses the
`system-raw` feature for its IC query export. Simulator dependencies are
confined to qualification.

From the repository root, explicitly select a prepared server:

```sh
POCKET_IC_BIN=/absolute/path/to/pocket-ic make measure-consumer-ic
```

The command requires curl and never downloads a server. It uses locked Cargo dependencies,
creates fresh per-profile guest targets and retains instructions.json,
compiler identity and the exact measured artifacts under qualification/target.
The report contains current measurements without a historical comparison gate.
Counter intervals include result destruction and loop overhead; setup and raw
reply wrapping are outside them. Loop control is reported, not subtracted.

The [measurement contract](../../docs/design/performance.md) records operations
and evidence limits. Focused checks for the native driver, without starting a server:

```sh
cargo metadata --manifest-path qualification/Cargo.toml --format-version 1 --locked > /dev/null
cargo clippy --manifest-path qualification/Cargo.toml -p ic-wire-instructions --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --manifest-path qualification/Cargo.toml -p ic-wire-instructions --no-deps --locked
```

All common Cargo, Rust, Rustdoc and Clippy lints are inherited by the driver.
Ordinary library requirements allow compatible updates; the lockfile fixes the
reviewed graph and the Toko Tooling source selection remains exact.
Root dependency commands and formatting include this package through the
qualification workspace. The measurement target admits the qualification Toko Tooling selection.
The inherited package source/license markers are development-only; all packages
remain unpublished. Ordinary consumer tests need neither this runner nor a server.

To print the bounded list's native allocation measurements, run from the repository root:

```sh
cargo run --locked --manifest-path qualification/Cargo.toml -p ic-wire-compatibility --example numeric-bounded
```

Each `numeric-*-ic` Cargo example builds an IC query as a Wasm cdylib. The
`numeric-*` native examples run the same codecs and inputs with an instrumented
allocator. The IC targets use Platform Runtime’s raw system calls. Use the
numeric runner to build and measure all four representations at opt-z and opt-3:

```sh
POCKET_IC_BIN=/absolute/path/to/pocket-ic bash qualification/ic-wire-instructions/run.sh --numeric
```

The Wire rows compare list field representations inside the same sparse
message root. Each measured payload includes its empty extension block.

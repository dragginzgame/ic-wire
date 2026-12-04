# IC Wire

Evolvable messages over bounded Serde/Postcard, with optional schema collection,
bulk-field advice and generated TypeScript clients. The codec is `no_std` with `alloc`,
Wasm-safe and independent of IC SDKs. Rust 1.100.0 is the compiler floor and the
pinned development toolchain.

`ic-wire` re-exports the macros from its matching `ic-wire-derive` release.
Start with the [package guide](crates/ic-wire/README.md) for installation, a Rust
round trip, feature flags and TypeScript delivery.

- One `Encoding` selection covers payloads and request/response frames.
- Derive `Wire` on message structs and tuple structs. Each derived record carries a sparse
  extension block. Closed enum payloads recursively project their fields.
- Owned, reusable `Vec` and caller-slice outputs share bounded field admission.
- Explicit byte, text, list and packed fields retain consumer-selected layouts.
- The `typescript` feature adds schema collection and generated clients backed
  by one bundled TypeScript interpreter. The message derive works with default features.
- Transport, authentication, retries, endpoint execution and deployment belong
  to consuming applications.

Limits cover bytes, conservative allocation charges, traversal nodes and depth;
they are not a process heap cap. Custom Serde work remains trusted. Preserve
original bytes for signing, hashing and retries because decode/re-encode may
normalize collections or accepted noncanonical encodings.

For existing clients or stored positional payloads, follow the
[pre-0.33 migration guide](crates/ic-wire/README.md#upgrading-from-the-pre-033-positional-format).

## Repository map

| Path | Responsibility |
| --- | --- |
| `crates/ic-wire/` | Portable codec, field adapters and optional schema tooling |
| `crates/ic-wire-derive/` | Typed message projections and optional schema metadata |
| `qualification/` | Private contract tests and standalone consumer workspace |
| `qualification/ic-wire-instructions/` | Private native simulator driver |
| `vendor/toko-tooling/` | Snapshot-owned tooling; no local edits |

## Developing Wire

Read the [contributor instructions](AGENTS.md) for Wire’s product constraints.
Run these setup commands from the repository root:

```sh
rustup show
cargo fetch --locked
cargo fetch --locked --manifest-path qualification/Cargo.toml
make qualification-tooling-check
make install-tools
make install-hooks
```

`make help` lists the available checks. Choose one for the contract you changed.
For example, `make test-host` runs native schema tests and `make check-wasm-host`
executes a derived schema on Wasm. See the [qualification guide](qualification/README.md)
for prerequisites, byte fixtures and benchmark commands. The [CI workflow](.github/workflows/ci.yml)
defines the checks that run on GitHub.

The [tooling receipt](.toko-tooling.snapshot) records the installed bundle.
After updating its Cargo selection, run `make toko-tooling-preview` to review
the changes and `make toko-tooling-update` to apply them. Run
`make qualification-tooling-check` to verify the snapshot and both workspaces.

## Design and evidence

- [Current architecture and contracts](docs/DESIGN.md)
- [Current feature scope](docs/design/parity.md)
- [Performance measurement scope](docs/design/performance.md)
- [Package/browser verification and release procedure](docs/release.md)
- [Changelog](CHANGELOG.md) and [Apache License 2.0](LICENSE.md)

Measurements apply to their recorded workloads and source hashes. Current-only
Wasm size and IC instruction runners report costs separately; correctness checks
do not establish performance.

## Licensing

Wire's first-party source in this tree, including both product crates and the
bundled TypeScript runtime, uses the [Apache License 2.0](LICENSE.md) beginning
with release 0.31.1. The published 0.31.0 archives carry their
original licence. The installed Toko Tooling baseline and vendored tools are
covered by the [Toko Tooling licence](LICENSES/toko-tooling.md). External
dependencies retain their respective licences.

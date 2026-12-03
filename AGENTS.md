# IC Wire

Read [Toko Tooling](TOKO-TOOLING.md), the [README](README.md) and the
[design contract](docs/DESIGN.md) before implementation. Wire adopts the installed
Toko Tooling baseline with the following product constraints.

## Product contract

- Apply the approved [hard cut](docs/DESIGN.md#current-contract) when changing
  the API, format, schema, acceptance rules or budgets. Record intentional
  changes and qualify the current contract with independent evidence.
- Keep one Wasm-safe production codec on published Serde/Postcard, independent
  of SDKs and native tools. Consumers own their Serde representations and
  collection normalization. A change of codec requires a separate design decision.
- Admit work before codec-controlled allocation and preserve typed errors for
  malformed input. Account explicitly for work performed by trusted custom Serde.
- Downstream applications own endpoint execution, transport, authentication,
  retries and deployment. Platform Types owns Principal/Account identities and
  their Serde implementations. Keep Wire's schema integration optional.
- Require measured justification for new abstraction layers and per-type codec
  specialization. Prioritize total uncompressed Wasm at opt-z. Report opt-3
  regressions, IC instructions, allocation and payload bytes separately.
- Keep design decisions concise. Introduce orchestration for a concrete caller
  and require a destination contract, provenance and focused qualification for reuse.

## Qualification layout

Keep the public packages under `crates/` in the root virtual workspace. The
private compatibility, consumer and instruction packages live directly under
`qualification/` and share its manifest and lockfile. Use published Host, Build
and Testkit for native tooling. Confine simulator dependencies and the optional
dev-only Candid comparator to qualification.

Product packages forbid unsafe code. The qualification workspace denies unsafe
code so guests can narrowly expect the Rust 2024 export attribute. The native
instruction driver forbids unsafe code.

## Dependency selection

Use Cargo-compatible registry requirements and qualify each workspace's locked
selection. Check affected consumers after supplier updates. New benchmark claims
require new measurements.

Update and qualify the runtime and derive crates together. Their generated
metadata API requires exact version coupling. Both workspaces also select the
same exact authenticated Toko Tooling bundle.

Install tooling through the authenticated exporter and use the immutable
references in its installed baseline. The compiler is Rust 1.100.0.
`make toko-tooling-check` verifies the root declarations, lockfile and snapshot.
`make qualification-tooling-check` also compares the two workspace selections.
`make snapshot-check` verifies the installed bytes.

## Release scope

Follow the installed baseline and [package publication procedure](docs/release.md)
for requested releases. Consumer migration, production rollout, live persisted-state
changes and deletion of the original repository each require separate authorization.

## Wire licence and contribution exception

For work after v0.31.0, Wire's first-party product uses Apache-2.0 and external
pull requests require the Apache-2.0 inbound CLA. Wire owns `LICENSE.md`,
`CONTRIBUTING.md` and `CLA.md`. Keep them outside the tooling snapshot. Both
workspaces inherit SPDX licence metadata, and both public packages ship
byte-identical copies of the root licence. Vendored tooling and third-party
components retain their suppliers' terms.

# Package verification and release

Wire publishes `ic-wire` and `ic-wire-derive` together. The
[workspace manifest](../Cargo.toml) records the package version, and the
[changelog](../CHANGELOG.md) records pending and released changes. Qualification
packages are private and use their own [lockfile](../qualification/Cargo.lock).

## Planning pre-1.0 releases

Group related breaking changes that are ready together into one minor release
so consumers can update their Rust code and regenerate affected clients once.
Use a patch for compatible changes. Describe the affected surface in each
release note so consumers can tell whether a change affects their generated
client, Rust source, retained bytes or deployment. A correctness fix can ship
as soon as its affected contracts have been checked.

Before proposing 1.0, maintainers should be ready to support the frame layout
and method identity rules, public error categories and limit accounting, and
the schema metadata shared by derive, generator and runtime. Review each
against literal frames, allowance boundaries and Rust/TypeScript exchange.
Document which future changes would require a major version and how consumers
can identify them. The release decision stays with the maintainers.

## Package contract

Both product manifests select crates.io and contain package README and repository
metadata. Archive checks compare the included licence with the root licence.
The bundled TypeScript runtime is included by `include_str!` and is available to
archive consumers generating clients. No separate npm runtime is required.
Rust 1.100.0 is the supported compiler floor.

The [package guide](../crates/ic-wire/README.md) covers encoding, field layouts
and TypeScript delivery. Ship generated clients with their matching runtime.

## Preparation checks

Run from the repository root with locked Rust dependencies already fetched:

```sh
make check-packages
# Install the private compiler if it is not already prepared:
npm ci --prefix qualification/typescript --ignore-scripts --no-audit --no-fund
# Use the client directory printed by check-packages and a prepared Chromium:
make check-browser CLIENT_DIR=/absolute/path/to/run/client BROWSER=/absolute/path/to/chrome
```

These are broad archive/browser checks for release preparation. `check-packages`
assembles both crates and extracts fresh copies under `target/`. It checks
README/licence inclusion, tests the core archive with all features, and copies
the real qualification consumer into scratch storage. The consumer checks literal
frames, metadata generation and published Platform Types identities. The script
also executes codec-only and derived Platform schema consumers on Wasm.

Only scratch manifests receive an empty `[workspace]` and local derive patch;
product source is not rewritten. This verifies archive contents without relying
on registry availability of the coordinated derive version. It is not proof that
registry consumers resolve the same packages without patches. Archive builds
resolve their scratch manifests using the caller’s Cargo settings; final
registry-dependent verification is separate.

The browser check compiles generated TypeScript to strict ES2022 modules with
rewritten `.js` imports, then executes the local fixture in the selected browser.
Its headless invocation disables Chromium's sandbox for this controlled test;
that is not an application deployment recommendation. It covers literal frames,
BigInt, UTF-8, typed arrays, selected spans, ownership, limits and malformed input.

## Publication procedure

A request to release, ship or deploy Wire includes GitHub delivery and crates.io
publication of both product packages. Follow the [delivery scope](../TOKO-TOOLING.md#scope-and-authorization)
and use the manual publication steps below.

For a version bump, update `workspace.package.version` and the exact
`ic-wire-derive` requirement in the root `Cargo.toml` together. Match the new
requirement in [the pinning exception](../ci/dependency-pinning-exceptions.json).

1. Review final source, versions, package lists and dependency selections. Verify
   registry state and credentials at delivery time; do not treat old supplier
   freshness observations as a current review.
2. Reuse unchanged focused runtime evidence and rerun checks affected by changed
   contents or dependencies. Keep final archive verification fresh.
3. Push the prepared version to GitHub and verify the remote commit.
   Publish `ic-wire-derive` at that version first. Once its selected version is visible in the
   registry index, verify the core archive against that actual dependency.
4. Publish `ic-wire`. Confirm both versions and build a fresh registry consumer
   without path patches. Resume partial publication from observed registry state;
   never repeat or modify a version already uploaded.

```sh
cargo publish -p ic-wire-derive --locked
# After the selected derive version is available:
cargo publish -p ic-wire --all-features --locked --dry-run
cargo publish -p ic-wire --all-features --locked
```

Consumer rollout, persisted-state operations and tag creation remain separately
scoped actions. Package verification itself performs none of them.

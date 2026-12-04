# Performance measurement scope

Measure the current implementation with the real standalone consumer. Report
opt-z total uncompressed Wasm first, then opt-3, code-section bytes, payload bytes,
allocation behavior and IC instructions separately. The standalone consumer runs against the local Wire source.
Use the
[endpoint and codec benchmarks](../../qualification/README.md#many-endpoint-wasm-benchmark)
to measure size across many types.

## Standalone Wasm

Run `make measure-consumer-wasm` from the repository root with locked dependencies,
Rust 1.100.0, the Wasm target and Node prepared. It builds the upload consumer at
`wire-size` (opt-z) and `wire-speed` (opt-3) in fresh target directories, checks
zero host imports and executes each workload's assertions. Reports under
`qualification/target/wasm-measurement-*/` retain compiler identity, input hashes,
artifact hashes and total/code/other byte counts. Profile and compiler flag
overrides are rejected to keep runs reproducible. Gzip size is not measured.

The separate finite-f32 workload uses:

```sh
node qualification/ic-wire-consumer/measure-wasm.mjs wire-float-consumer
```

It checks finite values by bits, including signed zero and subnormals, and rejects
nonfinite words. Its size does not stand in for the upload workload or IC costs.

## Installed instructions

`POCKET_IC_BIN=/absolute/path/to/pocket-ic make measure-consumer-ic` measures the
upload consumer in a local simulator at both profiles. The
[native runner](../../qualification/ic-wire-instructions/README.md) uses published
Testkit for original PocketIC types and explicit bounded server/instance
ownership. It records three batches of eight repetitions for
request/response encode/decode, bad headers, truncation and loop control. Reports
retain samples and median batches without subtracting loop overhead. Every query
also checks the complete request and response against the driver’s
[independent frame literals](../../qualification/ic-wire-instructions/src/main.rs).

The runner reports measurements without a historical performance threshold.
Any future regression gate needs a separately reviewed workload and explicit
budget. These runs do not deploy a service or measure network/consensus latency.

## Allocation and limits

`make test-allocation` measures selected allocation boundaries in an isolated
process. It checks preflight refusal, output reservation, borrowed spans, field
bounds and domain validation. It is not a total-heap benchmark or a guarantee
about arbitrary custom Serde. See [qualification](../../qualification/README.md).
Native timing, full schema generation cost, cross-engine browser speed and actual
big-endian execution require their own evidence.

## Numeric list comparison

With a prepared PocketIC executable, run:

```sh
POCKET_IC_BIN=/absolute/path/to/pocket-ic bash qualification/ic-wire-instructions/run.sh --numeric
```

The runner compares ordinary, bounded and packed lists with Candid at opt-z
and opt-3. Wire payloads include the sparse root’s extension block. Compare
payload bytes, IC instructions and native allocations separately.

## Recorded comparisons

- Wire 0.34.7 inlined bounded sequence access. In the Toko Project 0.46.0 build,
  this saved 42,760 bytes at opt-z plus Binaryen and cost 261 bytes at opt-3
  plus Binaryen. [Project measurements and instruction samples](https://github.com/dragginzgame/ic-wire/blob/028fa3e261a802e70ed684c5ab3e67bf86893ae8/docs/design/performance.md#bounded-request-decoding-in-project-0460)
- The earlier Project 0.22.0 experiment isolated shared encoder and decoder
  changes on Wire 0.31.1. [Positional codec comparison](https://github.com/dragginzgame/ic-wire/blob/028fa3e261a802e70ed684c5ab3e67bf86893ae8/docs/design/performance.md#toko-project-canister)
- The positional numeric probe informed the one-element initial allocation for
  bounded lists. Its payload sizes and instruction counts describe that codec.
  [List measurements and growth decision](https://github.com/dragginzgame/ic-wire/blob/028fa3e261a802e70ed684c5ab3e67bf86893ae8/docs/design/performance.md#numeric-list-comparison)
- Exact-width packed reads and typed allowance diagnostics had different size
  costs in the upload and finite-float guests. [Wasm and IC measurements](https://github.com/dragginzgame/ic-wire/blob/028fa3e261a802e70ed684c5ab3e67bf86893ae8/docs/design/performance.md#packed-reads-and-allowance-diagnostics)

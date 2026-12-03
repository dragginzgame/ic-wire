// Run from the repository root with Binaryen 133 on PATH (or set WASM_OPT).
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { header } from './fixture.mjs';
import { flags, codeBytes } from './wasm.mjs';

const run = (tool, args) => execFileSync(tool, args, { encoding: 'utf8' }).trim();
const opt = process.env.WASM_OPT || 'wasm-opt';
const binaryen = run(opt, ['--version']);
assert.match(binaryen, /version 133\b/);
for (const [key, value] of Object.entries(process.env)) {
  if (value) assert(!/^(RUSTFLAGS$|CARGO_ENCODED_RUSTFLAGS$|RUSTC(_WORKSPACE)?_WRAPPER$|CARGO_PROFILE_|CARGO_TARGET_.*_RUSTFLAGS$)/.test(key), 'unset ' + key);
}
const target = 'qualification/target';
mkdirSync(target, { recursive: true });
const out = mkdtempSync(join(target, 'codec-scale-'));
const sha256 = bytes => createHash('sha256').update(bytes).digest('hex');
const report = { commit: run('git', ['rev-parse', 'HEAD']),
  qualification_lock: sha256(readFileSync('qualification/Cargo.lock')),
  guest: sha256(readFileSync('qualification/ic-wire-consumer/examples/codec_scale/mod.rs')), rustc: run('rustc', ['-Vv']), binaryen, flags, rows: [] };

function verify(bytes, count, encode) {
  const { exports } = new WebAssembly.Instance(new WebAssembly.Module(bytes));
  const methods = Array.from({ length: count }, (_, i) => 'm' + String(i).padStart(2, '0'));
  assert.deepEqual(Object.keys(exports).filter(k => /^m\d+$/.test(k)).sort(), methods);
  const buffer = () => new Uint8Array(exports.memory.buffer, exports.buffer(), 256);
  for (const name of methods) {
    const call = exports[name];
    for (const seed of [7, 171]) {
      const n = seed < 128 ? [seed] : [seed % 128 + 128, 1];
      const payload = [...n, 3, 114, 111, 119, 1, ...n, 1, ...n, 0];
      const frame = [...header(name, Number(encode)), ...payload];
      if (encode) {
        const len = call(seed, 256);
        assert.equal(len, frame.length);
        assert.deepEqual([...buffer().slice(0, len)], frame);
        assert.equal(call(seed, 0), -1);
      } else {
        buffer().set(frame);
        assert.equal(call(frame.length, 256), seed ^ 3 ^ (2 * seed));
        assert.equal(call(frame.length, 0), -1);
        assert.equal(call(frame.length - 1, 256), -1);
        buffer()[2] ^= 1;
        assert.equal(call(frame.length, 256), -1);
        buffer().set([...frame.slice(0, -1), 3, 1, 1, 9]);
        assert.equal(call(frame.length + 3, 256), -1);
      }
    }
  }
}

for (const direction of ['decode', 'encode']) {
  for (const shape of ['flat', 'nested']) {
    const cases = [[1, 'shared'], [46, 'shared'], [46, 'distinct']];
    if (shape === 'nested') cases.push([46, 'varied']);
    for (const [count, types] of cases) {
      const features = [direction === 'encode' && 'encode', shape === 'nested' && 'nested',
        count > 1 && 'many', types !== 'shared' && types].filter(Boolean).map(f => 'codec-scale-' + f);
      run('cargo', ['build', '--locked', '--target-dir', target, '--manifest-path', 'qualification/Cargo.toml',
        '-p', 'ic-wire-consumer', '--target', 'wasm32-unknown-unknown', '--profile', 'wire-size',
        '--example', 'codec-scale', '--features', features.join(',')]);
      const raw = join(target, 'wasm32-unknown-unknown/wire-size/examples/codec_scale.wasm');
      const artifact = join(out, [direction, shape, count, types].join('-') + '.wasm');
      run(opt, ['-Oz', ...flags, raw, '-o', artifact]);
      const bytes = readFileSync(artifact);
      verify(bytes, count, direction === 'encode');
      const linked = readFileSync(raw);
      report.rows.push({ direction, shape, count, types, linked_bytes: linked.length, linked_code: codeBytes(linked),
        bytes: bytes.length, code: codeBytes(bytes), sha256: sha256(bytes) });
    }
  }
}
console.table(report.rows, ['direction', 'shape', 'count', 'types', 'linked_bytes', 'linked_code', 'bytes', 'code']);
writeFileSync(join(out, 'report.json'), JSON.stringify(report, null, 2) + '\n');
console.log(out);

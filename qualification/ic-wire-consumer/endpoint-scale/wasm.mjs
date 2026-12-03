export const flags = ['mutable-globals', 'nontrapping-float-to-int', 'bulk-memory', 'sign-ext', 'reference-types',
  'multivalue', 'bulk-memory-opt', 'call-indirect-overlong'].map(f => '--enable-' + f);

export function codeBytes(bytes) {
  let at = 8;
  while (at < bytes.length) {
    const id = bytes[at++];
    let size = 0, shift = 0, b;
    do { b = bytes[at++]; size += (b & 127) * 2 ** shift; shift += 7; } while (b & 128);
    if (id === 10) return size;
    at += size;
  }
  throw Error('missing Wasm code section');
}

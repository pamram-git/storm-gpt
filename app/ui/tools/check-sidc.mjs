// Checks that every symbol code produced by storm_data::app6 is understood by milsymbol.
// Usage: storm-tools symbols <base.bin> > symbols.tsv ; node tools/check-sidc.mjs symbols.tsv
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const ms = require('milsymbol');
const codes = new Map();
for (const line of readFileSync(process.argv[2], 'utf8').split('\n').filter(Boolean)) {
  const f = line.split('\t');
  for (const id of ['F', 'H']) {
    const c = f[3].slice(0, 1) + id + f[3].slice(2);
    codes.set(c, (codes.get(c) || 0) + 1);
  }
}
let bad = 0;
for (const [c, n] of [...codes].sort()) {
  const s = new ms.Symbol(c, { size: 30 });
  const ok = s.isValid();
  if (!ok) { bad += 1; console.log(`INVALID ${c} (${n} platforms)`); }
}
console.log(`${codes.size} distinct codes, ${bad} invalid`);
process.exit(bad ? 1 : 0);

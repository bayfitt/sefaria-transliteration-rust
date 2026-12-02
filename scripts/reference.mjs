import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join } from 'node:path';
import vm from 'node:vm';
import { createInterface } from 'node:readline';
import { runtimeSettings } from './schema-data.mjs';

const args = process.argv.slice(2);
const directory = args.shift();
let schemaPath;
const schemaIndex = args.indexOf('--schema');
if (schemaIndex !== -1) {
  schemaPath = args[schemaIndex + 1];
  if (!schemaPath || schemaPath.startsWith('-')) throw new Error('--schema requires a path');
  args.splice(schemaIndex, 2);
}
if (!directory || args.some(argument => !['--raw', '--diagnostic', '--identity', '--reader-stream'].includes(argument))) {
  throw new Error('Usage: node scripts/reference.mjs REFERENCE_DIRECTORY [--schema PATH] [--raw] [--diagnostic] [--identity] [--reader-stream]');
}
if (args.includes('--reader-stream') && (schemaPath || args.includes('--raw') || args.includes('--diagnostic'))) throw new Error('--reader-stream requires the implicit default schema and no other output mode');
const hashes = {
  'charles-schema.json': '2c0f2669769a69395d7eb244395c4ffaaf77d7eb0b2417847c3fa739403006f5',
  'transliterate_charles_library.gs': 'adb01866a26bd964b86d941c98368edc7568a23da67da6ddbfa2c4b9d920a0eb',
  'transliterate_sheets_wrapper.gs': '84a97d25de62d1ab060a26a10a2ea68cfaffdfa40f79375c0b9912c619cbdee9',
};
const sources = {};
for (const [name, expected] of Object.entries(hashes)) {
  const bytes = readFileSync(join(directory, name));
  const actual = createHash('sha256').update(bytes).digest('hex');
  if (actual !== expected) throw new Error(`Unpinned reference asset: ${name}: ${actual}`);
  sources[name] = bytes.toString('utf8');
}
if (args.includes('--identity')) {
  console.log(JSON.stringify({ reference: 'hebrew-transliteration@2.11.0', node: process.version, unicode: process.versions.unicode, hashes }));
  process.exit(0);
}
const context = vm.createContext({});
vm.runInContext(sources['transliterate_charles_library.gs'], context);
let wrapper = sources['transliterate_sheets_wrapper.gs'];
if (args.includes('--raw')) {
  const marker = '    rules.forEach(function(rule) {';
  if (wrapper.split(marker).length !== 2) throw new Error('Raw reference instrumentation did not match exactly once');
  wrapper = wrapper.replace(marker, '    return output;\n' + marker);
}
vm.runInContext(wrapper, context);
const rows = JSON.parse(sources['charles-schema.json']).rows;
const defaults = [rows.slice(2, 72).map(row => row.slice(0, 3)), rows.slice(76, 86).map(row => row.slice(0, 2)), rows[89][1], rows[90][1]];
const settings = schemaPath ? runtimeSettings(readFileSync(schemaPath, 'utf8'), defaults) : defaults;
const diagnostic = args.includes('--diagnostic');
const readerStream = args.includes('--reader-stream');
if (readerStream) {
  const [schemaRows, cleanupRows, removeApostrophe, vowels] = settings;
  console.log(JSON.stringify({ engine: 'hebrew-transliteration@2.11.0', schema: createHash('sha256').update(JSON.stringify({schemaRows, cleanupRows, removeApostrophe, vowels})).digest('hex'), wrapper: hashes['transliterate_sheets_wrapper.gs'], library: hashes['transliterate_charles_library.gs'] }));
}
for await (const line of createInterface({ input: process.stdin, crlfDelay: Infinity })) {
  const input = JSON.parse(line);
  if (!Array.isArray(input) || input.some(value => value !== null && typeof value !== 'string')) {
    throw new Error('Expected an array of strings/null');
  }
  const output = input.map(value => {
    if (value === null && !readerStream) return null;
    try {
      const output = context.CHARLES_TRANSLITERATE(value, ...settings);
      if (readerStream) return typeof output === 'string' && output.trim() && !/[\u05d0-\u05ea]|%%%|\$\$\$|\^\^\^/u.test(output) ? {latin: output} : {hold: 'engine output unresolved'};
      return diagnostic ? { output } : output;
    } catch (error) {
      if (readerStream) return {hold: 'engine rejected input'};
      if (!diagnostic) throw error;
      return { error: error.message };
    }
  });
  console.log(JSON.stringify(output));
}

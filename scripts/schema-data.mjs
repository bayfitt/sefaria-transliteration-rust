export function uniqueJSON(text) {
  let position = 0;
  const whitespace = () => { while (/[\x20\t\r\n]/u.test(text[position] ?? 'x')) position++; };
  function string() {
    const start = position++;
    while (position < text.length) {
      const character = text[position++];
      if (character === '\\') position++;
      else if (character === '"') {
        const value = JSON.parse(text.slice(start, position));
        if (/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/u.test(value)) {
          throw new Error('Schema strings must contain Unicode scalars');
        }
        return value;
      }
    }
    throw new Error('Unterminated JSON string');
  }
  function value(depth = 0) {
    if (depth > 120) throw new Error('Schema JSON is too deeply nested');
    whitespace();
    if (text[position] === '"') return string();
    if (text[position] === '{' || text[position] === '[') {
      const object = text[position++] === '{';
      const result = object ? Object.create(null) : [];
      const end = object ? '}' : ']';
      whitespace();
      if (text[position] === end) { position++; return result; }
      while (true) {
        whitespace();
        if (object) {
          if (text[position] !== '"') throw new Error('Expected JSON key');
          const key = string();
          if (Object.hasOwn(result, key)) throw new Error(`Duplicate JSON key: ${key}`);
          whitespace();
          if (text[position++] !== ':') throw new Error('Expected colon');
          result[key] = value(depth + 1);
        } else result.push(value(depth + 1));
        whitespace();
        if (text[position] === end) { position++; return result; }
        if (text[position++] !== ',') throw new Error('Expected comma');
      }
    }
    const token = /^(?:true|false|null|-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?)/u.exec(text.slice(position));
    if (!token) throw new Error('Expected JSON value');
    position += token[0].length;
    const result = JSON.parse(token[0]);
    if (typeof result === 'number' && !Number.isFinite(result)) throw new Error('Nonfinite number');
    return result;
  }
  const result = value();
  whitespace();
  if (position !== text.length) throw new Error('Trailing JSON data');
  return result;
}

export const mappingKeys = new Set(`VOCAL_SHEVA HATAF_SEGOL HATAF_PATAH HATAF_QAMATS HIRIQ TSERE SEGOL PATAH QAMATS HOLAM HOLAM_HASER QUBUTS DAGESH MAQAF PASEQ SOF_PASUQ QAMATS_QATAN FURTIVE_PATAH HIRIQ_YOD TSERE_YOD SEGOL_YOD SHUREQ HOLAM_VAV QAMATS_HE PATAH_HE SEGOL_HE TSERE_HE MS_SUFX ALEF BET_DAGESH BET GIMEL GIMEL_DAGESH DALET DALET_DAGESH HE VAV ZAYIN HET TET YOD FINAL_KAF KAF KAF_DAGESH LAMED FINAL_MEM MEM FINAL_NUN NUN SAMEKH AYIN FINAL_PE PE PE_DAGESH FINAL_TSADI TSADI QOF RESH SHIN SIN TAV TAV_DAGESH DIVINE_NAME DIVINE_NAME_ELOHIM SYLLABLE_SEPARATOR`.split(' '));
export const liveOptions = ['longVowels', 'wawShureq', 'article', 'sqnmlvy', 'shevaAfterMeteg', 'shevaWithMeteg'];
const booleanOptions = new Set([...liveOptions, 'DAGESH_CHAZAQ', 'qametsQatan', 'strict', 'allowNoNiqqud']);
const jsonOptions = new Set(['ADDITIONAL_FEATURES', 'STRESS_MARKER', 'ketivQeres']);
const options = new Set([...booleanOptions, ...jsonOptions, 'holemHaser']);
const requireType = (condition, message) => { if (!condition) throw new Error(message); };
const object = value => value !== null && typeof value === 'object' && !Array.isArray(value);
const blank = row => row.every(cell => cell === null || cell === '');
const cellBoolean = value => {
  if (typeof value === 'boolean') return value;
  requireType(typeof value === 'string' && /^(?:true|false)$/iu.test(value), 'Invalid boolean cell');
  return value.toLowerCase() === 'true';
};

export function runtimeSettings(text, defaults) {
  const config = uniqueJSON(text);
  const settings = structuredClone(defaults);
  const schema = new Map(settings[0].filter(row => row[0]).map(row => [row[0], row]));
  const seen = new Set();
  function set(key, value) {
    requireType(!seen.has(key), `Duplicate schema key: ${key}`);
    seen.add(key);
    if (mappingKeys.has(key)) {
      requireType(typeof value === 'string', `${key} must be a string`);
      if (key === 'HOLAM_HASER') requireType(value === 'ō', 'Unsupported HOLAM_HASER');
      if (key === 'FURTIVE_PATAH') requireType(value === '%%%a', 'Unsupported FURTIVE_PATAH');
      schema.set(key, [key, value, 'string']);
      return;
    }
    requireType(options.has(key), `Unknown or unsupported key: ${key}`);
    if (booleanOptions.has(key)) requireType(typeof value === 'boolean', `${key} must be boolean`);
    if (['DAGESH_CHAZAQ', 'qametsQatan', 'strict'].includes(key)) requireType(value === false, `Unsupported ${key}`);
    if (key === 'allowNoNiqqud') requireType(value === true, 'Unsupported allowNoNiqqud');
    if (key === 'holemHaser') requireType(value === 'remove', 'Unsupported holemHaser');
    if (['ADDITIONAL_FEATURES', 'ketivQeres'].includes(key)) requireType(Array.isArray(value) && !value.length, `Unsupported ${key}`);
    if (key === 'STRESS_MARKER') requireType(object(value) && Object.keys(value).length === 2 && value.location === '' && value.mark === '', 'Unsupported STRESS_MARKER');
    const type = booleanOptions.has(key) ? 'boolean' : jsonOptions.has(key) ? 'json' : 'string';
    schema.set(key, [key, type === 'json' ? JSON.stringify(value) : value, type]);
  }
  function cleanupRules(rules) {
    requireType(Array.isArray(rules), 'Cleanup rules must be an array');
    const finds = new Set();
    for (const pair of rules) {
      requireType(Array.isArray(pair) && pair.length === 2 && pair.every(cell => typeof cell === 'string') && pair[0].length && !finds.has(pair[0]), 'Invalid or duplicate cleanup rule');
      finds.add(pair[0]);
    }
    settings[1] = rules;
  }
  function cleanup(config) {
    requireType(object(config), 'Cleanup must be an object');
    for (const [key, value] of Object.entries(config)) {
      if (key === 'rules') cleanupRules(value);
      else if (key === 'removeApostropheBeforeConsonants') {
        requireType(typeof value === 'boolean', 'Cleanup removal must be boolean');
        settings[2] = value;
      } else if (key === 'vowels') {
        requireType(typeof value === 'string', 'Cleanup vowels must be a string');
        settings[3] = value;
      } else throw new Error(`Unknown cleanup key: ${key}`);
    }
  }
  const rows = Array.isArray(config) ? config : config?.rows ?? config?.values;
  const sheet = Array.isArray(rows?.[1]) && rows[1][0] === 'Schema key' && rows[1][1] === 'Value' && rows[1][2] === 'Type';
  function applyRows(rows) {
    requireType(Array.isArray(rows), 'Rows must be an array');
    if (sheet) {
      requireType(rows.length >= 91, 'Production export requires at least 91 rows');
      rows.forEach((row, index) => {
        requireType(Array.isArray(row) && row.length <= 4, 'Export rows require at most four columns');
        if (!(index >= 2 && index < 72) && !(index >= 76 && index < 86)) {
          row.forEach((cell, column) => {
            if (column !== 1 || (index !== 89 && index !== 90)) requireType(cell == null || typeof cell === 'string', 'Invalid export metadata');
          });
          requireType(typeof row[2] !== 'string' || !['string', 'boolean', 'json', 'number'].includes(row[2].toLowerCase()), 'Typed schema row outside export rows 3-72');
        }
      });
    }
    for (const row of sheet ? rows.slice(2, 72) : rows) {
      requireType(Array.isArray(row), 'Schema row must be an array');
      if (blank(row)) continue;
      requireType(row.length >= 3 && row.length <= 4 && typeof row[0] === 'string' && typeof row[2] === 'string' && (row[3] == null || typeof row[3] === 'string'), 'Invalid schema row');
      const [key, value] = row;
      const type = row[2].toLowerCase();
      const expected = mappingKeys.has(key) ? 'string' : booleanOptions.has(key) ? 'boolean' : jsonOptions.has(key) ? 'json' : key === 'holemHaser' ? 'string' : null;
      requireType(expected === type, `Invalid row type for ${key}`);
      if (type === 'json') requireType(typeof value === 'string', 'JSON cells must be strings');
      set(key, type === 'boolean' ? cellBoolean(value) : type === 'json' ? uniqueJSON(value) : value);
    }
    if (sheet) {
      const rules = rows.slice(76, 86).filter(row => { requireType(Array.isArray(row), 'Invalid cleanup row'); return !blank(row); });
      for (const row of rules) requireType(row.length >= 2 && row.length <= 4 && row.slice(2).every(cell => cell == null || typeof cell === 'string'), 'Invalid cleanup row');
      cleanupRules(rules.map(row => row.slice(0, 2)));
      settings[2] = cellBoolean(rows[89]?.[1]);
      requireType(typeof rows[90]?.[1] === 'string', 'Invalid vowels setting');
      settings[3] = rows[90][1];
    }
  }
  if (Array.isArray(config)) applyRows(config);
  else {
    requireType(object(config) && ['mapping', 'rows', 'values'].filter(key => Object.hasOwn(config, key)).length === 1, 'Select exactly one mapping/rows/values format');
    for (const [key, value] of Object.entries(config)) {
      if (key === 'mapping' || (key === 'options' && !sheet)) {
        requireType(object(value), `${key} must be an object`);
        for (const [name, replacement] of Object.entries(value)) {
          requireType((key === 'mapping' ? mappingKeys : options).has(name), `Unknown ${key} key: ${name}`);
          set(name, replacement);
        }
      } else if (key === 'rows' || key === 'values') applyRows(value);
      else if (key === 'cleanup' && !sheet) cleanup(value);
      else if ((key === 'source' || key === 'range') && rows) requireType(typeof value === 'string', 'Metadata must be strings');
      else throw new Error(`Unknown or conflicting root key: ${key}`);
    }
  }
  settings[0] = [...schema.values()];
  return settings;
}

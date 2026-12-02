import assert from 'node:assert/strict';
import test from 'node:test';
import { runtimeSettings, uniqueJSON } from './schema-data.mjs';

test('unique JSON is scalar, strict and duplicate-aware at every depth', () => {
  for (const value of ['null', 'true', 'false', '0', '-1.25e3', '"😀"', '[]', '{"x":["a",null,{}]}']) {
    assert.equal(JSON.stringify(uniqueJSON(value)), JSON.stringify(JSON.parse(value)));
  }
  for (const invalid of ['{"x":0,"x":1}', '{"a":{"x":0,"\\u0078":1}}', '"\\ud800"',
    '"unterminated', '[1,]', '{"x":1,}', '01', 'NaN', '1e400', 'null false', '{"x":undefined}', '['] ) {
    assert.throws(() => uniqueJSON(invalid), undefined, invalid);
  }
});

test('the data-only reference adapter rejects unsupported settings', () => {
  const defaults = [[], [], true, 'aeiou'];
  for (const invalid of [
    { mapping: {}, options: { ON_COMPLETE: 'function() {}' } },
    { mapping: { BET: false } }, { mapping: { unknown: 'x' } },
    { mapping: {}, options: { article: 'false' } },
    { mapping: {}, options: { DAGESH_CHAZAQ: true } },
    { mapping: {}, options: { ADDITIONAL_FEATURES: [{}] } },
    { rows: [['ADDITIONAL_FEATURES', [], 'json']] },
    { rows: [['BET', 'b', 'string'], ['BET', 'v', 'string']] },
    { mapping: {}, cleanup: { rules: [['x', 'a'], ['x', 'b']] } },
    { mapping: {}, cleanup: { rules: [['', 'b']] } },
  ]) assert.throws(() => runtimeSettings(JSON.stringify(invalid), defaults));
  assert.throws(() => runtimeSettings('{"rows":[["STRESS_MARKER","{\\"mark\\":\\"\\",\\"mark\\":\\"\\",\\"location\\":\\"\\"}","json"]]}', defaults));
  assert.deepEqual(runtimeSettings('{"mapping":{"BET":"B"},"options":{"article":false}}', defaults)[0],
    [['BET', 'B', 'string'], ['article', false, 'boolean']]);
});

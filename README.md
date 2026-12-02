# Deterministic Hebrew transliteration CLI

Native Rust port of the pinned Charles Loder `hebrew-transliteration` 2.11.0 reader engine. The built-in reader schema and house cleanup remain the default; `--schema PATH` selects a validated, data-only runtime configuration. The implementation includes Unicode sequencing, Hebrew syllabification, vowel letters, sheva, holam, dagesh, furtive patah, suffixes and divine names. See `VERIFICATION.md` for tested scope and performance.

```
cargo build --release --locked
cargo test --locked
printf '["בָּבָא", null, ""]\n' | target/release/sefaria-transliteration
```

Each stdin line is a JSON array of strings or null. Each stdout line is its result array. Null remains null. Empty strings remain empty. Errors go to stderr and exit nonzero without emitting a partial row. The process accepts successive lines, flushing each result. `--raw` omits house cleanup; `--diagnostic` returns output/error objects for individual strings so rejected reference inputs can be reported separately.

Use `--reader-stream` for the existing reader protocol: an initial pinned engine/schema/wrapper/library metadata object, then arrays of `{ "latin": "..." }` or `{ "hold": "..." }`. Empty, unresolved, and rejected inputs retain their original hold labels. This mode rejects **any** `--schema`, including an explicit default, as well as `--raw` and `--diagnostic`, before emitting a handshake. Custom configurations therefore cannot be mislabeled with the built-in schema identity. No application integration or deployment is performed by this project.

Input text uses Unicode scalar values in JSON strings. Malformed JSON, invalid string escapes, and non-string/non-null array elements are rejected. The pinned engine's NFKD normalization, whitespace behavior, punctuation handling, and even its UTF-16 boundary truncation beside divine names are preserved. The latter can produce escaped lone surrogate code units in JSON output; the native `Output` type retains those units without replacing them with a different character.

It does not guess niqqud, expand abbreviations, translate text, or edit input sources. Runtime requires no Node, Python, network or corpus; an external schema is optional. The Rust library exposes `Schema::load`, `Schema::from_json`, `schema.transliterate` and `schema.transliterate_raw`; the existing free functions retain the built-in default.

## Runtime schema

The file is read, parsed and validated **once at startup**, before reading stdin. The immutable configuration is reused across all strings and request lines, without reopening the file or caching transliteration results. Errors exit nonzero with stderr and no stdout. JSON is never evaluated as code. Duplicate object keys at every depth (including escaped spellings and embedded JSON cells), duplicate schema rows, unknown keys, wrong value types and unsupported behaviors are errors, not ignored overrides.

```
printf '["בָּבָה"]\n' | target/release/sefaria-transliteration --schema examples/synthetic-schema.json
```

This invented example genuinely changes `bovo` into `Ba·vah`; it is a test configuration, not a recommended pronunciation scheme. `examples/default-schema.json` is the explicit-default control. Omitted settings always inherit the **reader defaults**, not the upstream library's generic defaults. The normal, `--raw` and `--diagnostic` modes support runtime schemas.

### Compact mapping format

Exactly one format selector (`mapping`, `rows`, or `values`) is required. A compact configuration looks like:

```json
{
  "mapping": {"BET_DAGESH": "B", "SYLLABLE_SEPARATOR": "·"},
  "options": {"longVowels": false},
  "cleanup": {
    "rules": [["%%%a", "a"], ["%%%o", "o"]],
    "removeApostropheBeforeConsonants": true,
    "vowels": "aeiouāēīōū"
  }
}
```

`options` and `cleanup` are optional. A supplied `cleanup.rules` list **replaces**, rather than extends, the inherited rules. Finds must be nonempty unique strings. Rules run in stable descending UTF-16 find-length order, using literal split/join replacement (dollar signs have no special meaning here). The apostrophe filter checks the same Latin ranges and lowercased vowel membership as the pinned wrapper; an empty `vowels` string uses its default vowel set.

All supported mapping values are strings (including empty strings):

```
VOCAL_SHEVA HATAF_SEGOL HATAF_PATAH HATAF_QAMATS HIRIQ TSERE SEGOL
PATAH QAMATS HOLAM QUBUTS DAGESH MAQAF PASEQ SOF_PASUQ QAMATS_QATAN
HIRIQ_YOD TSERE_YOD SEGOL_YOD SHUREQ HOLAM_VAV QAMATS_HE
PATAH_HE SEGOL_HE TSERE_HE MS_SUFX
ALEF BET BET_DAGESH GIMEL GIMEL_DAGESH DALET DALET_DAGESH HE VAV ZAYIN
HET TET YOD FINAL_KAF KAF KAF_DAGESH LAMED FINAL_MEM MEM FINAL_NUN NUN
SAMEKH AYIN FINAL_PE PE PE_DAGESH FINAL_TSADI TSADI QOF RESH SHIN SIN
TAV TAV_DAGESH DIVINE_NAME DIVINE_NAME_ELOHIM SYLLABLE_SEPARATOR
```

The pinned engine's rendering quirks are preserved: empty optional dagesh/he/divine-name alternatives disable those alternatives; injected Hebrew may be mapped again at the upstream rendering stage. Mapping strings used by upstream `String.replace` honor `$$`, `$&`, "$`" and `$'`; these are replacement-data tokens, not executable hooks. Direct character mappings and cleanup replacements remain literal. Scalar Unicode strings are required; lone-surrogate JSON configuration strings are rejected.

Six boolean options may vary: `longVowels` (default true), `wawShureq` (false), `article` (true), `sqnmlvy` (true), `shevaAfterMeteg` (true), `shevaWithMeteg` (false). Every combination is compared with the exact pinned JS engine, including cases demonstrating each option's effect.

Limits are explicit: `DAGESH_CHAZAQ`, `qametsQatan` and `strict` only accept false; `allowNoNiqqud` only true; `holemHaser` only `"remove"`; `ADDITIONAL_FEATURES` and `ketivQeres` only empty arrays; `STRESS_MARKER` only `{"location":"","mark":""}`. These recognized option defaults permit production exports without enabling unported behavior. `HOLAM_HASER` only accepts `"ō"` and `FURTIVE_PATAH` only `"%%%a"`: this upstream profile actually renders these through `HOLAM` / `PATAH`, so independent overrides are not offered. Automatic qamets-qatan conversion, consonant doubling, stress placement, ketiv/qere, additional features and `ON_COMPLETE` hooks are unsupported and rejected. An explicit `QAMATS_QATAN` mapping still applies to an input U+05C7.

### Typed mapping rows and production export

Typed rows may be a JSON matrix or wrapped in `{"rows":[...]}` / `{"values":[...]}`. For example:

```json
{"rows":[
  ["BET_DAGESH","B","string"],
  ["longVowels","FALSE","boolean"],
  ["ADDITIONAL_FEATURES","[]","json"]
]}
```

Rows contain key, value, type and optional string/null notes. Completely empty rows are skipped. Types are `string`, `boolean`, or `json` (case-insensitive), and must match the key. Boolean cells accept actual JSON booleans or case-insensitive `TRUE`/`FALSE`, not arbitrary truthy strings. `json` cells must contain JSON **text**, parsed strictly with duplicate-key checks. Numbers, null mapping values and executable features are not supported. Typed rows may also have compact `options` / `cleanup`; duplicate assignments remain errors. Optional root `source` and `range` metadata must be strings and never affect behavior.

The production sheet export is detected by row 2 starting with `["Schema key","Value","Type"]`. Supply at least rows 1–91, retaining their positions (one-based): mappings/options in A3:D72, cleanup find/replacement in A77:B86, apostrophe removal in B90, vowels in B91. The same matrix/`rows`/`values` wrappers are accepted. Header/footer text is metadata only; all rows have at most four columns, metadata/notes are string/null, and typed schema rows outside A3:D72 are rejected. Do not mix compact `options` / `cleanup` into a full-sheet export. The loader deliberately does not infer relocated columns, execute formulas, fetch sheet URLs or coerce malformed values. Only synthetic exports are generated by the tests; no production schema is distributed.

## Verification and benchmarking

The Node reference is used only by development verification, from an explicitly supplied read-only reference directory. Private corpora, benchmark output, and mismatch logs must remain outside this repository. Only synthetic inputs belong in `tests/fixtures/`.

Development verification requires Python 3.10+ and Node; the binary itself has no such runtime dependency. The reference adapter checks the exact library, wrapper, and schema SHA-256 hashes before executing the supplied assets. It never fetches or modifies them.

```
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR"
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --raw
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --reader-stream
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --schema examples/synthetic-schema.json
python3 scripts/schema_parity.py --reference-dir "$REFERENCE_DIR" --report /tmp/transliteration-schema-parity.json
node --test scripts/schema-data.test.mjs
python3 scripts/synthetic.py --split held --count 25000 > /tmp/transliteration-held.jsonl
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --input /tmp/transliteration-held.jsonl --report /tmp/transliteration-held-report.json
python3 scripts/benchmark.py --reference-dir "$REFERENCE_DIR" --per-group 150 --report /tmp/transliteration-synthetic-benchmark.json
python3 scripts/benchmark.py --reference-dir "$REFERENCE_DIR" --input "$PRIVATE_INPUT" --per-group 50 --report /tmp/transliteration-corpus-benchmark.json
```

Set `REFERENCE_DIR` to your verified reference asset directory. `PRIVATE_INPUT` may contain a list of strings, records with `text`/`id`/`split`/`category`, a JSONL record stream, or a group-to-string-array object. No corpus is bundled. Verification distinguishes byte mismatches, rejected-input mismatches, error-message mismatches, and matching holds. Large comparisons use bounded independent reference processes.

The benchmark defaults to `examples/synthetic-schema.json`; override it with `--schema PATH`. It compares default JS, same-settings custom JS, implicit-default Rust, explicit-default Rust and changed-custom Rust. All run on the same selected logical CPU (`--cpu`, otherwise the first inherited CPU), with randomized order, three excluded warmups, nine measured warm rounds and nine fresh launches per workload. Warm batches have disjoint input strings across **all** rounds, no result cache, and equal per-group counts; external data must contain enough distinct strings. Every response must match the corresponding JS stdout bytes, including fresh empty-request, one-string and full-batch launches. Reports contain medians, ranges, samples and hashes, never corpus text or answers, and must be outside the repository. `--baseline-binary` optionally adds a separately preserved audited native binary.

Explicit-default versus implicit-default holds behavior constant: fresh comparisons include configuration loading/validation, while warm comparisons check steady-state overhead after one-time loading. Custom versus default also changes syllabification/output size and is not a parser-only cost. Fresh timings include process creation and exit, with a warm filesystem cache, not cold-disk latency. Shared-host results are qualified workload measurements, not universal speed claims.

Both upstream MIT notices are preserved in `THIRD_PARTY_NOTICES.md` and `LICENSE-havarotjs.txt`. Dependencies are pinned by `Cargo.lock`; no dependency tree or reference engine is vendored.

# Deterministic Hebrew transliteration CLI

Native Rust port of the pinned Charles Loder `hebrew-transliteration` 2.11.0 reader engine with the fixed reader schema and house cleanup. The implementation includes Unicode sequencing, Hebrew syllabification, vowel letters, sheva, holam, dagesh, furtive patah, suffixes and divine names. See `VERIFICATION.md` for the tested scope and measured performance.

```
cargo build --release --locked
cargo test --locked
printf '["בָּבָא", null, ""]\n' | target/release/sefaria-transliteration
```

Each stdin line is a JSON array of strings or null. Each stdout line is its result array. Null remains null. Empty strings remain empty. Errors go to stderr and exit nonzero without emitting a partial row. The process accepts successive lines, flushing each result. `--raw` omits house cleanup; `--diagnostic` returns output/error objects for individual strings so rejected reference inputs can be reported separately.

Use `--reader-stream` for the existing reader protocol: an initial pinned engine/schema/wrapper/library metadata object, then arrays of `{ "latin": "..." }` or `{ "hold": "..." }`. Empty, unresolved, and rejected inputs retain their original hold labels. This mode cannot be combined with `--raw` or `--diagnostic`. No application integration or deployment is performed by this project.

Input text uses Unicode scalar values in JSON strings. Malformed JSON, invalid string escapes, and non-string/non-null array elements are rejected. The pinned engine's NFKD normalization, whitespace behavior, punctuation handling, and even its UTF-16 boundary truncation beside divine names are preserved. The latter can produce escaped lone surrogate code units in JSON output; the native `Output` type retains those units without replacing them with a different character.

The schema is fixed to the pinned configuration, including disabled qamets-qatan conversion and consonant doubling, empty additional features and stress marker, long-vowel/sheva behavior, house mapping, and ordered cleanup. It does not guess niqqud, expand abbreviations, translate text, or edit input sources. Runtime requires no Node, Python, network, corpus, or external schema.

The Node reference is used only by development verification, from an explicitly supplied read-only reference directory. Private corpora, benchmark output, and mismatch logs must remain outside this repository. Only synthetic inputs belong in `tests/fixtures/`.

Development verification requires Python 3.10+ and Node; the binary itself has no such runtime dependency. The reference adapter checks the exact library, wrapper, and schema SHA-256 hashes before executing the supplied assets. It never fetches or modifies them.

```
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR"
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --raw
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --reader-stream
python3 scripts/synthetic.py --split held --count 25000 > /tmp/transliteration-held.jsonl
python3 scripts/parity.py --reference-dir "$REFERENCE_DIR" --input /tmp/transliteration-held.jsonl --report /tmp/transliteration-held-report.json
python3 scripts/benchmark.py --reference-dir "$REFERENCE_DIR" --input "$PRIVATE_INPUT" --report /tmp/transliteration-benchmark.json
```

Set `REFERENCE_DIR` to your verified reference asset directory. `PRIVATE_INPUT` may contain a list of strings, records with `text`/`id`/`split`/`category`, a JSONL record stream, or a group-to-string-array object. No corpus is bundled. Verification distinguishes byte mismatches, rejected-input mismatches, error-message mismatches, and matching holds. Large comparisons use bounded independent reference processes; benchmark timings use persistent warmed processes and fresh processes separately, gating every measurement on exact response bytes.

Upstream permission and attribution are preserved in `THIRD_PARTY_NOTICES.md`. Dependencies are pinned by `Cargo.lock`; no dependency tree or reference engine is vendored.

# Verified scope

Verified on Debian on 2026-12-02 against the pinned reader bundle of Charles Loder's `hebrew-transliteration` 2.11.0, the current fixed schema, and its original house cleanup. This is a native Rust implementation; Node is used only as the development oracle.

| Same-input comparison | Inputs | Final mismatches |
| --- | ---: | ---: |
| Larger licensed corpus, raw engine | 10,500 | 0 |
| Same corpus, complete pipeline including cleanup | 10,500 | 0 |
| Edit-labeled generated raw cases | 19,773 | 0 |
| Held-labeled generated complete-pipeline cases | 29,773 | 0 |
| Reader protocol corpus sample | 831 | 0 |
| Labeled edge fixtures, raw / final / reader | 35 in each mode | 0 |

The larger sample contains 3,500 pointed leaves each from Tanakh, Bavli, and Mishneh Torah. The private edition manifest records source-byte hashes and license metadata: 39 Tanakh editions (CC-BY-SA), 35 vocalized Bavli editions (CC-BY-NC), and 77 Mishneh Torah Torat Emet 363 editions (Public Domain metadata). HTML visible text was extracted and whitespace collapsed identically before either engine received input. Selection used seeded reservoirs across all eligible pointed leaves, not reference-output filtering. No larger-sample input was rejected by either engine.

The held generator uses 25,000 independently seeded random cases; its 4,773 directed/permutation cases repeat the edit generator's fixed coverage. Counts are executions, not a claim of that many unique texts. The 35 edge fixtures include null, empty input, one matching whitespace-only reference error, mixed scripts, mark permutations, presentation forms, holam/shin, sheva/meteg, matres, suffixes, punctuation, and supplementary characters beside divine names. Five development mismatches in the latter category were corrected and retained as edit fixtures. No unresolved output-byte, rejection, or error-message mismatch remains in the final checks. Reader holds are compared separately from successful strings.

Seven Rust unit/integration tests pass, as do `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`, and the Python verification tools. Tests cover the cleanup handoff, native syllable regressions, UTF-16 output edges, incremental flushing before EOF, null/empty preservation, reader metadata/hold labels, and rejection without partial output.

These results establish parity for the tested inputs and pinned schema. They do not assert equivalence for every possible string, arbitrary schema changes, editorial niqqud correction, or translation. JSON inputs must contain Unicode scalar strings or null. Inherited UTF-16 truncation can produce lone surrogate output units, which the CLI preserves with JSON escapes.

# Measured performance

The benchmark uses the complete engine, schema mapping, cleanup, JSON parsing/serialization, and pipe I/O. The same 150 inputs (50 from each corpus group; 64,042 UTF-8 text bytes) run sequentially through both implementations on logical CPU 0 of the same AMD Ryzen 5 PRO 2400G Debian computer. Node v24.22.0 / Unicode 17.0 and rustc 1.99.1 were used. Every warm and fresh response matched exact stdout bytes before its timing was accepted.

| Measurement | JS median | Rust median | JS / Rust |
| --- | ---: | ---: | ---: |
| Warm persistent-process 150-input batch | 2,239.93 ms | 30.01 ms | 74.64× |
| Fresh process, one synthetic Hebrew string | 69.70 ms | 1.41 ms | 49.31× |
| Fresh process, same 150-input corpus batch | 2,801.78 ms | 32.25 ms | 86.89× |

Warm throughput was 66.97 versus 4,998.34 records/second on this batch. There were three excluded warmup rounds, seven measured warm rounds, and seven fresh launches per workload per implementation, with randomized alternating order. Fresh latency includes process creation, reference asset loading, one request and process exit; the filesystem cache was warm. This was a shared host: warm JS batches ranged from 1,978.87 to 4,302.22 ms and Rust from 28.36 to 103.47 ms. Ratios are qualified medians for this workload, not a universal engine or application speed claim. Cleanup-only prototype timings are not used.

# Reproducibility and release boundary

The release binary is 566,232 bytes and builds with `cargo build --release --locked`. A clean build into a separate target directory produced identical executable bytes on the same machine, SHA-256 `d068ec6402781aff9162da390aab953e24bc898893fef4a929425abadbf3b700`. The executable runs with Node and Python absent from PATH. It has no web interface, network service, or runtime reference-engine dependency.

Only CLI source, dependency lockfile, verification tools, documentation, upstream permission, and synthetic fixtures belong in the source release. Private corpora, edition manifests, source/member paths, raw mismatch/timing logs, generated corpus answers and credentials remain outside the repository. The pinned production assets were rechecked unchanged. The native Sefaria application and independent English lane were not modified. Publication and independent approval remain the parent's responsibility.

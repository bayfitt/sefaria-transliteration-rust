# Runtime schema verification

This update starts from audited public main `a2efb8ae134e6286f9650f76c632d6613fba3890`. Verification uses only the exact pinned Charles Loder `hebrew-transliteration` 2.11.0 reader library, wrapper and default settings, supplied read-only. The reference adapter checks their SHA-256 hashes before execution. Runtime configurations are parsed independently by the Rust loader and the data-only JS adapter; the original pinned JS engine and wrapper perform the reference transliteration.

| Same-input check | Executions | Mismatches |
| --- | ---: | ---: |
| Default licensed corpus, raw / final | 10,500 each | 0 |
| Changed synthetic configuration, same corpus, raw / final | 10,500 each | 0 |
| Default generated held cases, final | 29,773 | 0 |
| Default reader protocol corpus sample | 831 | 0 |
| Labeled edges, default raw / final / reader | 35 each | 0 |
| Same edges, changed configuration, raw / final | 35 each | 0 |
| Runtime schema profiles, raw and final combined | 233,284 | 0 |
| Audited native binary versus updated default, raw / final / reader | 60,081 each | 0 stdout-byte differences |
| Explicit-default and full production export versus audited native, raw / final | 60,081 per configuration/mode | 0 stdout-byte differences |

The private licensed corpus has 3,500 pointed strings each from Tanakh, Bavli and Mishneh Torah, selected by seeded reservoirs without output-based filtering. Its earlier visible-text extraction and whitespace preprocessing are identical for both engines. No corpus input is rejected under either the default or the changed example. Neither corpus text, source paths, edition manifests, actual production schema nor generated answers are distributed here.

The runtime schema suite has 154 profile/mode executions: 13 data profiles in raw and final modes, plus all 64 combinations of the six supported booleans in both modes. Each boolean has demonstrated output differences. Profiles exercise every variable mapping, empty optional alternatives, Hebrew and supplementary mapping values, JS replacement-data tokens, cleanup ordering/literal replacements/Unicode vowel membership, typed rows and synthetic full-sheet matrix/rows/values exports. Both successful outputs and reference errors must match. The unchanged default reader metadata and hold labels are checked separately; any explicit schema with reader mode is rejected before stdout.

Counts are executions, not unique texts: directed/permutation cases overlap across generated splits and schema profiles. The 60,081-input native baseline check combines the 10,500-input corpus, 19,773 edit-generated cases, 29,773 held-generated cases and 35 labeled edges. It gates entire stdout bytes, including JSON framing, escapes, nulls, errors and the reader handshake. The production export is tested privately without copying it into the repository. Public fixtures and schema examples are invented and redistributable.

Thirteen Rust unit/integration tests and two Node data-parser tests pass. They cover strict unknown/duplicate/type/unsupported rejection (including embedded JSON), startup failure without stdout, genuinely changed output, literal cleanup versus JS replacement tokens, production-row parsing, Unicode/UTF-16 edges, flush-before-EOF, default handshake/holds, and loading once: after the first response the schema file is deleted, and a different subsequent input still uses the loaded configuration. `cargo fmt --check`, `cargo clippy --locked --offline --all-targets -- -D warnings`, Python compilation and Node syntax checks pass.

These checks establish parity for tested settings and inputs, not arbitrary upstream features or every possible Unicode string. Unsupported behavior is rejected as documented in `README.md`; in particular executable hooks/features, automatic qamets-qatan conversion, consonant doubling, nonempty stress markers and ketiv/qere are not implemented. Scalar JSON input/configuration strings are required. Inherited UTF-16 truncation beside divine names can still produce escaped lone-surrogate output units, preserved without replacement.

# Measured performance

Measured on Debian on 2026-12-02, AMD Ryzen 5 PRO 2400G logical CPU 0, with Node v24.22.0 / Unicode 17.0 and rustc 1.99.1. All six processes (default/custom JS, implicit-default/explicit-default/custom Rust, and the preserved audited native binary) inherit the same single-CPU affinity. The full CLI pipeline and pipe round trip are measured, not just cleanup. The original JS wrapper still constructs its schema per string; both adapters load the runtime configuration file once per process.

Two workloads each use 150 strings per batch and 1,800 distinct strings over three excluded warmups and nine measured rounds. The corpus batches contain 50 strings per group and 62,575–76,770 UTF-8 text bytes; the fully reproducible synthetic batches use invented three-word combinations and 6,086–6,208 bytes. Warm batches are disjoint across **all** rounds, with no transliteration result cache. Every engine receives the same round's input, in randomized order. Every timed stdout response matches its corresponding default/custom pinned JS exactly. Fresh measurements use nine launches per engine/workload, including process creation, asset/configuration loading, one request and exit, with warm filesystem caches.

Medians in milliseconds (`explicit` is the unchanged-behavior `examples/default-schema.json`; `custom` is the changed 330-byte `examples/synthetic-schema.json`):

| Measurement | Default JS | Implicit Rust | Explicit Rust | Custom JS | Custom Rust |
| --- | ---: | ---: | ---: | ---: | ---: |
| Warm corpus batch | 2,452.94 | 32.98 | 33.15 | 2,692.11 | 33.23 |
| Warm synthetic batch | 512.88 | 6.92 | 7.50 | 419.95 | 8.03 |
| Fresh empty request, corpus series | 64.51 | 2.52 | 2.44 | 65.15 | 2.57 |
| Fresh one synthetic string, corpus series | 69.66 | 2.53 | 2.31 | 70.66 | 2.49 |
| Fresh corpus batch | 5,520.72 | 64.62 | 67.10 | 5,621.04 | 67.79 |
| Fresh empty request, synthetic series | 149.39 | 2.20 | 4.19 | 137.38 | 2.75 |
| Fresh one synthetic string, synthetic series | 143.67 | 2.79 | 2.73 | 147.96 | 3.98 |
| Fresh synthetic batch | 759.21 | 9.77 | 9.92 | 763.11 | 8.96 |

Custom Rust warm throughput is 4,513.32 versus 55.72 records/second on the corpus (**81.00×** same-settings JS), and 18,673.41 versus 357.18 on synthetic input (**52.28×**). Explicit-default warm medians differ from implicit-default by +0.170 ms (+0.52%) on corpus / +0.581 ms (+8.39%) on short synthetic batches; changed-custom differs by +0.255 ms (+0.77%) / +1.112 ms (+16.07%). No warm-path schema parsing or file I/O occurs. Custom/default differences also include changed syllabification and output length; they are not parser-only overhead. Fresh empty-request explicit-default deltas are -0.080 / +1.985 ms across the two series, illustrating startup noise rather than a stable parser-cost estimate. The audited native warm controls are 33.24 / 7.35 ms; no default regression or speedup is inferred from these noisy differences.

This is a shared host, not an isolated latency laboratory. Corpus custom warm samples span JS 2,134.85–7,276.50 ms and Rust 28.17–225.27 ms; synthetic custom samples span JS 348.44–1,014.74 ms and Rust 2.75–19.96 ms. All samples, including outliers, are retained. The changing fresh-startup medians also show contention. These are qualified workload medians, not universal speed claims, statistical significance claims or cold-disk startup measurements. Complete sample arrays, input/response hashes and byte gates remain in the private benchmark receipts, not in the source release.

# Reproduction and release boundary

Use the exact commands in `README.md` for reference parity, all runtime profiles, and synthetic or externally supplied corpus benchmarks. No benchmark input is filtered by oracle success. The reference loader refuses unpinned assets; reports stay outside the repository. The benchmark gates every timed warm/fresh response against the corresponding default/custom JS stdout bytes and refuses a custom configuration that does not actually change the tested output.

The release executable is 682,432 bytes, SHA-256 `feb228ad2395b7b6184b3aef0526e6c53bfbfdded17022549523fe48ea395f64`. `cargo build --release --locked --offline` into a separate clean target directory produced identical executable bytes on this machine. The custom-schema CLI runs with Node and Python absent from PATH. No network, service, interpreter or reference-engine dependency is introduced at runtime.

Only source, pinned dependency lockfile, documentation, upstream notices, verification tools and synthetic examples/fixtures belong in the commit. Both `THIRD_PARTY_NOTICES.md` and `LICENSE-havarotjs.txt` remain byte-identical to the audited base. Private schemas, paths, corpora, answers, raw reports and credentials remain external. Pinned reader assets were rechecked unchanged; no Sefaria application, worker prototype or deployment was modified. The local change is for the parent's independent verification and publication; nothing is pushed by this task.

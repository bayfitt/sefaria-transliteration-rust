import argparse
import datetime
import hashlib
import itertools
import json
import os
import pathlib
import platform
import random
import statistics
import subprocess
import time

from parity import ROOT, records


def digest(value):
    return hashlib.sha256(value).hexdigest()


def metrics(samples):
    return dict(median_ms=statistics.median(samples), min_ms=min(samples), max_ms=max(samples), samples_ms=samples)


def payload(texts):
    return (json.dumps(texts, ensure_ascii=False, separators=(",", ":")) + "\n").encode()


def request(process, data):
    started = time.perf_counter_ns()
    process.stdin.write(data)
    process.stdin.flush()
    response = process.stdout.readline()
    elapsed = (time.perf_counter_ns() - started) / 1_000_000
    if not response:
        raise RuntimeError(f"Worker stopped: {process.stderr.read().decode()[:2000]}")
    return response, elapsed


def synthetic_records():
    words = ["בָּבָה", "גַּבָּה", "בּוֹבָה", "גִּיבָה", "דָּגָה", "בֵּלָה", "גֶּמָה", "תּוּבָה",
             "בְּגָה", "הַיְבָה", "וַמְבָה", "שָׁבָה", "בָּלָיו", "גָּבַחַ", "בָּהּ", "כִּיבָה"]
    return [dict(category="synthetic", text=" ".join(parts)) for parts in itertools.product(words, repeat=3)]


def ratios(samples):
    medians = {name: statistics.median(values) for name, values in samples.items()}
    result = dict(custom_js_over_rust=medians["js_custom"] / medians["rust_custom"],
                  default_js_over_rust=medians["js_default"] / medians["rust_default"],
                  explicit_default_over_implicit=medians["rust_explicit_default"] / medians["rust_default"],
                  custom_over_implicit_default=medians["rust_custom"] / medians["rust_default"],
                  explicit_default_delta_ms=medians["rust_explicit_default"] - medians["rust_default"],
                  custom_delta_ms=medians["rust_custom"] - medians["rust_default"])
    if "rust_audited_baseline" in medians:
        result["default_over_audited_baseline"] = medians["rust_default"] / medians["rust_audited_baseline"]
    return result


def main():
    parser = argparse.ArgumentParser(description="Cache-neutral full-CLI default/custom benchmark; exact byte gate on every response; no corpus or answers written")
    parser.add_argument("--reference-dir", required=True, type=pathlib.Path)
    parser.add_argument("--input", type=pathlib.Path, help="External corpus; omitted uses invented synthetic three-word strings")
    parser.add_argument("--schema", type=pathlib.Path, default=ROOT / "examples/synthetic-schema.json")
    parser.add_argument("--report", required=True, type=pathlib.Path)
    parser.add_argument("--binary", type=pathlib.Path, default=ROOT / "target/release/sefaria-transliteration")
    parser.add_argument("--baseline-binary", type=pathlib.Path)
    parser.add_argument("--per-group", type=int, default=50)
    parser.add_argument("--rounds", type=int, default=9)
    parser.add_argument("--warmups", type=int, default=3)
    parser.add_argument("--fresh-runs", type=int, default=9)
    parser.add_argument("--cpu", type=int)
    args = parser.parse_args()
    binary_hash = digest(args.binary.read_bytes())
    schema_hash = digest(args.schema.read_bytes())
    if args.report.resolve().is_relative_to(ROOT):
        parser.error("Timing reports must be outside the repository")
    if min(args.per_group, args.rounds, args.warmups, args.fresh_runs) < 1:
        parser.error("Counts must be positive")
    original_affinity = sorted(os.sched_getaffinity(0))
    cpu_number = original_affinity[0] if args.cpu is None else args.cpu
    if cpu_number not in original_affinity:
        parser.error("--cpu must be within the inherited CPU affinity")
    load_at_start = os.getloadavg()
    os.sched_setaffinity(0, {cpu_number})
    grouped = {}
    seen = set()
    for record in records(args.input) if args.input else synthetic_records():
        text = record["text"]
        if not isinstance(text, str) or not text:
            parser.error("Benchmark requires nonempty string inputs")
        if text not in seen:
            grouped.setdefault(record.get("category", "unknown"), []).append(text)
            seen.add(text)
    randomizer = random.Random(2110005)
    count = args.warmups + args.rounds
    for group, texts in grouped.items():
        if len(texts) < count * args.per_group:
            parser.error(f"Not enough distinct strings in {group}: need {count * args.per_group}, have {len(texts)}; reduce --per-group or rounds")
        randomizer.shuffle(texts)
    if not grouped:
        parser.error("No benchmark inputs")
    batches = [[text for texts in grouped.values() for text in texts[index * args.per_group:(index + 1) * args.per_group]]
               for index in range(count)]
    payloads = [payload(texts) for texts in batches]
    reference = ["node", str(ROOT / "scripts/reference.mjs"), str(args.reference_dir)]
    commands = {
        "js_default": reference,
        "js_custom": reference + ["--schema", str(args.schema)],
        "rust_default": [str(args.binary)],
        "rust_explicit_default": [str(args.binary), "--schema", str(ROOT / "examples/default-schema.json")],
        "rust_custom": [str(args.binary), "--schema", str(args.schema)],
    }
    if args.baseline_binary:
        commands["rust_audited_baseline"] = [str(args.baseline_binary)]
    identity = json.loads(subprocess.check_output(reference + ["--identity"]))

    def expectations(data):
        default = subprocess.run(commands["js_default"], input=data, capture_output=True, check=True, timeout=180).stdout
        custom = subprocess.run(commands["js_custom"], input=data, capture_output=True, check=True, timeout=180).stdout
        return {name: custom if name in {"js_custom", "rust_custom"} else default for name in commands}

    expected = [expectations(data) for data in payloads]
    if not any(value["js_default"] != value["js_custom"] for value in expected):
        parser.error("Custom settings must demonstrably change output on the benchmark inputs")
    workers = {name: subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
               for name, command in commands.items()}
    timings = {name: [] for name in commands}
    try:
        for round_index, data in enumerate(payloads):
            order = list(commands)
            randomizer.shuffle(order)
            for name in order:
                response, elapsed = request(workers[name], data)
                if response != expected[round_index][name]:
                    raise RuntimeError(f"Warm stdout byte mismatch: {name}; no timing claim permitted")
                if round_index >= args.warmups:
                    timings[name].append(elapsed)
    finally:
        for process in workers.values():
            process.stdin.close()
        for process in workers.values():
            process.wait(timeout=15)
            if process.returncode:
                raise RuntimeError(f"Worker failed: {process.stderr.read().decode()[:2000]}")
    fresh = {}
    for name, data in {"empty_request": b"[]\n", "one_synthetic_string": payload(["בָּבָה"]),
                       "same_batch": payloads[args.warmups]}.items():
        expected_fresh = expectations(data)
        samples = {engine: [] for engine in commands}
        for _ in range(args.fresh_runs):
            order = list(commands)
            randomizer.shuffle(order)
            for engine in order:
                started = time.perf_counter_ns()
                completed = subprocess.run(commands[engine], input=data, capture_output=True, check=True, timeout=180)
                elapsed = (time.perf_counter_ns() - started) / 1_000_000
                if completed.stdout != expected_fresh[engine]:
                    raise RuntimeError(f"Fresh stdout byte mismatch: {engine}; no timing claim permitted")
                samples[engine].append(elapsed)
        fresh[name] = dict(engines={engine: metrics(values) for engine, values in samples.items()}, ratios=ratios(samples))
    cpu = next((line.split(":", 1)[1].strip() for line in pathlib.Path("/proc/cpuinfo").read_text().splitlines()
                if line.startswith("model name")), "unknown")
    if digest(args.binary.read_bytes()) != binary_hash or digest(args.schema.read_bytes()) != schema_hash:
        raise RuntimeError("Binary or schema changed during benchmarking; results invalid")
    output = dict(
        measured_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
        parity="Exact stdout bytes against the corresponding default/custom pinned JS for EVERY warm and fresh measurement",
        scope="Full JSONL CLI round trip: parse, native/reference engine, mapping, cleanup, serialization, pipes. Startup includes spawn, load/validate schema, one request and exit. Upstream JS wrapper still constructs its schema per string. Warm filesystem cache; shared host; not application/network timing.",
        cache_policy="No result cache; all warmup and measured warm batches contain disjoint strings, identical batch inputs and randomized engine order within each round. Fresh launches repeat identical inputs but cannot reuse process state.",
        overhead_interpretation="Explicit-default and implicit-default have identical semantics: fresh comparisons include loading; warm comparisons test steady-state overhead after one-time loading. Changed-custom / implicit-default also includes changes in syllabification and output size; it is NOT parser-only overhead.",
        host=dict(os=platform.platform(), cpu=cpu, logical_cpu=cpu_number, inherited_affinity=original_affinity,
                  load_at_start=load_at_start, load_at_end=os.getloadavg()),
        rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(), reference=identity,
        binary_bytes=args.binary.stat().st_size, binary_sha256=binary_hash,
        baseline_binary_sha256=digest(args.baseline_binary.read_bytes()) if args.baseline_binary else None,
        schema_bytes=args.schema.stat().st_size, schema_sha256=schema_hash,
        input_kind="external" if args.input else "invented synthetic", input_records_per_batch=len(batches[0]),
        distinct_warm_records=sum(len(batch) for batch in batches), input_groups={name: args.per_group for name in grouped},
        input_batches=[dict(sha256=digest(data), text_bytes=sum(len(text.encode()) for text in texts),
                            default_response_sha256=digest(values["js_default"]), custom_response_sha256=digest(values["js_custom"]))
                       for data, texts, values in zip(payloads, batches, expected)],
        warmups=args.warmups, rounds=args.rounds, fresh_runs=args.fresh_runs,
        warmed={name: metrics(values) for name, values in timings.items()}, warmed_ratios=ratios(timings), fresh=fresh,
    )
    for name in commands:
        output["warmed"][name]["records_per_second"] = len(batches[0]) * 1000 / output["warmed"][name]["median_ms"]
    args.report.parent.mkdir(parents=True, exist_ok=True)
    with args.report.open("w") as report:
        args.report.chmod(0o600)
        json.dump(output, report, indent=2)
        report.write("\n")
    print(json.dumps(dict(input_records_per_batch=len(batches[0]), distinct_warm_records=output["distinct_warm_records"],
                         warmed=output["warmed"], warmed_ratios=output["warmed_ratios"], fresh=fresh)))


if __name__ == "__main__":
    main()

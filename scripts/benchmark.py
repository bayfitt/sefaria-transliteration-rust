import argparse
import datetime
import hashlib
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


def request(process, payload):
    started = time.perf_counter_ns()
    process.stdin.write(payload)
    process.stdin.flush()
    response = process.stdout.readline()
    elapsed = (time.perf_counter_ns() - started) / 1_000_000
    if not response:
        raise RuntimeError(f"Worker stopped: {process.stderr.read().decode()[:2000]}")
    return response, elapsed


def main():
    parser = argparse.ArgumentParser(description="Same-input full CLI parity-gated timing; writes no corpus or answers")
    parser.add_argument("--reference-dir", required=True, type=pathlib.Path)
    parser.add_argument("--input", required=True, type=pathlib.Path)
    parser.add_argument("--report", required=True, type=pathlib.Path)
    parser.add_argument("--binary", type=pathlib.Path, default=ROOT / "target/release/sefaria-transliteration")
    parser.add_argument("--per-group", type=int, default=100)
    parser.add_argument("--rounds", type=int, default=9)
    parser.add_argument("--warmups", type=int, default=3)
    parser.add_argument("--fresh-runs", type=int, default=9)
    args = parser.parse_args()
    if args.report.resolve().is_relative_to(ROOT):
        parser.error("Timing reports must be outside the repository")
    if min(args.per_group, args.rounds, args.warmups, args.fresh_runs) < 1:
        parser.error("Counts must be positive")
    original_affinity = sorted(os.sched_getaffinity(0))
    load_at_start = os.getloadavg()
    os.sched_setaffinity(0, {original_affinity[0]})
    groups = {}
    texts = []
    for record in records(args.input):
        group = record.get("category", "unknown")
        if groups.get(group, 0) < args.per_group:
            if not isinstance(record["text"], str):
                raise RuntimeError("Benchmark requires string inputs")
            texts.append(record["text"])
            groups[group] = groups.get(group, 0) + 1
    if not texts:
        raise RuntimeError("No benchmark inputs")
    payload = (json.dumps(texts, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    commands = {
        "js": ["node", str(ROOT / "scripts/reference.mjs"), str(args.reference_dir)],
        "rust": [str(args.binary)],
    }
    identity = json.loads(subprocess.check_output(commands["js"] + ["--identity"]))
    baseline = subprocess.run(commands["js"], input=payload, capture_output=True, check=True).stdout
    result = subprocess.run(commands["rust"], input=payload, capture_output=True, check=True).stdout
    if baseline != result:
        raise RuntimeError("Byte parity failed; no timing claim is permitted")
    workers = {name: subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
               for name, command in commands.items()}
    randomizer = random.Random(2110)
    timings = {name: [] for name in commands}
    try:
        for round_index in range(args.warmups + args.rounds):
            order = list(commands)
            randomizer.shuffle(order)
            for name in order:
                response, elapsed = request(workers[name], payload)
                if response != baseline:
                    raise RuntimeError("Warm response byte mismatch; timings invalid")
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
    for name, fresh_payload in {
        "one_synthetic_string": (json.dumps(["בָּבָה"], ensure_ascii=False) + "\n").encode(),
        "corpus_batch": payload,
    }.items():
        expected = subprocess.run(commands["js"], input=fresh_payload, capture_output=True, check=True).stdout
        samples = {engine: [] for engine in commands}
        for _ in range(args.fresh_runs):
            order = list(commands)
            randomizer.shuffle(order)
            for engine in order:
                started = time.perf_counter_ns()
                completed = subprocess.run(commands[engine], input=fresh_payload, capture_output=True, check=True)
                elapsed = (time.perf_counter_ns() - started) / 1_000_000
                if completed.stdout != expected:
                    raise RuntimeError("Fresh response byte mismatch; timings invalid")
                samples[engine].append(elapsed)
        fresh[name] = {engine: metrics(values) for engine, values in samples.items()}
        fresh[name]["js_over_rust"] = statistics.median(samples["js"]) / statistics.median(samples["rust"])
    cpu = next((line.split(":", 1)[1].strip() for line in pathlib.Path("/proc/cpuinfo").read_text().splitlines()
                if line.startswith("model name")), "unknown")
    output = dict(
        measured_at=datetime.datetime.now(datetime.timezone.utc).isoformat(),
        parity="exact stdout bytes for every warm and fresh measurement",
        scope="Persistent-process JSONL round trip includes parse, full native/reference engine, cleanup, serialization and pipe IO; fresh includes spawn, loading, one request and exit. Warm filesystem cache; no application or network timing.",
        host=dict(os=platform.platform(), cpu=cpu, logical_cpu=original_affinity[0], inherited_affinity=original_affinity,
                  load_at_start=load_at_start, load_at_end=os.getloadavg()),
        rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(), reference=identity,
        binary_bytes=args.binary.stat().st_size, binary_sha256=digest(args.binary.read_bytes()),
        input_sha256=digest(payload), input_records=len(texts), input_text_bytes=sum(len(text.encode()) for text in texts),
        input_groups=groups, warmups=args.warmups, rounds=args.rounds, fresh_runs=args.fresh_runs,
        warmed={name: metrics(values) for name, values in timings.items()},
        warmed_js_over_rust=statistics.median(timings["js"]) / statistics.median(timings["rust"]), fresh=fresh,
    )
    for name in commands:
        output["warmed"][name]["records_per_second"] = len(texts) * 1000 / output["warmed"][name]["median_ms"]
    args.report.parent.mkdir(parents=True, exist_ok=True)
    with args.report.open("w") as report:
        args.report.chmod(0o600)
        json.dump(output, report, indent=2)
        report.write("\n")
    print(json.dumps(dict(input_records=len(texts), input_groups=groups, warmed=output["warmed"],
                         warmed_js_over_rust=output["warmed_js_over_rust"], fresh=fresh)))


if __name__ == "__main__":
    main()

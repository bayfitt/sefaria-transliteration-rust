import argparse
import hashlib
import json
import pathlib
import subprocess
import sys


ROOT = pathlib.Path(__file__).resolve().parents[1]


def file_digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def records(path):
    raw = path.read_text()
    try:
        values = json.loads(raw)
    except json.JSONDecodeError:
        values = [json.loads(line) for line in raw.split("\n") if line.strip()]
    if isinstance(values, dict):
        values = [dict(id=f"{group}:{index}", split="private", category=group, text=text)
                  for group, rows in values.items() for index, text in enumerate(rows)]
    return [value if isinstance(value, dict) else dict(id=str(index), split="private", text=value)
            for index, value in enumerate(values)]


def evaluate_process(command, inputs, batch_size=64):
    batches = [inputs[start:start + batch_size] for start in range(0, len(inputs), batch_size)]
    payload = "".join(json.dumps(batch, ensure_ascii=False) + "\n" for batch in batches)
    completed = subprocess.run(command, input=payload, capture_output=True, text=True, timeout=180)
    if completed.returncode:
        raise RuntimeError(f"{command[0]} exited {completed.returncode}: {completed.stderr[:2000]}")
    lines = completed.stdout.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    if "--reader-stream" in command:
        metadata = json.loads(lines.pop(0))
        if metadata != {
            "engine": "hebrew-transliteration@2.11.0",
            "schema": "bca35bddc3e4c8046698f9b85da9529a048f5be098a5c94ffcfd55c5104856cf",
            "wrapper": "84a97d25de62d1ab060a26a10a2ea68cfaffdfa40f79375c0b9912c619cbdee9",
            "library": "adb01866a26bd964b86d941c98368edc7568a23da67da6ddbfa2c4b9d920a0eb",
        }:
            raise RuntimeError("Reader stream handshake differs from pinned metadata")
    if len(lines) != len(batches):
        raise RuntimeError(f"Expected {len(batches)} response lines, got {len(lines)}")
    results = []
    for batch, line in zip(batches, lines):
        output = json.loads(line)
        if not isinstance(output, list) or len(output) != len(batch):
            raise RuntimeError("Response batch shape differs from request")
        results.extend(output)
    return results


def evaluate(command, inputs, batch_size=64):
    results = []
    for start in range(0, len(inputs), 512):
        results.extend(evaluate_process(command, inputs[start:start + 512], batch_size))
        if len(inputs) > 512:
            print(f"{pathlib.Path(command[0]).name}: {len(results)}/{len(inputs)} evaluated", file=sys.stderr, flush=True)
    return results


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--reference-dir", required=True, type=pathlib.Path)
    parser.add_argument("--input", type=pathlib.Path, default=ROOT / "tests/fixtures/synthetic.json")
    parser.add_argument("--binary", type=pathlib.Path, default=ROOT / "target/release/sefaria-transliteration")
    parser.add_argument("--raw", action="store_true")
    parser.add_argument("--schema", type=pathlib.Path)
    parser.add_argument("--reader-stream", action="store_true")
    parser.add_argument("--report", type=pathlib.Path)
    parser.add_argument("--show", type=int, default=6)
    args = parser.parse_args()
    if args.reader_stream and (args.raw or args.schema):
        parser.error("--reader-stream cannot be combined with --raw or --schema")
    if args.report and args.report.resolve().is_relative_to(ROOT):
        parser.error("Verification reports must be outside the repository")
    fixtures = records(args.input)
    binary_hash = file_digest(args.binary)
    schema_hash = file_digest(args.schema) if args.schema else None
    if not fixtures:
        parser.error("No parity fixtures; refusing an empty verification")
    inputs = [fixture["text"] for fixture in fixtures]
    flags = ["--reader-stream"] if args.reader_stream else ["--diagnostic"] + (["--raw"] if args.raw else [])
    if args.schema:
        flags += ["--schema", str(args.schema)]
    expected = evaluate(["node", str(ROOT / "scripts/reference.mjs"), str(args.reference_dir), *flags], inputs)
    actual = evaluate([str(args.binary), *flags], inputs)
    mismatches = []
    summary = dict(inputs=len(inputs), matched_outputs=0, matching_rejections=0, matching_holds=0,
                   output_byte_mismatches=0, rejection_mismatches=0, error_message_mismatches=0, groups={})
    for fixture, reference, native in zip(fixtures, expected, actual):
        group = f"{fixture.get('split', 'unknown')}/{fixture.get('category', 'unknown')}"
        group_result = summary["groups"].setdefault(group, dict(inputs=0, mismatches=0, rejected=0))
        group_result["inputs"] += 1
        if reference == native:
            if isinstance(reference, dict) and "error" in reference:
                summary["matching_rejections"] += 1
                group_result["rejected"] += 1
            elif isinstance(reference, dict) and "hold" in reference:
                summary["matching_holds"] += 1
            else:
                summary["matched_outputs"] += 1
            continue
        output_key = "latin" if args.reader_stream else "output"
        if isinstance(reference, dict) and isinstance(native, dict) and output_key in reference and output_key in native:
            kind = "output_byte_mismatches"
        elif isinstance(reference, dict) and isinstance(native, dict) and "error" in reference and "error" in native:
            kind = "error_message_mismatches"
        else:
            kind = "rejection_mismatches"
        summary[kind] += 1
        group_result["mismatches"] += 1
        mismatch = dict(fixture=fixture, expected=reference, actual=native, kind=kind)
        if kind == "output_byte_mismatches":
            reference_bytes = reference[output_key].encode("utf-8", "surrogatepass")
            native_bytes = native[output_key].encode("utf-8", "surrogatepass")
            mismatch["first_differing_byte"] = next((index for index, pair in enumerate(zip(reference_bytes, native_bytes))
                                                      if pair[0] != pair[1]), min(len(reference_bytes), len(native_bytes)))
        mismatches.append(mismatch)
    if file_digest(args.binary) != binary_hash or (args.schema and file_digest(args.schema) != schema_hash):
        raise RuntimeError("Binary or schema changed during verification; results invalid")
    result = dict(summary=summary, mismatches=mismatches, binary_sha256=binary_hash,
                  schema_sha256=schema_hash, input_sha256=file_digest(args.input))
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        with args.report.open("w") as output:
            args.report.chmod(0o600)
            json.dump(result, output, ensure_ascii=True, indent=2)
            output.write("\n")
    print(json.dumps(summary, ensure_ascii=False))
    for mismatch in mismatches[:args.show]:
        print(json.dumps(mismatch, ensure_ascii=True))
    return bool(mismatches)


if __name__ == "__main__":
    sys.exit(main())

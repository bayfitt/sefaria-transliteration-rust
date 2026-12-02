import argparse
import itertools
import json
import pathlib
import subprocess
import tempfile

from parity import ROOT, evaluate, file_digest, records
from synthetic import generate


MAPPING_KEYS = """VOCAL_SHEVA HATAF_SEGOL HATAF_PATAH HATAF_QAMATS HIRIQ TSERE SEGOL PATAH QAMATS HOLAM QUBUTS DAGESH MAQAF PASEQ SOF_PASUQ QAMATS_QATAN HIRIQ_YOD TSERE_YOD SEGOL_YOD SHUREQ HOLAM_VAV QAMATS_HE PATAH_HE SEGOL_HE TSERE_HE MS_SUFX ALEF BET_DAGESH BET GIMEL GIMEL_DAGESH DALET DALET_DAGESH HE VAV ZAYIN HET TET YOD FINAL_KAF KAF KAF_DAGESH LAMED FINAL_MEM MEM FINAL_NUN NUN SAMEKH AYIN FINAL_PE PE PE_DAGESH FINAL_TSADI TSADI QOF RESH SHIN SIN TAV TAV_DAGESH DIVINE_NAME DIVINE_NAME_ELOHIM SYLLABLE_SEPARATOR""".split()
OPTIONS = ["longVowels", "wawShureq", "article", "sqnmlvy", "shevaAfterMeteg", "shevaWithMeteg"]


def export_rows():
    rows = [[] for _ in range(91)]
    rows[0] = ["Synthetic export; no third-party settings"]
    rows[1] = ["Schema key", "Value", "Type", "Notes"]
    rows[2:7] = [["BET_DAGESH", "B", "string"], ["GIMEL_DAGESH", "G", "string"],
                 ["QAMATS", "a", "string"], ["article", "FALSE", "boolean"],
                 ["ADDITIONAL_FEATURES", "[]", "json"]]
    rows[76:79] = [["%%%a", "a"], ["%%%e", "e"], ["%%%o", "o"]]
    rows[89] = ["Remove apostrophe", "FALSE"]
    rows[90] = ["Vowels", "aeiou"]
    return rows


def profiles():
    yield "explicit-default", {"mapping": {}}
    yield "published-example", json.loads((ROOT / "examples/synthetic-schema.json").read_text())
    yield "all-mappings", {"mapping": {key: f"<{index}>" for index, key in enumerate(MAPPING_KEYS)}}
    yield "empty-mappings", {"mapping": {key: "" for key in MAPPING_KEYS}}
    yield "replacement-tokens", {"mapping": {key: "$$:$&:$`:$':$1:😀" for key in MAPPING_KEYS},
                                 "cleanup": {"rules": [], "removeApostropheBeforeConsonants": False}}
    yield "hebrew-mappings", {"mapping": {key: "שׁבָּֽ" for key in MAPPING_KEYS}}
    yield "cleanup-unicode", {"mapping": {"BET_DAGESH": "İ", "QAMATS": "😀x", "SHIN": "x"},
                              "cleanup": {"rules": [["x", "$&"], ["😀x", "z"], ["z", "$$"], ["$$", "ok"]],
                                          "vowels": "İĀé", "removeApostropheBeforeConsonants": True}}
    yield "cleanup-empty-vowels", {"mapping": {}, "cleanup": {"vowels": ""}}
    yield "inert-options", {"mapping": {"HOLAM_HASER": "ō", "FURTIVE_PATAH": "%%%a"},
                            "options": {"DAGESH_CHAZAQ": False, "qametsQatan": False, "strict": False,
                                        "allowNoNiqqud": True, "holemHaser": "remove", "ketivQeres": [],
                                        "ADDITIONAL_FEATURES": [], "STRESS_MARKER": {"mark": "", "location": ""}}}
    yield "typed-rows", {"rows": [["BET_DAGESH", "B", "string"], ["longVowels", "FALSE", "boolean"],
                                  ["STRESS_MARKER", '{"location":"","mark":""}', "json"]]}
    yield "production-rows", {"rows": export_rows(), "source": "synthetic", "range": "A1:D91"}
    yield "production-values", {"values": export_rows()}
    yield "production-matrix", export_rows()


def main():
    parser = argparse.ArgumentParser(description="Exact pinned JS parity for synthetic runtime schemas and all 64 live-option combinations")
    parser.add_argument("--reference-dir", required=True, type=pathlib.Path)
    parser.add_argument("--binary", type=pathlib.Path, default=ROOT / "target/release/sefaria-transliteration")
    parser.add_argument("--random-count", type=int, default=400)
    parser.add_argument("--report", type=pathlib.Path)
    args = parser.parse_args()
    if args.random_count < 1:
        parser.error("--random-count must be positive")
    if args.report and args.report.resolve().is_relative_to(ROOT):
        parser.error("Reports must remain outside the repository")
    edges = [row["text"] for row in records(ROOT / "tests/fixtures/synthetic.json")]
    edges += ["'בַּ 'i 'I", "גָּיו", "הַּ", "בַה", "בֶה", "בֵה", "בִי", "בֵי", "בֶי", "בֹו", "בָה",
              "יהִוה", "בִּיהִוה", "😀יהִוה😀", "abc$&", "😀x", "'İ 'é 'Ā", "בָּבָה·"]
    option_edges = [f"{prefix}{vowel}{meteg}{letter}ְ{sheva_meteg}בָה"
                    for prefix, vowel, meteg, letter, sheva_meteg in itertools.product(
                        ["ב", "ה", "ו"], ["ַ", "ָ", "ֵ", "וּ", "ִי"], ["", "ֽ"], ["י", "מ", "ב", "ש"], ["", "ֽ"])]
    option_edges += [f"וּ{meteg}{letter}ְ{sheva_meteg}בָה"
                     for meteg, letter, sheva_meteg in itertools.product(["", "ֽ"], ["ב", "מ", "י", "ש"], ["", "ֽ"])]
    generated = [row["text"] for row in generate("held", args.random_count, 2110004)]
    inputs = edges + option_edges + generated
    results = []
    option_results = {}
    reference = ["node", str(ROOT / "scripts/reference.mjs"), str(args.reference_dir)]
    native = [str(args.binary)]
    binary_hash = file_digest(args.binary)
    with tempfile.TemporaryDirectory(prefix="transliteration-schema-parity-") as directory:
        path = pathlib.Path(directory) / "schema.json"

        def check(name, config, texts, raw):
            path.write_text(json.dumps(config, ensure_ascii=False))
            flags = ["--schema", str(path), "--diagnostic"] + (["--raw"] if raw else [])
            expected = evaluate(reference + flags, texts)
            actual = evaluate(native + flags, texts)
            if expected != actual:
                index = next(index for index, pair in enumerate(zip(expected, actual)) if pair[0] != pair[1])
                raise RuntimeError(f"Parity failed: profile={name}, raw={raw}, synthetic index={index}, text={texts[index]!r}, JS={expected[index]!r}, native={actual[index]!r}")
            rejections = sum(isinstance(value, dict) and "error" in value for value in expected)
            results.append(dict(profile=name, raw=raw, inputs=len(texts), matching_outputs=len(texts) - rejections,
                                matching_rejections=rejections, mismatches=0))
            print(json.dumps(results[-1]), flush=True)
            return expected

        for name, config in profiles():
            for raw in [False, True]:
                check(name, config, inputs, raw)
        for mask in range(64):
            config = {"mapping": {"SYLLABLE_SEPARATOR": "·"},
                      "options": {name: bool(mask & (1 << index)) for index, name in enumerate(OPTIONS)}}
            for raw in [False, True]:
                result = check(f"options-{mask:02d}", config, edges + option_edges + generated[-args.random_count:], raw)
                if not raw:
                    option_results[mask] = result
        affected = {name: sum(sum(left != right for left, right in zip(option_results[mask], option_results[mask ^ (1 << index)]))
                              for mask in range(64) if not mask & (1 << index)) for index, name in enumerate(OPTIONS)}
        if not all(affected.values()):
            raise RuntimeError(f"At least one supported option had no demonstrated effect: {affected}")
        path.write_text((ROOT / "examples/synthetic-schema.json").read_text())
        sample = '["בָּבָה"]\n'.encode()
        default = subprocess.check_output(native, input=sample)
        custom = subprocess.check_output(native + ["--schema", str(path)], input=sample)
        if default == custom:
            raise RuntimeError("Synthetic example did not change output")
    if file_digest(args.binary) != binary_hash:
        raise RuntimeError("Binary changed during verification; results invalid")
    summary = dict(profiles=len(results), comparisons=sum(row["inputs"] for row in results), mismatches=0,
                   binary_sha256=binary_hash,
                   live_option_output_differences=affected, changed_example=True)
    if args.report:
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(dict(summary=summary, profiles=results), indent=2) + "\n")
        args.report.chmod(0o600)
    print(json.dumps(summary))


if __name__ == "__main__":
    main()

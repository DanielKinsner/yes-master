"""Controls for compare_baseline.py (beta-fix repair R5).

The comparator's verdict is only trustworthy if it can say both "same" and
"different". Three controls, all built from committed evidence files:

1. Known match: export-baseline.json against export-s9.json (two real runs,
   the same exports): must exit 0.
2. Known mismatch: export-s9.json against a copy with ONE decoded PCM
   checksum changed: must exit non-zero.
3. Missing entry: export-s9.json against a copy with one output removed:
   must exit non-zero.

Usage: python check_comparator.py   (exits 0 only if all three behave)
"""
import json
import os
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
COMPARE = os.path.join(HERE, "compare_baseline.py")
BASELINE = os.path.join(HERE, "export-baseline.json")
RUN = os.path.join(HERE, "export-s9.json")

# The output whose checksum the negative control changes.
SOURCE, OUTPUT = "synthetic-stereo-48k-24", "recommended/wav-24"


def compare(a, b):
    done = subprocess.run([sys.executable, COMPARE, a, b], capture_output=True, text=True)
    first = done.stdout.strip().splitlines()[0] if done.stdout.strip() else done.stderr.strip()
    return done.returncode, first


def write_variant(directory, name, mutate):
    data = json.load(open(RUN, encoding="utf-8"))
    mutate(data["outputs"])
    path = os.path.join(directory, name)
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(data, handle)
    return path


def flip_checksum(outputs):
    entry = outputs[SOURCE][OUTPUT]
    digest = entry["decoded_pcm_sha256"]
    entry["decoded_pcm_sha256"] = digest[:-1] + ("0" if digest[-1] != "0" else "1")


def drop_output(outputs):
    del outputs[SOURCE][OUTPUT]


def drop_nullable_report_field(outputs):
    entry = outputs["album-synthetic"]["flac/continuous"]
    assert entry.pop("report_lufs") is None


def main():
    results = []
    with tempfile.TemporaryDirectory() as tmp:
        code, line = compare(BASELINE, RUN)
        results.append(("known match exits 0", code == 0, code, line))
        code, line = compare(RUN, write_variant(tmp, "one-checksum.json", flip_checksum))
        results.append(("one changed PCM checksum exits non-zero", code != 0, code, line))
        code, line = compare(RUN, write_variant(tmp, "missing-entry.json", drop_output))
        results.append(("a missing output exits non-zero", code != 0, code, line))
        code, line = compare(
            RUN, write_variant(tmp, "missing-field.json", drop_nullable_report_field)
        )
        results.append(("a missing report field exits non-zero", code != 0, code, line))
    for name, ok, code, line in results:
        print(f"{'PASS' if ok else 'FAIL'}  {name}  (exit {code}: {line})")
    sys.exit(0 if all(ok for _, ok, _, _ in results) else 1)


if __name__ == "__main__":
    main()

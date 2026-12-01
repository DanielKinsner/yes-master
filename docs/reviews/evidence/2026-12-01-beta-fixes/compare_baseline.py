"""Compare two export-baseline JSONs. Ogg file hashes are expected to differ.

Exit status: 0 only when every field matches; 1 on any difference, any
output, source or field present in one run only, or nothing compared; 2 on
wrong usage. `check_comparator.py` holds the match and mismatch controls.
"""
import json
import sys

if len(sys.argv) != 3:
    print("usage: python compare_baseline.py <baseline.json> <run.json>", file=sys.stderr)
    sys.exit(2)

a = json.load(open(sys.argv[1]))["outputs"]
b = json.load(open(sys.argv[2]))["outputs"]
diffs = []
compared = 0
for src in sorted(set(a) | set(b)):
    ra, rb = a.get(src, {}), b.get(src, {})
    for key in sorted(set(ra) | set(rb)):
        va, vb = ra.get(key), rb.get(key)
        if va is None or vb is None:
            diffs.append((src, key, "missing in one run"))
            continue
        for field in sorted(set(va) | set(vb)):
            if field == "file_sha256" and ("ogg" in key):
                continue
            if field == "file_bytes" and ("ogg" in key):
                continue
            compared += 1
            # Repair R11: presence is compared, not only values. A field in
            # one run and absent in the other is a difference even when the
            # present value is null (`.get` returned None for both before).
            if (field in va) != (field in vb):
                diffs.append((src, key, field, "missing in one run"))
            elif va.get(field) != vb.get(field):
                diffs.append((src, key, field, va.get(field), vb.get(field)))
print(f"compared {compared} fields; {len(diffs)} differences")
for d in diffs[:40]:
    print(d)
if compared == 0:
    print("FAIL: nothing was compared")
    sys.exit(1)
sys.exit(1 if diffs else 0)

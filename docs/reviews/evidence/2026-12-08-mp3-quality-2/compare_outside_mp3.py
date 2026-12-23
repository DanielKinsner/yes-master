"""Compare two export-baseline JSONs across an intended MP3 encoder change.

Every output that is not an MP3 must match field for field (Ogg file hashes
and sizes are skipped, as in ../2026-12-01-beta-fixes/compare_baseline.py).
MP3 outputs are expected to differ; for them the script prints how far each
measured number moved, so the size of the change is on record.

Exit status: 0 when every non-MP3 field matches, every output and field is
present in both runs, and at least one MP3 output was found; 1 otherwise;
2 on wrong usage.
"""
import json
import sys

if len(sys.argv) != 3:
    print("usage: python compare_outside_mp3.py <before.json> <after.json>", file=sys.stderr)
    sys.exit(2)

a = json.load(open(sys.argv[1]))["outputs"]
b = json.load(open(sys.argv[2]))["outputs"]
diffs = []
compared = 0
mp3_rows = []
for src in sorted(set(a) | set(b)):
    ra, rb = a.get(src, {}), b.get(src, {})
    for key in sorted(set(ra) | set(rb)):
        va, vb = ra.get(key), rb.get(key)
        if va is None or vb is None:
            diffs.append((src, key, "missing in one run"))
            continue
        if set(va) != set(vb):
            diffs.append((src, key, "field sets differ", sorted(set(va) ^ set(vb))))
            continue
        if "mp3" in key:
            moved = {}
            for field in sorted(va):
                x, y = va[field], vb[field]
                if x == y:
                    continue
                if isinstance(x, (int, float)) and isinstance(y, (int, float)):
                    moved[field] = round(y - x, 4)
                else:
                    moved[field] = "changed"
            mp3_rows.append((src, key, moved))
            continue
        for field in sorted(va):
            if field in ("file_sha256", "file_bytes") and "ogg" in key:
                continue
            compared += 1
            if va[field] != vb[field]:
                diffs.append((src, key, field, va[field], vb[field]))

print(f"outside MP3: compared {compared} fields; {len(diffs)} differences")
for d in diffs[:40]:
    print(d)
print(f"MP3 outputs: {len(mp3_rows)}")
for src, key, moved in mp3_rows:
    print(f"  {src} / {key}: {moved if moved else 'identical'}")
if compared == 0 or not mp3_rows:
    print("FAIL: nothing compared, or no MP3 output found")
    sys.exit(1)
sys.exit(1 if diffs else 0)

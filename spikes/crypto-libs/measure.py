"""Throwaway measurement: per candidate project count packages, native (C/asm) source files and licenses."""
import json, os, subprocess, sys, collections
NATIVE = (".c", ".cc", ".cpp", ".S", ".s", ".asm", ".pl")
for d in sys.argv[1:]:
    m = json.loads(subprocess.check_output(["cargo","metadata","--format-version","1","--manifest-path",f"{d}/Cargo.toml"],text=True))
    root = m["resolve"]["root"]
    ids = {n["id"] for n in m["resolve"]["nodes"]}
    pk = [p for p in m["packages"] if p["id"] in ids and p["id"] != root]
    nat = {}
    lic = collections.Counter()
    for p in pk:
        base = os.path.dirname(p["manifest_path"])
        n = 0
        for dp, dn, fn in os.walk(base):
            if "/tests" in dp or "/benches" in dp or "/examples" in dp: continue
            n += sum(1 for f in fn if f.endswith(NATIVE))
        if n: nat[f'{p["name"]} {p["version"]}'] = n
        lic[p.get("license") or "NONE"] += 1
    print(f"== {d}: {len(pk)} packages, native-source files in {len(nat)} packages")
    for k, v in sorted(nat.items(), key=lambda x: -x[1])[:8]: print(f"   {v:6d}  {k}")
    print("   licenses:", dict(lic.most_common(6)))

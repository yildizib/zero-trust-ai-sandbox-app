#!/usr/bin/env bash
# plan-check.sh - consistency checks for the plan in the devflow kit layout (see plan/README.md,
# docs/workflow/planning-and-tracking.md and docs/WORKFLOW.md section 1.1).
# Checks (offline, runs in check.sh and CI):
#   - plan/epics/E*/ and plan/archive/E*/: epic.md front matter (id matches the folder, unique id,
#     legacy id, status, phase, order, depends_on)
#   - tasks/T*.md: id matches the file, epic matches the folder, valid status, completed needs a PR
#   - epic status vs task status (created: nothing completed; completed: all completed)
#   - depends_on references (E02 or E02-T01) exist
#   - plan/ROADMAP.md equals the table generated from the epic files (regenerate with --write-roadmap)
#   - relative markdown links inside plan/ resolve (templates excluded)
#   - scripts/verify.py audit --strict (acceptance criteria, branch names, evidence rules of the kit)
# Exit code != 0 on any problem.
set -uo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"
[ -d plan ] || { echo "plan-check: no plan/ directory (skipped)"; exit 0; }
exec python3 -I - "$root" "$@" <<'PY'
import glob, importlib.util, os, re, subprocess, sys

root = sys.argv[1]
write = "--write-roadmap" in sys.argv[2:]
errs = []
def err(m): errs.append(m)

spec = importlib.util.spec_from_file_location("verify", os.path.join(root, "scripts", "verify.py"))
verify = importlib.util.module_from_spec(spec)
spec.loader.exec_module(verify)

EPIC_STATUS = {"created", "in_progress", "blocked", "completed"}
epics = {}
for kind in ("epics", "archive"):
    for d in sorted(glob.glob(os.path.join(root, "plan", kind, "E*"))):
        if not os.path.isdir(d): continue
        rel = os.path.relpath(d, root)
        path = os.path.join(d, "epic.md")
        if not os.path.exists(path):
            err(f"{rel}: epic.md missing"); continue
        meta, _ = verify.frontmatter(path)
        eid = meta.get("id", "")
        where = f"{rel}/epic.md"
        if not re.fullmatch(r"E\d+", eid): err(f"{where}: id '{eid}' must look like E02"); continue
        if not os.path.basename(d).startswith(eid + "-"): err(f"{where}: folder must start with {eid}-")
        if eid in epics: err(f"{where}: duplicate epic id {eid}"); continue
        if meta.get("status") not in EPIC_STATUS: err(f"{where}: status '{meta.get('status')}' not in {sorted(EPIC_STATUS)}")
        if kind == "archive" and meta.get("status") != "completed": err(f"{where}: only completed epics may live in plan/archive")
        if meta.get("issue", "") and not meta["issue"].isdigit(): err(f"{where}: issue must be a number or empty")
        if not re.fullmatch(r"P\d-\d{2}", meta.get("legacy_id", "")): err(f"{where}: legacy_id must look like P0-02")
        if not meta.get("phase", "").isdigit(): err(f"{where}: phase must be a number")
        if not meta.get("order", "").isdigit(): err(f"{where}: order must be a number")
        epics[eid] = dict(meta=meta, dir=d, rel=rel, kind=kind, tasks={})

orders = {}
legacy = {}
for eid, e in epics.items():
    m = e["meta"]
    if m.get("order") in orders: err(f"{e['rel']}: order {m.get('order')} also used by {orders[m.get('order')]}")
    orders[m.get("order")] = eid
    if m.get("legacy_id") in legacy: err(f"{e['rel']}: legacy_id {m.get('legacy_id')} also used by {legacy[m.get('legacy_id')]}")
    legacy[m.get("legacy_id")] = eid
    for path in sorted(glob.glob(os.path.join(e["dir"], "tasks", "*.md"))):
        tm, _ = verify.frontmatter(path)
        rel = os.path.relpath(path, root)
        tid = tm.get("id", "")
        if not re.fullmatch(r"T\d{2}", tid): err(f"{rel}: id '{tid}' must look like T01"); continue
        if not os.path.basename(path).startswith(tid + "-"): err(f"{rel}: file name must start with {tid}-")
        if tm.get("epic") != eid: err(f"{rel}: epic '{tm.get('epic')}' does not match folder epic {eid}")
        if tid in e["tasks"]: err(f"{rel}: duplicate task id {tid}"); continue
        if tm.get("status") not in EPIC_STATUS: err(f"{rel}: status '{tm.get('status')}' not in {sorted(EPIC_STATUS)}")
        if tm.get("status") == "completed" and not tm.get("pr", "").isdigit(): err(f"{rel}: completed needs a numeric pr field")
        if tm.get("issue", "") and not tm["issue"].isdigit(): err(f"{rel}: issue must be a number or empty")
        e["tasks"][tid] = dict(meta=tm, rel=rel)

# dependencies and status consistency
for eid, e in epics.items():
    m = e["meta"]
    for dep in [x.strip() for x in m.get("depends_on", "").split(",") if x.strip()]:
        if dep not in epics: err(f"{e['rel']}/epic.md: depends_on '{dep}' is not an epic")
    for tid, t in e["tasks"].items():
        for dep in [x.strip() for x in t["meta"].get("depends_on", "").split(",") if x.strip()]:
            em = re.fullmatch(r"(E\d+)-(T\d{2})", dep)
            if not em or em.group(1) not in epics or em.group(2) not in epics[em.group(1)]["tasks"]:
                err(f"{t['rel']}: depends_on '{dep}' is not a task (expected E02-T01)")
    sts = [t["meta"].get("status") for t in e["tasks"].values()]
    done = sts.count("completed")
    st = m.get("status")
    if st == "created" and done: err(f"{e['rel']}/epic.md: status created but {done} task(s) completed")
    if st == "completed" and e["tasks"] and done != len(sts): err(f"{e['rel']}/epic.md: status completed but {len(sts) - done} task(s) not completed")
    if st == "in_progress" and e["tasks"] and done == len(sts): err(f"{e['rel']}/epic.md: all tasks completed; status should be completed")

# roadmap (generated, so it cannot drift from the epic files)
def roadmap():
    rows = sorted(epics.values(), key=lambda e: int(e["meta"].get("order", "0") or 0))
    out = ["# Roadmap", "",
           "Generated by `scripts/plan-check.sh --write-roadmap` from the `epic.md` files; do not edit by hand. "
           "Epics are listed in **execution order** (one agent, one epic at a time). "
           "`P` IDs are the original labels (older ADRs, PRs and the brainstorm use them); the `E` ID is canonical.", "",
           "| Order | Epic | Original ID | Title | Phase | Tier | Status | Depends on | Blocked by (A / ADR) | Issue |",
           "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for e in rows:
        m = e["meta"]
        link = os.path.relpath(e["dir"], os.path.join(root, "plan")) + "/epic.md"
        iss = "#" + m["issue"] if m.get("issue") else "-"
        out.append("| %s | [%s](%s) | %s | %s | %s | %s | %s | %s | %s | %s |" % (
            m.get("order"), m["id"], link, m.get("legacy_id"), m.get("title"), m.get("phase"), m.get("tier"),
            m.get("status"), m.get("depends_on") or "-", m.get("blocked_by") or "-", iss))
    out += ["", "Tasks: the files under each epic's `tasks/` folder. Original task IDs are in the `legacy_id` field "
            "(`P0-02.1` is `E02-T01`)."]
    return "\n".join(out) + "\n"

rm_path = os.path.join(root, "plan", "ROADMAP.md")
want = roadmap()
if write:
    open(rm_path, "w", encoding="utf-8").write(want)
    print("plan-check: wrote plan/ROADMAP.md")
elif not os.path.exists(rm_path) or open(rm_path, encoding="utf-8").read() != want:
    err("plan/ROADMAP.md is out of date; run scripts/plan-check.sh --write-roadmap")

# links
for dp, dn, fn in os.walk(os.path.join(root, "plan")):
    if "_templates" in dp.split(os.sep): continue
    for f in fn:
        if not f.endswith(".md"): continue
        p = os.path.join(dp, f)
        text = open(p, encoding="utf-8").read()
        text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
        text = re.sub(r"`[^`\n]*`", "", text)
        for m in re.finditer(r"\]\(([^)\s]+)\)", text):
            t = m.group(1)
            if t.startswith(("http://", "https://", "mailto:", "#")) or "<" in t: continue
            t = t.split("#")[0]
            if t and not os.path.exists(os.path.normpath(os.path.join(dp, t))):
                err(f"{os.path.relpath(p, root)}: broken link '{m.group(1)}'")

# the kit's own audit (acceptance criteria, branch rules, evidence); only ERROR findings fail
rc = subprocess.run([sys.executable, os.path.join(root, "scripts", "verify.py"), "audit", "--strict"],
                    cwd=root, capture_output=True, text=True)
if rc.returncode != 0:
    for line in rc.stdout.splitlines():
        if line.startswith("- ERROR"): err("verify.py audit: " + line[2:])
    if not any(e.startswith("verify.py audit") for e in errs): err("verify.py audit --strict failed")

if errs:
    print("plan-check: FAILED")
    for e in errs: print("  - " + e)
    sys.exit(1)
print(f"plan-check: ok ({len(epics)} epic(s), {sum(len(e['tasks']) for e in epics.values())} task(s))")
PY

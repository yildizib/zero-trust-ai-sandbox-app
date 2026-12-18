#!/usr/bin/env bash
# plan-check.sh - consistency checks for docs/plan (see docs/plan/PLAN.md section 4).
# Checks:
#   - epic rows in docs/plan/TASKS.md: valid, unique IDs; valid status; folder exists
#     (or '-' while status is todo); folder name starts with the epic ID
#   - epic folders: PLAN.md, TASKS.md, EVIDENCE.md present; no orphan folders
#   - sub-task lines: ID prefix matches the epic, unique IDs, valid marks [ ] [x] [~]
#   - epic status vs sub-task marks (todo: none merged; in-progress: >=1 merged and not all
#     closed; done: all [x]/[~], >=1 [x], last open item absent)
#   - every [x] sub-task has an EVIDENCE.md section starting with its ID; no evidence for
#     unknown IDs
#   - relative markdown links inside docs/plan resolve (templates excluded)
# Exit code != 0 on any problem.
set -uo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"
[ -d docs/plan ] || { echo "plan-check: no docs/plan (skipped)"; exit 0; }
exec python3 -I - "$root" <<'PY'
import os, re, sys
root = sys.argv[1]
plan = os.path.join(root, "docs", "plan")
errs = []
def err(m): errs.append(m)
def lines_of(path):
    """Lines of a markdown file with HTML comments blanked (line numbers preserved)."""
    t = open(path, encoding="utf-8").read()
    t = re.sub(r"<!--.*?-->", lambda m: "\n" * m.group(0).count("\n"), t, flags=re.S)
    return t.split("\n")

tasks_md = os.path.join(plan, "TASKS.md")
rows = []
if os.path.exists(tasks_md):
    for ln, line in enumerate(lines_of(tasks_md), 1):
        if re.match(r"^\|\s*P\d+-\d+\s*\|", line):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) != 9:
                err(f"TASKS.md:{ln}: expected 9 columns, got {len(cells)}"); continue
            rows.append((ln, cells))
else:
    err("docs/plan/TASKS.md missing")

STATUS = {"todo", "in-progress", "done", "dropped"}
seen = set()
folders = set()
for ln, c in rows:
    eid, title, phase, tier, issue, status, deps, blocked, folder = c
    where = f"TASKS.md:{ln} ({eid})"
    if not re.fullmatch(r"P\d+-\d{2}", eid): err(f"{where}: ID must look like P0-03")
    if eid in seen: err(f"{where}: duplicate epic ID")
    seen.add(eid)
    if status not in STATUS: err(f"{where}: status '{status}' not in {sorted(STATUS)} (there is no 'blocked' status; use the Blocked by column)")
    if not phase.isdigit() or not eid.startswith(f"P{phase}-"): err(f"{where}: phase '{phase}' does not match ID")
    if folder == "-":
        if status not in ("todo", "dropped"): err(f"{where}: folder '-' only allowed while status is todo/dropped")
        continue
    fdir = folder.strip("/")
    folders.add(os.path.basename(fdir))
    if not os.path.basename(fdir).startswith(eid + "-"): err(f"{where}: folder must be epics/{eid}-<slug>/")
    full = os.path.join(plan, fdir)
    if not os.path.isdir(full):
        err(f"{where}: folder '{folder}' does not exist"); continue
    for f in ("PLAN.md", "TASKS.md", "EVIDENCE.md"):
        if not os.path.exists(os.path.join(full, f)): err(f"{where}: {folder}{f} missing")
    # sub-tasks
    ttxt = os.path.join(full, "TASKS.md")
    marks = []
    subs = {}
    if os.path.exists(ttxt):
        for sl, line in enumerate(lines_of(ttxt), 1):
            m = re.match(r"^- \[( |x|~)\] \*\*(P\d+-\d+)\.(\d+)\*\*", line)
            if line.startswith("- [") and not m:
                err(f"{folder}TASKS.md:{sl}: malformed sub-task line (expected '- [ ] **{eid}.<n>** ...')"); continue
            if not m: continue
            mark, pid, n = m.group(1), m.group(2), m.group(3)
            sid = f"{pid}.{n}"
            if pid != eid: err(f"{folder}TASKS.md:{sl}: sub-task {sid} does not belong to epic {eid}")
            if sid in subs: err(f"{folder}TASKS.md:{sl}: duplicate sub-task ID {sid}")
            subs[sid] = (mark, sl)
            marks.append(mark)
            if mark == "~" and "dropped" not in line.lower() and "—" not in line:
                pass
    if status in ("in-progress", "done") and not marks:
        err(f"{where}: status {status} but no sub-tasks listed")
    merged = marks.count("x"); opened = marks.count(" ")
    if status == "todo" and merged: err(f"{where}: status todo but {merged} sub-task(s) are [x]")
    if status == "in-progress" and not merged: err(f"{where}: status in-progress but no sub-task is [x]")
    if status == "in-progress" and marks and opened == 0: err(f"{where}: all sub-tasks closed; status should be done")
    if status == "done":
        if opened: err(f"{where}: status done but {opened} sub-task(s) still open")
        if not merged: err(f"{where}: status done but nothing merged")
    # evidence
    ev = os.path.join(full, "EVIDENCE.md")
    ev_ids = set()
    if os.path.exists(ev):
        for line in lines_of(ev):
            m = re.match(r"^##\s+(P\d+-\d+\.\d+)\b", line)
            if m: ev_ids.add(m.group(1))
    for sid, (mark, sl) in subs.items():
        if mark == "x" and sid not in ev_ids: err(f"{folder}EVIDENCE.md: no section for merged sub-task {sid}")
    for sid in ev_ids:
        if sid not in subs: err(f"{folder}EVIDENCE.md: section for unknown sub-task {sid}")

epics_dir = os.path.join(plan, "epics")
if os.path.isdir(epics_dir):
    for d in sorted(os.listdir(epics_dir)):
        if os.path.isdir(os.path.join(epics_dir, d)) and d not in folders:
            err(f"epics/{d}: folder has no row in docs/plan/TASKS.md")

# links
for dp, dn, fn in os.walk(plan):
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

if errs:
    print("plan-check: FAILED")
    for e in errs: print("  - " + e)
    sys.exit(1)
print(f"plan-check: ok ({len(rows)} epic row(s))")
PY

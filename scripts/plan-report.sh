#!/usr/bin/env bash
# plan-report.sh - verify that the plan's claims match reality and write an HTML report.
# See docs/WORKFLOW.md section 1.1 and docs/plan/PLAN.md section 4.
#
# plan-check.sh checks that the plan files are consistent with each other (offline, runs in CI).
# plan-report.sh checks them against GitHub and git history (needs gh, runs locally):
#   - every [x] sub-task: EVIDENCE section and PR number; PR merged into develop; merge commit
#     is in origin/develop; PR title starts with the plan ID; sub-task issue closed; CI checks
#     green; PR touched the epic's TASKS.md and EVIDENCE.md; ai-authored label matches the
#     AI-Model trailers
#   - epic rows: done needs the epic issue closed
#   - reverse: merged plan PRs without tick/evidence; list of "Plan: none" PRs
#   - leftovers: worktrees, local branches and task temp dirs of finished tasks
#   - stats: progress per epic, AI commits by model
# Output: console summary + self-contained HTML (default reports/plan-report.html, git-ignored).
# The report contains repo-relative paths only.
#
# Usage: scripts/plan-report.sh [--offline] [--out <file>]
#   --offline  skip every gh call (local structure and git history checks only)
# Exit code 1 if any FAIL finding exists. Read-only: it never writes to GitHub or git.
set -uo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"
exec python3 -I - "$root" "$@" <<'PY'
import datetime, glob, html, json, os, re, subprocess, sys

root = sys.argv[1]
args = sys.argv[2:]
offline = False
out_rel = os.path.join("reports", "plan-report.html")
i = 0
while i < len(args):
    a = args[i]
    if a == "--offline":
        offline = True
    elif a == "--out" and i + 1 < len(args):
        i += 1
        out_rel = args[i]
    else:
        print("usage: scripts/plan-report.sh [--offline] [--out <file>]", file=sys.stderr)
        sys.exit(2)
    i += 1
out_path = out_rel if os.path.isabs(out_rel) else os.path.join(root, out_rel)

plan = os.path.join(root, "docs", "plan")
findings = []   # (level, scope, message); level in FAIL WARN INFO
def add(level, scope, msg): findings.append((level, scope, msg))

def run(cmd):
    try:
        p = subprocess.run(cmd, cwd=root, capture_output=True, text=True, timeout=120)
        return p.returncode, p.stdout
    except (OSError, subprocess.TimeoutExpired) as e:
        return 127, str(e)

have_gh = run(["gh", "--version"])[0] == 0
if not offline and not have_gh:
    print("plan-report: gh not found; use --offline or install gh", file=sys.stderr)
    sys.exit(2)
if not offline and run(["gh", "auth", "status"])[0] != 0:
    print("plan-report: gh is not authenticated; run 'gh auth login' or use --offline", file=sys.stderr)
    sys.exit(2)

_cache = {}
def gh_json(*a):
    key = a
    if key in _cache: return _cache[key]
    rc, out = run(["gh", *a])
    val = None
    if rc == 0:
        try: val = json.loads(out)
        except ValueError: val = None
    _cache[key] = val
    return val

def lines_of(path):
    t = open(path, encoding="utf-8").read()
    t = re.sub(r"<!--.*?-->", lambda m: "\n" * m.group(0).count("\n"), t, flags=re.S)
    return t.split("\n")

# ---- 0. structural check (offline) ---------------------------------------------------------
pc_rc, pc_out = run([os.path.join(root, "scripts", "plan-check.sh")])
if pc_rc != 0:
    add("FAIL", "plan-check", "scripts/plan-check.sh failed; fix it first:\n" + pc_out.strip())

# ---- 1. read the plan ----------------------------------------------------------------------
epics = []   # dicts
tasks_md = os.path.join(plan, "TASKS.md")
if os.path.exists(tasks_md):
    for line in lines_of(tasks_md):
        if re.match(r"^\|\s*P\d+-\d+\s*\|", line):
            c = [x.strip() for x in line.strip().strip("|").split("|")]
            if len(c) == 9:
                epics.append(dict(id=c[0], title=c[1], phase=c[2], tier=c[3], issue=c[4],
                                  status=c[5], folder=c[8], subs=[]))

def num(s):
    m = re.search(r"#?(\d+)", s or "")
    return int(m.group(1)) if m else None

for e in epics:
    if e["folder"] == "-": continue
    fdir = os.path.join(plan, e["folder"].strip("/"))
    tpath, epath = os.path.join(fdir, "TASKS.md"), os.path.join(fdir, "EVIDENCE.md")
    evidence = {}
    if os.path.exists(epath):
        cur = None
        for line in lines_of(epath):
            m = re.match(r"^##\s+(P\d+-\d+\.\d+)\b", line)
            if m: cur = m.group(1); evidence[cur] = []; continue
            if cur: evidence[cur].append(line)
    if os.path.exists(tpath):
        for line in lines_of(tpath):
            m = re.match(r"^- \[( |x|~)\] \*\*(P\d+-\d+\.\d+)\*\*\s*(.*)$", line)
            if not m: continue
            mark, sid, rest = m.group(1), m.group(2), m.group(3)
            title = re.split(r"\s+[—-]\s+", rest)[0].strip()
            task_pr = None
            pm = re.search(r"PR\s+#(\d+)", rest)
            if pm: task_pr = int(pm.group(1))
            im = re.search(r"issue\s+#(\d+)", rest)
            ev_pr = None
            body = "\n".join(evidence.get(sid, []))
            em = re.search(r"\*\*Issue\s*/\s*PR:\*\*\s*#?(\d+|-)\s*/\s*#?(\d+)", body)
            if em: ev_pr = int(em.group(2))
            e["subs"].append(dict(id=sid, mark=mark, title=title, task_pr=task_pr, ev_pr=ev_pr,
                                  has_ev=sid in evidence, issue=int(im.group(1)) if im else None))

# ---- 2. verify ticked sub-tasks ------------------------------------------------------------
rc, _ = run(["git", "rev-parse", "--verify", "-q", "refs/remotes/origin/develop"])
dev_ref = "origin/develop" if rc == 0 else "develop"
TRAILER = re.compile(r"^AI-Model:\s*(\S.*)$", re.M)
recorded_prs = set()
rows = []    # table rows for the report

for e in epics:
    for s in e["subs"]:
        row = dict(epic=e["id"], id=s["id"], title=s["title"], mark=s["mark"], pr="-", commit="-",
                   merged="-", issue="-", ci="-", ai="-", problems=0)
        rows.append(row)
        if s["mark"] != "x":
            continue
        scope = s["id"]
        def prob(level, msg):
            add(level, scope, msg)
            if level == "FAIL": row["problems"] += 1
        pr = s["ev_pr"] or s["task_pr"]
        if not s["has_ev"]: prob("FAIL", "ticked [x] but EVIDENCE.md has no section")
        if s["ev_pr"] and s["task_pr"] and s["ev_pr"] != s["task_pr"]:
            prob("FAIL", f"PR number differs: TASKS.md says #{s['task_pr']}, EVIDENCE.md says #{s['ev_pr']}")
        if not pr:
            prob("FAIL", "no PR number in TASKS.md or EVIDENCE.md"); continue
        recorded_prs.add(pr); row["pr"] = f"#{pr}"
        if s["issue"]: row["issue"] = f"#{s['issue']}"
        if offline:
            continue
        d = gh_json("pr", "view", str(pr), "--json",
                    "number,state,baseRefName,title,mergeCommit,labels,statusCheckRollup,commits,files")
        if not d:
            prob("FAIL", f"PR #{pr} not found on GitHub"); continue
        if d["state"] != "MERGED": prob("FAIL", f"PR #{pr} is {d['state']}, not MERGED")
        row["merged"] = d["state"].lower()
        if d["baseRefName"] != "develop": prob("FAIL", f"PR #{pr} base is '{d['baseRefName']}', expected develop")
        if not re.match(r"^\[" + re.escape(s["id"]) + r"\]", d["title"]):
            prob("FAIL", f"PR #{pr} title does not start with [{s['id']}]: '{d['title']}'")
        oid = (d.get("mergeCommit") or {}).get("oid")
        if d["state"] == "MERGED":
            if not oid:
                prob("FAIL", f"PR #{pr} merged but GitHub reports no merge commit")
            else:
                row["commit"] = oid[:10]
                if run(["git", "cat-file", "-e", oid + "^{commit}"])[0] != 0:
                    prob("WARN", f"merge commit {oid[:10]} not in local clone; run 'git fetch origin'")
                elif run(["git", "merge-base", "--is-ancestor", oid, dev_ref])[0] != 0:
                    prob("FAIL", f"merge commit {oid[:10]} is not in {dev_ref} history")
        if s["issue"]:
            iv = gh_json("issue", "view", str(s["issue"]), "--json", "state")
            if not iv: prob("FAIL", f"issue #{s['issue']} not found")
            elif iv["state"] != "CLOSED": prob("FAIL", f"issue #{s['issue']} is {iv['state']}, expected CLOSED")
        else:
            prob("WARN", "no issue number on the sub-task line")
        checks = d.get("statusCheckRollup") or []
        if not checks:
            row["ci"] = "none"; prob("WARN", f"PR #{pr} has no CI checks recorded")
        else:
            bad = []
            for c in checks:
                name = c.get("name") or c.get("context") or "?"
                concl = (c.get("conclusion") or c.get("state") or c.get("status") or "").upper()
                if concl in ("SUCCESS", "NEUTRAL", "SKIPPED"): continue
                bad.append(f"{name}={concl or 'unknown'}")
            row["ci"] = "green" if not bad else "red"
            if bad: prob("FAIL", f"PR #{pr} checks not green: " + ", ".join(bad))
        paths = {f.get("path") for f in (d.get("files") or [])}
        base = "docs/plan/" + e["folder"].strip("/") + "/"
        for need in ("TASKS.md", "EVIDENCE.md"):
            if base + need not in paths:
                prob("FAIL", f"PR #{pr} did not change {base}{need} (plan bookkeeping missing)")
        models, ai_author = set(), False
        for cm in d.get("commits") or []:
            for m in TRAILER.finditer(cm.get("messageBody") or ""): models.add(m.group(1).strip())
            if any((a.get("name") or "").startswith("AI-") for a in cm.get("authors") or []): ai_author = True
        labels = {l["name"] for l in d.get("labels") or []}
        is_ai = bool(models) or ai_author
        row["ai"] = ", ".join(sorted(models)) if models else ("AI" if ai_author else "human")
        if is_ai and "ai-authored" not in labels: prob("WARN", f"PR #{pr} has AI commits but no ai-authored label")
        if not is_ai and "ai-authored" in labels: prob("WARN", f"PR #{pr} is labeled ai-authored but has no AI trailers or author")

# ---- 3. epic rows --------------------------------------------------------------------------
if not offline:
    for e in epics:
        n = num(e["issue"])
        if not n or e["issue"] in ("-", ""): continue
        iv = gh_json("issue", "view", str(n), "--json", "state")
        if not iv: add("FAIL", e["id"], f"epic issue #{n} not found"); continue
        if e["status"] == "done" and iv["state"] != "CLOSED":
            add("FAIL", e["id"], f"epic is done but issue #{n} is still {iv['state']}")
        if e["status"] in ("todo", "in-progress") and iv["state"] == "CLOSED":
            add("WARN", e["id"], f"epic issue #{n} is closed but the epic is {e['status']}")

# ---- 4. reverse check: merged PRs ----------------------------------------------------------
plan_none = []
if not offline:
    merged = gh_json("pr", "list", "--state", "merged", "--base", "develop", "--limit", "500",
                     "--json", "number,title,mergedAt")
    if merged is None:
        add("WARN", "prs", "could not list merged PRs")
    else:
        for p in merged:
            m = re.match(r"^\[(P\d+-\d+\.\d+)\]", p["title"])
            if m:
                if p["number"] not in recorded_prs:
                    add("FAIL", m.group(1), f"merged PR #{p['number']} has a plan ID but no ticked sub-task / EVIDENCE entry")
            else:
                plan_none.append(p)

# ---- 5. leftovers --------------------------------------------------------------------------
if not offline:
    seen = set()
    def leftover(branch, where):
        if branch in seen or branch in ("main", "develop") or not branch: return
        seen.add(branch)
        prs = gh_json("pr", "list", "--head", branch, "--state", "all", "--json", "number,state") or []
        done = [p for p in prs if p["state"] == "MERGED"]
        if done:
            m = re.match(r"^[a-z]+/(\d+)-", branch)
            hint = f"scripts/cleanup-task.sh {m.group(1)}" if m else "clean it up"
            add("WARN", "leftover", f"{where} '{branch}' belongs to merged PR #{done[0]['number']}; run {hint}")
    rc, wt = run(["git", "worktree", "list", "--porcelain"])
    path = None
    for line in wt.splitlines():
        if line.startswith("worktree "): path = line[9:]
        elif line.startswith("branch refs/heads/") and path and "/.worktrees/" in path:
            leftover(line[len("branch refs/heads/"):], "worktree")
    rc, br = run(["git", "for-each-ref", "refs/heads", "--format=%(refname:short)"])
    for b in br.split():
        leftover(b, "local branch")
    tmp = os.environ.get("TMPDIR") or "/tmp"
    for d in sorted(glob.glob(os.path.join(tmp, "zt-task-*"))):
        add("WARN", "leftover", f"task temp dir '{os.path.basename(d)}' still exists; cleanup-task.sh removes it")

# ---- 6. stats ------------------------------------------------------------------------------
rc, log = run(["git", "log", dev_ref, "--format=%x1e%H%x1f%an%x1f%B"])
total = ai_commits = 0
by_model = {}
for rec in log.split("\x1e"):
    if not rec.strip(): continue
    parts = rec.split("\x1f", 2)
    if len(parts) < 3: continue
    total += 1
    models = {m.group(1).strip() for m in TRAILER.finditer(parts[2])}
    if models or parts[1].startswith("AI-"):
        ai_commits += 1
        for m in (models or {parts[1][3:]}): by_model[m] = by_model.get(m, 0) + 1
rc, head = run(["git", "rev-parse", "--short=10", dev_ref])
head = head.strip() or "-"

# ---- 7. output -----------------------------------------------------------------------------
fails = [f for f in findings if f[0] == "FAIL"]
warns = [f for f in findings if f[0] == "WARN"]
now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
h = html.escape
def table(headers, body):
    if not body: return "<p class=muted>none</p>"
    th = "".join(f"<th>{h(x)}</th>" for x in headers)
    tr = "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in body)
    return f"<table><thead><tr>{th}</tr></thead><tbody>{tr}</tbody></table>"

prog = []
for e in epics:
    x = sum(1 for s in e["subs"] if s["mark"] == "x")
    d = sum(1 for s in e["subs"] if s["mark"] == "~")
    o = sum(1 for s in e["subs"] if s["mark"] == " ")
    tot = len(e["subs"]); pct = int(100 * (x + d) / tot) if tot else 0
    bar = f"<div class=bar><span style='width:{pct}%'></span></div>"
    prog.append([h(e["id"]), h(e["title"]), h(e["phase"]), h(e["status"]), f"{x} / {d} / {o}", bar + f" {pct}%"])

sub_rows = []
for r in rows:
    flag = "<span class=fail>FAIL</span>" if r["problems"] else ("<span class=ok>ok</span>" if r["mark"] == "x" else "")
    mark = {"x": "done", "~": "dropped", " ": "open"}[r["mark"]]
    sub_rows.append([h(r["id"]), h(r["title"]), mark, h(r["pr"]), h(r["commit"]), h(r["merged"]),
                     h(r["issue"]), h(r["ci"]), h(r["ai"]), flag])

find_rows = [[f"<span class={l.lower()}>{l}</span>", h(s), f"<pre>{h(m)}</pre>"] for l, s, m in findings]
none_rows = [[f"#{p['number']}", h(p["title"]), h((p.get("mergedAt") or "")[:10])] for p in plan_none]
model_rows = [[h(m), str(c)] for m, c in sorted(by_model.items())]

verdict = "FAIL" if fails else ("WARN" if warns else "OK")
vcolor = {"OK": "#1a7f37", "WARN": "#9a6700", "FAIL": "#cf222e"}[verdict]
page = f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>Plan report</title>
<style>
body{{font:14px/1.5 system-ui,sans-serif;margin:2rem auto;max-width:1100px;padding:0 1rem;color:#1b1f24}}
h1{{margin-bottom:.2rem}} h2{{margin-top:2rem;border-bottom:1px solid #d0d7de;padding-bottom:.2rem}}
.muted{{color:#6e7781}} table{{border-collapse:collapse;width:100%;margin:.5rem 0}}
th,td{{border:1px solid #d0d7de;padding:.3rem .5rem;text-align:left;vertical-align:top}} th{{background:#f6f8fa}}
pre{{margin:0;white-space:pre-wrap;font:12px/1.4 ui-monospace,monospace}}
.ok{{color:#1a7f37;font-weight:600}} .fail{{color:#cf222e;font-weight:600}} .warn{{color:#9a6700;font-weight:600}} .info{{color:#0969da}}
.verdict{{display:inline-block;padding:.2rem .7rem;border-radius:1rem;color:#fff;font-weight:700;background:{vcolor}}}
.bar{{display:inline-block;width:120px;height:8px;background:#eaeef2;border-radius:4px;vertical-align:middle}}
.bar span{{display:block;height:100%;background:#1a7f37;border-radius:4px}}
</style></head><body>
<h1>Plan report</h1>
<p class=muted>Generated {h(now)} · {h(dev_ref)} at {h(head)} · mode: {'offline (no GitHub checks)' if offline else 'online (gh)'}</p>
<p><span class=verdict>{verdict}</span> &nbsp; {len(fails)} FAIL · {len(warns)} WARN · {len(epics)} epic(s) · {len(rows)} sub-task(s)</p>
<h2>Findings</h2>{table(["Level","Scope","Message"], find_rows)}
<h2>Epic progress</h2>{table(["Epic","Title","Phase","Status","done / dropped / open","Progress"], prog)}
<h2>Sub-tasks to PR to commit</h2>{table(["ID","Title","State","PR","Merge commit","PR state","Issue","CI","AI model","Check"], sub_rows)}
<h2>Merged PRs without a plan ID (Plan: none)</h2>{table(["PR","Title","Merged"], none_rows)}
<h2>Commits on {h(dev_ref)}</h2><p>{total} total · {ai_commits} AI-authored (author prefix or AI-Model trailer)</p>{table(["AI model","Commits"], model_rows)}
</body></html>
"""
os.makedirs(os.path.dirname(out_path), exist_ok=True)
with open(out_path, "w", encoding="utf-8") as f: f.write(page)

print(f"plan-report: {verdict}: {len(fails)} FAIL, {len(warns)} WARN, {len(epics)} epic(s), {len(rows)} sub-task(s)"
      + (" [offline]" if offline else ""))
for l, s, m in findings:
    print(f"  [{l}] {s}: {m.splitlines()[0]}")
print(f"  commits on {dev_ref}: {total} total, {ai_commits} AI-authored")
print(f"  report: {os.path.relpath(out_path, root) if out_path.startswith(root) else os.path.basename(out_path)}")
sys.exit(1 if fails else 0)
PY

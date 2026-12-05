#!/usr/bin/env python3
"""What the factory's agents cost, per phase and per task.

Reads every agent session log under ~/.factory/<project>/tasks/<task>/logs/agents/ and
prints a Markdown report. A session's cost is the `costUSD` Claude Code reports in its
last `result` event. A session without one (killed, crashed, still running) is
estimated from the token usage of its turns, priced at the rate of the sessions that
did report, and marked `~`. A session's model is the one the factory recorded in the
log's first line (`factory_session`), else the one Claude Code reported.

Usage: scripts/cost-report.py [--since YYYY-MM-DD] [--project NAME] [--root DIR]
"""

import argparse
import glob
import json
import os
import re
import sys
from collections import defaultdict
from datetime import datetime, timezone

# Relative prices of the token kinds, input = 1, for Claude Opus 5.5 and Sonnet 5.5
# (cache reads are 0.05x input on both). Used only to split a cost among token kinds
# and to estimate sessions that reported no cost.
WEIGHTS = {"input": 1.0, "write_5m": 1.25, "write_1h": 2.0, "read": 0.05, "output": 5.0}
KINDS = ["read", "write", "output", "input"]


def parse_args():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--since", help="only sessions started on or after this date (YYYY-MM-DD)")
    p.add_argument("--project", help="only this project")
    p.add_argument("--root", default=os.path.expanduser("~/.factory"))
    return p.parse_args()


def read_events(path):
    with open(path) as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    yield json.loads(line)
                except json.JSONDecodeError:
                    pass


def session_of(path):
    name = os.path.basename(path)
    # `<stamp>-<phase>.jsonl`, or `<stamp>-<phase>-<n>.jsonl` for a later session
    # started in the same second.
    m = re.match(r"(\d{8}T\d{6}Z)-([a-z]+)(?:-\d+)?\.jsonl$", name)
    if not m:
        return None
    started = datetime.strptime(m.group(1), "%Y%m%dT%H%M%SZ").replace(tzinfo=timezone.utc)
    s = {
        "log": name, "started": started, "phase": m.group(2), "cost": None,
        "turns": 0, "duration_s": None, "peak_ctx": 0, "models": set(), "compactions": 0,
        "tok": defaultdict(int), "model": None, "reported_model": None,
    }
    turns = {}  # message id -> usage; stream-json repeats a message once per content block
    result, seg_turns, seg_ms = None, 0, 0
    for e in read_events(path):
        t = e.get("type")
        if t == "factory_session":
            s["model"] = e.get("model")
        elif t == "assistant":
            m = e.get("message", {})
            if m.get("model"):
                s["models"].add(m["model"])
                s["reported_model"] = s["reported_model"] or m["model"]
            turns[m.get("id") or id(e)] = m.get("usage", {})
        elif t == "result":
            # A session that gets a new prompt after a result (a resume, a hook) reports
            # again: cost and usage are cumulative, turns and duration per segment.
            result = e
            seg_turns += e.get("num_turns") or 0
            seg_ms += e.get("duration_ms") or 0
        elif t == "system" and e.get("subtype") == "compact_boundary":
            s["compactions"] += 1
    for u in turns.values():
        ctx = u.get("input_tokens", 0) + u.get("cache_read_input_tokens", 0) + u.get("cache_creation_input_tokens", 0)
        s["peak_ctx"] = max(s["peak_ctx"], ctx)
    s["turns"] = len(turns)

    if result:
        s["cost"] = result.get("total_cost_usd")
        s["duration_s"] = seg_ms / 1000
        s["turns"] = seg_turns or s["turns"]
        for model, mu in (result.get("modelUsage") or {}).items():
            s["models"].add(model)
            s["tok"]["input"] += mu.get("inputTokens", 0)
            s["tok"]["read"] += mu.get("cacheReadInputTokens", 0)
            s["tok"]["write_5m"] += mu.get("cacheCreationEphemeral5mInputTokens", 0)
            s["tok"]["write_1h"] += mu.get("cacheCreationEphemeral1hInputTokens", 0)
            s["tok"]["output"] += mu.get("outputTokens", 0)
    else:
        for u in turns.values():
            cc = u.get("cache_creation") or {}
            s["tok"]["input"] += u.get("input_tokens", 0)
            s["tok"]["read"] += u.get("cache_read_input_tokens", 0)
            w1h = cc.get("ephemeral_1h_input_tokens", 0)
            s["tok"]["write_1h"] += w1h
            s["tok"]["write_5m"] += u.get("cache_creation_input_tokens", 0) - w1h
            s["tok"]["output"] += u.get("output_tokens", 0)
    return s


def model_of(s):
    """The model the factory recorded, else the one Claude Code reported, else unknown."""
    return s["model"] or s["reported_model"] or next(iter(sorted(s["models"])), None) or "unknown"


def model_shares(sessions, cost):
    """Each model with its share of `cost`, highest first: "sonnet 80% · opus 20%"."""
    by_model = defaultdict(float)
    for s in sessions:
        by_model[model_of(s)] += s["cost"]
    ranked = sorted(by_model.items(), key=lambda kv: (-kv[1], kv[0]))
    return " · ".join(f"{model} {pct(c, cost)}" for model, c in ranked)


def weighted(tok):
    return sum(WEIGHTS[k] * tok.get(k, 0) for k in WEIGHTS)


def kind_costs(s):
    """The session's cost split among read / write / output / input."""
    w = {
        "read": WEIGHTS["read"] * s["tok"]["read"],
        "write": WEIGHTS["write_5m"] * s["tok"]["write_5m"] + WEIGHTS["write_1h"] * s["tok"]["write_1h"],
        "output": WEIGHTS["output"] * s["tok"]["output"],
        "input": WEIGHTS["input"] * s["tok"]["input"],
    }
    total = sum(w.values()) or 1
    return {k: s["cost"] * v / total for k, v in w.items()}


def ended_reasons(task_dir):
    out = {}
    path = os.path.join(task_dir, "logs", "factory.jsonl")
    if os.path.exists(path):
        for e in read_events(path):
            if e.get("kind") == "session-ended" and e.get("log"):
                out[e["log"]] = e.get("ended", "")
    return out


def failed_gates(task_dir):
    n = defaultdict(int)
    path = os.path.join(task_dir, "logs", "factory.jsonl")
    if os.path.exists(path):
        for e in read_events(path):
            if e.get("kind") == "gate" and not e.get("passed"):
                n[e.get("phase")] += 1
    return n


def plan_size(repo, worktree, slug):
    """(tasks, chars) of the task's OpenSpec change, wherever it is now."""
    candidates = []
    for base in filter(None, [worktree, repo]):
        candidates.append(os.path.join(base, "openspec", "changes", slug))
    if repo:
        candidates += sorted(glob.glob(os.path.join(repo, "openspec", "changes", "archive", f"*-{slug}")))
    for d in candidates:
        tasks_md = os.path.join(d, "tasks.md")
        if os.path.exists(tasks_md):
            files = glob.glob(os.path.join(d, "*.md")) + glob.glob(os.path.join(d, "specs", "*", "*.md"))
            chars = sum(os.path.getsize(f) for f in files)
            with open(tasks_md) as f:
                tasks = sum(1 for line in f if re.match(r"\s*- \[[ xX]\]", line))
            return tasks, chars
    return None, None


def repo_of(project_dir):
    path = os.path.join(project_dir, "config.toml")
    if os.path.exists(path):
        with open(path) as f:
            m = re.search(r'^repository\s*=\s*"([^"]+)"', f.read(), re.M)
            if m:
                return m.group(1)
    return None


def money(x, est=False):
    return ("~" if est else "") + f"${x:,.2f}"


def ktok(n):
    return f"{n / 1e6:.1f}M" if n >= 1e6 else f"{n / 1e3:.0f}k"


def pct(x, total):
    return f"{100 * x / total:.0f}%" if total else "-"


def table(headers, rows, align=None):
    align = align or ["l"] + ["r"] * (len(headers) - 1)
    sep = ["---:" if a == "r" else "---" for a in align]
    lines = ["| " + " | ".join(headers) + " |", "| " + " | ".join(sep) + " |"]
    lines += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return "\n".join(lines)


def main():
    args = parse_args()
    since = datetime.strptime(args.since, "%Y-%m-%d").replace(tzinfo=timezone.utc) if args.since else None

    sessions, tasks = [], {}
    for project_dir in sorted(glob.glob(os.path.join(args.root, "*", "tasks"))):
        project_dir = os.path.dirname(project_dir)
        project = os.path.basename(project_dir)
        if args.project and project != args.project:
            continue
        repo = repo_of(project_dir)
        for task_dir in sorted(glob.glob(os.path.join(project_dir, "tasks", "*", ""))):
            task_dir = task_dir.rstrip("/")
            slug = os.path.basename(task_dir)
            reasons = ended_reasons(task_dir)
            task_sessions = []
            for log in sorted(glob.glob(os.path.join(task_dir, "logs", "agents", "*.jsonl"))):
                s = session_of(log)
                if not s or (since and s["started"] < since):
                    continue
                s.update(project=project, task=slug, ended=reasons.get(s["log"], "running or unknown"))
                task_sessions.append(s)
            if not task_sessions:
                continue
            sessions += task_sessions
            meta = {}
            try:
                with open(os.path.join(task_dir, "task.json")) as f:
                    meta = json.load(f)
            except (OSError, json.JSONDecodeError):
                pass
            n_tasks, plan_chars = plan_size(repo, meta.get("worktree_path"), slug)
            tasks[(project, slug)] = {
                "phase": meta.get("phase", "?"), "plan_tasks": n_tasks, "plan_chars": plan_chars,
                "failed_gates": failed_gates(task_dir),
            }

    if not sessions:
        print("No agent sessions found.")
        return

    # Price sessions that reported no cost at the rate of those that did, per model.
    rate = defaultdict(lambda: [0.0, 0.0])
    for s in sessions:
        if s["cost"] is not None and len(s["models"]) == 1:
            r = rate[next(iter(s["models"]))]
            r[0] += s["cost"]
            r[1] += weighted(s["tok"])
    all_cost = sum(r[0] for r in rate.values())
    all_w = sum(r[1] for r in rate.values()) or 1
    for s in sessions:
        s["estimated"] = s["cost"] is None
        if s["estimated"]:
            model = next(iter(s["models"]), None)
            c, w = rate.get(model, (all_cost, all_w))
            s["cost"] = weighted(s["tok"]) * (c / w if w else 0)

    total = sum(s["cost"] for s in sessions)
    first = min(s["started"] for s in sessions)
    last = max(s["started"] for s in sessions)
    phases = ["planning", "building", "verification", "publishing"]
    phases += sorted({s["phase"] for s in sessions} - set(phases))
    out = []

    out.append("# Factory agent cost report\n")
    out.append(
        f"{len(sessions)} sessions in {len(tasks)} tasks, {first:%Y-%m-%d %H:%M} to {last:%Y-%m-%d %H:%M} UTC. "
        f"**Total {money(total)}**. Costs marked `~` are estimated from token usage "
        "(the session reported none: killed, crashed or still running).\n"
    )

    # Per project
    by_project = defaultdict(list)
    for s in sessions:
        by_project[s["project"]].append(s)
    if len(by_project) > 1:
        out.append("## Per project\n")
        rows = [
            [p, len({x["task"] for x in ss}), len(ss), money(sum(x["cost"] for x in ss)), pct(sum(x["cost"] for x in ss), total)]
            for p, ss in sorted(by_project.items(), key=lambda kv: -sum(x["cost"] for x in kv[1]))
        ]
        out.append(table(["Project", "Tasks", "Sessions", "Cost", "Share"], rows) + "\n")

    # Per phase
    out.append("## Per phase\n")
    rows = []
    for ph in phases:
        ss = [s for s in sessions if s["phase"] == ph]
        if not ss:
            continue
        c = sum(s["cost"] for s in ss)
        n_tasks = len({(s["project"], s["task"]) for s in ss})
        kc = defaultdict(float)
        for s in ss:
            for k, v in kind_costs(s).items():
                kc[k] += v
        rows.append([
            ph, len(ss), n_tasks, money(c), pct(c, total), money(c / n_tasks), money(c / len(ss)),
            round(sum(s["turns"] for s in ss) / len(ss)), ktok(sum(s["peak_ctx"] for s in ss) / len(ss)),
            sum(s["compactions"] for s in ss),
            " / ".join(pct(kc[k], c) for k in KINDS),
            model_shares(ss, c),
        ])
    out.append(table(
        ["Phase", "Sessions", "Tasks", "Cost", "Share", "Per task", "Per session", "Avg turns",
         "Avg peak ctx", "Compactions", "Read / write / output / input", "Models"],
        rows, ["l"] + ["r"] * 10 + ["l"],
    ) + "\n")
    out.append(
        "*Read / write / output / input* splits the cost among cache reads (the context re-read on "
        "every turn), cache writes, output (thinking included) and uncached input, by relative price. "
        "*Models* gives each model's share of the phase's cost.\n"
    )

    # Where the money is lost: sessions that did not end normally
    out.append("## Sessions that did not end normally\n")
    bad = defaultdict(lambda: [0, 0.0])
    for s in sessions:
        if s["ended"] != "the agent ended":
            reason = re.sub(r", which resets at .*", "", s["ended"])
            bad[(s["phase"], reason)][0] += 1
            bad[(s["phase"], reason)][1] += s["cost"]
    if bad:
        rows = [[ph, r, n, money(c), pct(c, total)] for (ph, r), (n, c) in sorted(bad.items(), key=lambda kv: -kv[1][1])]
        out.append(table(["Phase", "How it ended", "Sessions", "Cost", "Share"], rows, ["l", "l", "r", "r", "r"]) + "\n")
    else:
        out.append("None.\n")
    reruns = defaultdict(lambda: [0, 0.0])
    for (project, slug), t in tasks.items():
        for ph in phases:
            ss = sorted((s for s in sessions if s["task"] == slug and s["project"] == project and s["phase"] == ph), key=lambda s: s["started"])
            if len(ss) > 1:
                reruns[ph][0] += len(ss) - 1
                reruns[ph][1] += sum(s["cost"] for s in ss[1:])
    if reruns:
        out.append("Phases run more than once for the same task (gate failures, plan gaps, findings, resumes, crashes):\n")
        rows = [[ph, n, money(c), pct(c, total)] for ph, (n, c) in sorted(reruns.items(), key=lambda kv: -kv[1][1])]
        out.append(table(["Phase", "Extra sessions", "Their cost", "Share"], rows) + "\n")

    # Per task
    out.append("## Per task\n")
    rows = []
    for (project, slug), t in sorted(tasks.items(), key=lambda kv: -sum(s["cost"] for s in sessions if s["task"] == kv[0][1] and s["project"] == kv[0][0])):
        ss = [s for s in sessions if s["task"] == slug and s["project"] == project]
        cells = []
        for ph in phases[:4]:
            p = [s for s in ss if s["phase"] == ph]
            if p:
                c = sum(s["cost"] for s in p)
                cells.append(money(c, any(s["estimated"] for s in p)) + (f" ×{len(p)}" if len(p) > 1 else ""))
            else:
                cells.append("")
        c = sum(s["cost"] for s in ss)
        name = slug if len(by_project) == 1 else f"{project}/{slug}"
        rows.append([
            name, t["phase"], *cells, money(c, any(s["estimated"] for s in ss)),
            t["plan_tasks"] if t["plan_tasks"] is not None else "",
            f"{t['plan_chars'] / 1000:.0f}k" if t["plan_chars"] else "",
            sum(t["failed_gates"].values()) or "",
        ])
    out.append(table(
        ["Task", "Now in", "Planning", "Building", "Verification", "Publishing", "Total", "Plan tasks", "Plan size", "Failed gates"],
        rows, ["l", "l"] + ["r"] * 8,
    ) + "\n")
    out.append("`×n`: the phase ran n sessions. Plan size: characters of the OpenSpec change's Markdown files.\n")

    # Most expensive sessions
    out.append("## Most expensive sessions\n")
    rows = [
        [s["task"], s["phase"], f"{s['started']:%m-%d %H:%M}", money(s["cost"], s["estimated"]), s["turns"],
         ktok(s["peak_ctx"]), ktok(s["tok"]["read"]), s["compactions"] or "",
         f"{s['duration_s'] / 60:.0f} min" if s["duration_s"] else "", s["ended"][:45]]
        for s in sorted(sessions, key=lambda s: -s["cost"])[:15]
    ]
    out.append(table(
        ["Task", "Phase", "Started (UTC)", "Cost", "Turns", "Peak ctx", "Cache reads", "Compactions", "Duration", "Ended"],
        rows, ["l", "l", "l", "r", "r", "r", "r", "r", "r", "l"],
    ) + "\n")

    sys.stdout.write("\n".join(out))


if __name__ == "__main__":
    main()

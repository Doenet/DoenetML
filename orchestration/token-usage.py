#!/usr/bin/env python3
"""Summarise what an agent session cost, from its own transcript files.

    python3 -I orchestration/token-usage.py [--since ISO] [--until ISO] [--read-price 0.05] [PATH ...]

PATH is a .jsonl transcript or a directory; the default is ~/.claude/projects.
Prints numbers only: no transcript text, commands, paths or session names.

Costs are in "units": one unit is the price of 1,000 uncached input tokens of
the model in use. The default weights are the published ratios for the current
model (output 5, five-minute cache write 1.25, one-hour cache write 2, cache
read 0.05). Units of different models can't be added; the per-model line says
whether there was more than one.

Exact: tokens of each kind, calls, context size, times. Estimated: a tool
output's tokens (characters / 3.5) and so the split of cache writes by kind.
"""
import argparse, collections, datetime, json, os, re, sys

ap = argparse.ArgumentParser()
ap.add_argument("paths", nargs="*", default=[os.path.expanduser("~/.claude/projects")])
ap.add_argument("--since", default="")
ap.add_argument("--until", default="")
ap.add_argument("--read-price", type=float, default=0.05)
A = ap.parse_args()
W_OUT, W_5M, W_1H, W_READ = 5.0, 1.25, 2.0, A.read_price


def ts(s):
    return datetime.datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp()


SINCE = ts(A.since) if A.since else 0
UNTIL = ts(A.until) if A.until else float("inf")

# Matched against the start of each part of a command line, so that a word in a
# search pattern or a here-document doesn't count. The first kind that any part
# matches wins, so a compound command counts as its costliest part.
KINDS = [
    ("cypress", r"(npx |npm run )?\S*cypress"),
    ("cargo test", r"cargo\s+(\S+\s+)*?(test|nextest)"),
    ("js test", r"(npx |npm exec )?vitest|npm (run |-w \S+ )*test"),
    ("clippy/fmt", r"cargo\s+(\S+\s+)*?(clippy|fmt|check)|(npx )?(prettier|tsc)\b|npm run \S*(lint|prettier|format)"),
    ("build", r"wasm-pack|(npx )?wireit|cargo\s+(build|run)|npm (run|ci|install|i)\b|\S*build\S*\.(sh|js|mjs|ts)"),
    ("git push/rebase", r"git\s+(\S+\s+)*?(push|rebase|fetch|pull)"),
    ("wait/poll", r"sleep\b|wait\b|tail -f|until\b|while\b"),
    ("git other", r"git\b"),
    ("github", r"gh\b"),
    ("script", r"python3?\b|node\b|npx\b|bash\b"),
    ("read/search", r"(cat|sed|grep|rg|head|tail|ls|find|awk|wc)\b"),
]
HEREDOC = re.compile(r"<<-?\s*(['\"]?)(\w+)\1(.*?)\n.*?\n\s*\2(?=\n|$)", re.S)
QUOTED = re.compile(r"'[^']*'|\"(?:\\.|[^\"\\])*\"", re.S)
PREFIX = re.compile(r"^(?:[\s({]|\w+=\S*\s|(?:time|nohup|env|then|do|else|if|!)\s|timeout\s+(?:-\S+\s+)*\S+\s)+")


def kind(name, inp):
    if name == "Bash":
        cmd = QUOTED.sub("Q", HEREDOC.sub(r"\3\n", str(inp.get("command", ""))))
        parts = [PREFIX.sub("", " " + x) for x in re.split(r"&&|\|\||[;|&\n]|\$\(", cmd)]
        for k, rx in KINDS:
            if any(re.match(rx, x) for x in parts):
                return "sh " + k
        return "sh other"
    if name.startswith("mcp__"):
        return "mcp " + name.split("__")[-1]
    return name


def size(content):
    if isinstance(content, str):
        return len(content)
    return sum(len(b.get("text", "")) for b in content or [] if isinstance(b, dict))


def files():
    for p in A.paths:
        if os.path.isfile(p):
            yield p
        for d, _, fs in os.walk(p):
            for f in sorted(fs):
                if f.endswith(".jsonl"):
                    yield os.path.join(d, f)


def k(n):
    return f"{n/1e6:.2f}M" if n >= 1e6 else f"{n/1e3:.0f}k"


def hm(s):
    return f"{int(s//3600)}h{int(s%3600//60):02d}"


def report(path):
    calls, order, uses, results, seen = {}, [], {}, {}, set()
    compactions, wakes = [], []
    with open(path, encoding="utf-8", errors="replace") as fh:
        for n, line in enumerate(fh):
            try:
                d = json.loads(line)
            except ValueError:
                continue
            # A resumed or forked session can repeat earlier lines.
            u = d.get("uuid")
            if u and u in seen:
                continue
            seen.add(u)
            if not d.get("timestamp"):
                continue
            t = ts(d["timestamp"])
            if not SINCE <= t <= UNTIL:
                continue
            if d.get("subtype") == "compact_boundary":
                compactions.append(t)
            m = d.get("message")
            if not isinstance(m, dict):
                continue
            if d["type"] == "assistant" and m.get("usage"):
                i = m.get("id") or d.get("requestId") or n
                if i not in calls:
                    calls[i] = dict(t=t, uses=[], fresh=[], model=m.get("model"))
                    order.append(i)
                c = calls[i]
                c["end"] = t
                # Later lines of one message can carry a fuller count.
                if m["usage"].get("output_tokens", 0) >= c.get("u", {}).get("output_tokens", 0):
                    c["u"] = m["usage"]
                c["effort"] = d.get("effort")
                for b in m.get("content") or []:
                    if b.get("type") == "tool_use" and b["id"] not in uses:
                        uses[b["id"]] = (kind(b["name"], b.get("input") or {}), t)
                        c["uses"].append(b["id"])
            elif d["type"] == "user":
                blocks = m.get("content")
                tool = False
                for b in blocks if isinstance(blocks, list) else []:
                    if isinstance(b, dict) and b.get("type") == "tool_result":
                        tool = True
                        results[b["tool_use_id"]] = (size(b.get("content")), t)
                if not tool and not d.get("isMeta") and not d.get("isCompactSummary"):
                    wakes.append(t)
    order = [i for i in order if (calls[i]["model"] or "") != "<synthetic>"]
    if not order:
        return None

    tot, hours = collections.Counter(), {}
    by = collections.defaultdict(collections.Counter)
    models, efforts = collections.Counter(), collections.Counter()
    prev, misses, idle, busy_wait = None, [], 0, 0
    ctxs, pending = [], []
    for i in order:
        c, u = calls[i], calls[i]["u"]
        cr, cw = u.get("cache_read_input_tokens") or 0, u.get("cache_creation_input_tokens") or 0
        five = (u.get("cache_creation") or {}).get("ephemeral_5m_input_tokens") or 0
        inp, out = u.get("input_tokens") or 0, u.get("output_tokens") or 0
        think = (u.get("output_tokens_details") or {}).get("thinking_tokens") or 0
        ctx = inp + cr + cw
        wprice = (five * W_5M + (cw - five) * W_1H) / cw if cw else W_1H
        cost = (inp + cr * W_READ + cw * wprice + out * W_OUT) / 1000
        row = dict(calls=1, inp=inp, cw=cw, cr=cr, out=out, think=think, cost=cost,
                   c_in=inp / 1000, c_cw=cw * wprice / 1000, c_cr=cr * W_READ / 1000,
                   c_out=out * W_OUT / 1000)
        tot.update(row)
        h = hours.setdefault(int(c["t"] // 3600), collections.Counter())
        h.update(row)
        h["max"] = max(h["max"], ctx)
        models[c["model"]] += 1
        efforts[str(c["effort"])] += 1
        for cap in (100, 150, 200, 300):
            tot[f"over{cap}"] += max(0, ctx - cap * 1000) * W_READ / 1000

        # Cache written again: tokens that the previous call already had cached.
        rewritten = 0
        if prev:
            compacted = any(prev["t"] <= x <= c["t"] for x in compactions) or ctx < prev["ctx"] * 0.7
            if not compacted and cr < prev["cached"] * 0.9:
                rewritten = min(cw, prev["cached"] - cr)
                misses.append((c["t"] - prev["end"], rewritten, rewritten * (wprice - W_READ) / 1000))
            if compacted:
                tot["afterCompact"] += cw * wprice / 1000
            gap_from = max([prev["end"]] + [results[x][1] for x in pending if x in results])
            if any(gap_from - 2 <= w <= c["end"] for w in wakes):
                idle += max(0, c["t"] - gap_from)
        # New cache writes go to the tool outputs that arrived before this call.
        new = (cw - rewritten) * wprice / 1000
        sizes = {x: results[x][0] / 3.5 for x in pending if x in results}
        est = sum(sizes.values())
        scale = min(1, (cw - rewritten) / est) if est and prev else 0
        for x, s in sizes.items():
            share = s * scale * wprice / 1000
            by[uses[x][0]]["cw"] += share
            new -= share
        by["(prompts, messages, own text)"]["cw"] += max(0, new)
        who = [uses[x][0] for x in c["uses"]] or ["(no tool: reply or end of turn)"]
        for w in who:
            by[w]["out"] += out * W_OUT / 1000 / len(who)
            by[w]["cr"] += cr * W_READ / 1000 / len(who)
        pending = c["uses"]
        ctxs.append(ctx)
        prev = dict(t=c["t"], end=c["end"], ctx=ctx, cached=cr + cw)
    big = []
    for x, (kd, t0) in uses.items():
        by[kd]["n"] += 1
        if x in results:
            s, t1 = results[x]
            by[kd]["chars"] += s
            by[kd]["sec"] += t1 - t0
            busy_wait += t1 - t0
            big.append((s, kd))
    C = tot["cost"]
    pc = lambda v: f"{100*v/C:.0f}%"
    span = calls[order[-1]]["end"] - calls[order[0]]["t"]
    out = []
    p = out.append
    p(f"cost {C:.0f} units | calls {tot['calls']} | turns started {len(wakes)} | span {hm(span)} | idle between turns {hm(idle)} | in tools {hm(busy_wait)}")
    p(f"tokens: input {k(tot['inp'])}, cache write {k(tot['cw'])}, cache read {k(tot['cr'])}, output {k(tot['out'])} (thinking {k(tot['think'])})")
    p(f"cost by kind: input {pc(tot['c_in'])}, cache write {pc(tot['c_cw'])}, cache read {pc(tot['c_cr'])}, output {pc(tot['c_out'])}")
    p(f"context: first {k(ctxs[0])}, median {k(sorted(ctxs)[len(ctxs)//2])}, max {k(max(ctxs))}, last {k(ctxs[-1])}; compactions {len(compactions)} (cache writes just after: {pc(tot['afterCompact'])})")
    p("cost of re-reading context above 100k/150k/200k/300k: " + "/".join(pc(tot[f"over{x}"]) for x in (100, 150, 200, 300)))
    late = [m for m in misses if m[0] > 3300]
    p(f"cache lost and written again: {len(misses)} times, {k(sum(m[1] for m in misses))} tokens, {pc(sum(m[2] for m in misses))}; after a pause over 55 min: {len(late)} times, {pc(sum(m[2] for m in late))}")
    p(f"models {dict(models)} effort {dict(efforts)}")
    p("hour(UTC) calls  cost  write   read    out  maxctx")
    for h in sorted(hours):
        r = hours[h]
        p(f"{datetime.datetime.fromtimestamp(h*3600, datetime.timezone.utc):%d %H}h {r['calls']:9d} {r['cost']:5.0f} {k(r['cw']):>6} {k(r['cr']):>6} {k(r['out']):>6} {k(r['max']):>7}")
    p("by kind: n | cost% = output + new cache writes + re-read | output chars | minutes")
    rows = sorted(by.items(), key=lambda e: -(e[1]["cw"] + e[1]["out"] + e[1]["cr"]))
    for name, r in rows[:16]:
        s = r["cw"] + r["out"] + r["cr"]
        p(f"  {name:32.32} {r['n']:4d} | {pc(s):>4} = {pc(r['out'])}+{pc(r['cw'])}+{pc(r['cr'])} | {k(r['chars'])} | {r['sec']/60:.0f}")
    big.sort(reverse=True)
    p("largest tool outputs (chars): " + ", ".join(f"{k(s)} {kd}" for s, kd in big[:8]))
    return C, "\n".join(out)


done = [r for r in (report(f) for f in files()) if r]
done.sort(key=lambda r: -r[0])
for n, (c, text) in enumerate(done[:3], 1):
    print(f"== transcript {n} of {len(done)}\n{text}")
if len(done) > 3:
    print(f"== {len(done)-3} more (subagents or older sessions): {sum(r[0] for r in done[3:]):.0f} units")
if not done:
    sys.exit("no assistant messages with usage found")

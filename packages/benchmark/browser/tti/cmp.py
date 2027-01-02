"""Medians of tti.mjs records side by side: FCP, math1, render, TTI and
first feedback (FB) per document x network x visit, for each file, and each
file's ΔTTI and ΔFCP against the first. TTI and FB as METHOD.md's TTI layer
defines them.

    python3 browser/tti/cmp.py base.jsonl other.jsonl [...]
"""
import json, sys, statistics as st, collections
def load(p):
    g = collections.defaultdict(list)
    for l in open(p):
        r = json.loads(l); g[(r["doc"], r["net"], r["kind"])].append(r)
    return g
def tti(r):
    m, t = r["marks"], r.get("tti")
    if not m.get("armedFrame"): return None
    if not t or t.get("timeout"): return m["armedFrame"]
    return m["armedFrame"] + (t["frame"] - t["key"])
def feedback(r):
    t, f = tti(r), r.get("feedback")
    return None if t is None or not f or f.get("timeout") else t + f["frame"] - f["key"]
def med(xs):
    xs = [x for x in xs if x is not None]; return st.median(xs) if xs else None
files = sys.argv[1:]
gs = [load(f) for f in files]
keys = sorted(gs[0].keys(), key=lambda k: (k[1], k[2], k[0]))
print("doc net visit | " + " | ".join(f"FCP,math1,render,TTI,FB [{i}]" for i in range(len(files))))
for k in keys:
    cells = []
    for g in gs:
        rs = g.get(k, [])
        f = lambda fn: med([fn(r) for r in rs])
        v = [f(lambda r: r["marks"].get("fcp")), f(lambda r: r.get("mjxFirst")), f(lambda r: r["marks"].get("flatDast")), f(tti), f(feedback)]
        cells.append(" ".join("   –" if x is None else f"{x/1000:5.2f}" for x in v))
    d = ""
    t0 = med([tti(r) for r in gs[0].get(k, [])]); f0 = med([r["marks"].get("fcp") for r in gs[0].get(k, [])])
    for g in gs[1:]:
        t1 = med([tti(r) for r in g.get(k, [])]); f1 = med([r["marks"].get("fcp") for r in g.get(k, [])])
        d += f"  ΔTTI {((t1-t0)/1000) if t0 and t1 else float('nan'):+.2f} ΔFCP {((f1-f0)/1000) if f0 and f1 else float('nan'):+.2f}"
    print(f"{k[0]:24s} {k[1]:6s} {k[2]:4s} | " + " | ".join(cells) + d)

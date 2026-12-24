#!/usr/bin/env python3
"""Summarize tti.mjs records (default .bench/tti/results.jsonl): medians per doc x net x visit; waterfalls."""
import json, os, sys, statistics as st, collections
path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "../../.bench/tti/results.jsonl")
rows = [json.loads(l) for l in open(path)]
DOCS = ["sample-headed-text", "sample-quadratic-inputs", "sample-triangle-medians", "lesson", "homework", "textbook"]
NETS = ["none", "fast4g", "slow4g"]

def tti(r):
    t = r.get("tti"); m = r["marks"]
    if not m.get("armedFrame"): return None
    if not t or t.get("timeout"): return m["armedFrame"]  # readable only
    # armed frame + the core's answer latency to one key (driver delay removed)
    return m["armedFrame"] + (t["frame"] - t["key"])

def wasm_end(r):
    for w in r.get("res") or []:
        if w["url"].endswith("cells_wasm_bg.wasm"): return w["end"]
def compile_end(r):
    c = [w for w in r["wasm"] if w["fn"] == "compileStreaming" and w.get("end")]
    return c[0]["end"] if c else None
def wire_bytes(r):
    return sum(w.get("transfer") or 0 for w in (r.get("res") or [])) + 0
def med(xs):
    xs = [x for x in xs if x is not None]
    return round(st.median(xs)) if xs else None

g = collections.defaultdict(list)
for r in rows: g[(r["doc"], r["net"], r["kind"])].append(r)
cols = ["entry", "wasmIn", "compiled", "render", "FCP", "math1", "TTI", "key→ans", "KB", "n"]
print("medians (ms from navigation); KB = transferred incl. CDN; render = first flat DAST in store")
print(f"{'doc':24s} {'net':7s} {'visit':5s} " + " ".join(f"{c:>8s}" for c in cols))
for d in DOCS:
    for n in NETS:
        for k in ["cold", "warm", "hot"]:
            rs = g.get((d, n, k))
            if not rs: continue
            vals = [
                med([r["marks"].get("entryEvaluated") for r in rs]),
                med([wasm_end(r) for r in rs]),
                med([compile_end(r) for r in rs]),
                med([r["marks"].get("flatDast") for r in rs]),
                med([r["marks"].get("fcp") for r in rs]),
                med([r.get("mjxFirst") for r in rs]),
                med([tti(r) for r in rs]),
                med([(r["tti"]["frame"] - r["tti"]["key"]) if r.get("tti") and not r["tti"].get("timeout") else None for r in rs]),
                med([wire_bytes(r) / 1000 for r in rs]),
                len(rs),
            ]
            print(f"{d:24s} {n:7s} {k:5s} " + " ".join(f"{'' if v is None else v:>8}" for v in vals))
    print()

if "--waterfall" in sys.argv:
    for d in DOCS:
        for n in [a.split("=", 1)[1] for a in sys.argv if a.startswith("--net=")] or ["slow4g"]:
            rs = g.get((d, n, "cold"))
            if not rs: continue
            r = rs[0]
            print(f"\n== waterfall {d} {n} cold (run {r['run']}); marks:", {k: round(v) for k, v in r["marks"].items()}, "mjx", r.get("mjxFirst") and round(r["mjxFirst"]))
            print("   compile/instantiate:", [(w["fn"], round(w["start"]), round(w.get("end") or -1)) for w in r["wasm"]])
            print("   loadTimings (worker):", r.get("loadTimings"))
            for w in sorted(r.get("res") or [], key=lambda w: w["start"]):
                print(f"   {w['start']:7.0f} {w['ttfb']:7.0f} {w['end']:7.0f} {w['transfer']:>9} {w['init']:8s} {w['url'][:95]}")

if "--table" in sys.argv:
    def s(x): return "–" if x is None else f"{x/1000:.2f}"
    print("\n| document | visit | net | FCP | first math | TTI |")
    print("|---|---|---|---|---|---|")
    for d in DOCS:
        for k in ["cold", "warm"]:
            for n in NETS:
                rs = g.get((d, n, k))
                if not rs: continue
                print(f"| {d} | {k} | {n} | {s(med([r['marks'].get('fcp') for r in rs]))} | {s(med([r.get('mjxFirst') for r in rs]))} | {s(med([tti(r) for r in rs]))} |")

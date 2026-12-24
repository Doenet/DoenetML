// JS coverage of the prototype standalone embed's eager chunk: unused
// bytes per source module (via its sourcemap), union over documents and a
// keystroke each.  env: DOCS=a,b CHUNK=index-CF6hfHjJ.js
// Writes .bench/tti/coverage.txt. Needs the prototype's build:standalone.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { SourceMapConsumer } from "source-map-js";
import {
    BASE,
    DOCS as META,
    launch,
    newContext,
    outDir,
    repoRoot,
} from "./common.mjs";
const DOCS = (process.env.DOCS ?? Object.keys(META).join(",")).split(",");
const DIST = resolve(repoRoot, "packages/doenetml-prototype/dist-standalone");
// The entry's one static import is the eager chunk.
const CHUNK =
    process.env.CHUNK ??
    readFileSync(resolve(DIST, "doenet-standalone.js"), "utf8").match(
        /from\s*"\.\/(index-[^"]+\.js)"/,
    )[1];
const code = readFileSync(`${DIST}/${CHUNK}`, "utf8");
const used = new Uint8Array(code.length); // 1 = executed in some run

const browser = await launch();
for (const doc of DOCS) {
    const ctx = await newContext(browser);
    const page = await ctx.newPage();
    await page.coverage.startJSCoverage({ resetOnNavigation: false });
    await page.goto(`${BASE}/tti/embed.html?doc=${doc}`);
    await page.waitForFunction(() => window.__initialized, null, {
        timeout: 120000,
    });
    await page.waitForTimeout(1500);
    const arm = META[doc].arm;
    if (arm && META[doc].interact?.type === "key") {
        const id = arm.match(/id="([^"]+)"/)[1];
        const ok = await page.evaluate((id) => {
            const f = document.getElementById(id);
            if (!f) return false;
            f.focus();
            return true;
        }, id);
        if (ok) {
            await page.keyboard.press("2");
            await page.keyboard.press("Enter");
            await page.waitForTimeout(1000);
        }
        console.log(doc, "typed:", ok);
    }
    const cov = await page.coverage.stopJSCoverage();
    const e = cov.find((c) => c.url.endsWith("/" + CHUNK));
    if (!e) {
        console.log(doc, "chunk not in coverage");
        continue;
    }
    // Per run: byte executed iff the innermost range covering it has count > 0.
    const run = new Uint8Array(code.length);
    const ranges = e.functions
        .flatMap((f) => f.ranges)
        .sort(
            (a, b) =>
                a.startOffset - b.startOffset || b.endOffset - a.endOffset,
        );
    for (const r of ranges)
        run.fill(r.count > 0 ? 1 : 0, r.startOffset, r.endOffset);
    for (let i = 0; i < code.length; i++) used[i] |= run[i];
    console.log(
        doc,
        "executed bytes this run:",
        run.reduce((a, b) => a + b, 0),
    );
    await ctx.close();
}
await browser.close();

// Attribute by source
const smc = new SourceMapConsumer(
    JSON.parse(readFileSync(`${DIST}/${CHUNK}.map`, "utf8")),
);
const lineStart = [0];
for (let i = 0; i < code.length; i++)
    if (code.charCodeAt(i) === 10) lineStart.push(i + 1);
const segs = [];
smc.eachMapping((m) => segs.push(m), null, SourceMapConsumer.GENERATED_ORDER);
const owner = (src) => {
    if (!src) return "(unmapped)";
    src = src.replace(/^(\.\.\/)+/, "");
    const nm = src.match(/node_modules\/((?:@[^/]+\/)?[^/]+)/g);
    if (nm) return "npm:" + nm.at(-1).replace("node_modules/", "");
    const m = src.match(/packages\/(.+)$/);
    return m ? m[1] : src;
};
const tot = new Map();
for (let i = 0; i < segs.length; i++) {
    const s = segs[i],
        n = segs[i + 1];
    const a = lineStart[s.generatedLine - 1] + s.generatedColumn;
    const b = n
        ? lineStart[n.generatedLine - 1] + n.generatedColumn
        : code.length;
    const k = owner(s.source);
    const t = tot.get(k) ?? { bytes: 0, used: 0 };
    t.bytes += b - a;
    for (let j = a; j < b; j++) t.used += used[j];
    tot.set(k, t);
}
// Roll up to package level too
const pkg = new Map();
for (const [k, t] of tot) {
    const p = k.startsWith("npm:")
        ? k
        : k
              .split("/")
              .slice(0, k.includes("/src/") ? 3 : 2)
              .join("/");
    const q = pkg.get(p) ?? { bytes: 0, used: 0 };
    q.bytes += t.bytes;
    q.used += t.used;
    pkg.set(p, q);
}
const fmt = (m, n) =>
    [...m]
        .sort((a, b) => b[1].bytes - b[1].used - (a[1].bytes - a[1].used))
        .slice(0, n)
        .map(
            ([k, t]) =>
                `${String(t.bytes - t.used).padStart(10)} unused of ${String(t.bytes).padStart(10)} (${(100 * (1 - t.used / t.bytes)).toFixed(0).padStart(3)}%)  ${k}`,
        )
        .join("\n");
const allUsed = used.reduce((a, b) => a + b, 0);
const out = `chunk ${CHUNK}: ${code.length} bytes, executed ${allUsed} (${((100 * allUsed) / code.length).toFixed(1)}%), docs ${DOCS.join(",")}\n\nby package:\n${fmt(pkg, 40)}\n\nby module:\n${fmt(tot, 60)}\n`;
mkdirSync(outDir, { recursive: true });
writeFileSync(resolve(outDir, "coverage.txt"), out);
console.log(out);

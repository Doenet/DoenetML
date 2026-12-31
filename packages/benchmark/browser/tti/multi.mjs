// n viewers of one document in iframes on one page (browser/tti/multi.html):
// when all have rendered, and which requests repeat. Cold cache.
// env: DOC=homework
import { BASE, NETWORKS as NET, launch, newContext } from "./common.mjs";
const DOC = process.env.DOC ?? "homework";
const browser = await launch();
for (const net of ["none", "fast4g"])
    for (const n of [1, 3])
        for (let run = 0; run < 2; run++) {
            const ctx = await newContext(browser);
            const page = await ctx.newPage();
            const cdp = await ctx.newCDPSession(page);
            await cdp.send("Network.enable");
            if (NET[net])
                await cdp.send("Network.emulateNetworkConditions", {
                    offline: false,
                    ...NET[net],
                });
            const reqs = [];
            page.on("requestfinished", async (r) => {
                const s = await r.sizes().catch(() => null);
                reqs.push([
                    r.url().replace(BASE, "").replace(/\?.*/, ""),
                    s?.responseBodySize ?? 0,
                ]);
            });
            await page.goto(`${BASE}/tti/multi.html?n=${n}&doc=${DOC}`);
            await page.waitForFunction(() => window.__allAt, null, {
                timeout: 180000,
                polling: 50,
            });
            const all = await page.evaluate(() => window.__allAt);
            await page.waitForTimeout(500);
            const by = {};
            for (const [u, b] of reqs) {
                by[u] ??= [0, 0];
                by[u][0]++;
                by[u][1] += b;
            }
            const rep = Object.entries(by)
                .filter(([, v]) => v[0] > 1)
                .map(([u, v]) => `${u.split("/").pop()}×${v[0]}`);
            const kb = Math.round(reqs.reduce((a, r) => a + r[1], 0) / 1000);
            console.log(
                `${net} n=${n} r${run}: all rendered ${Math.round(all)} ms, ${reqs.length} requests, ${kb} KB body; repeated: ${rep.join(", ")}`,
            );
            await ctx.close();
        }
await browser.close();

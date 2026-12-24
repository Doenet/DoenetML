/**
 * Aggregates the per-document comparisons into a ranked report:
 * `report.md` (for people) and `report.json` (for scripts and the CI check).
 *
 * A private document (from `--dir`) is counted like any other, but its
 * origin, text and markup never appear in an example, so a report can be
 * shared without its content.
 */
import fs from "node:fs";
import path from "node:path";
import { PIXEL_TOLERANCE } from "./compare.mjs";
import { ownerOf } from "./owners.mjs";

/** Components whose differences are page-level: the document frame and
 * chrome outside any component. */
const PAGE_COMPS = new Set(["(page)", "document"]);
/** A component counts as differing in pixels when it holds at least this
 * share of a document's differing pixels. */
const PIXEL_SHARE = 0.1;

/** Components that only hold a refusal's error box: the box the
 * prototype draws where the cells core refuses an attribute or a reference,
 * and the banner above the document. */
const MASK_COMPS = new Set(["(page)", "document", "_error"]);
/** A line of an error box the prototype draws inside a renderer: the
 * message, its bold "Error", its line break, its "Found on line" note and
 * its bare box. */
export function isErrorBoxLine(d) {
    return (
        d.side === "new" &&
        (/^div ": /.test(d.line) ||
            d.line === 'b "Error"' ||
            d.line === "br" ||
            /^em "Found on line/.test(d.line) ||
            d.line === "div")
    );
}
/** A bare `span` the prototype adds only to hold an error box: a
 * sideBySide or stack draws each child in a span of its own, error boxes
 * included, and DoenetViewer, which has no box there, has no span either. */
function isBoxWrapper(dom, i) {
    const d = dom[i];
    return (
        d.side === "new" &&
        d.line === "span" &&
        dom[i + 1]?.side === "new" &&
        dom[i + 1].line === "div" &&
        dom[i + 2]?.side === "new" &&
        /^div ": /.test(dom[i + 2].line)
    );
}
/** The differences left once every attribute and reference is supported:
 * the DOM lines and styles outside error boxes, the banner and the frame. */
/**
 * The cells core's crash in a viewer's console errors, as one line: a Rust
 * panic's location and message ("panicked at crates/…/define.rs:114:27:
 * internal error: entered unreachable code"), or the worker's "the cells core
 * trapped" when no panic text came with it; null when the core didn't crash.
 * A crash leaves the page undrawn, so without this a run reports only the
 * wait for the document that timed out.
 */
export function coreCrash(errors = []) {
    for (const e of errors) {
        const m = /panicked at ([^\s]+?):?\s+([^|\n]*?)(?:\s*\||\n|$)/.exec(e);
        if (m)
            return `the cells core crashed: panicked at ${m[1]}: ${m[2].trim()}`.slice(
                0,
                300,
            );
    }
    const t = errors.find((e) => /cells core (trapped|stopped)/.test(e));
    return t ? `the cells core crashed: ${t.slice(0, 200)}` : null;
}

export function maskedDiffs(r) {
    const dom = r.dom.filter(
        (d, i) =>
            !MASK_COMPS.has(d.comp) &&
            !isErrorBoxLine(d) &&
            !isBoxWrapper(r.dom, i),
    );
    const styles = r.styles.filter((s) => !MASK_COMPS.has(s.comp));
    return { dom, styles, boxes: r.dom.length - dom.length };
}
/** Same with errors masked: no visible difference, or no markup or style
 * difference left outside the error boxes (pixels then aside, since an
 * error box moves every pixel after it). */
export function maskedSame(r) {
    if (!r.visible) return true;
    const m = maskedDiffs(r);
    return !m.dom.length && !m.styles.length;
}

/** Accepted: random draw. A document with random content (`random`) whose
 * only difference, with errors masked, is the value drawn: every differing
 * element has a counterpart of the same tag and attributes on the other
 * side, with text on both, and no style differs; or the order drawn:
 * every differing line, attributes and text, is on the other side too. The spec requires the same
 * draw within a variant and through a reload (CHOICES-1.6), not the JS
 * core's values, so such a document isn't a failure; it is counted apart
 * and listed. What it can't check: that the draw is from its set, and that
 * it holds through a reload (the round trip checks that). */
/** The renderer a drawn line counts for. A lorem's paragraph is a `<p>` in
 * DoenetViewer and a text in the cells view, drawn with the same markup. */
function drawComp(d) {
    return d.comp === "text" && /^div\.para\b/.test(d.line) ? "p" : d.comp;
}

export function randomDrawOnly(r) {
    if (r.failed || !r.random || maskedSame(r)) return false;
    const m = maskedDiffs(r);
    if (m.styles.length || !m.dom.length) return false;
    // a shuffle: every differing line is on the other side too, in another
    // place (a card sort's cards, with the names made from them)
    const moved = new Map();
    for (const d of m.dom) {
        const k = drawComp(d) + "\0" + d.line;
        moved.set(k, (moved.get(k) ?? 0) + (d.side === "new" ? 1 : -1));
    }
    if ([...moved.values()].every((v) => v === 0)) return true;
    const count = new Map();
    for (const d of m.dom) {
        if (!/ ".*"$/.test(d.line)) return false;
        const k = drawComp(d) + "\0" + stripText(d.line);
        count.set(k, (count.get(k) ?? 0) + (d.side === "new" ? 1 : -1));
    }
    return [...count.values()].every((v) => v === 0);
}

/** Accepted: anonymous wrapper. A document whose only difference, with
 * errors masked, is spans the JavaScript viewer draws around unnamed
 * copies and repeats: every differing line is a JS-only bare `span` (its
 * sole attribute an auto id, which lines leave out), no style differs, and
 * the page's text is the same. The user decided that only an author-named
 * list or composite gets a wrapper span with its own id, so these are
 * counted apart and listed, not failed. */
export function anonWrapperOnly(r) {
    if (r.failed || maskedSame(r) || randomDrawOnly(r) || !r.textSame)
        return false;
    const m = maskedDiffs(r);
    return (
        !m.styles.length &&
        m.dom.length > 0 &&
        m.dom.every((d) => d.side === "old" && /^span( ".*")?$/s.test(d.line))
    );
}

/** Accepted: a footnote's `aria-expanded`. A document whose only difference,
 * with errors masked, is that the prototype's footnote disclosure button
 * carries `aria-expanded` (correct ARIA for a show/hide button, and
 * invisible) where DoenetViewer's doesn't: each such line, with that
 * attribute set aside, matches a JS line. Only this attribute on a
 * footnote's button qualifies (the orchestrator, for the user's rule). */
export function footnoteAriaOnly(r) {
    if (r.failed || maskedSame(r) || randomDrawOnly(r) || anonWrapperOnly(r))
        return false;
    const m = maskedDiffs(r);
    if (m.styles.length || !m.dom.length) return false;
    const count = new Map();
    for (const d of m.dom) {
        if (d.comp !== "footnote" || !/^button\[/.test(d.line)) return false;
        const k = d.line
            .replace(/aria-expanded=(true|false) ?/, "")
            .replace(/\[\s*\]/, "");
        count.set(k, (count.get(k) ?? 0) + (d.side === "new" ? 1 : -1));
    }
    return [...count.values()].every((v) => v === 0);
}

/** Accepted: an aside's heading level follows its depth. The prototype
 * gives an aside's heading the level of where it sits (an `<h2>` or `<h3>`
 * under a section), where DoenetViewer always draws an `<h4>`; its font
 * size follows the level. The orchestrator, for the user's rule, accepts
 * this kind. A document is accepted when its aside headings, their level
 * set aside, are the same on both sides and, with them and the headings'
 * font size taken out, what's left is the same or another accepted kind. */
const ASIDE_HEADING = /^h[1-6]( ".*")?$/s;
function isAsideHeading(d) {
    return d.comp === "aside" && ASIDE_HEADING.test(d.line);
}
/** The heading's font size, and its disclosure caret's offset, which
 * follows the font size (Font Awesome's icon sits in ems). */
function isAsideFontSize(s) {
    return (
        s.comp === "aside" &&
        (s.prop === "font-size" ||
            (s.prop === "vertical-align" &&
                /^svg\.fa-caret-/.test(s.sig ?? "")))
    );
}
/** The document with its aside heading levels set aside, or null when it
 * has none, or when the headings differ in more than their level. */
export function withoutAsideDepth(r) {
    const m = maskedDiffs(r);
    const heads = m.dom.filter(isAsideHeading);
    if (!heads.length) return null;
    const count = new Map();
    for (const d of heads) {
        const k = d.line.replace(/^h[1-6]/, "h");
        count.set(k, (count.get(k) ?? 0) + (d.side === "new" ? 1 : -1));
    }
    if (![...count.values()].every((v) => v === 0)) return null;
    return {
        ...r,
        dom: r.dom.filter((d) => !isAsideHeading(d)),
        styles: r.styles.filter((s) => !isAsideFontSize(s)),
    };
}
export function asideDepthOnly(r) {
    if (
        r.failed ||
        maskedSame(r) ||
        randomDrawOnly(r) ||
        anonWrapperOnly(r) ||
        footnoteAriaOnly(r)
    )
        return false;
    const w = withoutAsideDepth(r);
    if (!w) return false;
    const m = maskedDiffs(w);
    if (!m.dom.length && !m.styles.length) return true;
    return randomDrawOnly(w) || anonWrapperOnly(w) || footnoteAriaOnly(w);
}

function stripText(line) {
    return line.replace(/ ".*"$/, "");
}
function top(counter, n = 1) {
    return [...counter.entries()].sort((a, b) => b[1] - a[1]).slice(0, n);
}
function inc(map, key, by = 1) {
    map.set(key, (map.get(key) ?? 0) + by);
}

export function aggregate(results) {
    const ok = results.filter((r) => !r.failed);
    const comps = new Map();
    function comp(name) {
        if (!comps.has(name)) {
            comps.set(name, {
                name,
                docs: new Set(),
                dom: new Set(),
                style: new Set(),
                pixel: new Set(),
                domPatterns: new Map(),
                stylePatterns: new Map(),
                example: null,
            });
        }
        return comps.get(name);
    }
    for (const r of ok) {
        // a document the same with errors masked (no visible difference, or
        // none left once errors are masked) isn't ranked: a hidden element
        // in only one side's DOM would otherwise rank a component for a
        // document the headline counts as the same; an accepted random draw
        // or anonymous wrapper is counted apart, not ranked
        if (
            maskedSame(r) ||
            randomDrawOnly(r) ||
            anonWrapperOnly(r) ||
            footnoteAriaOnly(r) ||
            asideDepthOnly(r)
        )
            continue;
        // ranked on what's left with error boxes masked; a document's
        // pixels count only when it holds no error box, since a box moves
        // every pixel after it
        const m = maskedDiffs(r);
        const byComp = new Map();
        for (const d of m.dom) {
            if (!byComp.has(d.comp)) byComp.set(d.comp, { old: [], new: [] });
            byComp.get(d.comp)[d.side].push(stripText(d.line));
        }
        for (const [name, sides] of byComp) {
            const c = comp(name);
            c.dom.add(r.key);
            c.docs.add(r.key);
            const pat = `old: ${[...new Set(sides.old)].slice(0, 3).join(" ; ") || "∅"}\n      new: ${[...new Set(sides.new)].slice(0, 3).join(" ; ") || "∅"}`;
            inc(c.domPatterns, pat);
            if (!c.example && !r.private) c.example = r.origin;
        }
        const seenStyle = new Set();
        for (const s of m.styles) {
            const c = comp(s.comp);
            c.style.add(r.key);
            c.docs.add(r.key);
            const pat = `${s.sig.split("[")[0]} ${s.prop}: ${s.old} → ${s.new}`;
            const k = s.comp + "\0" + pat;
            if (!seenStyle.has(k)) {
                seenStyle.add(k);
                inc(c.stylePatterns, pat);
            }
            if (!c.example && !r.private) c.example = r.origin;
        }
        for (const [name, share] of Object.entries(r.pixel.comps)) {
            if (share < PIXEL_SHARE || m.boxes || name === "_error") continue;
            const c = comp(name);
            c.pixel.add(r.key);
            c.docs.add(r.key);
            if (!c.example && !r.private) c.example = r.origin;
        }
    }
    const ranked = [...comps.values()]
        .map((c) => ({
            name: c.name,
            page: PAGE_COMPS.has(c.name),
            docs: c.docs.size,
            dom: c.dom.size,
            style: c.style.size,
            pixel: c.pixel.size,
            owner: ownerOf(c.name),
            domPattern: top(c.domPatterns)[0] ?? null,
            stylePatterns: top(c.stylePatterns, 3),
            example: c.example,
        }))
        .sort((a, b) => b.docs - a.docs || (a.name < b.name ? -1 : 1));

    // page-level metrics
    const page = {
        bodyFont: new Map(),
        mathCountDiffers: 0,
        unrenderedMath: { js: 0, prototype: 0 },
        heightRatio: [],
        textDiffers: 0,
        protoErrors: 0,
        jsErrors: 0,
    };
    for (const r of ok) {
        const { js, prototype } = r.page;
        if (js.bodyFont !== prototype.bodyFont) {
            inc(page.bodyFont, `${js.bodyFont} → ${prototype.bodyFont}`);
        }
        if (js.mathCount !== prototype.mathCount) page.mathCountDiffers++;
        if (js.unrenderedMath) page.unrenderedMath.js++;
        if (prototype.unrenderedMath) page.unrenderedMath.prototype++;
        if (js.height > 0) page.heightRatio.push(prototype.height / js.height);
        if (!r.textSame) page.textDiffers++;
        if (r.errors.prototype.length) page.protoErrors++;
        if (r.errors.js.length) page.jsErrors++;
    }
    page.heightRatio.sort((a, b) => a - b);
    const median = page.heightRatio.length
        ? page.heightRatio[Math.floor(page.heightRatio.length / 2)]
        : null;

    const same = ok.filter((r) => !r.visible).length;
    const masked = ok.filter(maskedSame).length;
    const maskedFixed = ok.filter((r) => !r.random && maskedSame(r)).length;
    const randomDraws = ok.filter(randomDrawOnly);
    const anonWrappers = ok.filter(anonWrapperOnly);
    const footnoteAria = ok.filter(footnoteAriaOnly);
    const asideDepth = ok.filter(asideDepthOnly);
    const sameAligned = ok.filter((r) => !r.visibleAligned).length;
    const fixed = ok.filter((r) => !r.random);
    const sameFixed = fixed.filter((r) => !r.visible).length;
    const sameFixedAligned = fixed.filter((r) => !r.visibleAligned).length;
    const bySource = {};
    for (const r of ok) {
        const s = (bySource[r.source] ??= { docs: 0, same: 0, masked: 0 });
        s.docs++;
        if (!r.visible) s.same++;
        if (maskedSame(r)) s.masked++;
    }
    return {
        total: results.length,
        compared: ok.length,
        failed: results
            .filter((r) => r.failed)
            .map((r) => ({
                key: r.key,
                origin: r.private ? "(private)" : r.origin,
                failed: r.failed,
            })),
        masked,
        maskedShare: ok.length ? masked / ok.length : 0,
        maskedFixed,
        randomDraws: randomDraws.map((r) =>
            r.private ? "(private)" : r.origin,
        ),
        maskedWithDraws: masked + randomDraws.length,
        anonWrappers: anonWrappers.map((r) =>
            r.private ? "(private)" : r.origin,
        ),
        footnoteAria: footnoteAria.map((r) =>
            r.private ? "(private)" : r.origin,
        ),
        asideDepth: asideDepth.map((r) => (r.private ? "(private)" : r.origin)),
        maskedWithAccepted:
            masked +
            randomDraws.length +
            anonWrappers.length +
            footnoteAria.length +
            asideDepth.length,
        same,
        share: ok.length ? same / ok.length : 0,
        sameAligned,
        notRandom: fixed.length,
        sameFixed,
        sameFixedAligned,
        shareAligned: ok.length ? sameAligned / ok.length : 0,
        bySource,
        ranked,
        page: {
            bodyFont: top(page.bodyFont, 3),
            mathCountDiffers: page.mathCountDiffers,
            unrenderedMath: page.unrenderedMath,
            medianHeightRatio: median,
            textDiffers: page.textDiffers,
            protoErrors: page.protoErrors,
            jsErrors: page.jsErrors,
        },
    };
}

function pct(x) {
    return `${(100 * x).toFixed(1)}%`;
}

export function writeReport(results, outDir, meta = {}) {
    const a = aggregate(results);
    fs.writeFileSync(
        path.join(outDir, "report.json"),
        JSON.stringify({ meta, ...a }, null, 1),
    );
    const L = [];
    L.push("# Viewer parity report: JavaScript viewer vs prototype (cells)");
    L.push("");
    L.push(
        `**Headline (errors masked):** ${a.masked} of ${a.compared} documents (${pct(a.maskedShare)}) show no visible difference, or differ only where ` +
            `the cells core refuses an attribute or reference: no markup or style difference is left once its error boxes ` +
            `and banner are set aside. Every attribute is to be supported before students see the viewer, so this is the ` +
            `number that tracks the renderers. Leaving out random content: ${a.maskedFixed} of ${a.notRandom}.`,
    );
    L.push("");
    L.push(
        `**Accepted: random draw.** ${a.randomDraws.length} more documents differ only in a value drawn at random (the same element, ` +
            `another value): the spec asks for the same draw within a variant and through a reload, not the JavaScript core's (CHOICES-1.6). ` +
            `With them, ${a.maskedWithDraws} of ${a.compared} (${pct(a.compared ? a.maskedWithDraws / a.compared : 0)}).` +
            (a.randomDraws.length
                ? ` They are: ${a.randomDraws.join(", ")}.`
                : ""),
    );
    L.push("");
    L.push(
        `**Accepted: anonymous wrapper.** ${a.anonWrappers.length} more documents differ only in spans the JavaScript viewer draws ` +
            `around an unnamed copy or repeat (only an author-named list or composite gets a wrapper with its id). ` +
            (a.anonWrappers.length
                ? ` They are: ${a.anonWrappers.join(", ")}.`
                : ""),
    );
    L.push("");
    L.push(
        `**Accepted: a footnote's aria-expanded.** ${a.footnoteAria.length} more documents differ only in the prototype's footnote ` +
            `button carrying aria-expanded (correct for a show/hide button, and invisible). ` +
            `With every accepted kind, ${a.maskedWithAccepted} of ${a.compared} (${pct(a.compared ? a.maskedWithAccepted / a.compared : 0)}).` +
            (a.footnoteAria.length
                ? ` They are: ${a.footnoteAria.join(", ")}.`
                : ""),
    );
    L.push("");
    L.push(
        `**Accepted: an aside's heading level follows its depth.** ${a.asideDepth.length} more documents differ only in an aside's ` +
            `heading level (and its font size), alone or with another accepted kind; counted in every accepted kind above.` +
            (a.asideDepth.length
                ? ` They are: ${a.asideDepth.join(", ")}.`
                : ""),
    );
    L.push("");
    L.push(
        `Unmasked: ${a.same} of ${a.compared} documents (${pct(a.share)}) show no visible difference ` +
            `(at most ${pct(PIXEL_TOLERANCE)} of pixels differ, 1000px viewport, deviceScaleFactor 1).`,
    );
    L.push("");
    L.push(
        `With the page frame set aside (the prototype's document root moved onto the JS viewer's, so the viewer's padding and margins don't shift everything): ` +
            `${a.sameAligned} of ${a.compared} (${pct(a.shareAligned)}). Pixel counts below are of this aligned comparison.`,
    );
    L.push("");
    L.push(
        `Leaving out the ${a.compared - a.notRandom} documents with random content (the two cores draw different numbers): ` +
            `${a.sameFixed} of ${a.notRandom} same, ${a.sameFixedAligned} with the frame aligned.`,
    );
    L.push("");
    L.push(
        `Corpus: ${Object.entries(a.bySource)
            .map(
                ([s, v]) =>
                    `${s} ${v.masked}/${v.docs} masked, ${v.same} unmasked`,
            )
            .join(
                ", ",
            )}; ${a.failed.length} documents failed to render in a viewer. ` +
            `Sample ${meta.sample || "all"} per source; ${meta.seconds ?? "?"}s.`,
    );
    L.push("");
    L.push("## Page-level differences");
    L.push("");
    const p = a.page;
    L.push(
        `- Body font: ${p.bodyFont.length ? p.bodyFont.map(([k, n]) => `${k} (${n} docs)`).join("; ") : "same"}`,
    );
    L.push(
        `- Visible text differs in ${p.textDiffers} documents; MathJax element count differs in ${p.mathCountDiffers}; ` +
            `unrendered TeX left in js ${p.unrenderedMath.js}, prototype ${p.unrenderedMath.prototype}.`,
    );
    L.push(
        `- Median page height, prototype/js: ${p.medianHeightRatio?.toFixed(2) ?? "?"}.`,
    );
    L.push(
        `- Console or page errors: js ${p.jsErrors} docs, prototype ${p.protoErrors} docs.`,
    );
    const pageRows = a.ranked.filter((r) => r.page);
    for (const r of pageRows) {
        L.push(
            `- \`${r.name}\`: ${r.docs} docs (DOM ${r.dom}, style ${r.style}, pixels ${r.pixel})` +
                (r.stylePatterns[0]
                    ? `; most common style: \`${r.stylePatterns[0][0]}\` (${r.stylePatterns[0][1]})`
                    : ""),
        );
        if (r.domPattern) {
            L.push("");
            L.push("  ```");
            L.push(`      ${r.domPattern[0]}   (${r.domPattern[1]} docs)`);
            L.push("  ```");
        }
    }
    L.push("");
    L.push("## By renderer (ranked by documents that differ, errors masked)");
    L.push("");
    L.push(
        "Rows count a document when the renderer differs outside the error boxes; pixels count only in documents with no error box.",
    );
    L.push("");
    L.push("| # | component | owner | docs | DOM | style | pixels | example |");
    L.push("|---|---|---|---|---|---|---|---|");
    const rows = a.ranked.filter((r) => !r.page);
    rows.forEach((r, i) => {
        L.push(
            `| ${i + 1} | \`${r.name}\` | ${r.owner.stream} #${r.owner.issue} | ${r.docs} | ${r.dom} | ${r.style} | ${r.pixel} | ${r.example ? `\`${r.example}\`` : "(private only)"} |`,
        );
    });
    L.push("");
    L.push("## Typical difference per renderer");
    L.push("");
    for (const r of rows) {
        L.push(`### \`${r.name}\` (${r.docs} docs)`);
        L.push("");
        if (r.domPattern) {
            L.push(
                "Most common markup difference (in " +
                    r.domPattern[1] +
                    " docs):",
            );
            L.push("");
            L.push("```");
            L.push(`      ${r.domPattern[0]}`);
            L.push("```");
        }
        if (r.stylePatterns.length) {
            L.push("Most common style differences:");
            L.push("");
            for (const [pat, n] of r.stylePatterns)
                L.push(`- \`${pat}\` (${n} docs)`);
        }
        L.push("");
    }
    if (a.failed.length) {
        L.push("## Failed renders");
        L.push("");
        for (const f of a.failed.slice(0, 30)) {
            L.push(
                `- \`${f.origin}\`: js ${f.failed.js ?? "ok"}; prototype ${f.failed.prototype ?? "ok"}`,
            );
        }
        L.push("");
    }
    if (meta.blocked?.length) {
        L.push(
            `Off-origin requests refused during the run: ${meta.blocked.slice(0, 10).join(", ")}`,
        );
    }
    fs.writeFileSync(path.join(outDir, "report.md"), L.join("\n") + "\n");

    // the console summary
    const S = [];
    S.push(
        `Parity: ${a.masked}/${a.compared} documents (${pct(a.maskedShare)}) the same with errors masked (${a.maskedWithDraws} with ${a.randomDraws.length} accepted random draws, ${a.maskedWithAccepted} with ${a.anonWrappers.length} anonymous wrappers, ${a.footnoteAria.length} footnote aria-expanded and ${a.asideDepth.length} aside heading levels too); ${a.same}/${a.compared} (${pct(a.share)}) with no visible difference (${a.sameAligned}, ${pct(a.shareAligned)}, with the page frame aligned); ${a.failed.length} failed.`,
    );
    for (const r of a.ranked.slice(0, 25)) {
        S.push(
            `  ${r.name.padEnd(22)} ${(r.owner.stream + " #" + r.owner.issue).padEnd(8)} ${String(r.docs).padStart(4)} docs  (DOM ${r.dom}, style ${r.style}, pixels ${r.pixel})`,
        );
    }
    S.push(`Report: ${path.join(outDir, "report.md")}`);
    return S.join("\n");
}

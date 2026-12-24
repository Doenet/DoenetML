/**
 * Compares one document's two renders: the normalized DOM (a sequence diff
 * of element signatures and text, depth ignored), the computed styles of the
 * elements the DOM diff matched, and the screenshots, pixel by pixel. Every
 * difference is attributed to a component type (`comp`), the renderer that
 * drew the element (`(page)` for chrome outside any component).
 */
import { PNG } from "pngjs";
import { diffArrays } from "diff";

/** A pixel differs when a channel differs by more than this (of 255). */
export const PIXEL_CHANNEL_THRESHOLD = 40;
/** A document shows no visible difference when at most this share of the
 * union of the two screenshots' areas differs. */
export const PIXEL_TOLERANCE = 0.001;

/** Properties a child inherits: a difference in one is reported on the
 * element it starts at, not again on each descendant. */
const INHERITED = new Set([
    "font-family",
    "font-size",
    "font-weight",
    "font-style",
    "line-height",
    "color",
    "text-align",
    "white-space",
    "list-style-type",
]);

const NUMERIC = /^-?\d+(\.\d+)?px$/;

function lineOf(n) {
    return n.text ? `${n.sig} "${n.text}"` : n.sig;
}

/** Styles that differ between two matched elements: `{prop: [old, new]}`. */
/** A border of width 0 draws nothing, whatever its style and color. */
function normalizeStyle(st) {
    if (st["border-top-width"] === "0px") {
        return { ...st, "border-top-style": "none", "border-top-color": "" };
    }
    return st;
}

export function styleDiff(a, b) {
    if (!a || !b) return null;
    a = normalizeStyle(a);
    b = normalizeStyle(b);
    const out = {};
    for (const p of Object.keys(a)) {
        const x = a[p];
        const y = b[p];
        if (x === y) continue;
        // a list style is inherited and shows only on a list item
        if (
            p.startsWith("list-style") &&
            a.display !== "list-item" &&
            b.display !== "list-item"
        )
            continue;
        if (NUMERIC.test(x) && NUMERIC.test(y)) {
            if (Math.abs(parseFloat(x) - parseFloat(y)) < 0.6) continue;
        }
        out[p] = [x, y];
    }
    return Object.keys(out).length ? out : null;
}

/**
 * The pixel diff of two PNG buffers: `{ ratio, diffPng, mask, width,
 * height }`, where `mask` marks differing pixels of the union canvas, in
 * A's coordinates. `ox`, `oy` shift B: A's pixel (x, y) is compared with
 * B's (x + ox, y + oy).
 */
export function pixelDiff(bufA, bufB, ox = 0, oy = 0) {
    const a = PNG.sync.read(bufA);
    const b = PNG.sync.read(bufB);
    const width = Math.max(a.width, b.width - ox);
    const height = Math.max(a.height, b.height - oy);
    const out = new PNG({ width, height });
    const mask = new Uint8Array(width * height);
    let count = 0;
    for (let y = 0; y < height; y++) {
        for (let x = 0; x < width; x++) {
            const i = (y * width + x) * 4;
            const bx = x + ox;
            const by = y + oy;
            const inA = x < a.width && y < a.height;
            const inB = bx >= 0 && by >= 0 && bx < b.width && by < b.height;
            const ia = (y * a.width + x) * 4;
            const ib = (by * b.width + bx) * 4;
            let differs;
            if (inA && inB) {
                differs =
                    Math.abs(a.data[ia] - b.data[ib]) >
                        PIXEL_CHANNEL_THRESHOLD ||
                    Math.abs(a.data[ia + 1] - b.data[ib + 1]) >
                        PIXEL_CHANNEL_THRESHOLD ||
                    Math.abs(a.data[ia + 2] - b.data[ib + 2]) >
                        PIXEL_CHANNEL_THRESHOLD;
            } else {
                // outside one image: differs unless the other is white there
                const d = inA ? a.data : b.data;
                const k = inA ? ia : ib;
                differs = d[k] < 245 || d[k + 1] < 245 || d[k + 2] < 245;
            }
            // the diff image: the old render faded, differing pixels red
            const base = inA ? a.data : inB ? b.data : null;
            const k = inA ? ia : ib;
            const g = base ? 255 - (255 - base[k]) * 0.25 : 255;
            if (differs) {
                mask[y * width + x] = 1;
                count++;
                out.data[i] = 230;
                out.data[i + 1] = 0;
                out.data[i + 2] = 0;
            } else {
                out.data[i] = out.data[i + 1] = out.data[i + 2] = g;
            }
            out.data[i + 3] = 255;
        }
    }
    return {
        ratio: count / (width * height),
        count,
        width,
        height,
        mask,
        diffPng: () => PNG.sync.write(out),
    };
}

/**
 * Attribute differing pixels to the smallest element box (of either render)
 * containing them, sampling every 3rd pixel. Returns `{comp: share}` of the
 * sampled differing pixels.
 */
function attributePixels(px, nodesA, nodesB, ox, oy) {
    const boxes = [];
    for (const [nodes, dx, dy] of [
        [nodesA, 0, 0],
        [nodesB, ox, oy],
    ]) {
        for (const n of nodes) {
            if (!n.rect || n.rect[2] <= 0 || n.rect[3] <= 0) continue;
            const r = [n.rect[0] - dx, n.rect[1] - dy, n.rect[2], n.rect[3]];
            boxes.push({ r, area: r[2] * r[3], comp: n.comp });
        }
    }
    boxes.sort((x, y) => x.area - y.area);
    const counts = {};
    let total = 0;
    for (let y = 0; y < px.height; y += 3) {
        for (let x = 0; x < px.width; x += 3) {
            if (!px.mask[y * px.width + x]) continue;
            total++;
            const box = boxes.find(
                (b) =>
                    x >= b.r[0] &&
                    x < b.r[0] + b.r[2] &&
                    y >= b.r[1] &&
                    y < b.r[1] + b.r[3],
            );
            const comp = box ? box.comp : "(page)";
            counts[comp] = (counts[comp] ?? 0) + 1;
        }
    }
    for (const k of Object.keys(counts)) counts[k] /= total || 1;
    return counts;
}

/** The document's root: `.doenet-document` where the viewer has one (the
 * prototype's `document` renderer also draws the `div.doenet-viewer` frame
 * around it), else the first element the `document` renderer drew. */
function rootOf(nodes) {
    return (
        nodes.find(
            (n) => n.comp === "document" && /\.doenet-document\b/.test(n.sig),
        ) ?? nodes.find((n) => n.comp === "document")
    );
}

/** Components by their canonical names, and the frame the `document`
 * renderer draws around the root as page chrome, as it is in the
 * JavaScript viewer, where `DoenetViewer` draws it. */
function frameAsPage(nodes) {
    nodes = nodes.map((n) => {
        const comp = canonicalComp(n.comp);
        return comp === n.comp ? n : { ...n, comp };
    });
    // An input's label is drawn as `<label for=…><span>…</span></label>`
    // in both viewers. In the JavaScript viewer the span is the `label`
    // renderer's and what it holds (an `<m>`'s spans) is the children's;
    // the prototype's core sends the label as text, so all of it is the
    // input's. The span and everything in it are the label's on both
    // sides. (Nodes come parents first.) Only an input's label, `for`
    // another element: a choice's `label.radio-container` holds the
    // choice's own text.
    const inLabel = new Set();
    nodes = nodes.map((n, k) => {
        if (
            inLabel.has(n.p) ||
            (n.sig === "span" &&
                /^label\b[^ ]*\[for=/.test(nodes[n.p]?.sig ?? ""))
        ) {
            inLabel.add(k);
            return n.comp === "label" ? n : { ...n, comp: "label" };
        }
        return n;
    });
    // A document drawn inside a component (the viewer a `<codeEditor
    // showResults>` renders) is that component's: its frame and margins
    // are not the page's.
    const host = (k) => {
        for (let q = nodes[k].p; q >= 0 && q < nodes.length; q = nodes[q].p) {
            const c = nodes[q].comp;
            if (c !== "document" && c !== "(page)") return c;
        }
        return null;
    };
    nodes = nodes.map((n, k) => {
        if (n.comp !== "document") return n;
        const c = host(k);
        return c ? { ...n, comp: c } : n;
    });
    const root = rootOf(nodes);
    if (!root) return nodes;
    const i = nodes.indexOf(root);
    // what the `document` renderer draws outside the root (the frame
    // around it, the `div.before-keyboard` after it) is page chrome
    const inRoot = (k) => {
        for (let q = k; q >= 0 && q < nodes.length; q = nodes[q].p)
            if (q === i) return true;
        return false;
    };
    return nodes.map((n, k) =>
        n.comp === "document" && !inRoot(k) ? { ...n, comp: "(page)" } : n,
    );
}

/**
 * One name per renderer in both viewers. The cells core's parser writes
 * `<section>`, `<problem>` and the other sectioning tags as `<division>`
 * (cells-core's `containers/section.rs`), `<integer>` as `<number>` and
 * `<me>` as `<md>`, so the prototype names their elements by the canonical
 * tag; the JavaScript viewer names them by the author's tag.
 */
const SECTION_TAGS = [
    "section",
    "subsection",
    "subsubsection",
    "problem",
    "exercise",
    "example",
    "question",
    "activity",
    "definition",
    "note",
    "theorem",
    "paragraphs",
    "objectives",
    "part",
    "task",
    "problems",
    "exercises",
];
const ALIASES = new Map([
    ...SECTION_TAGS.map((t) => [t, "division"]),
    ["integer", "number"],
    ["me", "md"],
    // the cells view draws a `<term>` as an `<alert>` (view/elements.rs
    // names it so, and the bridge's contract checks the name), so the two
    // are one renderer here
    ["term", "alert"],
    // the cells core has no `_mathListInput`: an answer whose award is a
    // list makes a `mathInput`, drawn with the same markup
    ["_mathListInput", "mathInput"],
    // the cells view sends a cascade's message as a paragraph (fe20dd03d),
    // drawn with the markup DoenetViewer's cascadeMessage draws
    ["cascadeMessage", "p"],
    // and the cascade itself as a `div` (found by W), drawn with the markup
    // DoenetViewer's cascade draws
    ["cascade", "div"],
    // a matrix input's cells: DoenetViewer's are `_matrixComponentInput`s,
    // the cells view's `mathInput`s, drawn with the same markup
    ["_matrixComponentInput", "mathInput"],
    // DoenetViewer draws an `<ion>` with its math renderer and a `.latex`
    // with its text renderer (Latex.js, rendererType "text"); the cells
    // view sends them as a math and a text, drawn with the same markup
    ["ion", "math"],
    ["latex", "text"],
    // the cells core sends a `<cardSort>` as a matching whose cards are its
    // premises, drawn with the markup DoenetViewer's card sort draws
    ["cardSort", "matching"],
    ["card", "premise"],
]);
export function canonicalComp(comp) {
    return ALIASES.get(comp) ?? comp;
}

/** Compare two renders (`js`, `prototype`) of one document. */
export function compareRenders(js, proto) {
    const A = frameAsPage(js.nodes);
    const B = frameAsPage(proto.nodes);
    // Elements are matched within one renderer: a bare `div` of the JS
    // viewer's document root must not pair with a bare `div` the prototype's
    // graph draws, or a timing change in one renderer's markup moves which
    // elements pair, and their style differences with it.
    // The two document roots are one line whatever their markup (`div` and
    // `div.doenet-document`), so the root can't pair with a graph's bare
    // `div` and shift every element after it; a difference in the roots'
    // markup is reported once below.
    const rootA = rootOf(A);
    const rootB = rootOf(B);
    // The prototype marks a nested document's root (a code editor's
    // preview) with `doenet-document` too, as at the page root: the class
    // alone is no difference there either.
    const key = (n) =>
        n === rootA || n === rootB
            ? "\0document root"
            : `${n.comp}\0${lineOf(n).replace(/\.doenet-document\b/, "")}`;
    const parts = diffArrays(A.map(key), B.map(key));
    const dom = []; // {side, comp, line}
    const styles = []; // {comp, sig, prop, old, new}
    // old index → new index of the elements the diff matched, and their
    // style differences, so an inherited difference is counted once, on the
    // element it comes from
    const matched = new Map();
    const diffs = new Map();
    // what differs between the two document roots: an inherited difference
    // equal to one of these comes from the page, not from the renderer it
    // shows up in (the roots themselves rarely match: `div` vs `article`)
    // The prototype's root carries `doenet-document`, which its CSS scoping
    // and theme variables hang on; the class alone is no difference.
    const rootLine = (n) => lineOf(n).replace(/\.doenet-document\b/, "");
    if (rootA && rootB && rootLine(rootA) !== rootLine(rootB)) {
        dom.push({ side: "old", comp: "document", line: lineOf(rootA) });
        dom.push({ side: "new", comp: "document", line: lineOf(rootB) });
    }
    const pageDiff =
        (rootA && rootB && styleDiff(rootA.style, rootB.style)) || {};
    for (const [prop, [o, v]] of Object.entries(pageDiff)) {
        styles.push({
            comp: "(page)",
            sig: "document root",
            prop,
            old: o,
            new: v,
        });
    }
    // The diff as a list of steps: `[ia, ib]` a matched pair, `[ia, -1]`
    // an element only the JS viewer drew, `[-1, ib]` one only the
    // prototype drew. Within each stretch of unmatched elements a second
    // pass pairs those whose markup is the same though the viewers name
    // their renderer differently (the cells core's view draws an
    // `<equilibriumLine>` as a `line`, an `<equilibriumCurve>` as a
    // `polyline`), so a renderer's name alone isn't a markup difference.
    const steps = [];
    {
        let ia = 0;
        let ib = 0;
        let olds = [];
        let news = [];
        // only a renamed renderer pairs across names: one whose name the
        // other viewer's render never uses
        const compsA = new Set(A.map((n) => n.comp));
        const compsB = new Set(B.map((n) => n.comp));
        const flush = () => {
            const pairs = new Map();
            const pairByLine = (po, pn) => {
                if (!po.length || !pn.length) return;
                let i = 0;
                let j = 0;
                for (const p of diffArrays(
                    po.map((x) => lineOf(A[x])),
                    pn.map((x) => lineOf(B[x])),
                )) {
                    const n = p.count ?? p.value.length;
                    if (p.added) j += n;
                    else if (p.removed) i += n;
                    else
                        for (let k = 0; k < n; k++) pairs.set(po[i++], pn[j++]);
                }
            };
            pairByLine(
                olds.filter((x) => !compsB.has(A[x].comp)),
                news.filter((x) => !compsA.has(B[x].comp)),
            );
            // A label the JS viewer's `label` renderer draws is drawn by its
            // host in the prototype (a choiceInput's or an answer's label,
            // whose core sends it as text): the same markup is the label's.
            const taken = new Set(pairs.values());
            pairByLine(
                olds.filter((x) => !pairs.has(x) && A[x].comp === "label"),
                news.filter((x) => !taken.has(x)),
            );
            const paired = new Set(pairs.values());
            for (const x of olds) {
                if (pairs.has(x)) steps.push([x, pairs.get(x)]);
                else steps.push([x, -1]);
            }
            for (const x of news) if (!paired.has(x)) steps.push([-1, x]);
            olds = [];
            news = [];
        };
        for (const part of parts) {
            const n = part.count ?? part.value.length;
            if (part.added) for (let k = 0; k < n; k++) news.push(ib++);
            else if (part.removed) for (let k = 0; k < n; k++) olds.push(ia++);
            else {
                flush();
                for (let k = 0; k < n; k++) steps.push([ia++, ib++]);
            }
        }
        flush();
    }
    // The text an element and its descendants show, by index: a pair whose
    // parents aren't a pair, and whose texts or parents' renderers differ,
    // stands in different contexts (the cells core's one text "yes, no, maybe" where the JS
    // viewer draws a text per choice), so what it inherits from them is not
    // its own difference.
    const subtreeText = (nodes) =>
        nodes.map((n, i) => {
            let t = n.text ?? "";
            for (let j = i + 1; j < nodes.length && nodes[j].d > n.d; j++)
                t += " " + (nodes[j].text ?? "");
            return t.replace(/\s+/g, " ").trim();
        });
    const treeA = subtreeText(A);
    const treeB = subtreeText(B);
    for (const [ia, ib] of steps) {
        if (ia < 0) {
            dom.push({ side: "new", comp: B[ib].comp, line: lineOf(B[ib]) });
        } else if (ib < 0) {
            dom.push({ side: "old", comp: A[ia].comp, line: lineOf(A[ia]) });
        } else {
            matched.set(ia, ib);
            // the roots' style differences are the page's, reported above
            if (A[ia] === rootA) continue;
            const sd = styleDiff(A[ia].style, B[ib].style);
            if (!sd) continue;
            diffs.set(ia, sd);
            const pa = A[ia].p;
            const parentDiff =
                pa >= 0 && matched.get(pa) === B[ib].p
                    ? diffs.get(pa)
                    : undefined;
            const pb = B[ib].p;
            const elsewhere =
                !(pa >= 0 && matched.get(pa) === pb) &&
                (treeA[ia] !== treeB[ib] || A[pa]?.comp !== B[pb]?.comp);
            for (const [prop, [o, v]] of Object.entries(sd)) {
                const same = (d) =>
                    d?.[prop]?.[0] === o && d?.[prop]?.[1] === v;
                if (
                    INHERITED.has(prop) &&
                    (elsewhere || same(parentDiff) || same(pageDiff))
                ) {
                    continue;
                }
                styles.push({
                    comp: A[ia].comp,
                    sig: A[ia].sig,
                    prop,
                    old: o,
                    new: v,
                });
            }
        }
    }
    const px = pixelDiff(js.png, proto.png);
    // The same, with the prototype's document root moved onto the JS
    // viewer's: what differs once the page frame (the viewer's padding and
    // margins) is set aside, which is what is attributed to renderers.
    const ox = rootA && rootB ? rootB.rect[0] - rootA.rect[0] : 0;
    const oy = rootA && rootB ? rootB.rect[1] - rootA.rect[1] : 0;
    const aligned = ox || oy ? pixelDiff(js.png, proto.png, ox, oy) : px;
    const pixelComps =
        aligned.ratio > PIXEL_TOLERANCE
            ? attributePixels(aligned, A, B, ox, oy)
            : {};
    // the visible words, order aside (a graph's labels come in any order)
    const words = (nodes) =>
        nodes
            .map((n) => n.text)
            .filter(Boolean)
            .join(" ")
            .split(/\s+/)
            .filter(Boolean)
            .sort()
            .join(" ");
    const textA = words(A);
    const textB = words(B);
    return {
        dom,
        styles,
        pixel: {
            ratio: px.ratio,
            aligned: aligned.ratio,
            offset: [ox, oy],
            size: [
                [js.png.readUInt32BE(16), js.png.readUInt32BE(20)],
                [proto.png.readUInt32BE(16), proto.png.readUInt32BE(20)],
            ],
            comps: pixelComps,
        },
        visible: px.ratio > PIXEL_TOLERANCE,
        visibleAligned: aligned.ratio > PIXEL_TOLERANCE,
        textSame: textA === textB,
        page: { js: js.page, prototype: proto.page },
        diffPng: aligned.ratio > PIXEL_TOLERANCE ? aligned.diffPng : null,
    };
}

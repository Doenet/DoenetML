/**
 * Runs in the page (`page.evaluate(extractDocument)`): reads what a viewer
 * drew into the normalized form the harness compares.
 *
 * The result is a pre-order list of the drawn elements, each
 * `{ d, sig, comp, text, rect, style }`:
 *  - `d`: depth below the viewer root, for display only (the diff ignores
 *    it, so one extra wrapper is one difference, not one per descendant);
 *  - `sig`: tag, kept classes, role, aria-* and a few semantic attributes,
 *    with generated ids left out (an id reference becomes `→tag`);
 *  - `comp`: the DoenetML component that drew it, read from the React fiber
 *    of the renderer above it (`componentInstructions.componentType` in the
 *    JavaScript viewer, `node.name` of the flat DAST element in the
 *    prototype). Chrome outside any component is `(page)`;
 *  - `text`: the element's own visible text, whitespace collapsed;
 *  - `rect`: its box in CSS px, relative to the viewer root;
 *  - `style`: the computed styles the harness compares.
 *
 * MathJax output is one element, `math`, whose text is its assistive MathML
 * text; MathQuill fields and JSXGraph boards are likewise not descended into
 * past their own text and labels, since their insides are drawn by those
 * libraries, not by our renderers.
 */
// eslint-disable-next-line no-unused-vars
function extractDocument({ unwrapComposites = false } = {}) {
    const STYLE_PROPS = [
        "display",
        "position",
        "float",
        "vertical-align",
        "text-align",
        "font-family",
        "font-size",
        "font-weight",
        "font-style",
        "line-height",
        "color",
        "background-color",
        "margin-top",
        "margin-right",
        "margin-bottom",
        "margin-left",
        "padding-top",
        "padding-right",
        "padding-bottom",
        "padding-left",
        "border-top-width",
        "border-top-style",
        "border-top-color",
        "border-left-width",
        "border-radius",
        "list-style-type",
        "white-space",
    ];
    const KEEP_ATTRS = [
        "role",
        "type",
        "disabled",
        "readonly",
        "tabindex",
        "alt",
        "title",
        "href",
        "open",
        "scope",
        "colspan",
        "rowspan",
    ];
    const ID_REF_ATTRS = new Set([
        "aria-labelledby",
        "aria-describedby",
        "aria-controls",
        "aria-owns",
        "aria-activedescendant",
        "aria-details",
        "aria-errormessage",
        "for",
    ]);
    const SKIP_TAGS = new Set([
        "SCRIPT",
        "STYLE",
        "LINK",
        "META",
        "TEMPLATE",
        "NOSCRIPT",
    ]);

    const container = document.querySelector("#root > div");
    if (!container) return { error: "no viewer container" };
    const rootRect = container.getBoundingClientRect();

    function fiberOf(el) {
        for (const k in el) {
            if (k.startsWith("__reactFiber$")) return el[k];
        }
        return null;
    }
    /** The component type of the renderer that drew `el`, or null. */
    function compOf(el) {
        // An element a library made (MathJax, MathQuill, JSXGraph) has no
        // fiber: the renderer is the one of its nearest React-made ancestor.
        let f = fiberOf(el);
        while (!f && el.parentElement) {
            el = el.parentElement;
            f = fiberOf(el);
        }
        while (f) {
            const p = f.memoizedProps;
            if (p && typeof p === "object") {
                const ci = p.componentInstructions;
                if (ci && typeof ci.componentType === "string") {
                    return ci.componentType;
                }
                const n = p.node;
                if (
                    n &&
                    typeof n === "object" &&
                    n.type === "element" &&
                    typeof n.name === "string"
                ) {
                    // the cells core sends a spreadsheet as a `tabular`
                    // with its grid of cells, which the prototype draws as
                    // a spreadsheet (`TabularOrSpreadsheet`): it is one
                    if (
                        n.name === "tabular" &&
                        n.data?.props &&
                        typeof n.data.props === "object" &&
                        "cells" in n.data.props
                    ) {
                        return "spreadsheet";
                    }
                    return n.name;
                }
            }
            f = f.return;
        }
        return null;
    }
    function keepClass(c) {
        // generated: emotion/styled-components hashes, react-select ids
        if (/^(css|sc|jsx)-[a-z0-9]+$/i.test(c)) return null;
        const rs = /^css-[a-z0-9]+-(.+)$/i.exec(c);
        if (rs) return rs[1];
        if (/^JXG[a-zA-Z]*\d/.test(c)) return null;
        if (/[0-9a-f]{6,}/i.test(c)) return null;
        // CodeMirror's generated theme classes (`ͼ1q`), numbered by the
        // order its themes were mounted, not by what they style
        if (/^ͼ/.test(c)) return null;
        // a class that carries a generated id (the JS viewer's
        // `section-heading-_id_2`, the cells view's `section-heading-quiz:1`
        // for an unnamed division made by sugar): keep its stem
        const id = /^(.+?)-(?:_?id_\w+|[A-Za-z]\w*:\d+)$/.exec(c);
        if (id) return id[1];
        return c;
    }
    /**
     * The JavaScript viewer's span around a composite's replacements (a
     * sequence, a repeat and its instances, a group, a collect, a select...):
     * `<span id={compositeName}>`, keyed by that name
     * (`doenetml`'s `renderers/utils/composites.tsx`), so that a link to the
     * composite scrolls to it. The prototype draws a list or a composite in
     * text as a span with its id too (the cells view's `span` element,
     * #4042), but not around each instance of a repeat or a copy of a
     * composite. So with `unwrapComposites` the span is left out on both
     * sides: its children and its text (the `", "` between list items) stand
     * where it stood. Only a span with an id and no other attribute is one:
     * in the JavaScript viewer one whose React key is that id, in the
     * prototype one drawn for the view's `span` element.
     *
     * Accepted difference (user decision, 2026-12-22, from the span count
     * on the sample): the prototype does not add the span for an unnamed
     * composite (`_id_N`: a copy of a composite, a repeat and its
     * instances). It is invisible to layout (inline, no attributes or
     * styling), to CSS (no DoenetViewer rule selects a bare span outside a
     * feedback) and to the accessibility tree (role generic, no name), and
     * no author's ref can target an unnamed composite. Named lists and
     * composites keep a wrapper with their id in the prototype (Y2).
     */
    function isCompositeSpan(el) {
        if (!unwrapComposites || el.tagName !== "SPAN") return false;
        if (el.attributes.length !== 1 || !el.id) return false;
        // the JS viewer draws a label's own text as such a span too (an
        // answer's label beside its check-work button), and the prototype
        // draws the same span: inside a label it is the label's, not a
        // composite's
        if (el.parentElement?.closest("label")) return false;
        const f = fiberOf(el);
        if (!f) return false;
        // the JavaScript viewer's: keyed by the composite's name
        if (f.key === el.id) return true;
        // the prototype's (#4042): the cells view sends a list or a
        // composite in text as a `span` element carrying its id
        // (the host fiber's props are the element's; the view's node is on
        // the component that drew it)
        let g = f.return;
        while (g && typeof g.type === "string") g = g.return;
        const n = g?.memoizedProps?.node;
        // An author's own `<span>` is a `span` element too. For a view
        // that doesn't mark its wrapper yet, tell them apart by what they hold and their
        // names: the wrapper holds its items (components) and carries the
        // list's or composite's id, an author's unnamed span a generated
        // `_id_N` (an author's named span holding components is the case
        // this gets wrong)
        if (!n || typeof n !== "object" || n.type !== "element") return false;
        // the view marks its wrapper with the wrapped tag (Y2, #4042)
        if (n.data?.props?.wraps) return true;
        // a lorem is a composite in the JavaScript viewer, which draws its
        // span keyed by its id; the prototype's lorem renderer draws the
        // same span around its paragraphs, words or sentences
        if (n.name === "lorem") return true;
        return (
            n.name === "span" &&
            !/^_id_/.test(el.id) &&
            Array.isArray(n.children) &&
            n.children.some((c) => c && typeof c === "object")
        );
    }
    function ownText(el) {
        let t = "";
        const add = (e) => {
            for (const n of e.childNodes) {
                if (n.nodeType === 3) t += n.nodeValue;
                else if (n.nodeType === 1 && isCompositeSpan(n)) add(n);
            }
        };
        add(el);
        return t.replace(/\s+/g, " ").trim();
    }
    function sigOf(el) {
        const tag = el.tagName.toLowerCase();
        const classes = [...el.classList].map(keepClass).filter(Boolean).sort();
        let s = tag + (classes.length ? "." + classes.join(".") : "");
        const attrs = [];
        for (const a of el.attributes) {
            const name = a.name;
            if (ID_REF_ATTRS.has(name)) {
                const targets = a.value
                    .split(/\s+/)
                    .filter(Boolean)
                    .map((id) => {
                        const t = document.getElementById(id);
                        return t ? "→" + t.tagName.toLowerCase() : "→missing";
                    });
                attrs.push(`${name}=${targets.join(",")}`);
            } else if (name.startsWith("aria-") || KEEP_ATTRS.includes(name)) {
                let v = a.value;
                if (name === "href") v = v ? "*" : "";
                attrs.push(v === "" ? name : `${name}=${v}`);
            }
        }
        attrs.sort();
        if (attrs.length) s += "[" + attrs.join(" ") + "]";
        return s;
    }
    function styleOf(cs) {
        const o = {};
        for (const p of STYLE_PROPS) {
            let v = cs.getPropertyValue(p);
            if (p === "font-family") {
                v = v.split(",")[0].trim().replace(/["']/g, "");
            }
            o[p] = v;
        }
        return o;
    }
    function rectOf(el) {
        const r = el.getBoundingClientRect();
        return [
            Math.round(r.left - rootRect.left),
            Math.round(r.top - rootRect.top),
            Math.round(r.width),
            Math.round(r.height),
        ];
    }

    const out = [];
    // index in `out` of the element being visited's parent, for `p`
    let parent = -1;
    function push(el, d, sig, text, cs) {
        out.push({
            d,
            p: parent,
            sig,
            comp: compOf(el) ?? "(page)",
            text,
            rect: rectOf(el),
            style: styleOf(cs),
        });
    }

    function visit(el, d) {
        if (SKIP_TAGS.has(el.tagName)) return;
        // the code editor's footer names the DoenetML build (`v0.7.27`,
        // `v0.9.0-alpha1`): the two viewers are different releases by
        // design, so it is no difference in the document
        if (el.classList.contains("doenetml-version")) return;
        const cs = getComputedStyle(el);
        if (cs.display === "none") return;
        const tag = el.tagName.toLowerCase();

        if (tag === "mjx-container") {
            const mml = el.querySelector("mjx-assistive-mml");
            const text = (mml ? mml.textContent : el.textContent)
                .replace(/\s+/g, "")
                .trim();
            const display = el.getAttribute("display") === "true";
            push(el, d, display ? "math[display]" : "math", text, cs);
            return;
        }
        if (
            el.classList.contains("mq-editable-field") ||
            el.classList.contains("mq-math-mode")
        ) {
            push(
                el,
                d,
                sigOf(el),
                (el.querySelector(".mq-root-block")?.textContent ?? "")
                    .replace(/\s+/g, "")
                    .trim(),
                cs,
            );
            return;
        }
        if (el.classList.contains("jxgbox")) {
            push(el, d, sigOf(el), "", cs);
            // a label JSXGraph keeps in the board but hides (a point's
            // label switched off, an object hidden or off the board) is not
            // drawn: leave it out, as an element of the page is
            const labels = [...el.querySelectorAll(".JXGtext")]
                .filter((t) => {
                    if (getComputedStyle(t).visibility === "hidden") {
                        return false;
                    }
                    for (let e = t; e && e !== el; e = e.parentElement) {
                        if (getComputedStyle(e).display === "none") {
                            return false;
                        }
                    }
                    return true;
                })
                .map((t) => t.textContent.replace(/\s+/g, " ").trim())
                .filter(Boolean)
                .sort();
            for (const l of labels) {
                out.push({
                    d: d + 1,
                    p: out.length - 1,
                    sig: "jxg-label",
                    comp: out[out.length - 1].comp,
                    text: l,
                    rect: null,
                    style: null,
                });
            }
            return;
        }
        if (isCompositeSpan(el)) {
            // its text is its parent's; its children are its parent's
            for (const c of el.children) visit(c, d);
            return;
        }
        push(el, d, sigOf(el), ownText(el), cs);
        const saved = parent;
        parent = out.length - 1;
        for (const c of el.children) visit(c, d + 1);
        parent = saved;
    }

    // The first child is the Cypress page's own header ("Test DoenetML for
    // Cypress"); the viewer is what follows it.
    const parts = [...container.children].slice(1);
    for (const c of parts) visit(c, 0);

    const page = {
        bodyFont: getComputedStyle(document.body).fontFamily,
        bodySize: getComputedStyle(document.body).fontSize,
        title: document.title,
        height: Math.round(container.getBoundingClientRect().height),
        mathCount: container.querySelectorAll("mjx-container").length,
        unrenderedMath: /\\\(|\\\[/.test(container.innerText),
    };
    return { nodes: out, page };
}

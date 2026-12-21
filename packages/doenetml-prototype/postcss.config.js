import path from "node:path";
import { fileURLToPath } from "node:url";
import tailwindNesting from "tailwindcss/nesting/index.js";
import tailwindcss from "tailwindcss";
import autoprefixer from "autoprefixer";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import postcss from "postcss";

/**
 * The prototype's CSS is loaded into pages it does not own: the legacy
 * `DoenetEditor`, and host pages such as PreTeXt books once it ships in
 * `@doenet/standalone` (#3967). So none of its rules may reach outside the
 * elements it renders. The `scopeToPrototype` step below, run after Tailwind
 * has expanded `@tailwind`, `@apply` and nesting, enforces that on the CSS
 * as it is emitted.
 *
 * It rewrites only the prototype's own CSS, the files under `src/`; the
 * CSS of its dependencies, of `index.html` and of the dev page (`dev/`) is
 * left as it is.
 *
 * 1. Rules for elements rather than classes: Tailwind's base
 *    layer (preflight, the `--tw-*` defaults) and our own `a`, `hr` are
 *    written for a whole page (`html`, `body`, `*`, `button`, `h1`...). They
 *    apply only inside `ROOTS`:
 *    - `html`, `:host`, `:root` become the roots themselves (which take the
 *      font, line height and tab size preflight gives a page);
 *    - `body` is dropped (its `line-height: inherit` would undo the line
 *      height just given to the root; its `margin: 0` has no use there);
 *    - `*` and pseudo-elements match the roots and everything in them;
 *    - any other selector `s` becomes `:where(<roots>) s`.
 *    `:where()` adds no specificity, so these rules weigh what they did and
 *    the prototype's own rules override them as before.
 *
 * 2. Rules for classes, in the document's CSS (every file under `src/` but
 *    the editor's, `src/editor/`): those not already under `.doenet-document`
 *    are put under `:where(.doenet-document)`, again with no change to their
 *    weight. These are mostly what Tailwind generates rather than what we
 *    write: the utilities (`.hidden`, `.flex`, `.table`...) and the
 *    `@layer components` classes (`.radio`, `.secondary`...) that it emits
 *    for any word in the sources that names one. The document's own rules
 *    are written under `.doenet-document` (or `:where(.doenet-document)`).
 *
 * The editor's UI (`src/editor/`) keeps its own class names (`.editor-viewer`,
 * `.ui-*`): its popups are portalled into `document.body`, outside any root
 * but their own.
 */

// The elements the prototype renders whole: the document, the editor, and
// the editor's popups, which Ariakit portals into `document.body`.
const ROOTS = [
    ".doenet-document",
    ".editor-viewer",
    ".ui-modal",
    ".ui-modal-backdrop",
    ".ui-dropdown-menu",
];
const WHERE_ROOTS = `:where(${ROOTS.join(", ")})`;
const WHERE_DOCUMENT = ":where(.doenet-document)";

const SRC = path.join(path.dirname(fileURLToPath(import.meta.url)), "src");
const EDITOR_SRC = path.join(SRC, "editor");

/**
 * Which of the prototype's CSS `file` is: `"document"` (under `src/` but not
 * `src/editor/`), `"editor"` (under `src/editor/`), or `undefined` for CSS
 * that is not the prototype's own (dependencies, `index.html`, `dev/`).
 */
function prototypeCss(file) {
    if (!file) {
        return undefined;
    }
    const resolved = path.resolve(file.split("?")[0]);
    const inside = (dir) => resolved.startsWith(dir + path.sep);
    if (inside(EDITOR_SRC)) {
        return "editor";
    }
    return inside(SRC) ? "document" : undefined;
}

/** Split a selector list on its top-level commas. */
function splitSelectors(selector) {
    const parts = [];
    let depth = 0;
    let quote = null;
    let start = 0;
    for (let i = 0; i < selector.length; i++) {
        const c = selector[i];
        if (quote) {
            if (c === "\\") i++;
            else if (c === quote) quote = null;
        } else if (c === '"' || c === "'") quote = c;
        else if (c === "\\") i++;
        else if (c === "(" || c === "[") depth++;
        else if (c === ")" || c === "]") depth--;
        else if (c === "," && depth === 0) {
            parts.push(selector.slice(start, i).trim());
            start = i + 1;
        }
    }
    parts.push(selector.slice(start).trim());
    return parts.filter((p) => p !== "");
}

function scopeSelector(s, documentCss) {
    if (ROOTS.some((root) => s.includes(root))) {
        return [s];
    }
    if (s.startsWith(".")) {
        return documentCss ? [`${WHERE_DOCUMENT} ${s}`] : [s];
    }
    if (s === "html" || s === ":host" || s === ":root") {
        return [WHERE_ROOTS];
    }
    if (s === "body") {
        return [];
    }
    if (s === "*") {
        return [WHERE_ROOTS, `${WHERE_ROOTS} *`];
    }
    if (s.startsWith("::")) {
        return [`${WHERE_ROOTS}${s}`, `${WHERE_ROOTS} ${s}`];
    }
    return [`${WHERE_ROOTS} ${s}`];
}

function insideKeyframes(node) {
    for (let p = node.parent; p; p = p.parent) {
        if (p.type === "atrule" && /keyframes$/i.test(p.name)) return true;
    }
    return false;
}

const scopeToPrototype = () => ({
    postcssPlugin: "doenet-scope-to-prototype",
    OnceExit(root) {
        const kind = prototypeCss(root.source?.input.file);
        if (!kind) {
            return;
        }
        const documentCss = kind === "document";
        root.walkRules((rule) => {
            if (rule.parent.type === "rule" || insideKeyframes(rule)) {
                return;
            }
            const selectors = [
                ...new Set(
                    splitSelectors(rule.selector).flatMap((s) =>
                        scopeSelector(s, documentCss),
                    ),
                ),
            ];
            if (selectors.length === 0) {
                rule.remove();
            } else {
                rule.selector = selectors.join(",\n");
            }
        });
    },
});
scopeToPrototype.postcss = true;

const require = createRequire(import.meta.url);

/**
 * Tailwind's preflight, kept out of the document: `@scoped-preflight;`
 * becomes the preflight with every selector limited to elements outside
 * `.doenet-viewer`, so the editor's chrome keeps the reset while the
 * document is drawn on `DoenetViewer`'s base (the browser's defaults and
 * DoenetML.css). `:where` adds no specificity, so utilities still win.
 * `html` and `body` are outside the document already.
 */
function scopedPreflight() {
    const outside = ":where(:not(.doenet-viewer *))";
    const scope = (selector) => {
        if (/^(html|:host|body)\b/.test(selector)) return selector;
        const at = selector.indexOf("::");
        const base = at < 0 ? selector : selector.slice(0, at);
        const pseudo = at < 0 ? "" : selector.slice(at);
        return `${base || "*"}${outside}${pseudo}`;
    };
    return {
        postcssPlugin: "scoped-preflight",
        // `Once`, before Tailwind's, which resolves the preflight's
        // `theme()` calls.
        Once(root) {
            root.walkAtRules("scoped-preflight", (atRule) => {
                const css = readFileSync(
                    require.resolve("tailwindcss/src/css/preflight.css"),
                    "utf8",
                );
                const preflight = postcss.parse(css);
                preflight.walkRules((rule) => {
                    rule.selectors = rule.selectors.map(scope);
                });
                atRule.replaceWith(preflight.nodes);
            });
        },
    };
}
scopedPreflight.postcss = true;

export default {
    plugins: [
        // Before Tailwind: preflight only outside `.doenet-viewer`, so the
        // document is drawn on `DoenetViewer`'s base.
        scopedPreflight(),
        tailwindNesting(),
        tailwindcss(),
        scopeToPrototype(),
        autoprefixer(),
    ],
};

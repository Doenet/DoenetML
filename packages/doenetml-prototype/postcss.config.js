import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";
import postcss from "postcss";
import tailwindNesting from "tailwindcss/nesting/index.js";
import tailwindcss from "tailwindcss";
import autoprefixer from "autoprefixer";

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
 * 3. Tailwind's preflight is the editor's alone: `@editor-preflight` (in
 *    `src/styles/base.css`, with Tailwind's own preflight turned off) puts it
 *    there, scoped as in 1 but to the editor's roots, so the document is
 *    drawn on `DoenetViewer`'s base instead: the browser's defaults and
 *    DoenetML.css's viewer rules (`.doenet-viewer …`, #2929).
 *
 * The editor's UI (`src/editor/`) keeps its own class names (`.editor-viewer`,
 * `.ui-*`): its popups are portalled into `document.body`, outside any root
 * but their own.
 */

// The elements the prototype renders whole: the document in its frame
// (`DoenetViewer`'s `.doenet-viewer`), the editor, and the editor's popups,
// which Ariakit portals into `document.body`.
const EDITOR_ROOTS = [
    ".editor-viewer",
    ".ui-modal",
    ".ui-modal-backdrop",
    ".ui-dropdown-menu",
];
const ROOTS = [".doenet-viewer", ".doenet-document", ...EDITOR_ROOTS];
const WHERE_ROOTS = `:where(${ROOTS.join(", ")})`;
const WHERE_EDITOR_ROOTS = `:where(${EDITOR_ROOTS.join(", ")})`;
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

function scopeSelector(s, documentCss, roots = WHERE_ROOTS) {
    if (ROOTS.some((root) => s.includes(root))) {
        return [s];
    }
    if (s.startsWith(".")) {
        return documentCss ? [`${WHERE_DOCUMENT} ${s}`] : [s];
    }
    if (s === "html" || s === ":host" || s === ":root") {
        return [roots];
    }
    if (s === "body") {
        return [];
    }
    if (s === "*") {
        return [roots, `${roots} *`];
    }
    // A pseudo-element: on the roots themselves and in them.
    if (s.startsWith("::")) {
        return [`${roots}${s}`, `${roots} ${s}`];
    }
    // DoenetML.css's theme (`[data-theme="dark"]`, on the div around
    // `.doenet-viewer`, as `DoenetViewer` draws it): on the roots inside a
    // themed element, and on and in a root that is themed itself.
    if (s.startsWith("[data-theme")) {
        const end = s.indexOf("]") + 1;
        const theme = s.slice(0, end);
        const rest = s.slice(end);
        return [`${theme} ${roots}${rest}`, `${roots}${s}`, `${roots} ${s}`];
    }
    return [`${roots} ${s}`];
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

/** `@editor-preflight;`: Tailwind's preflight, for the editor's roots. */
const editorPreflight = () => ({
    postcssPlugin: "doenet-editor-preflight",
    // `Once`, before Tailwind's, which resolves its `theme()` calls.
    Once(root) {
        root.walkAtRules("editor-preflight", (atRule) => {
            const from = createRequire(import.meta.url).resolve(
                "tailwindcss/src/css/preflight.css",
            );
            const preflight = postcss.parse(readFileSync(from, "utf8"), {
                from,
            });
            preflight.walkRules((rule) => {
                const selectors = splitSelectors(rule.selector).flatMap((s) =>
                    scopeSelector(s, false, WHERE_EDITOR_ROOTS),
                );
                if (selectors.length === 0) rule.remove();
                else rule.selector = [...new Set(selectors)].join(",\n");
            });
            atRule.replaceWith(preflight.nodes);
        });
    },
});
editorPreflight.postcss = true;

export default {
    plugins: [
        editorPreflight(),
        tailwindNesting(),
        tailwindcss(),
        scopeToPrototype(),
        autoprefixer(),
    ],
};

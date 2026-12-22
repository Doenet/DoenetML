import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import postcss from "postcss";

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
        scopedPreflight(),
        require("tailwindcss/nesting"),
        require("tailwindcss"),
        require("autoprefixer"),
    ],
};

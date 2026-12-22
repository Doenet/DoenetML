/**
 * The PostCSS step in `postcss.config.js` that keeps the prototype's CSS
 * inside the elements it renders (#3967). Run on its own, on small inputs,
 * so a change to its selector rewriting shows here rather than only as a
 * restyled host page.
 */
import { describe, expect, it } from "vitest";
import path from "node:path";
import postcss from "postcss";
import type { AcceptedPlugin } from "postcss";

const packageRoot = path.resolve(__dirname, "..");
const ROOTS =
    ":where(.doenet-viewer, .doenet-document, .editor-viewer, .ui-modal, .ui-modal-backdrop, .ui-dropdown-menu)";
const EDITOR_ROOTS =
    ":where(.editor-viewer, .ui-modal, .ui-modal-backdrop, .ui-dropdown-menu)";
const DOCUMENT = ":where(.doenet-document)";

async function configPlugin(name: string): Promise<AcceptedPlugin> {
    // A computed path: the config is JavaScript without types.
    const configPath = path.join(packageRoot, "postcss.config.js");
    const config = await import(/* @vite-ignore */ configPath);
    const plugin = config.default.plugins.find(
        (p: { postcssPlugin?: string }) => p.postcssPlugin === name,
    );
    expect(plugin).toBeDefined();
    return plugin;
}

/** The selectors of each rule `css` becomes, as if it were `file`. */
async function scope(css: string, file: string) {
    const result = await postcss([
        await configPlugin("doenet-scope-to-prototype"),
    ]).process(css, {
        from: path.join(packageRoot, file),
    });
    const selectors: string[][] = [];
    result.root.walkRules((rule) => {
        selectors.push(rule.selector.split(",\n"));
    });
    return { selectors, css: result.css };
}

describe("scoping the prototype's CSS", () => {
    it("puts the document's element rules inside the roots, and its class rules inside the document", async () => {
        const { selectors } = await scope(
            `html, :host { line-height: 1.5 }
             body { margin: 0 }
             *, ::before { box-sizing: border-box }
             button, [type='button'] { color: red }
             a { color: blue }
             .flex { display: flex }
             .doenet-document .own { color: green }
             :where(.doenet-document) .already { color: green }
             .x:is(.a, .b) { color: red }`,
            "src/styles/base.css",
        );
        expect(selectors).toEqual([
            [ROOTS],
            // `body` is dropped, and the rule with it.
            [ROOTS, `${ROOTS} *`, `${ROOTS}::before`, `${ROOTS} ::before`],
            [`${ROOTS} button`, `${ROOTS} [type='button']`],
            [`${ROOTS} a`],
            [`${DOCUMENT} .flex`],
            [".doenet-document .own"],
            [":where(.doenet-document) .already"],
            [`${DOCUMENT} .x:is(.a, .b)`],
        ]);
    });

    it("leaves keyframes alone, and scopes the rules inside @media", async () => {
        const { selectors } = await scope(
            `@keyframes spin { from { opacity: 0 } to { opacity: 1 } }
             @media (min-width: 1px) { .hidden { display: none } }`,
            "src/styles/base.css",
        );
        expect(selectors).toEqual([["from"], ["to"], [`${DOCUMENT} .hidden`]]);
    });

    it("keeps the editor's class names, but scopes its element rules", async () => {
        const { selectors } = await scope(
            `.ui-button { color: red }
             button { color: blue }`,
            "src/editor/editor-viewer.css",
        );
        expect(selectors).toEqual([[".ui-button"], [`${ROOTS} button`]]);
    });

    it("leaves CSS that is not the prototype's alone", async () => {
        const css = `body { margin: 0 } .flex { display: flex }`;
        expect((await scope(css, "dev/main.css")).css).toBe(css);
        expect(
            (await scope(css, "../ui-components/src/mathquill.css")).css,
        ).toBe(css);
    });

    it("puts DoenetML.css's dark theme on the roots inside a themed element", async () => {
        const { selectors } = await scope(
            `[data-theme="dark"] { --canvas: #121212 }
             [data-theme="dark"] .smart-label-pure { color: white }
             .doenet-viewer h1 { font-size: 2em }`,
            "src/styles/layout.css",
        );
        expect(selectors).toEqual([
            [
                `[data-theme="dark"] ${ROOTS}`,
                `${ROOTS}[data-theme="dark"]`,
                `${ROOTS} [data-theme="dark"]`,
            ],
            [
                `[data-theme="dark"] ${ROOTS} .smart-label-pure`,
                `${ROOTS}[data-theme="dark"] .smart-label-pure`,
                `${ROOTS} [data-theme="dark"] .smart-label-pure`,
            ],
            [".doenet-viewer h1"],
        ]);
    });

    it("keeps Tailwind's preflight in the editor, out of the document", async () => {
        const result = await postcss([
            await configPlugin("doenet-editor-preflight"),
            await configPlugin("doenet-scope-to-prototype"),
        ]).process("@editor-preflight;", {
            from: path.join(packageRoot, "src/styles/base.css"),
        });
        const selectors: string[] = [];
        result.root.walkRules((rule) => {
            selectors.push(...rule.selector.split(",\n"));
        });
        expect(selectors).toContain(`${EDITOR_ROOTS} button`);
        expect(selectors).toContain(`${EDITOR_ROOTS} *`);
        expect(selectors).not.toContain("body");
        for (const selector of selectors) {
            expect(selector.startsWith(EDITOR_ROOTS)).toBe(true);
        }
    });
});

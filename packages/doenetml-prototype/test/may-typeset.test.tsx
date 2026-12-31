// @vitest-environment jsdom
/**
 * Which sources load MathJax as they load (`MAY_TYPESET_TAGS`, from the
 * renderer map, read by `lazy-mathjax.tsx`): every tag the map draws with
 * a renderer that typesets must be one, or a source with only that tag
 * would wait for MathJax until it first typesets. A renderer typesets when
 * its module uses MathJax (`MATHJAX`), or a helper that does (`_*` modules, through
 * one another), but for the helpers that typeset only math a listed tag
 * brings (`TYPESET_ONLY_LISTED_MATH`).
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import { readFileSync, readdirSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import * as mainChunkRenderers from "../src/renderers/doenet";
import {
    MAY_TYPESET_TAGS,
    TEXT_MODE_COMPONENTS,
} from "../src/renderers/renderers";
import { LAZY_RENDERERS } from "../src/renderers/lazy-renderers";

const dir = resolve(__dirname, "../src/renderers/doenet");
/** A module that typesets: MathJax's React context or loader, a JSXGraph
 * text typeset with MathJax, or the page's MathJax itself. */
const MATHJAX =
    /from "(?:better-react-mathjax|@doenet\/utils\/mathjax|\.\/jsxgraph\/typeset)"|useMathJax:|\)\.MathJax\b/;

/**
 * The helpers that typeset only math a tag of `MAY_TYPESET_TAGS` brings,
 * so a renderer using them needs no tag of its own on the list, with why.
 */
const TYPESET_ONLY_LISTED_MATH: Record<string, string> = {
    // `labelHasLatex`: the core gives a label LaTeX only from the math
    // among its children (an `<m>`, a `<math>`).
    "_labeled-input": "a label's math",
    // An input in an `<m>`'s slot, typeset with that `<m>`.
    "_math-slots": "the math of the <m> it is in",
};

function modules() {
    return readdirSync(dir)
        .filter((name) => /\.tsx?$/.test(name) && name !== "index.ts")
        .map((name) => ({
            name: name.replace(/\.tsx?$/, ""),
            text: readFileSync(resolve(dir, name), "utf8"),
        }));
}

/** The modules that typeset: those importing MathJax, or a helper that
 * typesets. */
function typesettingModules(): Set<string> {
    const all = modules();
    const typesets = new Set(
        all
            .filter(
                ({ name, text }) =>
                    MATHJAX.test(text) && !(name in TYPESET_ONLY_LISTED_MATH),
            )
            .map(({ name }) => name),
    );
    for (let grew = true; grew;) {
        grew = false;
        for (const { name, text } of all) {
            if (typesets.has(name) || name in TYPESET_ONLY_LISTED_MATH) {
                continue;
            }
            const helpers = [...text.matchAll(/from "\.\/(_[^"]+)"/g)].map(
                (m) => m[1],
            );
            if (helpers.some((helper) => typesets.has(helper))) {
                typesets.add(name);
                grew = true;
            }
        }
    }
    return typesets;
}

/** The module each renderer the map draws is exported from. */
function moduleOf(): Map<unknown, string> {
    const exportedBy = new Map<string, string>();
    for (const { name, text } of modules()) {
        for (const m of text.matchAll(
            /export (?:const|function) ([A-Z]\w*)/g,
        )) {
            exportedBy.set(m[1], name);
        }
    }
    const of = new Map<unknown, string>();
    for (const [exportName, component] of Object.entries(mainChunkRenderers)) {
        const module = exportedBy.get(exportName);
        if (module) of.set(component, module);
    }
    for (const renderer of Object.values(TEXT_MODE_COMPONENTS)) {
        const name = /^Lazy\((\w+)\)$/.exec(
            (renderer.component as { displayName?: string }).displayName ?? "",
        )?.[1];
        if (name && name in LAZY_RENDERERS && exportedBy.has(name)) {
            of.set(renderer.component, exportedBy.get(name)!);
        }
    }
    return of;
}

describe("the tags that load MathJax as a document loads", () => {
    it("finds the renderers that typeset", () => {
        const typesets = typesettingModules();
        for (const module of [
            "m",
            "point",
            "angle",
            "math-input",
            "graph-value",
            "graph-legend",
        ]) {
            expect(typesets, module).toContain(module);
        }
        expect(typesets).not.toContain("text-input");
    });

    it("are every tag the map draws with a renderer that typesets", () => {
        const typesets = typesettingModules();
        const of = moduleOf();
        const may = new Set(MAY_TYPESET_TAGS);
        const missing = Object.entries(TEXT_MODE_COMPONENTS)
            .filter(([tag, renderer]) => {
                const module = of.get(renderer.component);
                return (
                    module !== undefined &&
                    typesets.has(module) &&
                    !may.has(tag)
                );
            })
            .map(([tag, renderer]) => `${tag} (${of.get(renderer.component)})`);
        expect(missing).toEqual([]);
    });
});

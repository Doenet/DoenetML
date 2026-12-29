/**
 * The PreFigure examples in the docs, drawn by the prototype as
 * `DoenetViewer` draws them (#2925): for each `<graph renderer="prefigure">`
 * and `<chart>`, the diagram XML the prototype builds from the cells core's
 * view (`prefigureXmlOf`) is the XML the JavaScript core's `prefigureXML`
 * gives, which is what PreFigure then compiles. An example that draws
 * random numbers draws a diagram for each of DoenetViewer's: the two cores
 * draw different samples, which change its numbers and which marks there
 * are (a box plot's outliers), so its XML cannot be compared.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { createTranslator } from "@doenet/i18n";
import { headlessFactory } from "../../doenetml-worker-javascript/src/test/utils/headless-cores";
import { prefigureXmlOf } from "../src/renderers/doenet/_prefigure-xml";

const DOCS = path.resolve(__dirname, "../../docs-nextra/content");
/** The pages whose examples draw through PreFigure. */
const PAGES = [
    "reference/annotation.mdx",
    "reference/annotations.mdx",
    "reference/slopeField.mdx",
    "reference/vectorField.mdx",
    "reference/chart.mdx",
    "reference/tally.mdx",
    "guides/accessible-interactive-graphs.mdx",
    "guides/charting-a-simulation.mdx",
];
const ENGLISH = createTranslator(["en"], {});

/** Each example of `page` that draws through PreFigure. */
function examples(page: string): { name: string; source: string }[] {
    const text = fs.readFileSync(path.join(DOCS, page), "utf-8");
    return [...text.matchAll(/^```doenet[a-z-]*[^\n]*\n([\s\S]*?)^```/gm)]
        .map((m, i) => ({ name: `${page} #${i}`, source: m[1] }))
        .filter(
            ({ source }) =>
                source.includes('renderer="prefigure"') ||
                source.includes("<chart"),
        );
}

function elementsOf(root: any): any[] {
    return Array.isArray(root.elements)
        ? root.elements
        : Object.values(root.elements);
}

/** The JavaScript core's diagrams, in document order; null for none. */
async function javascriptXml(source: string): Promise<(string | null)[]> {
    const core = await (
        await headlessFactory("js")
    ).create({
        doenetML: source,
    });
    return elementsOf(await core.getFlatDast())
        .filter((e) => e?.data?.props && "prefigureXML" in e.data.props)
        .map((e) => e.data.props.prefigureXML ?? null);
}

/** The prototype's diagrams from the cells core's view, in order. */
async function prototypeXml(source: string): Promise<(string | null)[]> {
    const core = await (
        await headlessFactory("cells")
    ).create({
        doenetML: source,
        // A fixed seed: a new load otherwise draws anew, and a random
        // example would compare a different sample each run.
        seed: 1,
    });
    const root: any = await core.getFlatDast();
    return elementsOf(root)
        .filter(
            (e) =>
                e?.name === "chart" ||
                (e?.name === "graph" &&
                    e?.data?.props?.renderer === "prefigure"),
        )
        .map(
            (node) =>
                prefigureXmlOf({
                    node,
                    elements: root.elements,
                    darkMode: false,
                    translate: ENGLISH,
                }).xml,
        );
}

const RANDOM = /<sample|<select|random/i;

describe("the docs' PreFigure examples (#2925)", () => {
    const all = PAGES.flatMap(examples);

    it("are found", () => {
        expect(all.length).toBeGreaterThanOrEqual(40);
    });

    it.each(all)(
        "$name hands PreFigure DoenetViewer's diagram",
        async ({ source }) => {
            const js = await javascriptXml(source);
            const prototype = await prototypeXml(source);
            if (RANDOM.test(source)) {
                expect(prototype.map((xml) => xml !== null)).toEqual(
                    js.map((xml) => xml !== null),
                );
            } else {
                expect(prototype).toEqual(js);
            }
        },
        60_000,
    );
});

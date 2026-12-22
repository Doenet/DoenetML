/**
 * The colors a text is drawn in (`./textStyles.ts`): the list of renderers
 * that read a style, checked against the renderers' sources and the
 * JavaScript core's classes, so that a renderer added to the set or taken
 * from it fails here until the list says so; the reading, on flat DAST
 * written by hand in the form each core sends it; the form of a check; and,
 * end to end on both cores, that a check passes when it states what is
 * drawn and fails, naming what differs, when it doesn't.
 */
import fs from "node:fs";
import path from "node:path";
import { describe, expect, it, vi } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import { allComponentClasses } from "../../ComponentTypes";
import { CORES } from "../utils/headless-cores";
import { runCase } from "./runCase";
import { caseProblems } from "./specCases";
import {
    CONTROL_RENDERERS,
    DRAWN_BY,
    LINK_RENDERER,
    PAGE_COLOR_RENDERERS,
    TEXT_STYLE_READERS,
    describeTextStyle,
    rendererOf,
    textStyleFailures,
} from "./textStyles";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

const RENDERERS_DIR = path.resolve(
    import.meta.dirname,
    "../../../../doenetml/src/Viewer/renderers",
);

/** Each renderer's source, by renderer name (its file's name). */
const SOURCES = new Map(
    fs
        .readdirSync(RENDERERS_DIR)
        .filter((f) => f.endsWith(".tsx"))
        .map((f) => [
            f.replace(/\.tsx$/, ""),
            fs.readFileSync(path.join(RENDERERS_DIR, f), "utf8"),
        ]),
);

/** The renderers whose source matches `pattern`, sorted. */
function renderersMatching(pattern: RegExp): string[] {
    return [...SOURCES]
        .filter(([, source]) => pattern.test(source))
        .map(([name]) => name)
        .sort();
}

describe("the renderers that read a text's style", () => {
    it("outside a graph: exactly those that call textRendererStyle", () => {
        expect(Object.keys(TEXT_STYLE_READERS.outside).sort()).toEqual(
            renderersMatching(/\btextRendererStyle\(/),
        );
    });

    it("read textStyleWhereDrawn first exactly where the renderer passes it", () => {
        for (const [renderer, props] of Object.entries(
            TEXT_STYLE_READERS.outside,
        )) {
            const call = /textRendererStyle\(([^;]*)\)/.exec(
                SOURCES.get(renderer)!,
            )![1];
            expect(props[0] === "textStyleWhereDrawn", renderer).toBe(
                /\btextStyleWhereDrawn\b/.test(call),
            );
            expect(props.at(-1), renderer).toBe("selectedStyle");
        }
    });

    it("in a graph: exactly those that call resolveTextColor, but the legend (docs/tags/legend.md, Open items)", () => {
        expect(Object.keys(TEXT_STYLE_READERS.inGraph).sort()).toEqual(
            renderersMatching(/\bresolveTextColor\(/).filter(
                (r) => r !== "legend",
            ),
        );
    });

    it("in a graph, read only the props each renderer passes resolveTextColor", () => {
        for (const [renderer, props] of Object.entries(
            TEXT_STYLE_READERS.inGraph,
        )) {
            const passed = [
                ...SOURCES.get(renderer)!.matchAll(
                    /resolveTextColor\(\s*SVs\.(\w+)/g,
                ),
            ].map((m) => m[1]);
            expect(props, renderer).toEqual([...new Set(passed)]);
        }
    });

    it("draw a label or a choice in their own colors: exactly the controls", () => {
        expect([...CONTROL_RENDERERS].sort()).toEqual(
            renderersMatching(
                /\buseRenderedLabel\(|InputLabelContext\.Provider|ChoiceInputInlineContext\.Provider/,
            ),
        );
    });

    it("set a color of their own: the page's, the link's, or a control's", () => {
        expect(
            renderersMatching(/\bcolor: "var\(--canvasText\)"/).filter(
                (r) => !CONTROL_RENDERERS.has(r),
            ),
        ).toEqual([...PAGE_COLOR_RENDERERS].sort());
        expect(renderersMatching(/\bcolor: "var\(--linkText\)"/)).toEqual([
            LINK_RENDERER,
        ]);
    });

    it("draw the kinds DRAWN_BY says, as the JavaScript core's classes name their renderer", () => {
        const named = new Set([
            ...Object.keys(TEXT_STYLE_READERS.outside),
            ...Object.keys(TEXT_STYLE_READERS.inGraph),
            ...CONTROL_RENDERERS,
            ...PAGE_COLOR_RENDERERS,
            LINK_RENDERER,
        ]);
        const fromClasses: Record<string, string[]> = {};
        for (const [kind, cls] of Object.entries(
            allComponentClasses() as Record<string, any>,
        )) {
            const renderer = cls.rendererType;
            if (named.has(renderer) && renderer !== kind) {
                (fromClasses[renderer] ??= []).push(kind);
            }
        }
        const sorted = (m: Record<string, string[]>) =>
            Object.fromEntries(
                Object.entries(m)
                    .map(([k, v]) => [k, [...v].sort()])
                    .sort(([a], [b]) => (a < b ? -1 : 1)),
            );
        expect(sorted(DRAWN_BY)).toEqual(sorted(fromClasses));
        expect(rendererOf("updateValue")).toBe("button");
        expect(rendererOf("p")).toBe("p");
    });
});

/** A flat DAST of `elements`, each `[name, props, children ids]`, the
 * first at the root; ids are places in the list. */
function dast(
    elements: [string, Record<string, unknown>, number[]?][],
): HeadlessFlatDast {
    return {
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: elements.map(([name, props, children], id) => ({
            type: "element",
            name,
            attributes: {},
            children: (children ?? []).map((c) => ({
                id: c,
                annotation: "original",
            })),
            data: { id, props },
        })),
    } as unknown as HeadlessFlatDast;
}

/** A style as the JavaScript core sends it (`selectedStyle`), with only
 * the keys read. */
function sent(
    textColor: string,
    textColorDarkMode: string,
    backgroundColor = "",
    backgroundColorDarkMode = "",
) {
    return {
        textColor,
        textColorDarkMode,
        backgroundColor,
        backgroundColorDarkMode,
        lineColor: "#1f5dff",
    };
}
const RED = sent("#D4042D", "#FF7A7A");
const BLACK = sent("black", "white");
const PAGE = {
    textColor: "black",
    textColorDarkMode: "white",
    backgroundColor: "none",
    backgroundColorDarkMode: "none",
};
const RED_DRAWN = {
    ...PAGE,
    textColor: "#D4042D",
    textColorDarkMode: "#FF7A7A",
};

describe("describeTextStyle, in the JavaScript core's form", () => {
    it("reads a text's own style, its background included", () => {
        const d = dast([
            ["document", {}, [1, 2]],
            ["text", { selectedStyle: RED }],
            [
                "text",
                {
                    selectedStyle: sent(
                        "green",
                        "#80ff80",
                        "yellow",
                        "#ffff00",
                    ),
                },
            ],
        ]);
        expect(describeTextStyle(d, 1)).toEqual(RED_DRAWN);
        expect(describeTextStyle(d, 2)).toEqual({
            textColor: "green",
            textColorDarkMode: "#80ff80",
            backgroundColor: "yellow",
            backgroundColorDarkMode: "#ffff00",
        });
    });

    it("reads a container, which sends no style, as the page's text", () => {
        const d = dast([
            ["document", {}, [1]],
            ["p", { colorCorrectness: true }, [2, 3]],
            ["text", { selectedStyle: RED }],
            ["em", {}],
        ]);
        expect(describeTextStyle(d, 1)).toEqual(PAGE);
        expect(describeTextStyle(d, 3)).toEqual(PAGE);
        expect(describeTextStyle(d, 2)).toEqual(RED_DRAWN);
    });

    it("reads what a label draws in its color, as CSS inherits it, but not its background", () => {
        const d = dast([
            ["document", {}, [1]],
            [
                "label",
                { selectedStyle: sent("#D4042D", "#FF7A7A", "yellow", "") },
                [2, 3],
            ],
            ["em", {}],
            ["boolean", {}],
        ]);
        expect(describeTextStyle(d, 2)).toEqual(RED_DRAWN);
        expect(describeTextStyle(d, 3)).toEqual(RED_DRAWN);
        expect(describeTextStyle(d, 1)).toMatchObject({
            backgroundColor: "yellow",
        });
    });

    it("reads a math drawn as text by where it is drawn (textStyleWhereDrawn) first", () => {
        const d = dast([
            ["document", {}, [1]],
            [
                "function",
                {
                    selectedStyle: sent("#BE5A0E", "#FFA94D"),
                    textStyleWhereDrawn: RED,
                },
            ],
        ]);
        expect(describeTextStyle(d, 1)).toEqual(RED_DRAWN);
    });

    it("in a graph, reads a text's own style, and nothing around it", () => {
        const d = dast([
            ["document", {}, [1]],
            ["label", { selectedStyle: RED }, [2]],
            ["graph", {}, [3, 4, 5, 6]],
            ["text", { selectedStyle: BLACK }],
            ["math", { selectedStyle: RED }],
            ["point", { selectedStyle: RED }],
            ["text", {}],
        ]);
        expect(describeTextStyle(d, 3)).toEqual(PAGE);
        // A text sent no style in a graph is the page's, not its
        // container's: the board draws it on its own.
        expect(describeTextStyle(d, 6)).toEqual(PAGE);
        expect(describeTextStyle(d, 4)).toEqual(RED_DRAWN);
        expect(describeTextStyle(d, 5)).toMatch(
            /^it is drawn in a graph as a <point>: only a text/,
        );
        expect(describeTextStyle(d, 2)).toMatch(/^it is a graph/);
    });

    it("doesn't describe a control, what is in one, or a link's words", () => {
        const d = dast([
            ["document", {}, [1, 3, 5, 7, 9]],
            ["updateValue", { selectedStyle: RED }, [2]],
            ["label", { selectedStyle: RED }],
            ["textInput", {}, [4]],
            ["text", { selectedStyle: RED }],
            ["ref", {}, [6]],
            ["em", {}],
            ["ref", {}, [8]],
            ["text", { selectedStyle: RED }],
            ["ref", { createButton: true }, [10]],
            ["text", { selectedStyle: RED }],
        ]);
        expect(describeTextStyle(d, 1)).toMatch(
            /^it is drawn as an <updateValue>, which draws its words in colors of its own/,
        );
        expect(describeTextStyle(d, 2)).toMatch(
            /^it is drawn inside an <updateValue>/,
        );
        expect(describeTextStyle(d, 4)).toMatch(
            /^it is drawn inside a <textInput>/,
        );
        expect(describeTextStyle(d, 6)).toMatch(/in a link's color/);
        // A text in a link draws its own color over the link's.
        expect(describeTextStyle(d, 8)).toEqual(RED_DRAWN);
        // A <ref> drawn as a button draws its words in a button's colors.
        expect(describeTextStyle(d, 10)).toMatch(
            /^it is drawn inside a <ref>, which draws its words in colors of its own/,
        );
    });

    it("reaches a division's title, sent apart from its children, as drawn inside the division", () => {
        const d = dast([
            ["document", {}, [1]],
            ["label", { selectedStyle: RED }, [2]],
            ["division", { title: 3 }, [4]],
            ["title", {}, [5]],
            ["p", {}],
            ["text", { selectedStyle: sent("green", "#80ff80") }],
        ]);
        expect(describeTextStyle(d, 3)).toEqual(RED_DRAWN);
        expect(describeTextStyle(d, 5)).toEqual({
            ...PAGE,
            textColor: "green",
            textColorDarkMode: "#80ff80",
        });
        expect(describeTextStyle(d, 4)).toEqual(RED_DRAWN);
    });

    it("reads a footnote's content as the page's, whatever encloses it", () => {
        const d = dast([
            ["document", {}, [1]],
            ["label", { selectedStyle: RED }, [2]],
            ["footnote", {}, [3]],
            ["em", {}],
        ]);
        expect(describeTextStyle(d, 3)).toEqual(PAGE);
    });

    it("is null for what isn't drawn", () => {
        const d = dast([
            ["document", {}, [1]],
            ["p", { hidden: true }, [2]],
            ["text", { selectedStyle: RED }],
        ]);
        expect(describeTextStyle(d, 2)).toBe(null);
        expect(describeTextStyle(d, 7)).toBe(null);
    });
});

describe("describeTextStyle, in the cells core's form", () => {
    it("reads every text as the page's: the cells core sends no style for text (#2983)", () => {
        const d = dast([
            ["document", {}, [1, 3]],
            ["p", {}, [2]],
            ["text", { value: "hmm" }],
            ["graph", {}, [4]],
            ["text", { value: "g" }],
        ]);
        expect(describeTextStyle(d, 1)).toEqual(PAGE);
        expect(describeTextStyle(d, 2)).toEqual(PAGE);
        expect(describeTextStyle(d, 4)).toEqual(PAGE);
    });
});

describe("textStyleFailures", () => {
    const d = dast([
        ["document", {}, [1, 2]],
        ["p", {}],
        ["text", { selectedStyle: RED }],
    ]);

    it("compares only the fields named, a color without case", () => {
        expect(
            textStyleFailures(d, 2, {
                textColor: "#d4042d",
                backgroundColor: "none",
            }),
        ).toEqual([]);
    });

    it("names each field that differs", () => {
        expect(
            textStyleFailures(d, 1, {
                textColor: "#D4042D",
                textColorDarkMode: "white",
                backgroundColorDarkMode: "yellow",
            }),
        ).toEqual([
            'textColor is "black", expected "#D4042D"',
            'backgroundColorDarkMode is "none", expected "yellow"',
        ]);
    });

    it("says so when nothing is drawn", () => {
        expect(textStyleFailures(d, 9, { textColor: "black" })).toEqual([
            "it is not drawn (it is hidden, or inside something hidden)",
        ]);
    });
});

describe("the form of a check of a text's colors", () => {
    const withRenders = (renders: unknown) =>
        caseProblems({ name: "c", doenetML: "<p/>", expect: { renders } });

    it("takes the four fields, beside the others", () => {
        expect(
            withRenders({
                p: {
                    textColor: "#D4042D",
                    textColorDarkMode: "#FF7A7A",
                    backgroundColor: "none",
                    backgroundColorDarkMode: "none",
                },
                d: { division: "section", textColor: "black" },
            }),
        ).toEqual([]);
    });

    it("refuses one that isn't a color written as a string", () => {
        expect(
            withRenders({ p: { textColor: 3, backgroundColor: "" } }),
        ).toEqual([
            'expect: renders p: textColor is not a color, written as a string ("#D4042D", "black", "none")',
            'expect: renders p: backgroundColor is not a color, written as a string ("#D4042D", "black", "none")',
        ]);
    });
});

describe.each(CORES)("renders a text's colors on the %s core", (core) => {
    const doenetML = `
        <styleDefinition styleNumber="4" textColor="green" backgroundColor="yellow"/>
        <p name="p" styleNumber="2">hello <text name="t">hmm</text> <em name="e">x</em></p>
        <text name="t2" styleNumber="2">red</text>
        <text name="t4" styleNumber="4">bg</text>
        <section name="s"><title>T</title><p name="q">plain</p></section>
        <graph><text name="gt" styleNumber="2">g</text><point name="P">(1,2)</point></graph>`;
    const failures = async (renders: Record<string, unknown>) =>
        (await runCase({ doenetML, expect: { renders } as any }, core)).join(
            "\n",
        );
    const styled = core === "js";

    it("passes when it states what is drawn", { timeout: 60000 }, async () => {
        expect(
            await failures({
                p: { textColor: "black", backgroundColor: "none" },
                e: { textColor: "black", textColorDarkMode: "white" },
                t: styled
                    ? { textColor: "#d4042d", textColorDarkMode: "#ff7a7a" }
                    : { textColor: "black" },
                t2: styled
                    ? { textColor: "#D4042D", backgroundColor: "none" }
                    : { textColor: "black" },
                t4: styled
                    ? {
                          textColor: "green",
                          backgroundColor: "yellow",
                          backgroundColorDarkMode: "#ffff00",
                      }
                    : { backgroundColor: "none" },
                q: { textColor: "black" },
                s: { textColor: "black", division: "section" },
                gt: { textColor: styled ? "#D4042D" : "black" },
            }),
        ).toBe("");
    });

    it(
        "fails, naming what differs, when it doesn't",
        { timeout: 60000 },
        async () => {
            expect(
                await failures({
                    p: { textColor: "#D4042D" },
                    t4: { backgroundColor: "none", kind: "text" },
                    P: { textColor: "black" },
                }),
            ).toBe(
                [
                    'after the load: renders p: textColor is "black", expected "#D4042D"',
                    ...(styled
                        ? [
                              'after the load: renders t4: backgroundColor is "yellow", expected "none"',
                          ]
                        : []),
                    "after the load: renders t4: it is drawn as a text outside a graph, which has no description yet",
                    "after the load: renders P: it is drawn in a graph as a <point>: only a text, a math, a number or a label in a graph has text colors (a graphical object's are its style's)",
                ].join("\n"),
            );
        },
    );
});

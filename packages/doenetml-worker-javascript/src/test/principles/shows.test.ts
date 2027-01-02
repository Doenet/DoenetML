/**
 * The `shows` serializer (`./shows.ts`) on flat DAST written by hand: each
 * rule of `shows` in `docs/principles/README.md` ("Cases"), apart from any
 * core. The cases run it on both cores' own flat DAST.
 */
import { readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";
import {
    canonicalShows,
    latexToText,
    NOT_VALUES,
    shows,
    showsMatch,
    showsOf,
    VALUES,
} from "./shows";

type Node =
    | string
    | {
          name: string;
          props?: Record<string, unknown>;
          children?: Node[];
      }
    | {
          error: string;
          code?: string;
          children?: Node[];
      };

/** A flat DAST of `children`, each element given the next id. */
function flat(...children: Node[]): HeadlessFlatDast {
    const elements: (HeadlessFlatDastElement | HeadlessFlatDastError)[] = [];
    function add(node: Node): HeadlessFlatDastContent {
        if (typeof node === "string") return node;
        const id = elements.length;
        elements.push(null as any);
        const kids = (node.children ?? []).map(add);
        elements[id] =
            "error" in node
                ? {
                      type: "error",
                      message: node.error,
                      ...(node.code ? { code: node.code } : {}),
                      children: kids,
                      data: { id },
                  }
                : {
                      type: "element",
                      name: node.name,
                      attributes: {},
                      children: kids,
                      data: { id, props: node.props ?? {} },
                  };
        return { id };
    }
    return { type: "root", children: children.map(add), elements };
}

describe("shows", () => {
    it("shows text as written, and a value's text", () => {
        expect(
            shows(
                flat({
                    name: "p",
                    children: [
                        "a ",
                        { name: "math", props: { latex: "\\left(x\\right)" } },
                        " ",
                        { name: "text", props: { text: "t" } },
                        " ",
                        { name: "number", props: { value: 3 } },
                        " ",
                        { name: "boolean", props: { value: false } },
                    ],
                }),
            ),
        ).toBe("a (x) t 3 false");
    });

    it("shows an operator's value as a value's: a math, a boolean, a text", () => {
        expect(
            shows(
                flat({
                    name: "p",
                    children: [
                        { name: "variance", props: { latex: "1.67" } },
                        " ",
                        { name: "and", props: { value: false } },
                        " ",
                        { name: "or", props: { text: "true" } },
                        " ",
                        { name: "pluralize", props: { text: "apples" } },
                        " ",
                        { name: "derivative", props: {} },
                    ],
                }),
            ),
        ).toBe("1.67 false true apples ＿");
    });

    it("shows a function and any other element drawn as math as a value", () => {
        // What each core sends under these names (#3590): the JavaScript
        // core a function, an interval, a set of reals, a system of ODEs,
        // a variable's name (`_variableName`, an entry of a line's
        // `variables`) and the chemistry tags under their own names; the
        // cells core a line outside a graph and a substitute. Each
        // with a `latex` of the kind it sends (the JavaScript core sends `＿`
        // for a clamp or a periodic wrap function).
        const sent: [string, string][] = [
            ["function", "x^{2}"],
            ["piecewiseFunction", "x"],
            ["clampFunction", "\\_\\_"],
            ["wrapFunctionPeriodic", "x"],
            ["interval", "\\left( 1, 2 \\right]"],
            ["subsetOfReals", "\\left\\{ 5 \\right\\}"],
            ["line", "0 = -x + y"],
            ["substitute", "y + 1"],
            ["odeSystem", "x(0) &= 0"],
            ["rightHandSide", "x^{2}"],
            ["_variableName", "t"],
            ["atom", "\\text{H}"],
            ["ion", "\\text{Na}^+"],
            ["ionicCompound", "\\text{Na} \\text{Cl}"],
            ["electronConfiguration", "1 s^{2}"],
        ];
        expect(
            sent.map(([name, latex]) =>
                shows(flat({ name, props: { latex }, children: ["kept"] })),
            ),
        ).toEqual([
            "x^{2}",
            "x",
            "＿",
            "x",
            "( 1, 2 ]",
            "\\{ 5 \\}",
            "0 = -x + y",
            "y + 1",
            "x(0) &= 0",
            "x^{2}",
            "t",
            "\\text{H}",
            "\\text{Na}^+",
            "\\text{Na} \\text{Cl}",
            "1 s^{2}",
        ]);
        // Sent with nothing to draw, as the cells core sends a function in
        // text (#3645): a blank.
        expect(shows(flat({ name: "function", props: {} }))).toBe("＿");
    });

    it("shows a blank as ＿: a value with nothing to draw, a missing reference, a LaTeX blank", () => {
        expect(
            shows(
                flat(
                    { name: "math", props: {} },
                    { name: "_missing" },
                    { name: "math", props: { latex: "1+\\_\\_\\_" } },
                ),
            ),
        ).toBe("＿＿1+＿");
        expect(latexToText("1 + \\_\\_")).toBe("1 + ＿");
    });

    it("reads the JavaScript core's blank in typeset math as ＿, of any width, alone or in \\text{}", () => {
        // An empty input written in typeset math: the JavaScript core's
        // LaTeX (`MATH_BLANK_LATEX`), where the cells core writes ＿.
        expect(latexToText("x = \\underline{\\hspace{2em}} + 3")).toBe(
            "x = ＿ + 3",
        );
        expect(latexToText("x = ＿ + 3")).toBe("x = ＿ + 3");
        expect(latexToText("\\underline{\\hspace{3em}}")).toBe("＿");
        expect(latexToText("\\underline{ \\hspace{1.5cm} }")).toBe("＿");
        // Alone in \\text{}: the JavaScript core's form and the cells
        // core's both read ＿.
        expect(latexToText("\\text{ \\underline{\\hspace{2em}} }")).toBe("＿");
        expect(latexToText("\\text{ ＿ }")).toBe("＿");
        // A brace around it that isn't `\text{}`'s stays.
        expect(latexToText("\\frac{\\underline{\\hspace{2em}}}{2}")).toBe(
            "\\frac{＿}{2}",
        );
        // An underline of anything else is not a blank.
        expect(latexToText("\\underline{x}")).toBe("\\underline{x}");
    });

    it("shows a button's label: its label child, or, with none, its label prop, math in \\( \\) read as math", () => {
        // The JavaScript core's form: a `<label>` child.
        expect(
            shows(
                flat({
                    name: "updateValue",
                    props: { label: "Go", labelHasLatex: false },
                    children: [{ name: "label", children: ["Go"] }],
                }),
            ),
        ).toBe("Go");
        // The cells core's form: a prop only.
        expect(
            shows(
                flat({
                    name: "callAction",
                    props: { label: "Adjust graph axes to fit" },
                }),
            ),
        ).toBe("Adjust graph axes to fit");
        expect(
            shows(
                flat({
                    name: "triggerSet",
                    props: { label: "Go \\(x^2\\) now", labelHasLatex: true },
                }),
            ),
        ).toBe("Go x^2 now");
        // Drawn as written when it isn't said to hold math.
        expect(
            shows(
                flat({
                    name: "callAction",
                    props: { label: "Go \\(x^2\\) now", labelHasLatex: false },
                }),
            ),
        ).toBe("Go \\(x^2\\) now");
        // No label; and a label prop on what isn't a button isn't drawn.
        expect(shows(flat({ name: "updateValue", props: { label: "" } }))).toBe(
            "",
        );
        expect(shows(flat({ name: "p", props: { label: "x" } }))).toBe("");
    });

    it("shows a slider's label: its label child, or, with no children, its label prop, math in \\( \\) read as math", () => {
        // The JavaScript core's form: a `<label>` child, with the same
        // label in props, shown once.
        expect(
            shows(
                flat({
                    name: "slider",
                    props: { label: "Speed", labelHasLatex: false },
                    children: [{ name: "label", children: ["Speed"] }],
                }),
            ),
        ).toBe("Speed");
        expect(
            shows(
                flat({
                    name: "slider",
                    props: { label: "Rate \\(x^2\\)", labelHasLatex: true },
                    children: [
                        {
                            name: "label",
                            children: [
                                "Rate ",
                                { name: "m", props: { latex: "x^2" } },
                            ],
                        },
                    ],
                }),
            ),
        ).toBe("Rate x^2");
        // The cells core's form: no children, the label in props (and the
        // label element named by `labelElementId`, drawn by the page).
        expect(
            shows(
                flat({
                    name: "slider",
                    props: {
                        label: "Speed",
                        labelHasLatex: false,
                        labelElementId: 2,
                    },
                }),
            ),
        ).toBe("Speed");
        expect(
            shows(
                flat({
                    name: "slider",
                    props: {
                        label: "Rate \\(x^2\\)",
                        labelHasLatex: true,
                        labelElementId: 2,
                    },
                }),
            ),
        ).toBe("Rate x^2");
        // With the element it names, its markup (inheritance.md, "the label
        // of an input, a point, a button, a slider and an answer…").
        const marked = flat({
            name: "div",
            children: [
                {
                    name: "slider",
                    props: { label: "S “D”", labelElementId: 2 },
                },
            ],
        });
        marked.elements[2] = {
            type: "element",
            name: "label",
            attributes: {},
            children: ["S ", "<D>"],
            data: { id: 2 },
        } as (typeof marked.elements)[number];
        expect(shows(marked)).toBe("S <D>");
        // Drawn as written when it isn't said to hold math; no label.
        expect(
            shows(
                flat({
                    name: "slider",
                    props: { label: "Rate \\(x^2\\)", labelHasLatex: false },
                }),
            ),
        ).toBe("Rate \\(x^2\\)");
        expect(shows(flat({ name: "slider", props: { label: "" } }))).toBe("");
        expect(shows(flat({ name: "slider" }))).toBe("");
    });

    it("shows a label with nothing in its children by its value, math in \\( \\) read as math", () => {
        // The JavaScript core's `$l.value` in a `<p>`: a new label with no
        // children, which its renderer draws from its value.
        expect(
            shows(
                flat({
                    name: "label",
                    props: { value: "Area \\(x^2\\) is big", hasLatex: true },
                }),
            ),
        ).toBe("Area x^2 is big");
        expect(
            shows(
                flat({
                    name: "label",
                    props: { value: "hello", hasLatex: false },
                }),
            ),
        ).toBe("hello");
        // A label with children draws them, not its value.
        expect(
            shows(
                flat({
                    name: "label",
                    props: { value: "from value", hasLatex: false },
                    children: ["from children"],
                }),
            ),
        ).toBe("from children");
    });

    it("shows a title an element names by its id first, unless it is a child", () => {
        // The title element (0), then a division naming it (1), with a
        // paragraph (2).
        const d = flat(
            { name: "title", children: ["Intro"] },
            {
                name: "division",
                props: { title: 0 },
                children: [{ name: "p", children: ["a"] }],
            },
        );
        expect(showsOf(d, 1)).toBe("Introa");
        // A title among the children (the JavaScript core's `<part>`) is
        // drawn once, where it is.
        const part = flat({
            name: "part",
            props: { title: "Part" },
            children: [{ name: "title", children: ["Part"] }, "a"],
        });
        expect(shows(part)).toBe("Parta");
        const child = flat({
            name: "division",
            props: { title: 1 },
            children: [{ name: "title", children: ["T"] }, "a"],
        });
        expect(shows(child)).toBe("Ta");
    });

    it("shows the characters an entity draws, and quotes around a q and an sq", () => {
        const d = flat({
            name: "p",
            children: [
                "a",
                { name: "mdash" },
                "b",
                { name: "ndash" },
                "c",
                { name: "ellipsis" },
                { name: "br" },
                { name: "lq" },
                "d",
                { name: "rq" },
                { name: "lsq" },
                "e",
                { name: "rsq" },
                { name: "q", children: ["f"] },
                { name: "sq", children: ["g"] },
            ],
        });
        expect(shows(d)).toBe("a—b–c…\n“d”‘e’“f”‘g’");
        const space = flat({
            name: "p",
            children: ["a", { name: "nbsp" }, "b"],
        });
        expect(shows(space)).toBe("a\u00a0b");
    });

    it("shows a closed hint's title only, and an open one's content too, its title named either way", () => {
        // The cells core names the title by `title`.
        const cells = (open: boolean) =>
            flat({
                name: "hint",
                props: { open, title: 1 },
                children: [{ name: "title", children: ["T"] }, "body"],
            });
        expect(shows(cells(false))).toBe("T");
        expect(shows(cells(true))).toBe("Tbody");
        // The JavaScript core names it by `titleChildName`, with `title`
        // its text.
        const js = flat({
            name: "hint",
            props: { open: false, title: "T", titleChildName: 1 },
            children: [{ name: "title", children: ["T"] }, "body"],
        });
        expect(shows(js)).toBe("T");
        // Open, its title first, wherever it is written.
        const late = flat({
            name: "hint",
            props: { open: true, title: "T", titleChildName: 1 },
            children: ["body", { name: "title", children: ["T"] }],
        });
        expect(shows(late)).toBe("Tbody");
        // Hidden by the host, nothing.
        const hidden = flat({
            name: "hint",
            props: { open: true, showHints: false, title: 1 },
            children: [{ name: "title", children: ["T"] }, "body"],
        });
        expect(shows(hidden)).toBe("");
    });

    it("shows a closed collapsible division's title only, and a closed solution nothing", () => {
        const division = (open: boolean) =>
            flat({
                name: "division",
                props: { collapsible: true, open, title: 1 },
                children: [{ name: "title", children: ["C"] }, "body"],
            });
        // The title is sent apart (`title`), so drawn first; the child
        // title is the same element.
        expect(shows(division(false))).toBe("C");
        // The JavaScript core's own form (an `<aside>`, a collapsible
        // `<problem>`): its title child named by `titleChildName`.
        const aside = flat({
            name: "aside",
            props: {
                collapsible: true,
                open: false,
                title: "Aside 1",
                titleChildName: 1,
            },
            children: [{ name: "title", children: ["C"] }, "body"],
        });
        expect(shows(aside)).toBe("C");
        // Not collapsible, it is drawn open whatever `open` says.
        const notCollapsible = flat({
            name: "division",
            props: { collapsible: false, open: false },
            children: ["body"],
        });
        expect(shows(notCollapsible)).toBe("body");
        for (const name of ["solution", "givenAnswer"]) {
            const solution = (open: boolean) =>
                flat({ name, props: { open }, children: ["s"] });
            expect(shows(solution(false))).toBe("");
            expect(shows(solution(true))).toBe("s");
        }
        // A closed hint with no title shows nothing.
        const untitled = flat({
            name: "hint",
            props: { open: false },
            children: ["body"],
        });
        expect(shows(untitled)).toBe("");
    });

    it("drops \\left and \\right as delimiter sizing, and keeps the arrows", () => {
        expect(latexToText("\\left(x\\right) \\left\\{y\\right\\}")).toBe(
            "(x) \\{y\\}",
        );
        expect(
            latexToText(
                "a \\rightarrow b, a \\leftarrow b, a \\leftrightarrow b",
            ),
        ).toBe("a \\rightarrow b, a \\leftarrow b, a \\leftrightarrow b");
    });

    it("shows an input's value in brackets, an empty one as []", () => {
        expect(
            shows(
                flat(
                    { name: "mathInput", props: { rawRendererValue: "x^2" } },
                    { name: "mathInput", props: { rawRendererValue: "" } },
                    { name: "textInput", props: { immediateValue: "hi" } },
                    { name: "booleanInput", props: { value: true } },
                    { name: "mathInput", props: { text: "＿" } },
                ),
            ),
        ).toBe("[x^2][][hi][true][]");
    });

    it("shows a choice input's selected choices, in the order sent, and not its choices", () => {
        const choiceInput = (selectedIndices: number[]) => ({
            name: "choiceInput",
            props: {
                choiceTexts: ["cat", " dog ", "bird"],
                selectedIndices,
            },
            children: [
                { name: "choice", children: ["cat"] },
                { name: "choice", children: [" dog "] },
                { name: "choice", children: ["bird"] },
            ],
        });
        expect(
            shows(flat(choiceInput([]), choiceInput([2]), choiceInput([3, 1]))),
        ).toBe("[][dog][bird, cat]");
    });

    it("shows a pretzel's problems in the order drawn, from its children or from the places it names", () => {
        const p = (text: string): Node => ({ name: "p", children: [text] });
        const text = "A2[1]P1A1[]P2";
        expect(
            shows(
                flat({
                    name: "pretzel",
                    children: [
                        p("A2"),
                        { name: "textInput", props: { text: "1" } },
                        p("P1"),
                        p("A1"),
                        { name: "textInput", props: { text: "" } },
                        p("P2"),
                    ],
                }),
            ),
        ).toBe(text);
        // The elements `places` names, by id, sent apart from the pretzel's
        // children: the `<setup>` is element 0.
        const doc = flat(
            {
                name: "setup",
                children: [
                    p("P1"),
                    { name: "_pretzelResponse", props: { value: "1" } },
                    p("A1"),
                    { name: "_pretzelResponse", props: { value: "" } },
                    p("A2"),
                ],
            },
            {
                name: "pretzel",
                props: {
                    places: [
                        { answer: 5, response: 2, statement: 1 },
                        { answer: 3, response: 4, statement: null },
                    ],
                },
            },
        );
        expect(shows(doc)).toBe("A2[1]P1A1[]");
        // What is in a place is drawn, so a case can check it by its name.
        expect(showsOf(doc, 1)).toBe("P1");
    });

    it("shows a displayDoenetML's DoenetML as its text", () => {
        expect(
            shows(
                flat({
                    name: "displayDoenetML",
                    props: { text: "<math>1/3</math> $f" },
                }),
            ),
        ).toBe("<math>1/3</math> $f");
    });

    it("shows a feedback's feedbackText before its children, and only its children without one", () => {
        expect(
            shows(
                flat(
                    {
                        name: "feedback",
                        props: { feedbackText: "Good job!" },
                    },
                    {
                        name: "feedback",
                        props: { feedbackText: "Close." },
                        children: [{ name: "p", children: ["more"] }],
                    },
                    {
                        name: "feedback",
                        children: [{ name: "p", children: ["only"] }],
                    },
                    { name: "p", props: { feedbackText: "not a feedback" } },
                ),
            ),
        ).toBe("Good job!Close.moreonly");
    });

    it("shows a graph and an answer as one piece, with the boxes inside them after", () => {
        expect(
            shows(
                flat(
                    {
                        name: "graph",
                        children: [
                            { name: "point", props: { latex: "(1,2)" } },
                            { error: "bad", code: "doenet-e0002" },
                        ],
                    },
                    {
                        name: "answer",
                        children: [{ name: "mathInput" }],
                    },
                ),
            ),
        ).toBe("[graph: point]⟦e0002⟧[answer]");
    });

    it("lists the kinds a graph draws, in order, through a list's wrapper, leaving out what is hidden", () => {
        expect(
            shows(
                flat(
                    {
                        name: "graph",
                        children: [
                            " ",
                            { name: "point" },
                            { name: "point", props: { hidden: true } },
                            {
                                name: "asList",
                                children: [
                                    { name: "point" },
                                    { name: "point" },
                                ],
                            },
                            { name: "circle" },
                        ],
                    },
                    { name: "graph" },
                ),
            ),
        ).toBe("[graph: point, point, point, circle][graph:]");
    });

    it("shows a box in its place, and a box inside a value right after the value", () => {
        expect(
            shows(
                flat(
                    {
                        name: "p",
                        children: [
                            "a ",
                            { error: "bad", code: "doenet-e0002" },
                            " b",
                        ],
                    },
                    {
                        name: "math",
                        props: { latex: "1+\\_\\_" },
                        children: [{ error: "missing" }],
                    },
                ),
            ),
        ).toBe("a ⟦e0002⟧ b1+＿⟦⟧");
    });

    it("draws no box of its own for an error that only keeps its children, or an `_error` that hides its message", () => {
        expect(
            shows(
                flat(
                    { error: "", children: ["kept"] },
                    {
                        name: "_error",
                        props: { showMessage: false },
                        children: [{ error: "inner", code: "e0104" }],
                    },
                    { name: "_error", props: { code: "doenet-e0005" } },
                ),
            ),
        ).toBe("kept⟦e0104⟧⟦e0005⟧");
    });

    it("shows nothing for what is not drawn, but a box beside it still shows", () => {
        expect(
            shows(
                flat(
                    { name: "setup", children: ["x"] },
                    {
                        name: "p",
                        props: { hidden: true },
                        children: ["hidden", { error: "inside" }],
                    },
                    { error: "after", code: "doenet-e0002" },
                    { name: "text", props: { text: "c", hidden: true } },
                ),
            ),
        ).toBe("⟦e0002⟧");
    });

    it("shows a list the JavaScript core wraps (`asList`) with `, ` between its children, as its renderer draws it", () => {
        expect(
            shows(
                flat({
                    name: "p",
                    children: [
                        {
                            name: "asList",
                            children: [
                                { name: "number", props: { value: 1 } },
                                { name: "number", props: { value: 2 } },
                                { name: "number", props: { value: 3 } },
                            ],
                        },
                    ],
                }),
            ),
        ).toBe("1, 2, 3");
        // An item that is more than one element shows as one item, and a
        // child that draws nothing still takes its comma, as in
        // `as-list.tsx`.
        expect(
            shows(
                flat({
                    name: "asList",
                    children: [
                        {
                            name: "_fragment",
                            children: [
                                "|",
                                { name: "number", props: { value: 5 } },
                            ],
                        },
                        { name: "text", props: { text: "x", hidden: true } },
                        { name: "text", props: { text: "y" } },
                    ],
                }),
            ),
        ).toBe("|5, , y");
    });

    it("shows a figure's content, then its name and caption", () => {
        // A caption sent among the children is drawn once, after the
        // content.
        const d = flat({
            name: "figure",
            props: { captionChild: 2, figureNamePrefix: "Figure 1: " },
            children: [
                { name: "p", children: ["content"] },
                { name: "caption", children: ["Cap"] },
            ],
        });
        expect(shows(d)).toBe("contentFigure 1: Cap");
        const bare = flat({
            name: "figure",
            props: {
                captionChild: null,
                figureName: "Figure 2",
                caption: null,
            },
            children: ["x"],
        });
        expect(shows(bare)).toBe("xFigure 2");
        const suppressed = flat({
            name: "figure",
            props: {
                suppressFigureNameInCaption: true,
                figureName: "Figure 3",
                caption: "plain",
            },
            children: ["y"],
        });
        expect(shows(suppressed)).toBe("yplain");
    });

    it("shows a footnote as its marker, its text left out", () => {
        const d = flat({
            name: "p",
            children: [
                "a",
                {
                    name: "footnote",
                    props: { footnoteTag: "2", text: "Note" },
                    children: ["Note"],
                },
            ],
        });
        expect(shows(d)).toBe("a[2]");
        const untagged = flat({ name: "footnote", props: {} });
        expect(shows(untagged)).toBe("[*]");
    });

    it("shows a ref's content, else its link text, else nothing", () => {
        const withContent = flat({
            name: "ref",
            props: { linkText: "Section 1" },
            children: ["see"],
        });
        expect(shows(withContent)).toBe("see");
        const empty = flat({ name: "ref", props: { linkText: "Section 1" } });
        expect(shows(empty)).toBe("Section 1");
        const noText = flat({ name: "ref", props: {} });
        expect(shows(noText)).toBe("");
    });

    it("leaves a graph's description out of the kinds it draws", () => {
        const d = flat({
            name: "graph",
            children: [{ name: "description", children: ["hidden"] }],
        });
        expect(shows(d)).toBe("[graph:]");
    });

    it("shows nothing of a description an image draws closed, and a stray one as written", () => {
        const d = flat({
            name: "image",
            children: [{ name: "description", children: ["hidden"] }],
        });
        expect(shows(d)).toBe("");
        const stray = flat({
            name: "p",
            children: ["a", { name: "description", children: ["b"] }],
        });
        expect(shows(stray)).toBe("ab");
    });

    it("keeps a no-break space when comparing, unlike other whitespace", () => {
        const none = new Map<string, string>();
        expect(showsMatch("a\u00a0b", "a\u00a0b", none)).toBe(true);
        expect(showsMatch("a\u00a0b", "a b", none)).toBe(false);
        expect(showsMatch("a\u00a0b", "ab", none)).toBe(false);
        expect(showsMatch("a b", "ab", none)).toBe(true);
    });

    it("ignores braces around one letter after words in typeset math, and no others", () => {
        const none = new Map<string, string>();
        const line = (t: string) => `\\text{if } ${t} < x`;
        expect(showsMatch(line("s"), line("{s}"), none)).toBe(true);
        expect(showsMatch(line("s"), line("{t}"), none)).toBe(false);
        expect(showsMatch(line("s"), line("\\{s\\}"), none)).toBe(false);
        expect(showsMatch("a", "{a}", none)).toBe(false);
    });

    it("compares without whitespace, with commas, and every box as ⟦⟧", () => {
        expect(canonicalShows("1, 2,  3 [0] ＿ ⟦e0104⟧")).toBe(
            canonicalShows("1,2,3[0]＿⟦⟧"),
        );
        expect(canonicalShows("1, 2, 3")).not.toBe(canonicalShows("1 2 3"));
        expect(showsMatch("1, 23", "12, 3", new Map())).toBe(false);
        expect(showsMatch("(1, 23)", "( 1,23 )", new Map())).toBe(true);
        expect(canonicalShows("a ⟦e0002⟧ b")).not.toBe(canonicalShows("a b"));
    });
});

describe("showsOf", () => {
    // Each element's id, and its `data.id`, is its place in the order
    // written: the first `p` is 0.
    const doc = flat(
        {
            name: "p",
            children: [
                "a ",
                { name: "math", props: { latex: "x+1" } },
                { name: "text", props: { text: "gone", hidden: true } },
            ],
        },
        { name: "setup", children: [{ name: "text", props: { text: "s" } }] },
        {
            name: "graph",
            children: [{ name: "point", props: { latex: "(1,2)" } }],
        },
        {
            name: "p",
            props: { hidden: true },
            children: [{ name: "text", props: { text: "h" } }],
        },
    );

    it("shows what one drawn component shows, read as the document is", () => {
        expect(shows(doc)).toBe("a x+1[graph: point]");
        expect(showsOf(doc, 0)).toBe("a x+1");
        expect(showsOf(doc, 1)).toBe("x+1");
        // Inside a graph, drawn as one piece in the document.
        expect(showsOf(doc, 6)).toBe("(1,2)");
    });

    it("gives null for a component not drawn: hidden, in a setup or in something hidden, or with no element", () => {
        expect(showsOf(doc, 2)).toBe(null);
        expect(showsOf(doc, 4)).toBe(null);
        expect(showsOf(doc, 8)).toBe(null);
        expect(showsOf(doc, 99)).toBe(null);
    });
});

describe("showsMatch", () => {
    it("stands «a» for any text, the same wherever it appears, and keeps it bound", () => {
        const bound = new Map<string, string>();
        expect(showsMatch("«a» |«a»|", "595 |595|", bound)).toBe(true);
        expect(bound.get("a")).toBe("595");
        expect(showsMatch("x «a»", "x 595", bound)).toBe(true);
        expect(showsMatch("x «a»", "x 596", bound)).toBe(false);
        expect(showsMatch("«b» |«b»|", "1 |2|", new Map())).toBe(false);
        expect(showsMatch("\\frac{x}{2}", "\\frac{x}{2}", new Map())).toBe(
            true,
        );
        expect(showsMatch("(«a», «b») |«b»|", "( 3, 4 )|4|", new Map())).toBe(
            true,
        );
    });

    it("stands «≠a» for any text but the one «a» stands for, and binds nothing", () => {
        const bound = new Map<string, string>([["a", "595"]]);
        expect(showsMatch("x «≠a»", "x 596", bound)).toBe(true);
        expect(showsMatch("x «≠a»", "x 595", bound)).toBe(false);
        // A text that only starts or ends like «a»'s differs.
        expect(showsMatch("x «≠a»", "x 5951", bound)).toBe(true);
        expect(showsMatch("x «≠a»", "x 59", bound)).toBe(true);
        expect([...bound.keys()]).toEqual(["a"]);
        // «a» bound earlier in the same text.
        expect(showsMatch("«b» |«≠b»|", "1, 2 |1, 3|", new Map())).toBe(true);
        expect(showsMatch("«b» |«≠b»|", "1, 2 |1, 2|", new Map())).toBe(false);
        // Several, each against its own name.
        const two = new Map([
            ["a", "1"],
            ["b", "2"],
        ]);
        expect(showsMatch("«≠a» «≠b»", "2 1", two)).toBe(true);
        expect(showsMatch("«≠a» «≠b»", "2 2", two)).toBe(false);
        // Whatever split of the text makes it differ: `«≠a»` is `1` here,
        // and `«b»` the rest.
        expect(
            showsMatch("«≠a», «b»", "1, 2, 3", new Map([["a", "1,2"]])),
        ).toBe(true);
        expect(showsMatch("«b», «≠b»", "1, 2, 1, 2", new Map())).toBe(true);
        expect(showsMatch("«c», «≠c»", "1, 1", new Map())).toBe(false);
        expect(showsMatch("«≠a»", "1, 2", new Map([["a", "1,2"]]))).toBe(false);
    });

    it("keeps the comma rules of «a» for «≠a»: its text keeps its commas, and never starts or ends with one", () => {
        const bound = new Map<string, string>([["a", "1, 2"]]);
        expect(showsMatch("|«≠a»|", "|1, 3|", bound)).toBe(true);
        expect(showsMatch("|«≠a»|", "|1, 2|", bound)).toBe(false);
        // A comma written next to it is checked, not taken into it.
        expect(showsMatch("|«≠a», |", "|5, |", bound)).toBe(true);
        expect(showsMatch("|«≠a», |", "|, 5, |", bound)).toBe(false);
        expect(showsMatch("|«≠a»|", "|5,|", bound)).toBe(false);
    });

    it("throws for «≠a» when nothing before it binds «a»", () => {
        expect(() => showsMatch("«≠a»", "1", new Map())).toThrow(
            "«≠a» names «a», which nothing before it binds",
        );
        // «a» written after it doesn't bind it in time.
        expect(() => showsMatch("«≠a» «a»", "1 2", new Map())).toThrow(
            "«≠a» names «a», which nothing before it binds",
        );
    });

    it("matches any graph with [graph], and a graph's listing exactly", () => {
        const bound = new Map<string, string>();
        expect(showsMatch("[graph]", "[graph: point, circle]", bound)).toBe(
            true,
        );
        expect(showsMatch("[graph]", "[graph:]", bound)).toBe(true);
        expect(
            showsMatch("[graph] [graph] 1", "[graph: point][graph:]1", bound),
        ).toBe(true);
        expect(showsMatch("[graph]⟦⟧", "[graph: point]⟦e0002⟧", bound)).toBe(
            true,
        );
        expect(showsMatch("[graph]", "[answer]", bound)).toBe(false);
        expect(
            showsMatch(
                "[graph: point, circle]",
                "[graph: point, circle]",
                bound,
            ),
        ).toBe(true);
        expect(
            showsMatch("[graph: point]", "[graph: point, circle]", bound),
        ).toBe(false);
        expect(showsMatch("[graph: ]", "[graph:]", bound)).toBe(true);
        expect(showsMatch("[graph] «a»", "[graph: point] 7", bound)).toBe(true);
        expect(bound.get("a")).toBe("7");
    });

    it("binds «a» to text with its commas, and compares it with them", () => {
        const bound = new Map<string, string>();
        expect(showsMatch("[«a»] |«a»|", "[1, 2] |1, 2|", bound)).toBe(true);
        expect(bound.get("a")).toBe("1,2");
        expect(showsMatch("x «a»", "x 1, 2", bound)).toBe(true);
        expect(showsMatch("x «a»", "x 12", bound)).toBe(false);
        expect(showsMatch("[«b»] |«b»|", "[1, 2] |12|", new Map())).toBe(false);
    });

    it("never binds «a» to text starting or ending with a comma", () => {
        expect(showsMatch("|«a», |«b»", "|5, |7", new Map())).toBe(true);
        expect(showsMatch("|«a», |«b»", "|, 5, |, 7", new Map())).toBe(false);
        expect(showsMatch("«a» x", "5, x", new Map())).toBe(false);
        expect(showsMatch("x «a»", "x 1, 2", new Map())).toBe(true);
    });
});

describe("the values `shows` reads", () => {
    /** The elements the prototype's renderer map draws in text as a value:
     * a math (`M`), a number, a boolean, a text, a formatted value (`TextValue`), an angle or a point, or one
     * of their props (`showAttrOnly`), read from its source. */
    function drawnAsValues(): Set<string> {
        const source = readFileSync(
            path.resolve(
                import.meta.dirname,
                "../../../../doenetml/src/renderers/renderers.ts",
            ),
            "utf8",
        );
        const start = source.indexOf("export const TEXT_MODE_COMPONENTS");
        const end = source.indexOf("\n};", start);
        expect(start).toBeGreaterThan(-1);
        const map = source.slice(start, end);
        const names = new Set<string>();
        // An entry is `name: { ..., component: M, ... }`, on one line or
        // several and with `component` anywhere in it, or
        // `name: showAttrOnly(...)`.
        const entry =
            /^\s*(\w+):\s*(?:\{[^{}]*?\bcomponent:\s*(M|Number|Boolean|Text|TextValue|Angle|PointInText)\b|showAttrOnly\()/gm;
        for (const [, name] of map.matchAll(entry)) names.add(name);
        return names;
    }

    it("reads every element the renderer map draws as a value, or lists why not", () => {
        const drawn = drawnAsValues();
        // The map is read: these are drawn as values in it.
        for (const name of ["math", "function", "intComma", "boolean"])
            expect(drawn).toContain(name);
        const unread = [...drawn].filter(
            (name) => !VALUES.has(name) && !NOT_VALUES.has(name),
        );
        expect(unread).toEqual([]);
        // An element listed as not a value is drawn as one, and not read.
        for (const name of NOT_VALUES.keys()) {
            expect(drawn).toContain(name);
            expect(VALUES.has(name)).toBe(false);
        }
    });
});

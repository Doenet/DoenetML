/**
 * The `shows` serializer (`./shows.ts`) on flat DAST written by hand: each
 * rule of `shows` in `docs/principles/cases/README.md`, apart from any core.
 * The cases run it on both cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";
import { canonicalShows, latexToText, shows, showsMatch } from "./shows";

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
        ).toBe("[graph]⟦e0002⟧[answer]");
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

    it("compares without whitespace or commas, and every box as ⟦⟧", () => {
        expect(canonicalShows("1, 2,  3 [0] ＿ ⟦e0104⟧")).toBe(
            canonicalShows("123[0]＿⟦⟧"),
        );
        expect(canonicalShows("a ⟦e0002⟧ b")).not.toBe(canonicalShows("a b"));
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
});

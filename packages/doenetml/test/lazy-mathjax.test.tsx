// @vitest-environment jsdom
/**
 * The document's MathJax (`src/lazy-mathjax.tsx`): loaded during the render
 * for a source that may typeset, as `@doenet/utils`' `MathJaxContext` loads
 * it, and otherwise only once something waits on it; and which sources may
 * typeset (`mayTypesetMath`).
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { MathJaxBaseContext } from "better-react-mathjax";
import { afterEach, describe, expect, it, vi } from "vitest";

const engine = { startup: { promise: Promise.resolve() } };
vi.mock("@doenet/utils/mathjax", async (original) => ({
    ...(await original<object>()),
    loadMathJax: vi.fn(() => Promise.resolve(engine)),
}));
const { loadMathJax } = await import("@doenet/utils/mathjax");
const {
    LazyMathJaxContext,
    mayTypesetMath,
    preloadMathJaxForDast,
    dastMayTypeset,
} = await import("../src/lazy-mathjax");
const { normalizeDocumentDast, lezerToDast } = await import("@doenet/parser");

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

afterEach(() => vi.mocked(loadMathJax).mockClear());

function mount(eager: boolean, child?: React.ReactNode) {
    const root = createRoot(document.createElement("div"));
    act(() =>
        root.render(
            <LazyMathJaxContext config={{}} eager={eager}>
                {child}
            </LazyMathJaxContext>,
        ),
    );
    return root;
}

describe("the document's MathJax", () => {
    it("loads during the render for a source that may typeset", () => {
        const root = mount(true);
        expect(loadMathJax).toHaveBeenCalledTimes(1);
        act(() => root.unmount());
    });

    it("loads for another source only once something waits on it, and once", async () => {
        let context: React.ContextType<typeof MathJaxBaseContext>;
        function Reader() {
            context = React.useContext(MathJaxBaseContext);
            return null;
        }
        const root = mount(false, <Reader />);
        expect(loadMathJax).not.toHaveBeenCalled();
        await expect(context!.promise).resolves.toBe(engine);
        await context!.promise.then(() => {});
        expect(loadMathJax).toHaveBeenCalledTimes(1);
        act(() => root.unmount());
    });
});

describe("an expanded DAST", () => {
    it("starts MathJax for a drawn document when it holds math its source doesn't name", () => {
        const root = mount(false);
        preloadMathJaxForDast(
            normalizeDocumentDast(
                lezerToDast("<section><p>Text</p></section>"),
            ),
        );
        expect(loadMathJax).not.toHaveBeenCalled();
        preloadMathJaxForDast(
            normalizeDocumentDast(
                lezerToDast("<section><p><m>x</m></p></section>"),
            ),
        );
        expect(loadMathJax).toHaveBeenCalledTimes(1);
        act(() => root.unmount());
    });
});

describe("which sources may typeset", () => {
    it("is one naming math, a math renderer's tag, a graph or an answer", () => {
        for (const source of [
            "<p><m>x^2</m></p>",
            "<math>x+1</math>",
            "<p><point>(1,2)</point></p>",
            "<function>x^2</function>",
            "<mathInput/>",
            "<choiceInput><choice>a</choice></choiceInput>",
            "<graph/>",
            "<answer>x</answer>",
            "<matrixInput/>",
            "<codeEditor/>",
            "<P><M>x</M></P>",
        ]) {
            expect(mayTypesetMath(source), source).toBe(true);
        }
    });

    it("is not one of text alone, nor a word that only starts like a tag", () => {
        for (const source of [
            "<section><title>Hi</title><p>Some <em>text</em>.</p></section>",
            "<p><mathy/> math m</p>",
        ]) {
            expect(mayTypesetMath(source), source).toBe(false);
        }
    });

    it("counts a number or an integer only with renderAsMath written, which typesets it", () => {
        for (const source of [
            "<p><number renderAsMath>pi</number></p>",
            '<integer name="k" renderasmath="true">3</integer>',
        ]) {
            expect(mayTypesetMath(source), source).toBe(true);
        }
        for (const source of [
            "<p><number>3</number> and <integer>4</integer></p>",
            '<p><number name="renderAsMath">3</number></p>',
        ]) {
            expect(mayTypesetMath(source), source).toBe(false);
        }
    });
});

describe("an expanded DAST's numbers", () => {
    it("may typeset only with renderAsMath written", () => {
        const dast = (source: string) =>
            normalizeDocumentDast(lezerToDast(source));
        expect(dastMayTypeset(dast("<p><number>3</number></p>"))).toBe(false);
        expect(
            dastMayTypeset(dast("<p><number renderAsMath>3</number></p>")),
        ).toBe(true);
    });
});

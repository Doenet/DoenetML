// @vitest-environment jsdom
/**
 * `useVariantIndex` (`src/use-variant-index.ts`): `DoenetViewer`'s rule
 * for the variant to load when none is requested (#3996).
 */
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it } from "vitest";
import { useVariantIndex } from "../src/use-variant-index";

(
    globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

/** Renders `hook` in a component and gives its latest result. */
function renderHook<P, R>(
    hook: (props: P) => R,
    options?: { initialProps: P },
) {
    const result = { current: undefined as R };
    function Probe(props: { p: P }) {
        result.current = hook(props.p);
        return null;
    }
    const root = createRoot(document.createElement("div"));
    const rerender = (p: P) =>
        act(() => root.render(React.createElement(Probe, { p })));
    rerender(options?.initialProps as P);
    return { result, rerender };
}

describe("useVariantIndex", () => {
    it("rounds a requested index, and gives 1 for a non-number", () => {
        expect(
            renderHook(() => useVariantIndex(2.6, "<p/>", "a", undefined))
                .result.current,
        ).toBe(3);
        expect(
            renderHook(() => useVariantIndex(NaN, "<p/>", "a", undefined))
                .result.current,
        ).toBe(1);
    });

    it("picks at random in 1 to 1,000,000 when none is requested", () => {
        const pick = (r: number) =>
            renderHook(() =>
                useVariantIndex(undefined, "<p/>", "a", undefined, () => r),
            ).result.current;
        expect(pick(0)).toBe(1);
        expect(pick(0.5)).toBe(500001);
        expect(pick(0.9999999)).toBe(1000000);
        const picks = new Set(
            Array.from(
                { length: 5 },
                () =>
                    renderHook(() =>
                        useVariantIndex(undefined, "<p/>", "a", "u"),
                    ).result.current,
            ),
        );
        expect(picks.size).toBeGreaterThan(1);
    });

    it("keeps its pick across rerenders until doenetML, activityId or userId changes", () => {
        let r = 0.1;
        const { result, rerender } = renderHook(
            (p: { doenetML: string; activityId: string; userId?: string }) =>
                useVariantIndex(
                    undefined,
                    p.doenetML,
                    p.activityId,
                    p.userId,
                    () => r,
                ),
            {
                initialProps: {
                    doenetML: "<p/>",
                    activityId: "a",
                } as { doenetML: string; activityId: string; userId?: string },
            },
        );
        expect(result.current).toBe(100001);
        r = 0.2;
        rerender({ doenetML: "<p/>", activityId: "a" });
        expect(result.current).toBe(100001);
        rerender({ doenetML: "<p>x</p>", activityId: "a" });
        expect(result.current).toBe(200001);
        r = 0.3;
        rerender({ doenetML: "<p>x</p>", activityId: "b" });
        expect(result.current).toBe(300001);
        r = 0.4;
        rerender({ doenetML: "<p>x</p>", activityId: "b", userId: "u" });
        expect(result.current).toBe(400001);
    });
});

// @vitest-environment jsdom
/**
 * `includeVariantSelector` (#3996), as `DoenetViewer`'s: a document with
 * more than one variant draws a picker above it, and the variant picked is
 * the one drawn; without the prop, or with saved state allowed, none.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRoot } from "react-dom/client";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { DoenetMLWithStore } from "../src/DoenetML";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
});

afterEach(() => {
    document.body.innerHTML = "";
    vi.restoreAllMocks();
});

const SOURCE = `<variantControl numVariants="3" variantNames="apple banana cherry" />
<p name="p"><selectFromSequence name="n" from="1" to="3" /></p>`;

/** Waits for `check` to hold, the document loading on the core meanwhile. */
async function until(check: () => boolean) {
    for (let i = 0; i < 100 && !check(); i++) {
        await act(() => new Promise((r) => setTimeout(r, 20)));
    }
    expect(check()).toBe(true);
}

async function mount(
    props: Partial<React.ComponentProps<typeof DoenetMLWithStore>>,
) {
    const store = createDoenetStore();
    store.instance.worker = new CellsCoreWorker() as any;
    const container = document.createElement("div");
    document.body.append(container);
    const root = createRoot(container);
    const variants: unknown[] = [];
    await act(() =>
        root.render(
            <DoenetMLWithStore
                store={store}
                doenetML={SOURCE}
                generatedVariantCallback={(v) => variants.push(v)}
                {...props}
            />,
        ),
    );
    await until(() => variants.length > 0);
    return { container, root, variants };
}

describe("includeVariantSelector", () => {
    it("draws a picker, and the variant picked", async () => {
        const { container, variants } = await mount({
            includeVariantSelector: true,
            flags: { allowLoadState: false, allowLocalState: false },
        });
        await until(() => !!container.querySelector(".variant-select"));
        expect(variants[0]).toMatchObject({
            allPossibleVariants: ["apple", "banana", "cherry"],
            variantInfo: { index: 1 },
        });
        expect(
            container.querySelector(".variant-select")?.textContent,
        ).toContain("apple");
        // Its "next" button draws the second variant.
        const next = container.querySelector(
            '[data-test="Next Variant"]',
        ) as HTMLElement;
        await act(() => next.click());
        await until(() =>
            variants.some(
                (v) =>
                    (v as { variantInfo: { index: number } }).variantInfo
                        .index === 2,
            ),
        );
        await until(
            () =>
                container
                    .querySelector(".variant-select")
                    ?.textContent?.includes("banana") ?? false,
        );
    });

    it("draws none without the prop", async () => {
        const { container } = await mount({
            flags: { allowLoadState: false, allowLocalState: false },
        });
        expect(container.querySelector(".variant-select")).toBeNull();
    });

    it("draws none when saved state may be loaded", async () => {
        const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
        const { container } = await mount({ includeVariantSelector: true });
        expect(container.querySelector(".variant-select")).toBeNull();
        expect(warn).toHaveBeenCalledWith(
            expect.stringContaining("includeVariantSelector cannot be used"),
        );
    });
});

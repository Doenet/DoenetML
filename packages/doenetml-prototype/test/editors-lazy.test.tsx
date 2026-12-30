// @vitest-environment jsdom
/**
 * The editors the package's index exports (`src/editors-lazy.tsx`) load when
 * first drawn: nothing is drawn, and the ref is empty, until the editor's code
 * has arrived; and code that can't be fetched draws a message in the editor's
 * place, not an error that takes the host's tree down.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it, vi } from "vitest";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const handle = { openDiagnosticsTab() {} };

/** Draw `DoenetEditor`, whose module is `load`'s, beside a host's element. */
async function draw(load: () => Record<string, unknown>) {
    vi.resetModules();
    vi.doMock("../src/doenet-editor", () => ({
        get DoenetEditor() {
            return load().DoenetEditor;
        },
    }));
    const { DoenetEditor } = await import("../src/editors-lazy");
    const container = document.createElement("div");
    const root = createRoot(container);
    const ref = React.createRef<any>();
    act(() =>
        root.render(
            <>
                <p>The host's own.</p>
                <DoenetEditor ref={ref} doenetML="" />
            </>,
        ),
    );
    return { container, root, ref };
}

/** Wait for `selector`, letting React draw what has arrived. */
async function untilDrawn(container: Element, selector: string) {
    await vi.waitFor(
        async () => {
            await act(async () => {});
            expect(container.querySelector(selector)).not.toBeNull();
        },
        { timeout: 10_000 },
    );
}

afterEach(() => {
    vi.doUnmock("../src/doenet-editor");
    vi.restoreAllMocks();
});

describe("the lazy editors", () => {
    it("draw nothing, with an empty ref, until the editor's code arrives", async () => {
        const Editor = React.forwardRef(function Editor(_props: any, ref) {
            React.useImperativeHandle(ref, () => handle);
            return <div data-test="editor" />;
        });
        const { container, root, ref } = await draw(() => ({
            DoenetEditor: Editor,
        }));
        expect(container.innerHTML).toBe("<p>The host's own.</p>");
        expect(ref.current).toBeNull();

        await untilDrawn(container, '[data-test="editor"]');
        expect(ref.current).toBe(handle);
        act(() => root.unmount());
    });

    it("draw a message where the editor's code can't be fetched", async () => {
        vi.spyOn(console, "warn").mockImplementation(() => {});
        vi.spyOn(console, "error").mockImplementation(() => {});
        const { container, root } = await draw(() => {
            throw new TypeError("Failed to fetch dynamically imported module");
        });

        await untilDrawn(container, '[role="alert"]');
        expect(
            container.querySelector('[role="alert"]')!.textContent,
        ).toContain("Please reload the page");
        expect(container.textContent).toContain("The host's own.");
        act(() => root.unmount());
    });
});

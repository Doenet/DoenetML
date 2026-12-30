// @vitest-environment jsdom
/**
 * The prototype's `DoenetEditor` is the editor of `@doenet/doenetml-editor`
 * with the prototype's `DoenetML` as its viewer (#3967): it mounts that
 * `DoenetEditor` with a `viewerComponent` that draws `DoenetML`,
 * and hands it every other prop and its ref as they are. The virtual
 * keyboard is the viewer's alone: one keyboard on the page's one tray.
 *
 * That editor is replaced by a stand-in that records what it
 * receives: the real one loads its editor lazily and reaches a browser's
 * workers, and what is checked here is only what this module passes it.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, it, vi } from "vitest";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const received: { props: Record<string, unknown>; ref: unknown }[] = [];

vi.mock("@doenet/doenetml-editor", async () => {
    const React = await import("react");
    return {
        DoenetEditor: React.forwardRef(function FakeEditor(
            props: Record<string, unknown>,
            ref,
        ) {
            received.push({ props, ref });
            return <div data-test="fake-editor" />;
        }),
    };
});

describe("DoenetEditor", () => {
    it("mounts the editor with DoenetML as its viewer", async () => {
        const { DoenetEditor } = await import("../src/doenet-editor");
        const { DoenetML } = await import("../src/DoenetML");
        const ref = React.createRef<any>();
        const onChange = () => {};

        const container = document.createElement("div");
        const root = createRoot(container);
        await act(async () => {
            root.render(
                <DoenetEditor
                    ref={ref}
                    doenetML="<p>hi</p>"
                    height="300px"
                    darkMode="dark"
                    immediateDoenetmlChangeCallback={onChange}
                />,
            );
        });

        expect(
            container.querySelector('[data-test="fake-editor"]'),
        ).not.toBeNull();
        const last = received[received.length - 1];
        // The viewer is `DoenetML`, with the keyboard props, and the
        // editor draws no keyboard of its own: it has no `frame` to.
        const Viewer = last.props.viewerComponent as React.FC<any>;
        const element = Viewer({ doenetML: "<p>hi</p>" }) as React.ReactElement<
            Record<string, unknown>
        >;
        expect(element.type).toBe(DoenetML);
        expect(element.props).toMatchObject({
            doenetML: "<p>hi</p>",
            addVirtualKeyboard: true,
            externalVirtualKeyboardProvided: false,
        });
        expect(last.props.addVirtualKeyboard).toBe(false);
        expect(last.props.frame).toBeUndefined();
        // What the editor needs of this package: its core, for the language
        // server, and its version. No worker, which would be the JavaScript
        // core's.
        expect(
            (last.props.getLanguageServerCore as () => unknown)(),
        ).toStrictEqual({
            cellsWasmUrl: expect.stringMatching(
                /\/doenetml-worker\/cells_wasm_bg\.wasm$/,
            ),
        });
        expect(last.props.doenetmlVersion).toBeTruthy();
        expect(last.props.doenetML).toBe("<p>hi</p>");
        expect(last.props.height).toBe("300px");
        expect(last.props.darkMode).toBe("dark");
        expect(last.props.immediateDoenetmlChangeCallback).toBe(onChange);
        expect(last.ref).toBe(ref);

        await act(async () => root.unmount());
    });

    it("hands the viewer the host's keyboard props", async () => {
        const { DoenetEditor } = await import("../src/doenet-editor");
        const root = createRoot(document.createElement("div"));
        await act(async () => {
            root.render(
                <DoenetEditor
                    doenetML="<p/>"
                    addVirtualKeyboard={false}
                    externalVirtualKeyboardProvided
                />,
            );
        });
        const last = received[received.length - 1];
        const Viewer = last.props.viewerComponent as React.FC<any>;
        expect(
            (Viewer({}) as React.ReactElement<Record<string, unknown>>).props,
        ).toMatchObject({
            addVirtualKeyboard: false,
            externalVirtualKeyboardProvided: true,
        });
        expect(last.props.addVirtualKeyboard).toBe(false);
        await act(async () => root.unmount());
    });
});

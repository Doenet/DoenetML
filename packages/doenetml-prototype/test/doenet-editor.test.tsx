// @vitest-environment jsdom
/**
 * The prototype's `DoenetEditor` is the legacy editor of `@doenet/doenetml`
 * with the prototype's `DoenetML` as its viewer (#3967): it mounts the
 * legacy `DoenetEditor` with `viewerComponent={DoenetML}`, and hands it
 * every other prop and its ref as they are.
 *
 * The legacy editor is replaced by a stand-in that records what it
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

vi.mock("@doenet/doenetml", async () => {
    const React = await import("react");
    return {
        DoenetEditor: React.forwardRef(function FakeEditor(
            props: Record<string, unknown>,
            ref,
        ) {
            received.push({ props, ref });
            return <div data-test="fake-legacy-editor" />;
        }),
    };
});

describe("DoenetEditor", () => {
    it("mounts the legacy editor with DoenetML as its viewer", async () => {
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
            container.querySelector('[data-test="fake-legacy-editor"]'),
        ).not.toBeNull();
        const last = received[received.length - 1];
        expect(last.props.viewerComponent).toBe(DoenetML);
        expect(last.props.doenetML).toBe("<p>hi</p>");
        expect(last.props.height).toBe("300px");
        expect(last.props.darkMode).toBe("dark");
        expect(last.props.immediateDoenetmlChangeCallback).toBe(onChange);
        expect(last.ref).toBe(ref);

        await act(async () => root.unmount());
    });
});

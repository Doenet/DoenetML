// @vitest-environment jsdom
/**
 * In a document without a math input, the prototype's keyboard tray draws
 * its keys only once it is opened, or about to be (`deferKeysUntilOpened`):
 * a closed tray is inert, so no reader meets its keys sooner. Opened before
 * they are typeset, it slides in once they are, never showing raw TeX. A
 * document with a math input draws them at once, as does the keyboard's own
 * default, which `DoenetViewer` keeps. MathJax doesn't run in jsdom: these
 * typeset the keys by hand.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";
import { VirtualKeyboard } from "@doenet/virtual-keyboard";
import {
    WithVirtualKeyboard,
    useVirtualKeyboard,
} from "../src/viewer/virtual-keyboard";

/** Stands in for a math input: it listens for the keys while mounted. */
function KeyListener() {
    const hub = useVirtualKeyboard();
    React.useEffect(() => hub.subscribe(() => {}), [hub]);
    return null;
}

/** What MathJax does to each math key. */
function typesetKeys() {
    for (const key of document.querySelectorAll(".key.math")) {
        key.replaceChildren(document.createElement("mjx-container"));
    }
}

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const roots: ReturnType<typeof createRoot>[] = [];

afterEach(async () => {
    for (const root of roots.splice(0)) {
        await act(() => root.unmount());
    }
    // The tray's root unmounts a tick after its last owner.
    await act(() => new Promise((ok) => setTimeout(ok, 0)));
    document.body.innerHTML = "";
});

async function mount(element: React.ReactElement) {
    const container = document.createElement("div");
    document.body.appendChild(container);
    const root = createRoot(container);
    roots.push(root);
    await act(() => root.render(element));
}

/** The tray's container, and how many keys it holds (its buttons other
 * than the close button). */
function tray() {
    const container = document.querySelector<HTMLElement>(
        ".keyboard-container",
    );
    const keys = container
        ? container.querySelectorAll("button:not(.close-keyboard-button)")
              .length
        : 0;
    const toggle = document.querySelector<HTMLButtonElement>(
        ".open-keyboard-button",
    );
    return { container, keys, toggle };
}

describe("the prototype's keyboard tray", () => {
    it("draws its keys only once it is opened", async () => {
        await mount(
            <WithVirtualKeyboard
                addVirtualKeyboard={true}
                externalVirtualKeyboardProvided={false}
            >
                <p>A document</p>
            </WithVirtualKeyboard>,
        );
        const closed = tray();
        expect(closed.container).not.toBeNull();
        expect(closed.container!.hasAttribute("inert")).toBe(true);
        expect(closed.toggle).not.toBeNull();
        expect(closed.keys).toBe(0);

        await act(() => closed.toggle!.click());
        // Drawn, and waiting for MathJax before the tray is shown open.
        expect(tray().keys).toBeGreaterThan(20);
        expect(tray().container!.hasAttribute("inert")).toBe(true);
        expect(
            document.querySelector("#virtual-keyboard-tray")!.classList,
        ).not.toContain("open");

        await act(() => typesetKeys());
        const opened = tray();
        expect(opened.container!.hasAttribute("inert")).toBe(false);
        expect(
            document.querySelector("#virtual-keyboard-tray")!.classList,
        ).toContain("open");

        // Closing slides the tray away; its keys stay drawn.
        await act(() => opened.toggle!.click());
        expect(tray().container!.hasAttribute("inert")).toBe(true);
        expect(tray().keys).toBe(opened.keys);
    });

    it("starts drawing them as the reader reaches its tab", async () => {
        await mount(
            <WithVirtualKeyboard
                addVirtualKeyboard={true}
                externalVirtualKeyboardProvided={false}
            >
                <p>A document</p>
            </WithVirtualKeyboard>,
        );
        expect(tray().keys).toBe(0);
        await act(() => tray().toggle!.focus());
        expect(tray().keys).toBeGreaterThan(20);
        expect(tray().container!.hasAttribute("inert")).toBe(true);
    });

    it("draws them at once in a document with a math input", async () => {
        await mount(
            <WithVirtualKeyboard
                addVirtualKeyboard={true}
                externalVirtualKeyboardProvided={false}
            >
                <KeyListener />
            </WithVirtualKeyboard>,
        );
        expect(tray().keys).toBeGreaterThan(20);
        // Opened before MathJax has typeset them, the tray still waits.
        await act(() => tray().toggle!.click());
        expect(tray().container!.hasAttribute("inert")).toBe(true);
        await act(() => typesetKeys());
        expect(tray().container!.hasAttribute("inert")).toBe(false);
    });

    it("draws them at once when the source writes a math input", async () => {
        await mount(
            <WithVirtualKeyboard
                addVirtualKeyboard={true}
                externalVirtualKeyboardProvided={false}
                sourceHasMathInput
            >
                <p>The core has not drawn the input yet.</p>
            </WithVirtualKeyboard>,
        );
        expect(tray().keys).toBeGreaterThan(20);
    });

    it("is the keyboard's own default only when asked", async () => {
        const ownerRef = { current: null };
        await mount(<VirtualKeyboard ownerRef={ownerRef} />);
        expect(tray().container!.hasAttribute("inert")).toBe(true);
        expect(tray().keys).toBeGreaterThan(20);
        // A viewer that says nothing about its keys (the old one's) has the
        // tray open at once, as before, typeset or not.
        await act(() => tray().toggle!.click());
        expect(tray().container!.hasAttribute("inert")).toBe(false);
    });
});

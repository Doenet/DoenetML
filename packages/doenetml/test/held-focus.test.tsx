// @vitest-environment jsdom
/**
 * A control that locks while it has the keyboard's focus keeps it, disabled
 * for a screen reader and doing nothing, until the focus moves on (#2577).
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CheckWorkButton } from "../src/renderers/doenet/_check-work";
import { HeldButton, movesOnly } from "../src/renderers/doenet/_held-focus";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

let container: HTMLDivElement;
let root: Root;
beforeEach(() => {
    container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
});
afterEach(() => {
    act(() => root.unmount());
    container.remove();
});

const press = vi.fn();
const drawn = {
    "a check-work button": (disabled: boolean) => (
        <CheckWorkButton
            state="unvalidated"
            creditAchieved={0}
            label="Check Work"
            showText
            pending={false}
            disabled={disabled}
            onSubmit={press}
        />
    ),
    "a button, such as a paginator's": (disabled: boolean) => (
        <HeldButton value="Next" disabled={disabled} onClick={press} />
    ),
};

describe.each(Object.entries(drawn))("%s", (_, draw) => {
    const button = () => container.querySelector("button")!;
    const show = (disabled: boolean) => act(() => root.render(draw(disabled)));

    it("keeps the focus when it locks, and is disabled once it moves on", async () => {
        press.mockClear();
        await show(false);
        act(() => button().focus());
        await show(true);
        expect(document.activeElement).toBe(button());
        expect(button().disabled).toBe(false);
        expect(button().getAttribute("aria-disabled")).toBe("true");
        act(() => button().click());
        expect(press).not.toHaveBeenCalled();
        act(() => button().blur());
        expect(button().disabled).toBe(true);
    });

    it("is disabled as ever when it hasn't the focus", async () => {
        await show(true);
        expect(button().disabled).toBe(true);
    });
});

describe("the keys a held field takes", () => {
    const key = (key: string, ctrlKey = false) =>
        movesOnly({ key, ctrlKey, metaKey: false });
    it("move, leave, select or copy", () => {
        expect(["Tab", "ArrowLeft", "Home"].every((k) => key(k))).toBe(true);
        expect(key("c", true) && key("a", true)).toBe(true);
        expect(["a", "Backspace", "Enter", "Delete"].some((k) => key(k))).toBe(
            false,
        );
        expect(key("v", true) || key("z", true)).toBe(false);
    });
});

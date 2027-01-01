// @vitest-environment jsdom
/**
 * What a document that waits for the saved work (#5943) lets through: it
 * can be read, and nothing in it can be worked.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
    drawnDisabled,
    keepFromChanges,
} from "../src/viewer/waiting-for-saved-work";

let box: HTMLElement;
let stop: () => void;
const heard = vi.fn();
const TYPES = ["mousedown", "click", "keydown", "paste", "touchstart"];
beforeEach(() => {
    box = document.body.appendChild(document.createElement("div"));
    box.innerHTML = `<div class="doenet-document" tabindex="-1">
        <p>text</p><input id="i"><input id="r" type="range">
        <button id="b">go</button><button id="ref" class="ref-button">to</button>
        <sup><button id="fn">[1]</button></sup>
        <a id="a" href="#x">there</a><div class="jxgbox"><svg></svg></div>
        <span class="mq-editable-field"><i></i></span></div>`;
    heard.mockClear();
    for (const t of TYPES) box.firstElementChild!.addEventListener(t, heard);
    stop = keepFromChanges(box);
});
afterEach(() => {
    stop();
    box.remove();
});

/** Send an event to `selector`; whether the document heard it, and whether
 * the browser still does its part. */
function send(selector: string, e: Event) {
    heard.mockClear();
    const browsers = box.querySelector(selector)!.dispatchEvent(e);
    return { heard: heard.mock.calls.length > 0, browsers };
}
const press = (type = "mousedown") =>
    new MouseEvent(type, { bubbles: true, cancelable: true });
const key = (key: string, more = {}) =>
    new KeyboardEvent("keydown", {
        key,
        bubbles: true,
        cancelable: true,
        ...more,
    });
const touch = () =>
    new Event("touchstart", { bubbles: true, cancelable: true });
const NOTHING = { heard: false, browsers: false };

describe("a document that waits for the saved work", () => {
    it("lets no input, button or graph be pressed", () => {
        for (const s of ["#i", "#b", "svg", ".mq-editable-field i"]) {
            expect(send(s, press()), s).toEqual(NOTHING);
            expect(send(s, press("click")), s).toEqual(NOTHING);
        }
    });

    it("lets text be selected, a link or a reference be followed, and a footnote be opened", () => {
        expect(send("p", press())).toEqual({ heard: false, browsers: true });
        for (const s of ["#a", "#ref", "#fn"]) {
            expect(send(s, press("click")), s).toEqual({
                heard: true,
                browsers: true,
            });
        }
    });

    it("lets a touch scroll, but not move a slider", () => {
        expect(send("svg", touch())).toEqual({ heard: false, browsers: true });
        expect(send("#r", touch())).toEqual(NOTHING);
    });

    it("lets the keys through that read, move the focus or copy, and no others", () => {
        for (const e of [
            key("Tab"),
            key("Escape"),
            key("c", { ctrlKey: true }),
            key("r", { metaKey: true }),
        ]) {
            expect(send("#i", e).browsers, e.key).toBe(true);
        }
        for (const e of [
            key("a"),
            key("Enter"),
            key("ArrowUp"),
            key("v", { ctrlKey: true }),
            key("z", { metaKey: true }),
        ]) {
            expect(send("#i", e), e.key).toEqual(NOTHING);
        }
        // Scrolls the page.
        expect(send("p", key("PageDown")).browsers).toBe(true);
    });

    it("lets everything through once it is over", () => {
        stop();
        expect(send("#i", press())).toEqual({ heard: true, browsers: true });
    });

    it("draws disabled what can be, and leaves a reference", () => {
        const node = (name: string, props: object) => ({
            name,
            data: { id: 1, props },
        });
        expect(
            drawnDisabled(node("textInput", { disabled: false })).data.props,
        ).toEqual({ disabled: true });
        expect(
            drawnDisabled(node("codeEditor", { readOnly: false })).data.props,
        ).toEqual({ readOnly: true });
        const ref = node("ref", { disabled: false });
        expect(drawnDisabled(ref)).toBe(ref);
        const p = node("p", {});
        expect(drawnDisabled(p)).toBe(p);
    });
});

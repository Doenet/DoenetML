import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { TEXT_FONT_TIMEOUT_MS } from "./text-font";

/** A page's fonts, whose loads settle when the test says so. */
function installFonts() {
    const loads: Record<string, { resolve(): void; reject(): void }> = {};
    const faces: object[] = [];
    const loaded = new Set<string>();
    const fonts = {
        load: vi.fn(
            (font: string) =>
                new Promise<void>((resolve, reject) => {
                    loads[font] = { resolve, reject };
                }),
        ),
        check: (font: string) => loaded.has(font),
        [Symbol.iterator]: () => faces[Symbol.iterator](),
    };
    vi.stubGlobal("document", { fonts });
    vi.stubGlobal("getComputedStyle", (element: object) => element);
    return { fonts, loads, faces, loaded };
}

const REGULAR = 'normal 400 16px "Open Sans"';
const BOLD = 'normal 700 16px "Open Sans"';
const bold = {
    fontStyle: "normal",
    fontWeight: "700",
    fontFamily: '"Open Sans"',
} as unknown as HTMLElement;

/** Whether `promise` has settled once the pending microtasks have run. */
async function settled(promise: Promise<unknown>) {
    let done = false;
    promise.then(() => (done = true));
    await vi.advanceTimersByTimeAsync(0);
    return done;
}

describe("waiting for the text's font", () => {
    // A fresh module, as it remembers which fonts it has waited for.
    let textFont: typeof import("./text-font");
    beforeEach(async () => {
        vi.useFakeTimers();
        vi.resetModules();
        textFont = await import("./text-font");
    });
    afterEach(() => {
        vi.useRealTimers();
        vi.unstubAllGlobals();
    });

    it("waits for the regular face", async () => {
        const { loads } = installFonts();
        const ready = textFont.textFontReady();
        expect(await settled(ready)).toBe(false);
        loads[REGULAR].resolve();
        expect(await settled(ready)).toBe(true);
    });

    it("waits for the other faces the page is loading, but not other fonts", async () => {
        const { loads, faces } = installFonts();
        const face = { status: "loading", style: "normal" };
        faces.push(
            { ...face, family: '"Open Sans"', weight: "bold" },
            { ...face, family: "Host Icons", weight: "400" },
        );
        const ready = textFont.textFontReady();
        loads[REGULAR].resolve();
        expect(await settled(ready)).toBe(false);
        loads[BOLD].resolve();
        expect(await settled(ready)).toBe(true);
        expect(Object.keys(loads)).toEqual([REGULAR, BOLD]);
    });

    it("gives up on a font that fails", async () => {
        const { loads } = installFonts();
        const ready = textFont.textFontReady();
        loads[REGULAR].reject();
        expect(await settled(ready)).toBe(true);
    });

    it("gives up on a font that takes too long, for the math drawn after it too", async () => {
        installFonts();
        const ready = textFont.textFontReady();
        await vi.advanceTimersByTimeAsync(TEXT_FONT_TIMEOUT_MS - 1);
        expect(await settled(ready)).toBe(false);
        await vi.advanceTimersByTimeAsync(1);
        expect(await settled(ready)).toBe(true);
        // The same face, as the browser gives an element's.
        const regular = {
            fontStyle: "normal",
            fontWeight: "400",
            fontFamily: '"Open Sans", sans-serif',
        } as unknown as HTMLElement;
        expect(textFont.elementFontsReady([regular])).toBeUndefined();
    });

    it("waits for no other face of a font that takes too long", async () => {
        const { fonts } = installFonts();
        const ready = textFont.textFontReady();
        await vi.advanceTimersByTimeAsync(TEXT_FONT_TIMEOUT_MS);
        expect(await settled(ready)).toBe(true);
        expect(textFont.elementFontsReady([bold])).toBeUndefined();
        expect(fonts.load).toHaveBeenCalledTimes(1);
    });

    it("waits for nothing where there are no web fonts", async () => {
        vi.stubGlobal("document", undefined);
        expect(await settled(textFont.textFontReady())).toBe(true);
        expect(textFont.elementFontsReady([bold])).toBeUndefined();
    });

    it("has nothing to wait for once an element's font has loaded", () => {
        const { fonts, loaded } = installFonts();
        loaded.add(BOLD);
        expect(textFont.elementFontsReady([bold])).toBeUndefined();
        expect(fonts.load).not.toHaveBeenCalled();
    });

    it("waits for an element's font once, though it never comes", async () => {
        const { fonts } = installFonts();
        const first = textFont.elementFontsReady([bold])!;
        await vi.advanceTimersByTimeAsync(TEXT_FONT_TIMEOUT_MS / 2);
        // Asked for again meanwhile, it is the same wait.
        const second = textFont.elementFontsReady([bold, bold])!;
        await vi.advanceTimersByTimeAsync(TEXT_FONT_TIMEOUT_MS / 2);
        expect(await settled(first)).toBe(true);
        expect(await settled(second)).toBe(true);
        expect(fonts.load).toHaveBeenCalledTimes(1);
        expect(textFont.elementFontsReady([bold])).toBeUndefined();
    });
});

import { describe, expect, it } from "vitest";
import {
    CANVAS_TEXT_DARK_MODE_COLOR,
    CANVAS_TEXT_LIGHT_MODE_COLOR,
    PAGE_TEXT_STYLE_NUMBER,
    STYLE_PALETTE_NAMES,
    applyReaderStyleOverrides,
    expandStylePalette,
    getStyleValueString,
    returnDefaultStyleDefinitions,
    returnPaletteStyleDefinitions,
    selectStyleForStyleNumber,
    textRendererStyle,
    type StylePalette,
} from "../src/style";

/**
 * The `ancestorWithStyle` dependency value as the core supplies it: a section
 * holding a merged style map, and the palette it selected, if any.
 */
function ancestorWith(
    styleDefinitions: ReturnType<typeof returnDefaultStyleDefinitions>,
    activeStylePaletteName: string | null = null,
) {
    return {
        stateValues: {
            styleDefinitions,
            activeStylePaletteName,
            readerStyleOverrides: null,
        },
    };
}

// Style 0 is the page's text, which no palette sets (INHERITANCE-1.5, #2695).
describe("style 0, the page's text", () => {
    it("is style number 0", () => {
        expect(PAGE_TEXT_STYLE_NUMBER).toBe(0);
    });

    it("draws text in the page's colors, in light and dark mode", () => {
        const style = selectStyleForStyleNumber({
            styleNumber: 0,
            ancestorWithStyle: undefined,
        });
        expect(style.textColor).toBe(CANVAS_TEXT_LIGHT_MODE_COLOR);
        expect(style.textColorDarkMode).toBe(CANVAS_TEXT_DARK_MODE_COLOR);
        expect(textRendererStyle("light", style)).toEqual({ color: "black" });
        expect(textRendererStyle("dark", style)).toEqual({ color: "white" });
        expect(style.textColorWord).toBe("black");
        expect(style.textColorWordDarkMode).toBe("white");
    });

    it("draws lines and markers, if any land on it, in the page's text colors", () => {
        const style = selectStyleForStyleNumber({
            styleNumber: 0,
            ancestorWithStyle: undefined,
        });
        expect(style.lineColor).toBe("black");
        expect(style.markerColorDarkMode).toBe("white");
        expect(style.fillColor).toBe("black");
    });

    it("is the same under every palette", () => {
        for (const paletteName of STYLE_PALETTE_NAMES) {
            const style = selectStyleForStyleNumber({
                styleNumber: 0,
                ancestorWithStyle: ancestorWith(
                    returnPaletteStyleDefinitions(paletteName),
                    paletteName,
                ),
            });
            expect(style.textColor, paletteName).toBe("black");
            expect(style.textColorDarkMode, paletteName).toBe("white");
        }
    });

    it("isn't part of a palette's style map", () => {
        for (const paletteName of STYLE_PALETTE_NAMES) {
            expect(
                returnPaletteStyleDefinitions(paletteName)["0"],
                paletteName,
            ).toBeUndefined();
        }
    });

    it("isn't changed by a reader's palette or style overrides", () => {
        const defs = returnDefaultStyleDefinitions();
        applyReaderStyleOverrides(defs, {
            palette: "grumpyNarwhal",
            styles: { 0: { textColor: "red" }, 1: { textColor: "green" } },
        });
        // The reader's style 1 override applies; style 0 is not in the map,
        // so the override for it is dropped.
        expect(getStyleValueString(defs["1"], "textColor")).toBe("green");
        expect(defs["0"]).toBeUndefined();

        const style = selectStyleForStyleNumber({
            styleNumber: 0,
            ancestorWithStyle: ancestorWith(defs, "grumpynarwhal"),
        });
        expect(style.textColor).toBe("black");
    });
});

describe("style 1's text color", () => {
    it("is its high-contrast blue in the default palette, in light and dark mode", () => {
        const style = selectStyleForStyleNumber({
            styleNumber: 1,
            ancestorWithStyle: undefined,
        });
        expect(style.textColor).toBe("#2963FF");
        expect(style.textColorDarkMode).toBe("#92B4FF");
        expect(textRendererStyle("light", style)).toEqual({
            color: "#2963FF",
        });
        expect(textRendererStyle("dark", style)).toEqual({
            color: "#92B4FF",
        });
        expect(style.textColorWord).toBe("blue");
    });

    it("changes with the palette, which leaves style 0 alone", () => {
        const defs = returnPaletteStyleDefinitions("okabeito");
        const ancestor = ancestorWith(defs, "okabeito");
        const one = selectStyleForStyleNumber({
            styleNumber: 1,
            ancestorWithStyle: ancestor,
        });
        expect(one.textColor).toBe("#0072b2");
        expect(one.textColorDarkMode).toBe(one.highContrastColorDarkMode);

        const zero = selectStyleForStyleNumber({
            styleNumber: 0,
            ancestorWithStyle: ancestor,
        });
        expect(zero.textColor).toBe("black");
        expect(zero.textColorDarkMode).toBe("white");
    });
});

describe("a palette style with no text color writes text in its high-contrast color", () => {
    const palette: StylePalette = {
        name: "testHighContrastText",
        description: "Palette whose style 1 states no text color.",
        styles: {
            1: {
                lineColor: "#669ab5",
                highContrastColor: "#507a90",
                highContrastColorWord: "steel",
            },
            2: {
                lineColor: "#000000",
                highContrastColor: "#000000",
                highContrastColorDarkMode: "#eeeeee",
            },
            3: {
                lineColor: "#D4042D",
                textColor: "#D4042D",
                highContrastColor: "#000000",
            },
        },
    };

    it("takes the light and dark high-contrast colors and a pinned word", () => {
        const expanded = expandStylePalette(palette);
        expect(getStyleValueString(expanded[1], "textColor")).toBe("#507a90");
        expect(getStyleValueString(expanded[1], "textColorDarkMode")).toBe(
            getStyleValueString(expanded[1], "highContrastColorDarkMode"),
        );
        expect(getStyleValueString(expanded[1], "textColorWord")).toBe("steel");
    });

    it("takes an authored dark high-contrast color", () => {
        const expanded = expandStylePalette(palette);
        expect(getStyleValueString(expanded[2], "textColorDarkMode")).toBe(
            "#eeeeee",
        );
    });

    it("never overwrites an authored text color", () => {
        const expanded = expandStylePalette(palette);
        expect(getStyleValueString(expanded[3], "textColor")).toBe("#D4042D");
    });
});

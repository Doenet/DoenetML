/**
 * A style's descriptions in the document's language (#2983).
 *
 * The cells core holds no translated text. A description (`thick dashed
 * blue line`) is no word it could take at load, as its other words are
 * (`./words.ts`): its adjectives agree with its noun and with their place
 * in it, and a regular polygon's noun with its side count. So the core asks
 * for each as it shows it, giving the style's words in English and what they
 * describe (`cells_core::words::Describe`), and `@doenet/utils`'
 * `styleDescriptions` renders it from the catalog, as it does for the
 * JavaScript core.
 */

import type { Translator } from "@doenet/i18n/worker";
import {
    describeBorder,
    describeClosedShape,
    describeColor,
    describeFill,
    describeMarker,
    describeRegion,
    describeStrokedShape,
    describeText,
    noBackgroundWord,
    type NounKey,
    type NounSpec,
    type StyleDescriptionKind,
    type StyleDescriptionNoun,
} from "@doenet/utils/style/descriptions";

/** What the core asks for: the prop, what it describes and the style's
 * words, in English, each empty where the style has none. */
type Request = {
    prop:
        | "textColor"
        | "backgroundColor"
        | "textStyleDescription"
        | "styleDescription"
        | "styleDescriptionWithNoun"
        | "borderStyleDescription"
        | "fillStyleDescription";
    kind: StyleDescriptionKind;
    noun: StyleDescriptionNoun;
    filled: boolean;
    words: Record<
        | "lineWidthWord"
        | "lineStyleWord"
        | "lineColorWord"
        | "markerStyleWord"
        | "markerColorWord"
        | "fillStyleWord"
        | "fillColorWord"
        | "textColorWord"
        | "backgroundColorWord",
        string
    >;
};

/** What renders a style's descriptions, as the core calls it
 * (`StyleDescriber` of the wasm). */
export type StyleDescriber = {
    render(request: string, sides: number): string | undefined;
};

/** The descriptions rendered with `t`; none for a regular polygon with no
 * side count, whose English stays. */
export function styleDescriber(t: Translator): StyleDescriber {
    return {
        render(json, sides) {
            const request: Request = JSON.parse(json);
            if (
                request.noun === "regular-polygon" &&
                request.prop === "styleDescriptionWithNoun" &&
                !Number.isFinite(sides)
            ) {
                return undefined;
            }
            return render(t, request, sides);
        },
    };
}

function render(t: Translator, request: Request, sides: number): string {
    const { prop, kind, filled, words } = request;
    const stroke = {
        colorWord: words.lineColorWord,
        lineWidthWord: words.lineWidthWord,
        lineStyleWord: words.lineStyleWord,
    };
    const { fillColorWord, fillStyleWord } = words;
    switch (prop) {
        case "textColor":
            return describeColor(t, words.textColorWord, "text");
        case "backgroundColor":
            return words.backgroundColorWord
                ? describeColor(t, words.backgroundColorWord, "background")
                : noBackgroundWord(t);
        case "textStyleDescription":
            return describeText(t, {
                color: describeColor(
                    t,
                    words.textColorWord,
                    "text",
                    "text-clause",
                ),
                background: words.backgroundColorWord
                    ? describeColor(
                          t,
                          words.backgroundColorWord,
                          "background",
                          "background-clause",
                      )
                    : undefined,
            });
        case "borderStyleDescription":
            return describeBorder(t, stroke);
        case "fillStyleDescription":
            return describeFill(
                t,
                { fillColorWord, fillStyleWord },
                { filled },
            );
    }
    const withNoun = prop === "styleDescriptionWithNoun";
    const noun: NounSpec =
        request.noun === "regular-polygon"
            ? { key: "regular-polygon", numSides: sides }
            : { key: request.noun as NounKey };
    switch (kind) {
        case "marker":
            return describeMarker(
                t,
                {
                    markerColorWord: words.markerColorWord,
                    markerStyleWord: words.markerStyleWord,
                },
                { withNoun },
            );
        case "region":
            return describeRegion(t, { fillColorWord }, { noun, withNoun });
        case "closedShape":
            return describeClosedShape(
                t,
                { ...stroke, fillColorWord, fillStyleWord },
                { filled, noun, withNoun },
            );
        case "stroke":
            return describeStrokedShape(t, stroke, { noun, withNoun });
    }
}

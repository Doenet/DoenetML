/**
 * How a `<sideBySide>`, an `<image>` and a `<video>` are laid out, as the
 * cases check it (`renders` in `docs/tags/README.md`), from what both
 * cores send their renderers:
 *
 * - A side-by-side's `widths` and `margins`, each a list of percentages of
 *   the width, and its `valigns`, each panel's vertical alignment (the
 *   prototype's `side-by-side.tsx` reads `valigns`; the JavaScript core
 *   sends it as `vAligns`), and its `gapWidth`.
 * - An image's or a video's `width`, the CSS length it is drawn at
 *   (`425px`), and what it shows: an image's or a video's `source`, a
 *   video's `youtube`; and its `shortDescription`.
 */
import type { HeadlessFlatDastElement } from "@doenet/utils";

/** The fields a `renders` check may name for these. */
export const LAYOUT_FIELDS = new Set([
    "widths",
    "margins",
    "valigns",
    "gapWidth",
    "width",
    "source",
    "youtube",
    "shortDescription",
]);

function propsOf(element: HeadlessFlatDastElement): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

/** A size `{ size, isAbsolute }` as the CSS length it is drawn at. */
function cssLength(size: unknown): string | undefined {
    if (typeof size !== "object" || size === null) return undefined;
    const { size: n, isAbsolute } = size as {
        size?: unknown;
        isAbsolute?: unknown;
    };
    if (typeof n !== "number") return undefined;
    return `${n}${isAbsolute ? "px" : "%"}`;
}

/** The layout fields of `element`; `null` for one with none. */
export function describeLayout(
    element: HeadlessFlatDastElement,
): Record<string, unknown> | null {
    const props = propsOf(element);
    if (element.name === "sideBySide") {
        return {
            widths: props.widths,
            margins: props.margins,
            valigns: props.valigns ?? props.vAligns,
            gapWidth: props.gapWidth,
        };
    }
    if (element.name === "image" || element.name === "video") {
        return {
            width: cssLength(props.width),
            source: props.source ?? null,
            ...(element.name === "video"
                ? { youtube: props.youtube ?? null }
                : {}),
            shortDescription: props.shortDescription ?? "",
        };
    }
    return null;
}

/**
 * The `<description>` a component is given, as the cases check it
 * (`renders` in `docs/tags/README.md`): `description`, the text of the
 * description an image, a video, a graph, a chart, an input or an answer
 * (through its input) is drawn with, read as `shows` reads text; `""` when
 * it has none (for an input or an answer, no field at all). The
 * JavaScript core sends a description as a `description` element among
 * the component's children (its viewer draws it in a closed disclosure the
 * reader opens, `utils/Description.tsx`); the cells core sends none
 * (#4134), which reads as `""`. A graph's is read into the rest of its
 * description (`./graphics.ts`'s `describeGraph`, called by `runCase`), so
 * a check names its bounds and its description alike.
 */
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";

/** The fields a `renders` check may name for a described component. */
export const DESCRIPTION_FIELDS = new Set(["description"]);

/** The components drawn with a description of their own, besides the
 * inputs, which `./correctness.ts` describes, and a graph, which
 * `describeGraph` describes. */
export const DESCRIBED = new Set(["image", "video", "chart"]);

/** What an element shows, by its id: `shows`'s reading, which the caller
 * passes in (`./shows` reads a graph through `./graphics`). */
export type TextOf = (flatDast: HeadlessFlatDast, elementId: number) => string;

/** A reading for a caller that passes none: the strings inside. */
const plainText: TextOf = (flatDast, elementId) => {
    const element = (flatDast.elements as any)[elementId];
    return ((element?.children ?? []) as unknown[])
        .map((child) =>
            typeof child === "string"
                ? child
                : plainText(flatDast, (child as { id: number }).id),
        )
        .join("");
};

/** The text of the description `element` is drawn with. */
export function descriptionOf(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
    textOf: TextOf = plainText,
): string {
    for (const child of element.children ?? []) {
        if (typeof child === "string") continue;
        const inner = (flatDast.elements as any)[child.id] as
            HeadlessFlatDastElement | undefined;
        if (inner?.name === "description") {
            const text = inner.children
                .map((c) =>
                    typeof c === "string" ? c : textOf(flatDast, c.id),
                )
                .join("");
            return text.replace(/[^\S\u00a0]+/g, " ").trim();
        }
    }
    return "";
}

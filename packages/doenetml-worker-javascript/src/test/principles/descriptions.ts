/**
 * The `<description>` a component is given, as the cases check it
 * (`renders` in `docs/tags/README.md`): `description`, the text of the
 * description an image, a video, a graph, a chart, an input or an answer
 * (through its input) is drawn with, read as `shows` reads text; `""` when
 * it has none (for an input or an answer, no field at all). The
 * JavaScript core sends a description as a `description` element among
 * the component's children (its viewer draws it in a closed disclosure the
 * reader opens, `utils/Description.tsx`); the cells core sends it as the
 * element's `descriptionElementId`, an element no element holds, which
 * the viewer draws beside it. A graph's is read into the rest of its
 * description (`./graphics.ts`'s `describeGraph`, called by `runCase`), so
 * a check names its bounds and its description alike.
 *
 * The same reading gives what a component is named by, its accessible
 * name: `shortDescription`, the text of the `<shortDescription>` it is
 * drawn with (`shortDescriptionOf`), for an image, a video, a graph, a
 * chart, an input and an answer (through its input); and `decorative`, for
 * a graph, an image and a chart, whether it is drawn as decoration, with no
 * name. Both cores send a short description as the text of the element's
 * `shortDescription` prop, `""` with none, read with its spaces collapsed
 * and trimmed, as a browser reads an accessible name (a blank one is
 * `""`). One a core doesn't send at all
 * (the cells core's graph, #3345) is `undefined`, so a check of it fails
 * saying "not sent", apart from one sent empty. A `decorative` not sent is
 * `false`: the renderers draw it named. A `<matrixInput>`'s and a
 * `<fractionInput>`'s `boxesNamed` says whether each of its boxes is sent a
 * name of its own (`boxesNamed`).
 */
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";

/** The fields a `renders` check may name for a described component. */
export const DESCRIPTION_FIELDS = new Set(["description"]);

/** The fields a `renders` check may name for what a component is named
 * by. */
export const SHORT_DESCRIPTION_FIELDS = new Set([
    "shortDescription",
    "decorative",
    "boxesNamed",
]);

/** The components a reader can be told are decoration (`decorative`). */
export const DECORATIVE = new Set(["graph", "image", "chart"]);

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
    const textOfDescription = (inner: HeadlessFlatDastElement) =>
        inner.children
            .map((c) => (typeof c === "string" ? c : textOf(flatDast, c.id)))
            .join("")
            .replace(/[^\S\u00a0]+/g, " ")
            .trim();
    for (const child of element.children ?? []) {
        if (typeof child === "string") continue;
        const inner = (flatDast.elements as any)[child.id] as
            HeadlessFlatDastElement | undefined;
        if (inner?.name === "description") {
            return textOfDescription(inner);
        }
    }
    // The cells core sends the element its description is as
    // `descriptionElementId`, which the viewer draws beside it.
    const id = (element.data?.props as Record<string, unknown> | undefined)
        ?.descriptionElementId;
    if (typeof id === "number") {
        const inner = (flatDast.elements as any)[id] as
            HeadlessFlatDastElement | undefined;
        if (inner?.name === "description") {
            return textOfDescription(inner);
        }
    }
    return "";
}

/** The short description sent in `props`, as a reader's browser makes an
 * accessible name of it, its spaces collapsed and trimmed (a blank one is
 * `""`); `undefined` when none is sent, which a check reports as "not
 * sent", apart from `""`. */
export function shortDescriptionOf(
    props: Record<string, unknown>,
): string | undefined {
    return typeof props.shortDescription === "string"
        ? props.shortDescription.replace(/[^\S\u00a0]+/g, " ").trim()
        : undefined;
}

/** What the component `name`, sent `props`, is named by: its
 * `shortDescription`, and its `decorative` where it can be decoration
 * (`false` when not sent). */
export function describeShortDescription(
    name: string,
    props: Record<string, unknown>,
): { shortDescription: string | undefined; decorative?: boolean } {
    return {
        shortDescription: shortDescriptionOf(props),
        ...(DECORATIVE.has(name)
            ? { decorative: props.decorative === true }
            : {}),
    };
}

/** The elements drawn as the boxes of a `<matrixInput>` or a
 * `<fractionInput>`: on the JavaScript core its `_matrixComponentInput`s
 * or `_fractionInputComponent`s, on the cells core the `mathInput`s inside
 * it (a matrix's in a `span` per row). */
const BOXES = new Set([
    "_matrixComponentInput",
    "_fractionInputComponent",
    "mathInput",
]);

/** The boxes of the `<matrixInput>` or `<fractionInput>` `element`, in the
 * order drawn: row by row, or the numerator and the denominator. An input
 * in its description isn't one. */
export function boxElements(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): HeadlessFlatDastElement[] {
    return (element.children ?? []).flatMap((child) => {
        if (typeof child === "string") return [];
        const inner = (flatDast.elements as any)[child.id] as
            HeadlessFlatDastElement | undefined;
        if (inner?.type !== "element") return [];
        if (BOXES.has(inner.name)) return [inner];
        // The cells core's rows.
        return inner.name === "span" ? boxElements(flatDast, inner) : [];
    });
}

/** Whether each box of the `<matrixInput>` or `<fractionInput>` `element`
 * is sent a name of its own: a short description that isn't blank, and no
 * two boxes the same. Its wording is the core's, not checked. `false` with
 * no box. */
export function boxesNamed(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): boolean {
    const names = boxElements(flatDast, element).map((box) =>
        (
            shortDescriptionOf(
                (box.data?.props ?? {}) as Record<string, unknown>,
            ) ?? ""
        ).trim(),
    );
    return (
        names.length > 0 &&
        names.every((n) => n !== "") &&
        new Set(names).size === names.length
    );
}

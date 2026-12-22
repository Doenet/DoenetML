/**
 * The marker a list item is drawn with, as the cases check it (`renders`
 * in `docs/tags/README.md`): `marker`, the text before the item, the same
 * for every core, made from what a core sends in its flat DAST.
 *
 * - The cells core sends each `<li>` its marker as `label` (`1.`, `•`),
 *   which the prototype's `li.tsx` draws.
 * - The JavaScript core sends the `<ol>` or `<ul>` its `marker`, `numbered`
 *   and `level`, and sends no item a marker: its `list.tsx` draws a native
 *   list, the item's marker the browser's, from the list's style (its
 *   `marker`, or by its level: `decimal`, `lower-alpha`, `lower-roman`,
 *   `upper-alpha`, `upper-roman`; `disc`, `circle`, `square`) and the
 *   item's place among the items drawn. A numbered marker is written
 *   `1.`, `a.`, `i.`, `A.`, `I.`, and a bullet `•`, `◦`, `▪`.
 */
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";

/** The fields a `renders` check may name for a list item. */
export const LIST_ITEM_FIELDS = new Set(["marker"]);

const NUMBERED = [
    "decimal",
    "lower-alpha",
    "lower-roman",
    "upper-alpha",
    "upper-roman",
];
const BULLETS: Record<string, string> = { disc: "•", circle: "◦", square: "▪" };
const UNNUMBERED = ["disc", "circle", "square"];

function propsOf(element: HeadlessFlatDastElement): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

function roman(n: number): string {
    const parts: [number, string][] = [
        [1000, "m"],
        [900, "cm"],
        [500, "d"],
        [400, "cd"],
        [100, "c"],
        [90, "xc"],
        [50, "l"],
        [40, "xl"],
        [10, "x"],
        [9, "ix"],
        [5, "v"],
        [4, "iv"],
        [1, "i"],
    ];
    let out = "";
    for (const [value, letters] of parts) {
        while (n >= value) {
            out += letters;
            n -= value;
        }
    }
    return out;
}

function alpha(n: number): string {
    let out = "";
    while (n > 0) {
        n -= 1;
        out = String.fromCharCode(97 + (n % 26)) + out;
        n = Math.floor(n / 26);
    }
    return out;
}

/** The browser's marker for the `n`th item of a list of `style`. */
export function nativeMarker(style: string, n: number): string {
    switch (style) {
        case "decimal":
            return `${n}.`;
        case "lower-alpha":
            return `${alpha(n)}.`;
        case "upper-alpha":
            return `${alpha(n).toUpperCase()}.`;
        case "lower-roman":
            return `${roman(n)}.`;
        case "upper-roman":
            return `${roman(n).toUpperCase()}.`;
        default:
            return BULLETS[style] ?? "•";
    }
}

/** The style the JavaScript core's `list.tsx` gives a list. */
function jsStyle(props: Record<string, any>, name: string): string {
    const level = typeof props.level === "number" ? props.level : 1;
    const marker = typeof props.marker === "string" ? props.marker : "";
    if (
        props.numbered === true ||
        (props.numbered === undefined && name === "ol")
    ) {
        if (marker !== "") {
            const first = marker[0];
            if (first === "1") return "decimal";
            if (first === "a") return "lower-alpha";
            if (first === "i") return "lower-roman";
            if (first === "A") return "upper-alpha";
            if (first === "I") return "upper-roman";
        }
        return NUMBERED[(level - 1) % NUMBERED.length];
    }
    // A marker that is no bullet style falls back to the level's, as in
    // `list.tsx`.
    if (UNNUMBERED.includes(marker.toLowerCase())) return marker.toLowerCase();
    return UNNUMBERED[(level - 1) % UNNUMBERED.length];
}

/** The elements of `flatDast` by id: an array, or (the cells bridge's)
 * an object keyed by id. */
function entries(
    flatDast: HeadlessFlatDast,
): [number, HeadlessFlatDastElement][] {
    return Object.entries(flatDast.elements as unknown as object)
        .filter(([, e]) => e && (e as any).type === "element")
        .map(([k, e]) => [Number(k), e as HeadlessFlatDastElement]);
}

/** The element whose children include the element `id`, if any. */
function parentOf(
    flatDast: HeadlessFlatDast,
    id: number,
): HeadlessFlatDastElement | null {
    for (const [, element] of entries(flatDast)) {
        if (
            (element.children ?? []).some(
                (c) => typeof c !== "string" && c.id === id,
            )
        ) {
            return element;
        }
    }
    return null;
}

/** A list item's marker; `null` when `element` is no list item. */
export function describeListItem(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
): { marker: string } | null {
    if (element.name !== "li") return null;
    const props = propsOf(element);
    // The cells core: the marker the item is sent.
    if (typeof props.label === "string") return { marker: props.label };
    const id = entries(flatDast).find(([, e]) => e === element)?.[0] ?? -1;
    const list = parentOf(flatDast, id);
    if (!list || (list.name !== "ol" && list.name !== "ul")) {
        return { marker: "" };
    }
    // Its place among the items drawn: those sent and not hidden.
    let place = 0;
    for (const child of list.children ?? []) {
        if (typeof child === "string") continue;
        const sibling = (flatDast.elements as any)[child.id] as
            HeadlessFlatDastElement | undefined;
        if (!sibling || sibling.name !== "li") continue;
        if (propsOf(sibling).hidden === true) continue;
        place += 1;
        if (child.id === id) break;
    }
    return { marker: nativeMarker(jsStyle(propsOf(list), list.name), place) };
}

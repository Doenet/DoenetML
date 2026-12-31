/**
 * How a division, a solution and a hint are drawn outside a graph, as the
 * cases check it (`renders` in `docs/tags/README.md`): one description per
 * element, the same for every core, made from the props a core sends in its
 * flat DAST (`HeadlessCore.getFlatDast`), as `./correctness.ts` describes
 * how a submission's correctness is shown.
 *
 * - A division (a `<section>`, a `<problem>`, a `<part>`, …; the cells
 *   core sends each as a `division`, the JavaScript core a `<section>` as a
 *   `division` and the others under their own names) draws a heading: the
 *   words of its label and number, or its title (`heading`, as `shows`
 *   reads text). Both cores send what the prototype's `division.tsx`
 *   reads: `xrefLabel.label`, `codeNumber`, `titlePrefix` and `title`, the
 *   id of its title element, which the renderer draws as
 *   `{titlePrefix}{title}` when it has one, else as `{label} {codeNumber}`
 *   (the JavaScript core puts the whole heading in the label:
 *   `flatDast/jsRustConversions/section.ts`). What isn't sent is read as
 *   the renderer draws it without it: no label, no number, no title. A
 *   list item the JavaScript core draws (a `<part>`, a `<task>`, a
 *   section in an `asList` section) is read by its number as its marker,
 *   `1.`, then its title child; a division it doesn't send in the
 *   prototype's form (a `<definition>`, a `<problems>`), as its own
 *   renderer reads it: its `titlePrefix` and its title child, else its
 *   `title`, the whole heading.
 *   Also `division` (its kind, `divisionType`, else the element's name),
 *   `depth` (the heading's level, `divisionDepth`, else `level`), `boxed`,
 *   `collapsible` and `open`, as drawn: a collapsible division in a box,
 *   one that isn't collapsible open.
 * - A solution draws a disclosure whose summary is its `sectionName`
 *   (`heading`) and whose content shows when it is `open` (`solution.tsx`).
 *   A `<givenAnswer>` is one, headed "Answer".
 * - A hint draws a disclosure whose summary is its title, else "Hint"
 *   (`heading`), and whose content shows when it is `open` (`hint.tsx`).
 *   The cells core sends `title` as its title element's id; the JavaScript
 *   core sends it as text.
 */
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";

/** What an element shows, by its id in `flatDast.elements`: `shows`'s
 * reading (`showsOfElement`), which the caller passes in, since `./shows`
 * reads a graph through `./graphics`, which reads these fields. */
export type TextOf = (flatDast: HeadlessFlatDast, elementId: number) => string;

/** A reading of an element's text for a caller that passes none: its
 * strings, and those of the elements inside it. */
export const plainText: TextOf = (flatDast, elementId) => {
    const element = (flatDast.elements as any)[elementId];
    return ((element?.children ?? []) as unknown[])
        .map((child) =>
            typeof child === "string"
                ? child
                : plainText(flatDast, (child as { id: number }).id),
        )
        .join("");
};

export type DivisionDescription = {
    kind: "division";
    division: string;
    heading: string;
    depth: number | undefined;
    boxed: boolean;
    collapsible: boolean;
    open: boolean;
};

export type DisclosureDescription = {
    kind: "solution" | "hint";
    heading: string;
    open: boolean;
};

/** What is drawn as a solution: a `<givenAnswer>` is one headed "Answer",
 * which the JavaScript core sends by its own name. */
export const SOLUTIONS = new Set(["solution", "givenAnswer"]);

/** The fields a `renders` check may name for these. */
export const DIVISION_FIELDS = new Set([
    "division",
    "heading",
    "depth",
    "boxed",
    "collapsible",
    "open",
]);

/** The sectioning elements, each drawn by the division's renderer. */
export const SECTIONING = new Set([
    "division",
    "aside",
    "article",
    "subsection",
    "subsubsection",
    "problem",
    "exercise",
    "example",
    "theorem",
    "note",
    "proof",
    "question",
    "activity",
    "paragraphs",
    "definition",
    "part",
    "task",
    "objectives",
    "problems",
    "exercises",
]);

function propsOf(element: HeadlessFlatDastElement): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

/** Text as `shows` compares it: runs of whitespace as one space, trimmed. */
function tidy(text: string): string {
    return text.replace(/\s+/g, " ").trim();
}

/** What a title prop names: the text of the element whose id it is, or
 * the text itself; `""` for none. */
function titleText(
    flatDast: HeadlessFlatDast,
    title: unknown,
    textOf: TextOf,
): string {
    if (typeof title === "number") return textOf(flatDast, title);
    if (typeof title === "string") return title;
    return "";
}

/** The fields of a division's heading and frame. */
export function describeDivision(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
    textOf: TextOf = plainText,
): Omit<DivisionDescription, "kind"> {
    const props = propsOf(element);
    let heading: string;
    if (props.isListItem === true) {
        // A list item the JavaScript core draws as an item of its parent's
        // list (`section.tsx`), whatever else it sends (a section in an
        // `asList` section is sent in the prototype's form too): its number
        // as the item's marker, `1.`, then, if it has a title child, its
        // title prefix and that title.
        const title =
            typeof props.titleChildName === "number"
                ? titleText(flatDast, props.titleChildName, textOf)
                : "";
        // A list item the core sends no number for has no marker.
        const marker =
            typeof props.sectionNumber === "string" &&
            props.sectionNumber !== ""
                ? `${props.sectionNumber}. `
                : "";
        heading = `${marker}${title === "" ? "" : (props.titlePrefix ?? "")}${title}`;
    } else if (props.xrefLabel !== undefined) {
        // As the prototype's `division.tsx` draws it: a titled division
        // its `titlePrefix` and its title child, an untitled one its label
        // and its number.
        const label =
            typeof props.xrefLabel?.label === "string"
                ? props.xrefLabel.label
                : "";
        const number =
            typeof props.codeNumber === "string" ? props.codeNumber : "";
        if (typeof props.title === "number") {
            const prefix =
                typeof props.titlePrefix === "string" ? props.titlePrefix : "";
            heading = `${prefix}${titleText(flatDast, props.title, textOf)}`;
        } else {
            heading = `${label} ${number}`;
        }
    } else if (typeof props.titleChildName === "number") {
        // A division the JavaScript core sends as its own renderer reads it
        // (`section.tsx`), not in the prototype's form: a `<definition>`, a
        // `<problems>`. Its heading is its `titlePrefix`
        // and its title child, else its `title`, the whole heading.
        heading = `${props.titlePrefix ?? ""}${titleText(flatDast, props.titleChildName, textOf)}`;
    } else {
        heading = typeof props.title === "string" ? props.title : "";
    }
    const depth = props.divisionDepth ?? props.level;
    return {
        division:
            typeof props.divisionType === "string"
                ? props.divisionType
                : element.name,
        heading: tidy(heading),
        depth: typeof depth === "number" ? depth : undefined,
        // As drawn: a collapsible division is drawn in a box, and one that
        // isn't collapsible is always open (`division.tsx`, `section.tsx`).
        boxed: props.boxed === true || props.collapsible === true,
        collapsible: props.collapsible === true,
        open: props.collapsible !== true || props.open !== false,
    };
}

/** A solution's or a hint's description; `null` for another element. */
export function describeDisclosure(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
    textOf: TextOf = plainText,
): DisclosureDescription | null {
    const props = propsOf(element);
    if (SOLUTIONS.has(element.name)) {
        return {
            kind: "solution",
            heading: tidy(
                typeof props.sectionName === "string" ? props.sectionName : "",
            ),
            open: props.open === true,
        };
    }
    if (element.name === "hint") {
        const title = tidy(titleText(flatDast, props.title, textOf));
        return {
            kind: "hint",
            heading: title === "" ? "Hint" : title,
            open: props.open === true,
        };
    }
    return null;
}

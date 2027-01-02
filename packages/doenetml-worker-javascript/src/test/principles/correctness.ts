/**
 * How a submission's correctness is shown, as the cases check it (`renders`
 * in `docs/principles/README.md`, "Cases"): one description per component
 * outside a graph that shows it, the same for every core, made from the
 * props a core sends in its flat DAST (`HeadlessCore.getFlatDast`), as
 * `./graphics.ts` describes what a graph draws.
 *
 * - An answer, and a container with check work, draw a check-work button
 *   (`checkWork`): what it says (`state`: `unsubmitted`, `correct`,
 *   `incorrect`, `partial` with its `percent`, or `submitted` where
 *   correctness isn't shown), its `label` and whether it is `disabled`.
 *   `null` when the component draws none: an answer in a container whose
 *   check work submits it.
 * - An input shows the correctness of what was submitted (`correctness`:
 *   `correct`, `incorrect`, `partial`, or `none`) as the core tells its
 *   renderer, whether or not that renderer draws a color for it.
 * - A list item's description has its `marker` too (`./listItems.ts`).
 * - A container whose title is drawn in a colored bar (a boxed or
 *   collapsible section) draws its title in a color that shows its progress
 *   (`titleColor`, `titleColorDarkMode`).
 * - A division's description also has its heading and frame, and a
 *   solution and a hint have one of their own (`./divisions.ts`).
 *
 * The same description of an input says how it is presented: a text
 * input's box (`expanded`, `width`, and `height` when expanded) and a math
 * input's `minWidth`, each size as the CSS length its renderer draws
 * (`300px`, `50%`). The JavaScript core sends a text input's `expanded`,
 * and its `width` and `height` as sizes (`{ size, isAbsolute }`), which its
 * renderer draws in pixels or as a percentage (`sizeToCSS`), a `height`
 * only for an expanded input (a one-line input is a line tall); and a math
 * input's `minWidth`, a number its renderer draws in pixels, none below 0.
 * The cells core sends a text input's `expanded` only, which the
 * prototype's renderer draws as a box of several lines, at its own size.
 * A size a core doesn't send is `undefined`: "not sent".
 *
 * It says how it is labeled too: its `label`, typeset, whether that has
 * LaTeX (`labelHasLatex`), and the side of the box the label is on
 * (`labelPosition`, `start` or `end`), all as both cores send them. A
 * choice input drawn as a list of buttons (not `inline`) has no
 * `labelPosition`, its label being above them, and a boolean input drawn
 * as a toggle button none, its label being in it, whatever is sent. An
 * answer's description has these of the one input drawn in it, the one it
 * makes for itself, which no path names, or one written in it. They are
 * what the renderer is sent: that it draws the label on that side is the
 * viewer's to check.
 *
 * A slider's description is the value its handle is at, the value written
 * beside it, its label, its ticks, its width and its short description. The
 * cells core sends its value and its label only.
 *
 * The JavaScript core sends each element what its renderer reads
 * (`checkWork.tsx`): `justSubmitted`, `creditAchieved` (a container's
 * check work its `creditAchievedForCheckWork` when it sends one),
 * `numAttemptsLeft`, `showCorrectness`, `colorCorrectness`, `submitLabel`,
 * `disabled`, and `showCheckWork` on the element that draws an answer's
 * button: the answer, or the one input it sits beside. The cells core
 * sends what the prototype's renderers read (`answer.tsx`,
 * `_check-work.tsx`, `_input-credit.tsx`): an answer's or container's
 * `justSubmitted`, `numSubmissions`, `creditAchieved`, `numAttemptsLeft`,
 * `submitLabel`, `submitLabelNoCorrectness`, `disabled`, and
 * `showCorrectness` only when it is `false`; an input's `creditAchieved`,
 * which it shows while the answer around it was just submitted. What a
 * core doesn't send is read as its renderer draws it without it.
 */
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";
import { LIST_ITEM_FIELDS, describeListItem } from "./listItems";
import {
    DESCRIBED,
    DESCRIPTION_FIELDS,
    SHORT_DESCRIPTION_FIELDS,
    boxElements,
    boxesNamed,
    describeShortDescription,
    descriptionOf,
    shortDescriptionOf,
} from "./descriptions";
import { LAYOUT_FIELDS, describeLayout } from "./layout";
import {
    DIVISION_FIELDS,
    SECTIONING,
    describeDisclosure,
    describeDivision,
    plainText,
    type DisclosureDescription,
    type TextOf,
    type DivisionDescription,
} from "./divisions";

/** What a check-work button says. */
export type CheckWorkState =
    "unsubmitted" | "correct" | "incorrect" | "partial" | "submitted";

export const CHECK_WORK_STATES = new Set<string>([
    "unsubmitted",
    "correct",
    "incorrect",
    "partial",
    "submitted",
]);

export type CheckWork = {
    state: CheckWorkState;
    /** The credit shown as a percent, rounded, only when `partial`. */
    percent?: number;
    /** What the button says before a submission is checked. */
    label: string;
    /** Whether it takes no click: disabled, or no attempts left. */
    disabled: boolean;
};

/** The correctness an input shows. */
export type InputCorrectness = "correct" | "incorrect" | "partial" | "none";

export const INPUT_CORRECTNESS = new Set<string>([
    "correct",
    "incorrect",
    "partial",
    "none",
]);

export type AnswerDescription = {
    kind: "answer";
    checkWork: CheckWork | null;
    /** The text of its `<description>`, or its input's
     * (`./descriptions.ts`); no field when it has none. */
    description?: string;
    /** Its first input's short description (`./descriptions.ts`),
     * `undefined` when it has no input or none is sent. */
    shortDescription?: string;
} & LabelDescription;
/** How an input is labeled. */
export type LabelDescription = {
    /** Its label as typeset, math in `\(…\)`; `""` when it has none. */
    label?: string;
    labelHasLatex?: boolean;
    /** The side of the box its label is on, `start` or `end`; no field for
     * a list of buttons, whose label is above them, nor for a toggle button,
     * whose label is in it. */
    labelPosition?: string;
    /** A choice input's: whether it is a dropdown, not a list of buttons. */
    inline?: boolean;
};
export type InputDescription = LabelDescription & {
    kind: string;
    correctness: InputCorrectness;
    /** The text of its `<description>` (`./descriptions.ts`). */
    description?: string;
    /** What it is named by (`./descriptions.ts`): `undefined` when not
     * sent. */
    shortDescription?: string;
    /** A matrix input's and a fraction input's: whether each of its boxes
     * is sent a name of its own (`./descriptions.ts`). */
    boxesNamed?: boolean;
    /** What each of its boxes shows of a submission, in the order drawn. */
    boxCorrectness?: InputCorrectness[];
    /** The least width of each of its boxes, as a math input's `minWidth`. */
    boxWidths?: (string | undefined)[];
    /** A matrix input's: whether its size controls are drawn. */
    sizeControls?: boolean;
    /** A text input's: whether it is a box of several lines. */
    expanded?: boolean;
    /** A text input's width, and an expanded one's height, as CSS lengths
     * (`300px`, `50%`); `undefined` where the core sends none. */
    width?: string;
    height?: string;
    /** A math input's least width, as a CSS length (`50px`); `undefined`
     * where the core sends none. */
    minWidth?: string;
};
/** A slider's: where its handle is and what is drawn around it. A field a
 * core doesn't send is `undefined`. */
export type SliderDescription = {
    kind: "slider";
    label?: string;
    labelHasLatex?: boolean;
    /** The value its handle is at. */
    value?: number | string;
    /** The value written beside it, as displayed; `""` when it isn't
     * shown. */
    valueShown?: string;
    /** Whether tick marks are drawn. */
    ticks?: boolean;
    /** Its width, a CSS length. */
    width?: string;
    /** What it is named by, its short description (`./descriptions.ts`),
     * `undefined` when none is sent. */
    shortDescription?: string;
};
export type ContainerDescription = Partial<
    Omit<DivisionDescription, "kind">
> & {
    kind: string;
    checkWork: CheckWork | null;
    /** A list item's marker (`./listItems.ts`). */
    marker?: string;
    /** Its title's color, light and dark, when it is drawn in a colored
     * bar. */
    titleColor?: string;
    titleColorDarkMode?: string;
};

/** An image's, a video's, a graph's or a chart's description
 * (`./descriptions.ts`). */
export type DescribedDescription = {
    kind: string;
    description?: string;
    /** Layout fields (`./layout.ts`). */
    [field: string]: unknown;
};

export type CorrectnessDescription =
    | AnswerDescription
    | InputDescription
    | SliderDescription
    | ContainerDescription
    | DisclosureDescription
    | DescribedDescription;

/** The fields a `renders` check may name for these, and in a `checkWork`. */
export const CORRECTNESS_FIELDS = new Set([
    "kind",
    "checkWork",
    "correctness",
    "titleColor",
    "titleColorDarkMode",
    // A list item's marker (`./listItems.ts`).
    ...LIST_ITEM_FIELDS,
    // The description a component is drawn with, and what it is named by
    // (`./descriptions.ts`).
    ...DESCRIPTION_FIELDS,
    ...SHORT_DESCRIPTION_FIELDS,
    // A side-by-side's, an image's and a video's layout (`./layout.ts`).
    ...LAYOUT_FIELDS,
    // A division's heading and frame, a solution's and a hint's
    // (`./divisions.ts`).
    ...DIVISION_FIELDS,
]);
/** The fields of how an input is presented, in an input's description. */
export const PRESENTATION_FIELDS = new Set([
    "expanded",
    "width",
    "height",
    "minWidth",
    "boxCorrectness",
    "boxWidths",
    "sizeControls",
    "label",
    "labelHasLatex",
    "labelPosition",
    "inline",
    // A slider's.
    "value",
    "valueShown",
    "ticks",
]);
export const CHECK_WORK_FIELDS = new Set([
    "state",
    "percent",
    "label",
    "disabled",
]);

/** The inputs that show the correctness of their answer's submission. */
export const INPUTS = new Set([
    "mathInput",
    "textInput",
    "booleanInput",
    "choiceInput",
    "matrixInput",
    "fractionInput",
    // The JavaScript core's `<mathInput>` with `list`, and the list input
    // an answer makes for itself (`<answer><mathList>…`): described as a
    // `mathInput`, the tag written.
    "_mathListInput",
]);

/** The kind an input is described as: the tag an author writes. */
function inputKind(name: string): string {
    return name === "_mathListInput" ? "mathInput" : name;
}

/** The elements that hold a check-work button for what is inside them,
 * with section-wide check work. */
const CONTAINERS = new Set([
    ...SECTIONING,
    // Sent under their own names by both cores (the cells core with no
    // props).
    "statement",
    "introduction",
    "conclusion",
    "document",
    "p",
    "ol",
    "ul",
    "li",
    "div",
    "span",
]);

type Element = HeadlessFlatDastElement | HeadlessFlatDastError;

function propsOf(element: Element): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

function noAttemptsLeft(numAttemptsLeft: unknown): boolean {
    return typeof numAttemptsLeft === "number" && numAttemptsLeft < 1;
}

/** Whether a core is the cells core, by what it sends: the cells core sends
 * a container's without `showCheckWork`, and an answer's with
 * `delegateCheckWork`, which the JavaScript core's answer doesn't send (the
 * cells core sends an answer's `showCheckWork` too, false under
 * `autoSubmit`). */
function isCells(props: Record<string, any>): boolean {
    return !("showCheckWork" in props) || "delegateCheckWork" in props;
}

/** What a credit shows, as each core's renderer reads it: the JavaScript
 * core's (`calculateValidationState`) exactly 1 correct, exactly 0
 * incorrect, anything else partial; the prototype's (`validationState`,
 * `useInputCreditClass`) 1 or more correct, 0 or less incorrect, a credit
 * that isn't a number 0. */
function shownCredit(
    sent: unknown,
    cells: boolean,
): "correct" | "incorrect" | "partial" {
    if (cells) {
        const credit =
            typeof sent === "number" && Number.isFinite(sent) ? sent : 0;
        return credit >= 1 ? "correct" : credit <= 0 ? "incorrect" : "partial";
    }
    return sent === 1 ? "correct" : sent === 0 ? "incorrect" : "partial";
}

/** The state of a check-work button that was or wasn't just submitted
 * (`validated`), for the credit `credit` as `cells`'s renderer or the
 * JavaScript core's reads it, shown or not (`showCorrectness`): as
 * `checkWork.tsx` and `_check-work.tsx` draw it. */
function buttonState(
    validated: boolean,
    credit: unknown,
    showCorrectness: boolean,
    cells: boolean,
): Pick<CheckWork, "state" | "percent"> {
    if (!validated) return { state: "unsubmitted" };
    if (!showCorrectness) return { state: "submitted" };
    const shown = shownCredit(credit, cells);
    if (shown !== "partial") return { state: shown };
    const n = typeof credit === "number" ? credit : NaN;
    return {
        state: "partial",
        percent: Math.round((cells && !Number.isFinite(n) ? 0 : n) * 100),
    };
}

/** The button the JavaScript core's element draws from `props`
 * (`createCheckWorkComponent`). */
function jsButton(props: Record<string, any>): CheckWork {
    const validated =
        props.justSubmitted === true || noAttemptsLeft(props.numAttemptsLeft);
    return {
        ...buttonState(
            validated,
            props.creditAchievedForCheckWork ?? props.creditAchieved,
            props.showCorrectness !== false,
            false,
        ),
        label: String(props.submitLabel ?? ""),
        disabled:
            Boolean(props.disabled) || noAttemptsLeft(props.numAttemptsLeft),
    };
}

/** The button the cells core's answer or container draws from `props`:
 * submitted when it has a submission and was just submitted. A container's
 * needs no submission of its own: its answers all just submitted are enough,
 * as where its check work is turned on after them (`SubmitAllButton`'s
 * `validationState`). It is disabled only with no attempts left (`SubmitAllButton` passes
 * its `numAttemptsLeft`, and no `disabled`). */
function cellsButton(
    props: Record<string, any>,
    { container }: { container: boolean },
): CheckWork {
    const submitted = container
        ? props.justSubmitted === true
        : props.numSubmissions > 0 && props.justSubmitted !== false;
    const showCorrectness = props.showCorrectness !== false;
    return {
        ...buttonState(
            submitted || noAttemptsLeft(props.numAttemptsLeft),
            props.creditAchieved,
            showCorrectness,
            true,
        ),
        label: String(
            (showCorrectness
                ? props.submitLabel
                : props.submitLabelNoCorrectness) ??
                (showCorrectness ? "Check Work" : "Submit Response"),
        ),
        disabled:
            (!container && Boolean(props.disabled)) ||
            noAttemptsLeft(props.numAttemptsLeft),
    };
}

/** The elements inside `element`, at any depth, in document order. */
function descendants(
    flatDast: HeadlessFlatDast,
    element: Element,
): HeadlessFlatDastElement[] {
    const found: HeadlessFlatDastElement[] = [];
    function visit(children: HeadlessFlatDastContent[]) {
        for (const child of children) {
            if (typeof child === "string") continue;
            const el = flatDast.elements[child.id] as Element | undefined;
            if (!el || el.type !== "element") continue;
            found.push(el);
            visit(el.children ?? []);
        }
    }
    visit(element.children ?? []);
    return found;
}

/** What an answer's check-work button shows: on the JavaScript core, the
 * one the answer draws, or the one input inside it that draws it
 * (`showCheckWork`); on the cells core, the answer's, unless a container's
 * check work submits it (`delegateCheckWork` without
 * `delegateCheckWorkToInput`). */
function answerCheckWork(
    flatDast: HeadlessFlatDast,
    answer: HeadlessFlatDastElement,
): CheckWork | null {
    const props = propsOf(answer);
    if (isCells(props)) {
        if (props.delegateCheckWork && !props.delegateCheckWorkToInput) {
            return null;
        }
        return cellsButton(props, { container: false });
    }
    if (props.showCheckWork === true) return jsButton(props);
    for (const el of descendants(flatDast, answer)) {
        if (INPUTS.has(el.name) && propsOf(el).showCheckWork === true) {
            return jsButton(propsOf(el));
        }
    }
    return null;
}

/** The answer around `input`, if any: on the cells core, the one whose
 * submission its renderer shows (`AnswerJustSubmittedContext`). */
function answerAround(
    flatDast: HeadlessFlatDast,
    input: HeadlessFlatDastElement,
): HeadlessFlatDastElement | null {
    for (const el of Object.values(
        flatDast.elements as unknown as Record<string, Element>,
    )) {
        if (el?.type !== "element" || el.name !== "answer") continue;
        if (descendants(flatDast, el).some((d) => d === input)) return el;
    }
    return null;
}

/** The correctness an input shows. The JavaScript core: when its
 * `colorCorrectness` holds and what it shows was just submitted, or no
 * attempts are left, its `creditAchieved` (exactly 1 correct, exactly 0
 * incorrect, else partial). The cells core: its `creditAchieved` (1 or more
 * correct, more than 0 partial), while the answer that reads it was just
 * submitted (the `answerJustSubmitted` it is sent, else the answer around
 * it); none outside an answer. */
function inputCorrectness(
    flatDast: HeadlessFlatDast,
    input: HeadlessFlatDastElement,
): InputCorrectness {
    const props = propsOf(input);
    if ("colorCorrectness" in props || "justSubmitted" in props) {
        const shown =
            props.colorCorrectness === true &&
            (props.justSubmitted === true ||
                noAttemptsLeft(props.numAttemptsLeft));
        return shown
            ? shownCredit(
                  props.creditAchievedForCheckWork ?? props.creditAchieved,
                  false,
              )
            : "none";
    }
    // An input outside its answer (`forAnswer`) is sent that answer's
    // `answerJustSubmitted`; one inside it reads the answer around it.
    let submitted: boolean;
    if (typeof props.answerJustSubmitted === "boolean") {
        submitted = props.answerJustSubmitted;
    } else {
        const answer = answerAround(flatDast, input);
        if (!answer) return "none";
        const a = propsOf(answer);
        submitted = a.numSubmissions > 0 && a.justSubmitted !== false;
    }
    if (
        !submitted ||
        typeof props.creditAchieved !== "number" ||
        Number.isNaN(props.creditAchieved)
    ) {
        return "none";
    }
    return shownCredit(props.creditAchieved, true);
}

/** A size as its renderer draws it, a CSS length: the `{ size, isAbsolute }`
 * both cores send, in its `unit` where one is sent (`em`), else in pixels
 * where `isAbsolute`, else as a percentage, as `sizeToCSS` reads it;
 * `undefined` for one not sent. An input's sizes and a graph's `width`
 * (`./graphics.ts`) are read by it. */
export function cssSize(size: unknown): string | undefined {
    if (typeof size !== "object" || size === null) return undefined;
    const {
        size: n,
        isAbsolute,
        unit,
    } = size as {
        size?: unknown;
        isAbsolute?: unknown;
        unit?: unknown;
    };
    if (typeof n !== "number") return undefined;
    if (typeof unit === "string" && unit !== "") return `${n}${unit}`;
    return `${n}${isAbsolute ? "px" : "%"}`;
}

/** The least width of a math input or of a box, as its renderer draws it:
 * none below 0. */
function leastWidth(props: Record<string, any>): string | undefined {
    return typeof props.minWidth === "number"
        ? `${props.minWidth > 0 ? props.minWidth : 0}px`
        : undefined;
}

/** How the input `element` is presented, the fields its kind has: a text
 * input's `expanded`, `width` and, when expanded, `height`; a math input's
 * `minWidth`. A size the core doesn't send is `undefined`. */
function inputPresentation(
    element: HeadlessFlatDastElement,
): Partial<InputDescription> {
    const props = propsOf(element);
    if (element.name === "textInput") {
        const expanded = props.expanded === true;
        return {
            expanded,
            width: cssSize(props.width),
            // A one-line input is drawn a line tall, whatever its `height`.
            ...(expanded ? { height: cssSize(props.height) } : {}),
        };
    }
    if (element.name === "mathInput") {
        return {
            minWidth: leastWidth(props),
        };
    }
    return {};
}

/** What the slider `element` draws, from what its core sends. */
function describeSlider(element: HeadlessFlatDastElement): SliderDescription {
    const props = propsOf(element);
    return {
        kind: "slider",
        label: props.label,
        labelHasLatex: props.labelHasLatex,
        value: props.value,
        valueShown:
            props.showValue === false
                ? ""
                : props.showValue === undefined ||
                    props.valueForDisplay === undefined
                  ? undefined
                  : String(props.valueForDisplay),
        ticks: props.showTicks,
        width: cssSize(props.width),
        shortDescription: shortDescriptionOf(props),
    };
}

/** How the input `element` is labeled, as the core tells its renderer: a
 * field the core doesn't send is `undefined`. */
function inputLabel(element: HeadlessFlatDastElement): LabelDescription {
    const props = propsOf(element);
    const isChoice = element.name === "choiceInput";
    const inline = props.inline === true;
    // Its label is above a list of buttons, and in a toggle button.
    const hasNoSide = isChoice ? !inline : props.asToggleButton === true;
    return {
        ...(isChoice ? { inline } : {}),
        label: props.label,
        labelHasLatex: props.labelHasLatex,
        ...(hasNoSide ? {} : { labelPosition: props.labelPosition }),
    };
}

/** The one input drawn inside `answer`: the one it makes for itself, or one
 * written in it; `null` when it has none, or several. An input inside
 * another is part of it: a matrix input's boxes, which the cells core sends
 * as math inputs, or an input in a choice. */
function oneInput(
    flatDast: HeadlessFlatDast,
    answer: HeadlessFlatDastElement,
): HeadlessFlatDastElement | null {
    const inputs: HeadlessFlatDastElement[] = [];
    function visit(children: HeadlessFlatDastContent[]) {
        for (const child of children) {
            if (typeof child === "string") continue;
            const el = flatDast.elements[child.id] as Element | undefined;
            if (el?.type !== "element" || propsOf(el).hidden === true) continue;
            // Every input tag's name ends so, one with no correctness of its
            // own to show (`INPUTS`) too.
            if (/Input$/.test(el.name)) inputs.push(el);
            else visit(el.children ?? []);
        }
    }
    visit(answer.children ?? []);
    return inputs.length === 1 ? inputs[0] : null;
}

/** What `element`, outside a graph, shows of a submission's correctness;
 * `null` for an element that shows none. */
export function describeCorrectness(
    flatDast: HeadlessFlatDast,
    element: HeadlessFlatDastElement,
    /** How a division's or a hint's title is read (`./divisions.ts`). */
    textOf: TextOf = plainText,
): CorrectnessDescription | null {
    const props = propsOf(element);
    if (element.name === "answer") {
        // An answer's description is drawn with the input it makes or
        // holds (the JavaScript core moves it there): read there first,
        // else on the answer itself.
        // Its short description is its first input's, which the reader
        // meets (both cores send it there, and none on the answer).
        let description = "";
        let shortDescription: string | undefined;
        let first = true;
        for (const child of element.children ?? []) {
            if (typeof child === "string") continue;
            const inner = (flatDast.elements as any)[child.id];
            if (inner?.type === "element" && INPUTS.has(inner.name)) {
                if (first)
                    shortDescription = shortDescriptionOf(propsOf(inner));
                first = false;
                description = descriptionOf(flatDast, inner, textOf);
                if (description !== "") break;
            }
        }
        if (description === "") {
            description = descriptionOf(flatDast, element, textOf);
        }
        const input = oneInput(flatDast, element);
        return {
            kind: "answer",
            checkWork: answerCheckWork(flatDast, element),
            ...(input ? inputLabel(input) : {}),
            ...(description === "" ? {} : { description }),
            shortDescription,
        };
    }
    if (INPUTS.has(element.name)) {
        return {
            kind: inputKind(element.name),
            correctness: inputCorrectness(flatDast, element),
            ...inputPresentation(element),
            shortDescription: shortDescriptionOf(props),
            ...(element.name === "matrixInput" ||
            element.name === "fractionInput"
                ? {
                      boxesNamed: boxesNamed(flatDast, element),
                      boxCorrectness: boxElements(flatDast, element).map(
                          (box) => inputCorrectness(flatDast, box),
                      ),
                      boxWidths: boxElements(flatDast, element).map((box) =>
                          leastWidth(propsOf(box)),
                      ),
                  }
                : {}),
            ...(element.name === "matrixInput"
                ? { sizeControls: Boolean(props.showSizeControls) }
                : {}),
            ...inputLabel(element),
            // Only when it has one, so the description stays out of the
            // rest of an input's checks.
            ...(descriptionOf(flatDast, element, textOf) === ""
                ? {}
                : { description: descriptionOf(flatDast, element, textOf) }),
        };
    }
    if (element.name === "slider") return describeSlider(element);
    if (DESCRIBED.has(element.name)) {
        return {
            kind: element.name,
            description: descriptionOf(flatDast, element, textOf),
            ...describeLayout(element),
            ...describeShortDescription(element.name, props),
        };
    }
    if (element.name === "sideBySide") {
        return { kind: "sideBySide", ...describeLayout(element) };
    }
    // A solution and a hint: a disclosure (`./divisions.ts`).
    const disclosure = describeDisclosure(flatDast, element, textOf);
    if (disclosure) return disclosure;
    // A container: one of those above, or any element that sends whether
    // it draws a button for the answers in it (`createSubmitAllButton`), as
    // a `<statement>`, an `<introduction>` and a `<conclusion>` do on the
    // JavaScript core.
    if (CONTAINERS.has(element.name) || "createSubmitAllButton" in props) {
        let checkWork: CheckWork | null = null;
        if (isCells(props)) {
            if (props.createSubmitAllButton === true) {
                checkWork = cellsButton(props, { container: true });
            }
        } else if (props.showCheckWork === true) {
            checkWork = jsButton(props);
        }
        const description: ContainerDescription = {
            kind: SECTIONING.has(element.name) ? "division" : element.name,
            checkWork,
            // A division's heading and frame (`./divisions.ts`).
            ...(SECTIONING.has(element.name)
                ? describeDivision(flatDast, element, textOf)
                : {}),
        };
        const item = describeListItem(flatDast, element);
        if (item) description.marker = item.marker;
        // A title is drawn in its color only in a bar: boxed or
        // collapsible (`section.tsx`).
        if (props.boxed === true || props.collapsible === true) {
            description.titleColor = props.titleColor;
            description.titleColorDarkMode = props.titleColorDarkMode;
        }
        return description;
    }
    return null;
}

/** The element drawn for the component `componentIdx`, outside or inside a
 * graph, found from the root through what isn't hidden; `null` if none
 * is. */
export function elementDrawn(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): HeadlessFlatDastElement | null {
    function search(
        children: HeadlessFlatDastContent[],
    ): HeadlessFlatDastElement | null {
        for (const child of children) {
            if (typeof child === "string") continue;
            const element = flatDast.elements[child.id] as Element | undefined;
            if (!element || element.type !== "element") continue;
            if (propsOf(element).hidden === true) continue;
            if (element.data?.id === componentIdx) return element;
            const inside = search(element.children ?? []);
            if (inside) return inside;
        }
        return null;
    }
    return search(flatDast.children);
}

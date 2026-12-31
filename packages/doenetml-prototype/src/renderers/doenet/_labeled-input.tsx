import React from "react";
import { useInMathSlot } from "./_math-slots";
import { Element } from "../element";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { _ServerSafeMath } from "./_server-safe-math";
import { AnswerSubmitContext, useDelegatedCheckWork } from "./_input-credit";
import { suffixedId } from "../utils";
import { useMathJaxOutOfTabOrder } from "@doenet/doenetml-editor/mathjax-tab-order.js";
import { asText } from "./_view-values";
import { useElementHtmlId } from "./ref";

/** The fields every input renderer takes for its label and Aria state. */
export type InputLabelProps = {
    label: string;
    labelHasLatex: boolean;
    labelPosition: "start" | "end";
    /** Description used for Aria state. */
    shortDescription?: string;
    /** The text of a `<label for>` written apart from it, which names it
     * when it has no label of its own (#2927). */
    externalLabel?: string;
    /** That `<label for>` as the element it is drawn as, which a control
     * whose markup hides its name (MathQuill's textarea) names in its
     * `aria-labelledby` (#2927). */
    externalLabelElementId?: number;
    /** The credit it shows once its answer is submitted (ADR 0077). */
    creditAchieved?: number;
    /** Whether the answer it is for was just submitted: sent to an input
     * that names its answer with `forAnswer`, which has no answer around
     * it to tell it (#3879). */
    answerJustSubmitted?: boolean;
    /** Its own `<label>` child, as an element the view sends apart, with
     * its markup; drawn by the label renderer, as `DoenetViewer` draws it. */
    labelElementId?: number;
    /** Its own `<description>`, an element no element lists as a child,
     * drawn behind an info button (`useDescription`, #2927). */
    descriptionElementId?: number;
};

/** What names a control with these label props, and what describes it,
 * when its own label doesn't (#2927): a `<label for>` written apart from
 * it names it, else its short description; a short description beside a
 * name describes it. Neither is set empty, which would name it nothing. */
export function accessibleName({
    label,
    shortDescription,
    externalLabel,
    externalLabelElementId,
}: Pick<
    InputLabelProps,
    "label" | "shortDescription" | "externalLabel" | "externalLabelElementId"
>) {
    const hasLabel = !!asText(label)?.trim();
    // A `<label for>` drawn as an element names the control natively, as
    // DoenetViewer's does; only a label not drawn needs its text here.
    const external =
        externalLabelElementId != null
            ? undefined
            : asText(externalLabel)?.trim() || undefined;
    const description = asText(shortDescription)?.trim() || undefined;
    // As `DoenetViewer`'s inputs: with no label of its own, the short
    // description names the control, and with one it describes it. A
    // `<label for>` written apart names it natively there; one the view
    // sends no element for names, by its text, a control that has no short
    // description.
    const name = hasLabel ? undefined : (description ?? external);
    return {
        name,
        description: hasLabel ? description : undefined,
    };
}

/** The Aria attributes of a control with these label props
 * (`accessibleName`). */
export function ariaProps(props: InputLabelProps) {
    const { name, description } = accessibleName(props);
    return {
        "aria-label": name,
        "aria-description": description,
    };
}

/**
 * The Aria attributes of a widget of several controls (a number line, an
 * orbital diagram): a group named by its own label (`ownLabelId`, the id
 * that is drawn with) and by a `<label for>` written apart from it, else
 * by its short description, which describes it when it has a name. None
 * when it has no name.
 */
export function useGroupProps(
    {
        label,
        shortDescription,
        externalLabel,
        externalLabelElementId,
    }: InputLabelProps,
    ownLabelId: string | undefined,
) {
    const externalId = useElementHtmlId(externalLabelElementId);
    const ownId = asText(label)?.trim() ? ownLabelId : undefined;
    const labelledBy = [ownId, externalId].filter(Boolean).join(" ");
    if (labelledBy) {
        return {
            role: "group",
            "aria-labelledby": labelledBy,
            "aria-description": asText(shortDescription)?.trim() || undefined,
        };
    }
    const { name } = accessibleName({
        label: "",
        shortDescription,
        externalLabel,
        externalLabelElementId,
    });
    return name ? { role: "group", "aria-label": name } : {};
}

/**
 * A control beside its label, in `DoenetViewer`'s markup (its
 * `textInput.tsx`, `mathInput.tsx`): an inline `span` with the input's id,
 * a `<label for>` before or after (as `labelPosition` says) when there is
 * a label, and between them an inline-flex row holding the control and,
 * when the input's answer delegates its check work to it, the answer's
 * check-work button. On a server it renders as `server`, what the control
 * shows as text, with no control.
 */
export function LabeledInput({
    className,
    bare = false,
    wrapTrailing = false,
    stacked = false,
    stretch = false,
    htmlId,
    labelProps,
    server,
    trailing,
    children,
}: React.PropsWithChildren<{
    /** The class of the frame (and of the server rendering). */
    className: string;
    /** No class on the frame, as `DoenetViewer`'s text and math inputs,
     * whose control carries their classes. */
    bare?: boolean;
    /** The check-work button in an inline-flex span of its own, as
     * `DoenetViewer`'s text input puts its trailing controls. */
    wrapTrailing?: boolean;
    /** The control and its check-work button in a column, capped at the
     * text's width, as `DoenetViewer` stacks an expanded text input's. */
    stacked?: boolean;
    /** Stacked, the row stretched to the column, as `DoenetViewer`'s is
     * for an expanded input of a relative width, so it measures against
     * it; one of an absolute width keeps the shrink-to-fit row. */
    stretch?: boolean;
    htmlId?: string;
    labelProps: InputLabelProps;
    server: React.ReactNode;
    /** What follows the check-work button in the row, as `DoenetViewer`
     * draws an input's description button there. */
    trailing?: React.ReactNode;
}>) {
    const onServer = useAppSelector(renderingOnServerSelector);
    const checkWork = useDelegatedCheckWork(htmlId);
    const inMathSlot = useInMathSlot();
    if (onServer) {
        return (
            // Bare, the class is the control's (DoenetViewer's styles for
            // it would land on this span too).
            <span className={bare ? undefined : className} id={htmlId}>
                {server}
            </span>
        );
    }
    const label = inputLabel(htmlId, labelProps, inMathSlot);
    const end = labelProps.labelPosition === "end";
    return (
        <span
            id={htmlId}
            className={bare ? undefined : className}
            style={{ display: "inline" }}
        >
            {end ? null : label}
            <span
                style={{
                    display: "inline-flex",
                    ...(stacked
                        ? { flexDirection: "column", maxWidth: "100%" }
                        : {}),
                    alignItems: "flex-start",
                    verticalAlign: "baseline",
                    ...(stacked && stretch ? { width: "100%" } : {}),
                }}
            >
                {children}
                {checkWork && wrapTrailing ? (
                    <span
                        style={{
                            display: "inline-flex",
                            alignItems: "flex-start",
                        }}
                    >
                        {checkWork}
                    </span>
                ) : (
                    checkWork
                )}
                {trailing}
            </span>
            {end ? label : null}
        </span>
    );
}

/** The id of an input's label, as `DoenetViewer`'s text and math inputs
 * name it. */
export function inputLabelId(htmlId: string | undefined) {
    return suffixedId(htmlId, "-input-label");
}

/** An input's own label as `DoenetViewer`'s `<label>` component draws it:
 * the label element the view sends, with its markup, or else its text in
 * a span. Null when it has no label. */
export function ownLabel(
    labelProps: Pick<
        InputLabelProps,
        "label" | "labelHasLatex" | "labelElementId"
    >,
): React.ReactNode {
    if (!asText(labelProps.label)?.trim()) {
        return null;
    }
    return labelProps.labelElementId != null ? (
        <Element id={labelProps.labelElementId} />
    ) : (
        <span>
            {processLabelWithMath(labelProps.label, labelProps.labelHasLatex)}
        </span>
    );
}

/** An input's `<label for>`, or null when it has no label. */
function inputLabel(
    htmlId: string | undefined,
    labelProps: InputLabelProps,
    inMathSlot: boolean,
) {
    if (!asText(labelProps.label)?.trim()) {
        return null;
    }
    return (
        <InputLabel
            htmlId={htmlId}
            labelProps={labelProps}
            inMathSlot={inMathSlot}
        />
    );
}

function InputLabel({
    htmlId,
    labelProps,
    inMathSlot,
}: {
    htmlId: string | undefined;
    labelProps: InputLabelProps;
    inMathSlot: boolean;
}) {
    // Out of sight in a slot, its math gets no tab stop, as in
    // `DoenetViewer`: MathJax gives every expression one, and a keyboard
    // user would land on nothing they can see. The ref is attached only
    // there.
    const slotLabelRef = React.useRef<HTMLLabelElement>(null);
    useMathJaxOutOfTabOrder(slotLabelRef);
    const end = labelProps.labelPosition === "end";
    return (
        // In an expression's slot the label is kept for a screen reader
        // only, as `DoenetViewer`'s: the expression names the input.
        <label
            ref={inMathSlot ? slotLabelRef : undefined}
            id={inputLabelId(htmlId)}
            htmlFor={suffixedId(htmlId, "_input")}
            className={inMathSlot ? "visually-hidden" : undefined}
            style={
                inMathSlot
                    ? undefined
                    : end
                      ? { marginInlineStart: "2px" }
                      : { marginInlineEnd: "2px" }
            }
        >
            {/* `DoenetViewer`'s `<label>` component draws its own span. */}
            {labelProps.labelElementId != null ? (
                <Element id={labelProps.labelElementId} />
            ) : (
                <span>
                    {processLabelWithMath(
                        labelProps.label,
                        labelProps.labelHasLatex,
                    )}
                </span>
            )}
        </label>
    );
}

/** The Aria attributes of an input's control (a text or boolean input's
 * `<input>`): those of `ariaProps`, and `aria-labelledby` its label when it
 * has one, as `DoenetViewer`'s. A `<label for>` written apart from it names
 * the control natively, so, as `DoenetViewer`'s, its text is no
 * `aria-label` (2b3e0c63 draws that label as a `<label for>`). */
export function controlAriaProps(
    htmlId: string | undefined,
    labelProps: InputLabelProps,
) {
    return {
        ...ariaProps({ ...labelProps, externalLabel: undefined }),
        "aria-labelledby": asText(labelProps.label)?.trim()
            ? inputLabelId(htmlId)
            : undefined,
    };
}

/**
 * A labeled text field whose text is sent when the student commits it (on
 * Enter or blur), not on every keystroke: what a `numberInput` or a
 * `mathInput` holds is what the text parses to. When the value the core
 * holds changes, the field shows it.
 */
export function CommitField({
    className,
    bare,
    htmlId,
    labelProps,
    current,
    commit,
}: {
    className: string;
    bare?: boolean;
    htmlId?: string;
    labelProps: InputLabelProps;
    /** The value the core holds, as text. */
    current: string;
    commit: (text: string) => void;
}) {
    // What the student has typed and not yet committed
    const [text, setText] = React.useState(current);
    React.useEffect(() => setText(current), [current]);
    const submit = React.useContext(AnswerSubmitContext);
    const send = () => {
        if (text !== current) {
            commit(text);
        }
    };
    return (
        <LabeledInput
            className={className}
            bare={bare}
            htmlId={htmlId}
            labelProps={labelProps}
            server={current}
        >
            <input
                type="text"
                id={suffixedId(htmlId, "_input")}
                value={text}
                className="text-input"
                {...controlAriaProps(htmlId, labelProps)}
                onChange={(e) => setText(e.target.value)}
                onBlur={send}
                onKeyUp={(e) => {
                    if (e.key === "Enter") {
                        send();
                        // Enter submits the answer it sits in.
                        submit?.();
                    }
                }}
            />
        </LabeledInput>
    );
}

/**
 * Creates a React node out of a label string that (possibly) contains math.
 * If `labelHasLatex` is false, no math processing is attempted.
 */
export function processLabelWithMath(
    label: string | undefined,
    labelHasLatex: boolean,
): React.ReactNode {
    label = asText(label)?.trim() || "";
    if (!label) {
        return null;
    }
    if (!labelHasLatex) {
        return label;
    }
    // If a label contains math, it is delimted by `\(` and `\)`.
    // We split the label on those delimiters, and wrap the math parts in a math component.
    const labelParts = label.split(/\\\(|\\\)/);
    return labelParts.map((part, index) => {
        if (index % 2 === 0) {
            return part;
        } else {
            // In the span an `<m>` draws, as `DoenetViewer`'s label holds it.
            return (
                <span key={index}>
                    <_ServerSafeMath>{part}</_ServerSafeMath>
                </span>
            );
        }
    });
}

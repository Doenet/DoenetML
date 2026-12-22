import React from "react";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { _ServerSafeMath } from "./_server-safe-math";
import { AnswerSubmitContext, useDelegatedCheckWork } from "./_input-credit";
import { suffixedId } from "../utils";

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
    /** The credit it shows once its answer is submitted (ADR 0077). */
    creditAchieved?: number;
};

/** What names a control with these label props, and what describes it,
 * when its own label doesn't (#2927): a `<label for>` written apart from
 * it names it, else its short description; a short description beside a
 * name describes it. Neither is set empty, which would name it nothing. */
export function accessibleName({
    label,
    shortDescription,
    externalLabel,
}: Pick<InputLabelProps, "label" | "shortDescription" | "externalLabel">) {
    const hasLabel = !!label?.trim();
    const external = externalLabel?.trim() || undefined;
    const description = shortDescription?.trim() || undefined;
    const name = hasLabel ? undefined : (external ?? description);
    return {
        name,
        description: hasLabel || external ? description : undefined,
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
    htmlId,
    labelProps,
    server,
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
    htmlId?: string;
    labelProps: InputLabelProps;
    server: React.ReactNode;
}>) {
    const onServer = useAppSelector(renderingOnServerSelector);
    const checkWork = useDelegatedCheckWork(htmlId);
    if (onServer) {
        return (
            <span className={className} id={htmlId}>
                {server}
            </span>
        );
    }
    const label = inputLabel(htmlId, labelProps);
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
                    alignItems: "flex-start",
                    verticalAlign: "baseline",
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
            </span>
            {end ? label : null}
        </span>
    );
}

/**
 * A control inside its label, the label's text before it (or after it, as
 * `labelPosition` says): the prototype's own markup, which the slider
 * keeps until it is drawn as `DoenetViewer` draws it. The label names the
 * control even when the label is empty, by the text the control shows. On
 * a server it renders as `server`, with no control.
 */
export function WrappedLabeledInput({
    className,
    htmlId,
    labelProps,
    server,
    children,
}: React.PropsWithChildren<{
    className: string;
    htmlId?: string;
    labelProps: InputLabelProps;
    server: React.ReactNode;
}>) {
    const onServer = useAppSelector(renderingOnServerSelector);
    if (onServer) {
        return (
            <span className={className} id={htmlId}>
                {server}
            </span>
        );
    }
    return (
        <span className={`${className} input`} id={htmlId}>
            <label className={`input-label-${labelProps.labelPosition}`}>
                <span className="input-label">
                    {processLabelWithMath(
                        labelProps.label,
                        labelProps.labelHasLatex,
                    )}
                </span>
                {children}
            </label>
        </span>
    );
}

/** The id of an input's label, as `DoenetViewer`'s text and math inputs
 * name it. */
export function inputLabelId(htmlId: string | undefined) {
    return suffixedId(htmlId, "-input-label");
}

/** An input's `<label for>`, or null when it has no label. */
function inputLabel(htmlId: string | undefined, labelProps: InputLabelProps) {
    if (!labelProps.label?.trim()) {
        return null;
    }
    const end = labelProps.labelPosition === "end";
    return (
        <label
            id={inputLabelId(htmlId)}
            htmlFor={suffixedId(htmlId, "_input")}
            style={
                end ? { marginInlineStart: "2px" } : { marginInlineEnd: "2px" }
            }
        >
            {processLabelWithMath(labelProps.label, labelProps.labelHasLatex)}
        </label>
    );
}

/** The Aria attributes of an input's control: those of `ariaProps`, and
 * `aria-labelledby` its label when it has one, as `DoenetViewer`'s. */
export function controlAriaProps(
    htmlId: string | undefined,
    labelProps: InputLabelProps,
) {
    return {
        ...ariaProps(labelProps),
        "aria-labelledby": labelProps.label?.trim()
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
    label = label?.trim() || "";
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
            return <_ServerSafeMath key={index}>{part}</_ServerSafeMath>;
        }
    });
}

import React from "react";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { _ServerSafeMath } from "./_server-safe-math";
import { AnswerSubmitContext, useInputCreditClass } from "./_input-credit";
import "./text-input.css";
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
 * A control beside its label. On a server it renders as `server`, what the
 * control shows as text, with no control.
 */
export function LabeledInput({
    className,
    htmlId,
    labelProps,
    server,
    labelFor,
    children,
}: React.PropsWithChildren<{
    className: string;
    htmlId?: string;
    labelProps: InputLabelProps;
    server: React.ReactNode;
    /** The id of the control, for a control a `<label>` can't hold (a
     * MathQuill field, which names itself from `aria-labelledby`): its
     * label is then a `<label for>` beside it, with the id `labelId` gives,
     * as in `DoenetViewer`, not a `<label>` around it. */
    labelFor?: { controlId?: string; labelId?: string };
}>) {
    const onServer = useAppSelector(renderingOnServerSelector);
    const creditClass = useInputCreditClass(labelProps.creditAchieved);
    if (onServer) {
        return (
            <span className={className} id={htmlId}>
                {server}
            </span>
        );
    }
    const outerClass = `${className} input${creditClass ? ` ${creditClass}` : ""}`;
    if (labelFor) {
        const text = processLabelWithMath(
            labelProps.label,
            labelProps.labelHasLatex,
        );
        const label = text ? (
            <label
                id={labelFor.labelId}
                htmlFor={labelFor.controlId}
                className="input-label"
            >
                {text}
            </label>
        ) : null;
        const atEnd = labelProps.labelPosition === "end";
        return (
            <span className={outerClass} id={htmlId}>
                <span className={`input-label-${labelProps.labelPosition}`}>
                    {atEnd ? null : label}
                    {children}
                    {atEnd ? label : null}
                </span>
            </span>
        );
    }
    return (
        <span className={outerClass} id={htmlId}>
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

/**
 * A labeled text field whose text is sent when the student commits it (on
 * Enter or blur), not on every keystroke: what a `numberInput` or a
 * `mathInput` holds is what the text parses to. When the value the core
 * holds changes, the field shows it.
 */
export function CommitField({
    className,
    htmlId,
    labelProps,
    current,
    commit,
}: {
    className: string;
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
            htmlId={htmlId}
            labelProps={labelProps}
            server={current}
        >
            <input
                type="text"
                id={suffixedId(htmlId, "_input")}
                value={text}
                {...ariaProps(labelProps)}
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

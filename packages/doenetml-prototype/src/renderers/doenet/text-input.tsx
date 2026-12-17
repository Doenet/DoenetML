import React from "react";
import { BasicComponent } from "../types";
import { useCore } from "./_core";
import { ariaProps, InputLabelProps, LabeledInput } from "./_labeled-input";
import { suffixedId } from "../utils";
import { useTypedText } from "./_typed-text";

/** Validation state for answer submissions */
export type ValidationState =
    "unvalidated" | "correct" | "incorrect" | "partialcorrect";

type TextInputData = {
    props: {
        immediateValue: string;
        /**
         * Whether to use a textarea instead of an input.
         */
        expanded: boolean;
        validationState: ValidationState;
    } & InputLabelProps;
};

/** A text field. Every keystroke is sent; Enter and blur commit it. */
export const TextInput: BasicComponent<TextInputData> = ({ node, htmlId }) => {
    const core = useCore();
    const id = node.data.id;
    const { immediateValue: value, expanded, ...labelProps } = node.data.props;

    const sendTyped = React.useCallback(
        (text: string) => {
            // Settles once the core's answer is in the store.
            return core.requestProp(id, "immediateValue", text);
        },
        [core, id],
    );
    const [text, type] = useTypedText(value, sendTyped);

    // Entering what was typed: a request for `value` (#3277).
    const updateValue = () => {
        core.requestProp(id, "value", text);
    };

    // TODO: change style to gray out when disabled
    const control = {
        id: suffixedId(htmlId, "_input"),
        value: text,
        ...ariaProps(labelProps),
        onChange: (
            e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>,
        ) => type(e.target.value),
        onBlur: updateValue,
        onKeyUp: (e: React.KeyboardEvent) => {
            if (e.key === "Enter") {
                updateValue();
            }
        },
    };

    return (
        <LabeledInput
            className="text-input"
            htmlId={htmlId}
            labelProps={labelProps}
            server={value}
        >
            {expanded ? (
                <textarea {...control} />
            ) : (
                <input type="text" {...control} />
            )}
        </LabeledInput>
    );
};

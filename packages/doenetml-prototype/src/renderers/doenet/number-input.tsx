import React from "react";
import { BasicComponent } from "../types";
import { CommitField, InputLabelProps } from "./_labeled-input";
import { useCoreAction } from "./_core-action";

type NumberInputData = {
    props: {
        /** NaN when no number is entered. */
        value: number;
    } & InputLabelProps;
};

/**
 * NumberInput renders a text field for a number. The number is sent when
 * the student commits it (on Enter or blur), not on every keystroke; empty
 * text is no number.
 */
export const NumberInput: BasicComponent<NumberInputData> = ({
    node,
    htmlId,
}) => {
    const send = useCoreAction("numberInput", node.data.id);
    const { value, ...labelProps } = node.data.props;
    if (value === undefined) {
        return null;
    }
    return (
        <CommitField
            className="text-input number-input"
            bare
            htmlId={htmlId}
            labelProps={labelProps}
            current={Number.isNaN(value) ? "" : String(value)}
            commit={(text) => {
                const n = text.trim() === "" ? null : Number(text);
                if (n !== null && Number.isNaN(n)) {
                    return;
                }
                send("updateValue", { value: n });
            }}
        />
    );
};

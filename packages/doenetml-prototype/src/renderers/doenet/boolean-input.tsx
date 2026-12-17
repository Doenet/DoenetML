import React from "react";
import classNames from "classnames";
import { BasicComponent } from "../types";
import { useCore } from "./_core";
import { ariaProps, InputLabelProps, LabeledInput } from "./_labeled-input";
import "./boolean-input.css";
import { suffixedId } from "../utils";

type BooleanInputData = {
    props: {
        asToggleButton: boolean;
        immediateValue: boolean;
        disabled?: boolean;
    } & InputLabelProps;
};

/**
 * BooleanInput component renders a checkbox input for boolean values. 
 * 
 * Sample code
 * -----------
 * ```
   Some stuff <booleanInput><label>Hello there!</label></booleanInput> and more
  <booleanInput asToggleButton><label>Hello there!</label></booleanInput>
  <booleanInput labelPosition="start"><label>Hello there!</label></booleanInput>
  ```
 */
export const BooleanInput: BasicComponent<BooleanInputData> = ({
    node,
    htmlId,
}) => {
    const core = useCore();
    const {
        immediateValue,
        asToggleButton,
        disabled = false,
        ...labelProps
    } = node.data.props;

    return (
        <LabeledInput
            className={classNames("boolean-input", {
                "as-toggle-button": asToggleButton,
            })}
            htmlId={htmlId}
            labelProps={labelProps}
            server={immediateValue ? "true" : "false"}
        >
            <input
                type="checkbox"
                id={suffixedId(htmlId, "_input")}
                checked={immediateValue}
                disabled={disabled}
                {...ariaProps(labelProps)}
                onChange={() => {
                    core.requestProp(node.data.id, "value", !immediateValue);
                }}
            />
        </LabeledInput>
    );
};

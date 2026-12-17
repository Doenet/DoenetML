import React from "react";
import { BasicComponent } from "../types";
import { useCore } from "./_core";
import { processLabelWithMath } from "./_labeled-input";

import "./_button.css";
import { suffixedId } from "../utils";

type ButtonData = {
    props: {
        clickAction: "updateValue" | "callAction" | "triggerActions";
        label: string;
        labelHasLatex: boolean;
        disabled: boolean;
    };
};

/**
 * A basic button. Not used directly, but as the renderer for `callAction`, `updateValue`, and `triggerActions` components. 
 * 
 * Sample code
 * -----------
 ```
    <number name="count">0</number>
    <boolean name="active">false</boolean>
    <sampleRandomNumbers name="dice" from="1" to="6" />

    <p>Count: $count</p>
    <p>Active: $active</p>
    <p>Dice roll: $dice</p>

    <updateValue target="$count" newValue="$count + 1" type="number">
    <label>Increment</label>
    </updateValue>

    <callAction target="$dice" actionName="resample">
    <label>Roll Dice</label>
    </callAction>

    <triggerSet>
    <label>Reset All <m>val</m></label>
    <updateValue target="$count" newValue="0" type="number" />
    <updateValue target="$active" newValue="true" type="boolean" />
    </triggerSet>
```
 */
export const Button: BasicComponent<ButtonData> = ({ node, htmlId }) => {
    const core = useCore();
    const { label, disabled, labelHasLatex } = node.data.props;

    // A button presses: the core's `trigger` (ADR 0120, Decision 4).
    const onClick = React.useCallback(() => {
        core.trigger(node.data.id);
    }, [core, node.data.id]);

    const displayLabel = processLabelWithMath(label, labelHasLatex);

    return (
        <span id={htmlId}>
            <button
                className="button action-button"
                id={suffixedId(htmlId, "_button")}
                disabled={disabled}
                onClick={onClick}
            >
                {displayLabel}
            </button>
        </span>
    );
};

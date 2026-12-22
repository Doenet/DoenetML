import React from "react";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { Action } from "@doenet/doenetml-worker";
import { coreActions } from "../../state/redux-slices/core";
import { processLabelWithMath } from "./_labeled-input";

import { Button as UiComponentsButton } from "@doenet/ui-components";
// Its buttons' own styles, which a host page may not load.
import "@doenet/ui-components/style.css";
// `DoenetViewer`'s own stylesheet for its buttons, so the two can't drift.
import "../../../../doenetml/src/Viewer/renderers/button.css";
import { suffixedId } from "../utils";
import { Element } from "../element";

type ButtonData = {
    props: {
        clickAction: "updateValue" | "callAction" | "triggerActions";
        label: string;
        labelHasLatex: boolean;
        /** Its own `<label>` child, as an element the view sends apart,
         * with its markup; drawn as `DoenetViewer` draws it. */
        labelElementId?: number;
        disabled: boolean;
        /** Its style; `highContrastColor` fills it, as `DoenetViewer`'s. */
        selectedStyle?: { highContrastColor?: string };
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
    const dispatch = useAppDispatch();
    const {
        clickAction,
        label,
        disabled,
        labelHasLatex,
        selectedStyle,
        labelElementId,
    } = node.data.props;

    const onClick = React.useCallback(() => {
        const action: Action = {
            component: node.name,
            componentIdx: node.data.id,
            actionName: clickAction,
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    }, [dispatch, node.name, node.data.id, clickAction]);

    const displayLabel = processLabelWithMath(label, labelHasLatex);

    // `DoenetViewer`'s markup (its `button.tsx` outside a graph): an
    // inline-block wrapper and ui-components' `Button`, kept no taller than
    // an inline check-work button (its `button.css`).
    return (
        <div id={htmlId} style={{ display: "inline-block" }}>
            <UiComponentsButton
                id={suffixedId(htmlId, "_button")}
                className="doenet-inline-action-button"
                disabled={disabled}
                onClick={onClick}
                fillColor={selectedStyle?.highContrastColor}
                // As `DoenetViewer`'s: with no label, the default "Button"
                // as the button's own text, with no label span.
                value={displayLabel ? undefined : "Button"}
            >
                {displayLabel ? (
                    <span className="doenet-button-label">
                        {/* The span `DoenetViewer`'s `<label>` draws. */}
                        {labelElementId != null ? (
                            <Element id={labelElementId} />
                        ) : (
                            <span>{displayLabel}</span>
                        )}
                    </span>
                ) : undefined}
            </UiComponentsButton>
        </div>
    );
};

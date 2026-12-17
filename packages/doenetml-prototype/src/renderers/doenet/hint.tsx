import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { useCore } from "./_core";

type HintData = {
    props: {
        /** Whether the student has opened the hint; kept by the core. */
        open: boolean;
    };
};

/**
 * Hint renders a disclosure that shows its children when opened.
 *
 * Sample code
 * -----------
 * ```
   <hint><p>Try factoring first.</p></hint>
  ```
 */
export const Hint: BasicComponentWithPassthroughChildren<HintData> = ({
    node,
    children,
    htmlId,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const id = node.data.id;
    const open = node.data.props.open;

    const core = useCore();

    const onToggle = React.useCallback(
        (e: React.SyntheticEvent<HTMLDetailsElement>) => {
            const nowOpen = e.currentTarget.open;
            if (nowOpen === open) {
                return;
            }
            core.requestProp(id, "open", nowOpen);
        },
        [core, id, open],
    );

    return (
        <details
            className="hint"
            id={htmlId}
            open={open}
            onToggle={onServer ? undefined : onToggle}
        >
            <summary>Hint</summary>
            {open ? children : null}
        </details>
    );
};

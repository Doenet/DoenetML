import React from "react";
import type { CoreAction } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../state/hooks";
import { coreActions } from "../state/redux-slices/core";

/**
 * Send actions of `node` to the core. Returns a stable callback
 * `(actionName, args = {})` that dispatches the action and returns the
 * dispatched thunk (a promise that settles once the core's updates are in
 * the store).
 *
 * `component` is the component the core is told the action is for; it is
 * `node.name` unless given. The callback reads the component and its index
 * as they are at the latest render, so a handler made once (a JSXGraph
 * event handler) never sends a stale one.
 */
export function useCoreAction(
    node: { name: string; data: { id: number } },
    component: string = node.name,
) {
    const dispatch = useAppDispatch();
    const target = React.useRef({ component, componentIdx: node.data.id });
    target.current = { component, componentIdx: node.data.id };
    return React.useCallback(
        (actionName: string, args: CoreAction["args"] = {}) => {
            const action: CoreAction = {
                ...target.current,
                actionName,
                args,
            };
            return dispatch(coreActions.dispatchAction(action));
        },
        [dispatch],
    );
}

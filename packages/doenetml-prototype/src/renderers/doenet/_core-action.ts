import React from "react";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";

/**
 * Send an action of the component `componentIdx` to the core:
 * `send(actionName, args)` dispatches it and resolves once the updates it
 * caused are in the store (it never rejects; a failure is logged). The
 * function keeps its identity while the component does.
 */
export function useCoreAction(component: string, componentIdx: number) {
    const dispatch = useAppDispatch();
    return React.useCallback(
        (actionName: string, args: Record<string, unknown> = {}) =>
            dispatch(
                coreActions.dispatchAction({
                    component,
                    componentIdx,
                    actionName,
                    args,
                }),
            ) as Promise<void>,
        [dispatch, component, componentIdx],
    );
}

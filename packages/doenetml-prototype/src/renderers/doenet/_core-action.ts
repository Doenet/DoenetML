import React from "react";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { withDrag } from "./jsxgraph/drag";

/**
 * Send an action of the component `componentIdx` to the core:
 * `send(actionName, args)` dispatches it and resolves once the updates it
 * caused are in the store (it never rejects; a failure is logged). The
 * function keeps its identity while the component does. A move sent
 * during a drag names the drag (`withDrag`).
 */
export function useCoreAction(component: string, componentIdx: number) {
    const dispatch = useAppDispatch();
    return React.useCallback(
        (actionName: string, args: Record<string, unknown> = {}) => {
            const raw = (sent: Record<string, unknown>) =>
                dispatch(
                    coreActions.dispatchAction({
                        component,
                        componentIdx,
                        actionName,
                        args: sent,
                    }),
                ) as Promise<void>;
            // A drag's moves name it (`./jsxgraph/drag`).
            return raw(
                withDrag(
                    `${componentIdx}:${actionName}`,
                    actionName,
                    args,
                    raw,
                ),
            );
        },
        [dispatch, component, componentIdx],
    );
}

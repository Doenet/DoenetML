import React from "react";
import type { PropChange } from "@doenet/doenetml-core";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";

/**
 * What a renderer asks of the core (ADR 0120, Decision 4): new values of
 * its element's public properties, and the three verbs for what is not a
 * value. Each call's reply is applied to the flat DAST, and settles once
 * it is.
 */
export function useCore() {
    const dispatch = useAppDispatch();
    return React.useMemo(
        () => ({
            /** Ask for new values of properties, in one tick. */
            request: (changes: PropChange[]) =>
                dispatch(coreActions.request(changes)),
            /** Ask for one property of one component. */
            requestProp: (
                component: number,
                prop: string,
                value: unknown,
                index?: number,
            ) =>
                dispatch(
                    coreActions.request([
                        {
                            component,
                            prop,
                            value,
                            ...(index !== undefined ? { index } : {}),
                        },
                    ]),
                ),
            /** Submit an answer, the answers a container holds, or every
             * answer. */
            submit: (component?: number) =>
                dispatch(coreActions.submit(component)),
            /** Press a button, or click something a button waits on. */
            trigger: (component: number) =>
                dispatch(coreActions.trigger(component)),
            /** Open a solution, asking the host first when it must. */
            revealSolution: (component: number) =>
                dispatch(coreActions.revealSolution(component)),
        }),
        [dispatch],
    );
}

/** The properties of an element a consumer may request now: its
 * `writable`, which the core API sends with each element. */
export function writableOf(node: { data: unknown }): string[] {
    return (node.data as { writable?: string[] }).writable ?? [];
}

/**
 * A switch of what a graph object shows as open or dashed (an endpoint's
 * `open`; an equilibrium point's, line's or curve's `stable`, which it
 * shows as open or dashed when false): the request that flips it, given
 * whether it shows open or dashed now. None when it has no such switch.
 */
export function switchRequest(
    writable: string[],
    shownOpen: boolean,
): { prop: string; value: boolean } | undefined {
    if (writable.includes("open")) return { prop: "open", value: !shownOpen };
    if (writable.includes("stable"))
        return { prop: "stable", value: shownOpen };
    return undefined;
}

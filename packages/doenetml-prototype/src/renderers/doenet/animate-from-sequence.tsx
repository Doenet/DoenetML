import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";

type AnimateFromSequenceData = {
    props: {
        animationOn: boolean;
        /** Milliseconds between steps. */
        animationInterval: number;
    };
};

/** The step the current core takes when `animationInterval` is no number. */
const DEFAULT_INTERVAL = 1000;

/**
 * An `<animateFromSequence>` draws nothing: it is its animation's clock. A
 * core that keeps no clock (the cells core, ADR 0116) is asked for each step:
 * while `animationOn` holds, `advanceAnimation` is sent every
 * `animationInterval` ms, the next timer set only once the step is answered,
 * so steps never queue behind a slow tick. A step that arrives after the
 * animation stopped changes nothing. It is started and stopped by the
 * document (a `<callAction>`, an input bound to `animationOn`).
 */
export const AnimateFromSequence: BasicComponent<AnimateFromSequenceData> = ({
    node,
}) => {
    const dispatch = useAppDispatch();
    const { animationOn, animationInterval } = node.data.props;
    const interval =
        Number.isFinite(animationInterval) && animationInterval > 0
            ? animationInterval
            : DEFAULT_INTERVAL;

    React.useEffect(() => {
        if (!animationOn) return;
        let stopped = false;
        let timer: ReturnType<typeof setTimeout> | undefined;
        const action: Action = {
            component: node.name,
            componentIdx: node.data.id,
            actionName: "advanceAnimation",
            args: {},
        };
        const step = () => {
            timer = setTimeout(async () => {
                if (stopped) return;
                try {
                    await dispatch(coreActions.dispatchAction(action));
                } finally {
                    if (!stopped) step();
                }
            }, interval);
        };
        step();
        return () => {
            stopped = true;
            clearTimeout(timer);
        };
    }, [animationOn, interval, dispatch, node.name, node.data.id]);

    return null;
};

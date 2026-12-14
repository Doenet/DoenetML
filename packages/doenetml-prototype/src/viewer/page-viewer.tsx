import React from "react";
import { DoenetMLFlags } from "../DoenetML";
import { useAppDispatch, useAppSelector } from "../state/hooks";
import { dastActions, errorsSelector } from "../state/redux-slices/dast";
import { Element } from "../renderers";
import { globalActions } from "../state/redux-slices/global";
import type { CoreType } from "../state/redux-slices/core/slice";
import type { Attempt } from "../state/redux-slices/core/thunks";
import { setHost } from "../host";
import type { HostSettings } from "../host";

export function PageViewer({
    source,
    flags,
    darkMode,
    coreType = "rust",
    attempt = {},
    host,
}: {
    source: string;
    flags: DoenetMLFlags;
    darkMode: string;
    coreType?: CoreType;
    /** The attempt to load; the document reloads when it names another. */
    attempt?: Attempt;
    /** The host's attempt and callbacks; the latest are used. */
    host?: HostSettings;
}) {
    if (host) {
        setHost(host);
    }
    const dispatch = useAppDispatch();
    const errors = useAppSelector(errorsSelector);
    const isInErrorState = errors.length > 0;

    React.useEffect(() => {
        dispatch(globalActions.watchForDarkModePreferenceChange());
    }, []);

    const flagsKey = JSON.stringify(flags);
    // The saved state is read when the attempt loads, so a new one alone
    // does not reload it, as in `DoenetViewer`.
    const { initialState: _initialState, ...attemptNamed } = attempt;
    const attemptKey = JSON.stringify(attemptNamed);
    React.useEffect(() => {
        dispatch(
            dastActions.setSourceAndStartWorker({
                source,
                flags,
                coreType,
                attempt,
            }),
        );
        // `flags` and `attempt` are fresh objects every render, but the core
        // should only restart when their values change, so depend on their
        // serialized values (`flagsKey`, `attemptKey`).
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [source, coreType, flagsKey, attemptKey]);

    if (isInErrorState) {
        return `Error: ${JSON.stringify(errors)}`;
    }

    // Render the document element
    return <Element id={0} ancestors="" annotation="original" />;
}

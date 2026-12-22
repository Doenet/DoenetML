import React from "react";
import { DoenetMLFlags } from "../DoenetML";
import { useAppDispatch, useAppSelector } from "../state/hooks";
import { dastActions, flatDastSelector } from "../state/redux-slices/dast";
import { Element } from "../renderers";
import { globalActions } from "../state/redux-slices/global";
import type { Attempt } from "../state/redux-slices/core/thunks";
import type { StoreExtra } from "../state/store";
import type { HostSettings } from "../host";

export function PageViewer({
    source,
    flags,
    darkMode,
    attempt = {},
    host,
}: {
    source: string;
    flags: DoenetMLFlags;
    /** "dark", "light", or "system" to follow the OS. */
    darkMode?: string;
    /** The attempt to load; the document reloads when it names another. */
    attempt?: Attempt;
    /** The host's attempt and callbacks; the latest are used. */
    host?: HostSettings;
}) {
    const dispatch = useAppDispatch();
    if (host) {
        // Its store's host (`makeStore`): the latest callbacks are used.
        dispatch(((_d: unknown, _g: unknown, extra: StoreExtra) =>
            extra.host.set(host)) as any);
    }

    React.useEffect(() => {
        dispatch(globalActions.watchForDarkModePreferenceChange(darkMode));
    }, [darkMode]);

    // The document's diagnostics, for tests in the page, as `DoenetViewer`
    // gives them (`returnDiagnostics1`). Only a core that sends them (the
    // cells core) fills them.
    const diagnostics = useAppSelector(flatDastSelector).diagnostics;
    const diagnosticsRef = React.useRef(diagnostics);
    diagnosticsRef.current = diagnostics;
    React.useEffect(() => {
        (window as any).returnDiagnostics1 = () => diagnosticsRef.current ?? [];
        return () => {
            delete (window as any).returnDiagnostics1;
        };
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
                attempt,
            }),
        );
        // `flags` and `attempt` are fresh objects every render, but the core
        // should only restart when their values change, so depend on their
        // serialized values (`flagsKey`, `attemptKey`).
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [source, flagsKey, attemptKey]);

    // The document is rendered whatever the parser found in its source:
    // the cells core shows a syntax error as a box where it is, beside the
    // content around it (its ADR 0096), and a warning (a deprecation, an
    // attribute's case) goes to the diagnostics, not over the document.
    return <Element id={0} ancestors="" annotation="original" />;
}

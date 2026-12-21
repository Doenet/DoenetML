import React from "react";
import { DoenetMLFlags } from "../DoenetML";
import { useAppDispatch, useAppSelector, useAppStore } from "../state/hooks";
import { dastActions, flatDastSelector } from "../state/redux-slices/dast";
import { Element } from "../renderers";
import { globalActions } from "../state/redux-slices/global";
import type { Attempt } from "../state/redux-slices/core/thunks";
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
    /** The host's attempt and callbacks; the latest are used. They are
     * kept beside this document's store, so another document on the page
     * has its own. */
    host?: HostSettings;
}) {
    const store = useAppStore();
    if (host) {
        store.instance.host = host;
    }
    const dispatch = useAppDispatch();

    // The theme: the host's when it names one (the editor passes the one
    // it resolved from its own `darkMode`), and otherwise the system's,
    // followed as it changes.
    React.useEffect(() => {
        if (darkMode === "dark" || darkMode === "light") {
            dispatch(globalActions.setDarkMode(darkMode === "dark"));
            return;
        }
        if (typeof window === "undefined" || !window.matchMedia) {
            return;
        }
        const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
        const listener = () =>
            dispatch(globalActions.setDarkMode(mediaQuery.matches));
        mediaQuery.addEventListener("change", listener);
        listener();
        return () => mediaQuery.removeEventListener("change", listener);
    }, [darkMode, dispatch]);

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

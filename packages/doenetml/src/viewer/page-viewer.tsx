import React from "react";
import { DoenetMLFlags } from "../DoenetML";
import { useAppDispatch, useAppSelector, useAppStore } from "../state/hooks";
import { dastActions, flatDastSelector } from "../state/redux-slices/dast";
import { Element } from "../renderers";
import {
    followDarkModeSetting,
    globalActions,
} from "../state/redux-slices/global";
import type { Attempt } from "../state/redux-slices/core/thunks";
import {
    listenForFlushState,
    listenForSubmitAllAnswers,
    leaveDocument,
    listenForPageHide,
    stateToGoOnFrom,
    type HostSettings,
} from "../host";
import { localizeDiagnostics } from "../state/instance";
import { refusalNotes } from "../state/refusal-notes";
import { selfSelector as coreSelector } from "../state/redux-slices/core/slice";
import { coreActions } from "../state/redux-slices/core";
import {
    ContentCatalogsContext,
    localeResourceKey,
    useT,
    type Translator,
} from "../i18n";
import {
    CORE_START_FAILED_DOCUMENT_MESSAGE,
    CORE_START_FAILED_MESSAGE,
    CORE_START_MISSING_FILE_MESSAGE,
} from "../state/boot";

/** What the first failure to start says, beside its "Try again", as
 * `DocViewer`'s `CORE_START_FAILED_RETRY_MESSAGE`: no advice to reload,
 * which restarts every document on the page. */
const CORE_START_FAILED_RETRY_MESSAGE = "This document could not be started.";
import type { ReaderStyleOverrides } from "@doenet/utils";
import { StateLoadNotice } from "./state-load-notice";

export function PageViewer({
    source,
    flags,
    darkMode,
    attempt = {},
    styleOverrides = null,
    host,
    render = true,
}: {
    source: string;
    flags: DoenetMLFlags;
    /** "dark", "light", or "system" to follow the OS. */
    darkMode?: string;
    /** The attempt to load; the document reloads when it names another. */
    attempt?: Attempt;
    /** The reader's style overrides, as `DoenetViewer`'s: the document
     * draws with them, and a change redraws it without reloading. */
    styleOverrides?: ReaderStyleOverrides | null;
    /** The host's attempt and callbacks; the latest are used. They are
     * kept beside this document's store, so another document on the page
     * has its own. */
    host?: HostSettings;
    /** `false` runs the core, reporting to the host as ever, and draws
     * nothing, as `DoenetViewer`'s `render={false}`. */
    render?: boolean;
}) {
    const store = useAppStore();
    if (host) {
        store.instance.host = host;
    }
    store.instance.styleOverrides = styleOverrides;
    const dispatch = useAppDispatch();

    // A change of the reader's style overrides after the load is sent to
    // the core, as `DocViewer` sends `setStyleOverrides`; the load draws
    // with the latest. Compared by value: a host may pass a fresh but
    // equal object each render.
    const styleKey = JSON.stringify(styleOverrides);
    const sentStyleKey = React.useRef(styleKey);
    React.useEffect(() => {
        if (sentStyleKey.current === styleKey) return;
        sentStyleKey.current = styleKey;
        dispatch(coreActions.setStyleOverrides(styleOverrides));
        // `styleKey` is `styleOverrides` by value.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [styleKey]);

    // The theme: the host's when it names one (the editor passes the one
    // it resolved from its own `darkMode`), and otherwise the system's,
    // followed as it changes.
    React.useEffect(() => {
        return followDarkModeSetting(darkMode, (dark) =>
            dispatch(globalActions.setDarkMode(dark)),
        );
    }, [darkMode, dispatch]);

    // A host's request to report the state now, before it takes the
    // document away (`SPLICE.flushState`).
    React.useEffect(() => listenForFlushState(store.instance), [store]);

    // A host's request to submit every answer (`SPLICE.submitAllAnswers`).
    React.useEffect(
        () =>
            listenForSubmitAllAnswers(
                store.instance,
                () => store.dispatch(coreActions.submitAllAnswers()),
                () => store.instance.worker != null,
            ),
        [store],
    );

    // And what the worker's throttle holds back, when the page hides or is
    // hidden, before it can go away with no time to ask the worker (#1726).
    React.useEffect(() => listenForPageHide(store.instance), [store]);

    // The document's diagnostics, for tests in the page, as `DoenetViewer`
    // gives them (`returnDiagnostics1`): in the chrome's language, as the
    // host's callback gets them (#3997). Only a core that sends them (the
    // cells core) fills them.
    const diagnostics = useAppSelector(flatDastSelector).diagnostics;
    const documentNumber = useAppSelector((s) => s.dast.documentNumber);
    // What the last document refused is told of an element by its number,
    // which is another element's in this one.
    React.useLayoutEffect(
        () => refusalNotes(store.instance).clear(),
        [store, documentNumber],
    );
    const diagnosticsRef = React.useRef(diagnostics);
    diagnosticsRef.current = diagnostics;
    React.useEffect(() => {
        (window as any).returnDiagnostics1 = () =>
            localizeDiagnostics(store.instance, diagnosticsRef.current ?? []);
        return () => {
            delete (window as any).returnDiagnostics1;
        };
    }, [store]);

    const flagsKey = JSON.stringify(flags);
    // The catalogs loaded for the content's language, an authored
    // `<document lang>` among them, handed to the core beside the host's,
    // as `DocViewer` hands its core the catalogs it loaded: a host that
    // names a language and passes no catalogs gets the document's words in
    // it. One that arrives after the load reloads the document, as a new
    // `documentLocale` does, which is `DocViewer`'s rebuild on a content
    // catalog's arrival.
    const contentCatalogs = React.useContext(ContentCatalogsContext);
    const withCatalogs: Attempt = contentCatalogs
        ? {
              ...attempt,
              localeData: {
                  locale: attempt.localeData?.locale ?? "en",
                  resources: {
                      ...contentCatalogs,
                      ...attempt.localeData?.resources,
                  },
              },
          }
        : attempt;
    // The saved state is read when the attempt loads, so a new one alone
    // does not reload it, as in `DoenetViewer`. The catalogs count by the
    // languages they are of, not their text.
    const {
        initialState: _initialState,
        localeData,
        ...attemptNamed
    } = withCatalogs;
    const attemptKey = JSON.stringify({
        ...attemptNamed,
        locale: localeData?.locale,
        catalogs: localeResourceKey(localeData?.resources),
        // The host's own, as before, by their text.
        hostCatalogs: attempt.localeData?.resources,
    });
    // A reader's "Try again" after the core failed to start (#1712, as
    // `DocViewer`'s `retryGeneration`): its bump starts the load over. One
    // retry a document: a failure after it is final, and says to reload.
    const [retryGeneration, setRetryGeneration] = React.useState(0);
    const loadKey = `${source}\u0000${flagsKey}\u0000${attemptKey}`;
    const [retriedLoad, setRetriedLoad] = React.useState<string | null>(null);
    // The work the last load was of, and the host and the saved state it
    // gave as of the last render, which are that load's until this one.
    const workKey = `${source}\u0000${JSON.stringify(attemptNamed)}`;
    const loadedWork = React.useRef<string>(undefined);
    const lastRender = React.useRef({
        host: store.instance.host,
        given: attempt.initialState,
    });
    React.useEffect(() => {
        const { instance } = store;
        let goOnFrom;
        if (loadedWork.current !== undefined) {
            const { host, given } = lastRender.current;
            leaveDocument(instance, host);
            if (loadedWork.current === workKey) {
                goOnFrom = stateToGoOnFrom(
                    instance,
                    given,
                    attempt.initialState,
                );
            }
        }
        loadedWork.current = workKey;
        dispatch(
            dastActions.setSourceAndStartWorker({
                source,
                flags,
                attempt: withCatalogs,
                goOnFrom,
            }),
        );
        // `flags` and `attempt` are fresh objects every render, but the core
        // should only restart when their values change, so depend on their
        // serialized values (`flagsKey`, `attemptKey`).
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [source, flagsKey, attemptKey, retryGeneration]);
    // After the load above, which reads the last render's.
    React.useEffect(() => {
        lastRender.current = {
            host: store.instance.host,
            given: attempt.initialState,
        };
    });

    // A document the core could not load: its message, in place of the
    // document, as `DoenetViewer`'s failure pane, rather than a blank page;
    // and beneath it the host's words when it couldn't give the saved work.
    const { loadError, loadErrorKind, stillLoading } =
        useAppSelector(coreSelector);
    const t = useT();
    if (!render) {
        return null;
    }
    if (loadError != null) {
        // Only a worker that would not start is worth another try, once:
        // a document that can't be built fails the same way again (#1920).
        const offerRetry =
            loadError === CORE_START_FAILED_MESSAGE && retriedLoad !== loadKey;
        return (
            <div
                className="doenet-load-failed"
                role="alert"
                style={{
                    backgroundColor: "var(--lightRed)",
                    color: "var(--canvasText)",
                    borderWidth: 3,
                    borderStyle: "solid",
                    borderColor: "var(--mainRed)",
                    fontSize: "1.3em",
                    marginInlineStart: "20px",
                    marginTop: "20px",
                    padding: "0.5em",
                }}
            >
                {offerRetry
                    ? t(
                          "core-start-failed-retry",
                          undefined,
                          CORE_START_FAILED_RETRY_MESSAGE,
                      )
                    : loadErrorKind === "document"
                      ? documentBuildFailedMessage(t, loadError)
                      : loadErrorKind === "file"
                        ? missingFileMessage(t, loadError)
                        : loadFailedMessage(t, loadError)}
                {offerRetry ? (
                    <div style={{ marginTop: "0.5em" }}>
                        <button
                            type="button"
                            onClick={() => {
                                setRetriedLoad(loadKey);
                                setRetryGeneration((g) => g + 1);
                            }}
                        >
                            {t("core-start-retry", undefined, "Try again")}
                        </button>
                    </div>
                ) : null}
                {/* The host's words about the saved work, when it couldn't
                    give it, beneath the give-up message whatever the order
                    they came in (#1741, defect 2): the notice the document
                    draws, here where there is no document. */}
                <StateLoadNotice />
            </div>
        );
    }

    // The core's wasm is taking a while on a slow connection (#6009). What
    // was drawn before, of a document being replaced, stays.
    const stillLoadingNotice = stillLoading ? (
        <p role="status" style={{ marginInlineStart: "20px" }}>
            {t(
                "document-still-loading",
                undefined,
                "This document is still loading. On a slow connection, this can take a few minutes.",
            )}
        </p>
    ) : null;

    // The document is rendered whatever the parser found in its source:
    // the cells core shows a syntax error as a box where it is, beside the
    // content around it (its ADR 0096), and a warning (a deprecation, an
    // attribute's case) goes to the diagnostics, not over the document.
    return (
        <>
            {stillLoadingNotice}
            <Element
                key={documentNumber}
                id={0}
                ancestors=""
                annotation="original"
            />
        </>
    );
}

/**
 * A document that could not be built: `core-start-failed-document`, then
 * its cause, as `DocViewer`'s pane. It offers no retry, since the same
 * source fails the same way.
 */
export function documentBuildFailedMessage(
    t: Translator,
    cause: string,
): string {
    const message = t(
        "core-start-failed-document",
        undefined,
        CORE_START_FAILED_DOCUMENT_MESSAGE,
    );
    return cause ? `${message} ${cause}` : message;
}

/**
 * A document that lacks a file it needs: `core-start-missing-file`, then
 * which file, for whoever serves the page.
 */
export function missingFileMessage(t: Translator, cause: string): string {
    const message = t(
        "core-start-missing-file",
        undefined,
        CORE_START_MISSING_FILE_MESSAGE,
    );
    return cause ? `${message} (${cause})` : message;
}

/**
 * A failed load's message in the reader's language: the prototype's own
 * messages are catalog keys' English fallbacks (a worker that never
 * started, `core-start-failed`, as `DocViewer`'s; a failure with no message,
 * `document-load-failed`); any other is the core's or the worker's words.
 */
export function loadFailedMessage(t: Translator, loadError: string): string {
    if (loadError === CORE_START_FAILED_MESSAGE) {
        return t("core-start-failed", undefined, CORE_START_FAILED_MESSAGE);
    }
    if (loadError === "") {
        return t(
            "document-load-failed",
            undefined,
            "The document could not be loaded.",
        );
    }
    return loadError;
}

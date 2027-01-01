import {
    SourceNodesContext,
    dastNodePosition,
    useSourceNavigation,
    type SourceNodes,
} from "./source-navigation";
import { useSpliceSavedState } from "./splice-get-state";
import { StateLoadNoticeContext } from "./viewer/state-load-notice";
import { WaitingForSavedWorkContext } from "./viewer/waiting-for-saved-work";
import { useVariantIndex } from "./use-variant-index";
import React from "react";
// `@doenet/utils`'s context, as `DoenetViewer`'s, so a viewer inside the
// editor, or on a page with MathJax of its own, shares the page's MathJax
// rather than loading a second. It provides `better-react-mathjax`'s
// context, which the renderers' `MathJax` reads.
import { LazyMathJaxContext, mayTypesetMath } from "./lazy-mathjax";
import { mathjaxConfig } from "@doenet/utils";
import type {
    DiagnosticRecord,
    ErrorRecord,
    ReaderStyleOverrides,
    ThemeSetting,
    WarningRecord,
} from "@doenet/utils";
import { PageViewer } from "./viewer/page-viewer";
import { withErrorsAndWarnings } from "./host";
import { IdPrefixContext } from "./renderers/utils";
import { AnswerResponsesContext } from "./renderers/doenet/_answer-responses";
import { Provider } from "react-redux";
import type { DoenetStore } from "./state/store";
import { useDoenetStore } from "./state/use-doenet-store";
import type {
    DocumentStructure,
    GeneratedVariant,
} from "@doenet/doenetml-worker";
import type { StateReport } from "./host";
import type { LocaleData } from "@doenet/i18n";
import { WithVirtualKeyboard } from "./viewer/virtual-keyboard";
import {
    DocumentI18nProvider,
    I18nProvider,
    resolveHostUiLocale,
    useLocaleCatalogs,
    useT,
    useUiLocale,
} from "./i18n";
import { useAppSelector } from "./state/hooks";
import {
    DEFAULT_DOENET_VIEWER_URL,
    HostUrlsProvider,
} from "./viewer/host-urls";
import { darkModeSelector } from "./state/redux-slices/global/slice";
import VariantSelect from "./renderers/doenet/_variant-select";

export type DoenetMLFlags = {
    showCorrectness: boolean;
    readOnly: boolean;
    solutionDisplayMode:
        "button" | "buttonRequirePermission" | "displayed" | "none";
    showFeedback: boolean;
    showHints: boolean;
    allowLoadState: boolean;
    allowSaveState: boolean;
    saveRendererState: boolean;
    allowSaveEvents: boolean;
    messageParent: boolean;
    autoSubmit: boolean;
    /** A cap on how many times each answer can be submitted; `null`, none. */
    maxNumAttempts: number | null;
};

type DoenetMLFlagsSubset = Partial<DoenetMLFlags>;

export const defaultFlags: DoenetMLFlags = {
    showCorrectness: true,
    readOnly: false,
    solutionDisplayMode: "button",
    showFeedback: true,
    showHints: true,
    allowLoadState: true,
    allowSaveState: true,
    saveRendererState: false,
    allowSaveEvents: true,
    messageParent: false,
    autoSubmit: false,
    maxNumAttempts: null,
};

/** A range in the DoenetML source, as `DocViewer`'s `SourcePosition`. */
export type SourcePosition = {
    start: { line: number; column: number; offset: number };
    end: { line: number; column: number; offset: number };
};

/**
 * The props a host passes, with the names and types of `DoenetViewer`'s
 * (`packages/doenetml-legacy/src/doenetml.tsx`) and `DocViewer`'s, so that the
 * editor can mount `DoenetML` as its `viewerComponent`
 * (`EditorEmbeddedViewerProps`, which `test/viewer-props.test.ts` checks
 * this against). The README's table says which of them this takes and
 * what each does with each core; those it says are accepted and inactive
 * are taken and not read.
 */
export type DoenetMLProps = {
    doenetML: string;
    flags?: DoenetMLFlagsSubset;
    activityId?: string;
    docId?: string;
    userId?: string;
    attemptNumber?: number;
    requestedVariantIndex?: number;
    /** The last state the host saved from a `reportScoreAndStateCallback`
     * for this attempt, which the load restores. */
    initialState?: Record<string, any> | null;
    reportScoreAndStateCallback?: (data: StateReport) => void;
    setIsInErrorState?: (isInErrorState: boolean) => void;
    generatedVariantCallback?: (data: GeneratedVariant) => void;
    documentStructureCallback?: (data: DocumentStructure) => void;
    initializedCallback?: (data: { activityId: string; docId: string }) => void;
    /** "dark" or "light" pins the theme; "system" (the default) follows
     * the OS's preference, as in `DoenetViewer`. */
    darkMode?: ThemeSetting;
    apiURLs?: {};
    /** The language of the document's words ("Problema 2"), unless its
     * `<document lang>` names another (#2945). */
    documentLocale?: string | null;
    /** FTL catalogs by locale, as `DoenetViewer` takes them; the prototype
     * loads none of its own, so a language without its catalog here
     * shows English. */
    localeResources?: Record<string, string> | null;
    /** Called after each load with its diagnostics (`[]` for none) and the
     * source they are of, and again when an action changes them. */
    setDiagnosticsCallback?: (
        diagnostics: DiagnosticRecord[],
        source: string,
    ) => void;
    /** Called with `{ activityId, docId }`, at most once a load, when a
     * load fails and the document will not be initialized. */
    coreStartFailedCallback?: Function;
    /** Called with the document's root element (`.doenet-document`) when
     * it is mounted. */
    onInit?: (element: HTMLElement) => void;
    /** The MathJax script to load when the page has none, and whether to
     * wait for the page's own, as `DoenetViewer`'s. */
    mathjaxUrl?: string;
    useExistingMathjax?: boolean;
    /** The language of the viewer's own words (buttons, messages), as in
     * `DoenetViewer`; without one, the document's (`documentLocale`). */
    uiLocale?: string | null;
    /** Whether to mount the Doenet virtual keyboard's tray for math inputs
     * (the default), as `DoenetViewer` does. */
    addVirtualKeyboard?: boolean;
    /** Whether the embedding page provides the keyboard, posting its keys
     * to this window as `keyboard` messages (`@doenet/doenetml-iframe`). */
    externalVirtualKeyboardProvided?: boolean;
    /** Where a link to another activity (`<ref to="doenet:…">`) goes, as
     * in `DoenetViewer`: `https://doenet.org/activityViewer` by default. */
    doenetViewerUrl?: string;

    /** Called with the language the viewer's own words are in, once
     * resolved and after each change, as in `DoenetViewer`. */
    resolvedUiLocaleCallback?: (uiLocale: string) => void;
    /** Asked to scroll the document's pane to an offset when a link
     * within the document is followed, as in `DoenetViewer`. */
    requestScrollTo?: (offset: number) => void;
    /** The DoenetML a `copy="doenet:…"` names, as in `DoenetViewer`. */
    fetchExternalDoenetML?: (arg: string) => Promise<string>;
    /** Whether a variant picker shows above the document when it has more
     * than one variant, as in `DoenetViewer`: the variant picked is drawn,
     * and `requestedVariantIndex` is ignored. Not with
     * `allowLoadState`, whose saved state names its own variant. */
    includeVariantSelector?: boolean;
    /** Whether each answer shows a button with the count of responses
     * to it the host gives in `answerResponseCounts`, by the answer's
     * name, as in `DoenetViewer`; a click posts `requestAnswerResponses`. */
    showAnswerResponseButton?: boolean;
    answerResponseCounts?: Record<string, number>;
    /** What the document's html ids start with, as `DoenetViewer`'s: for a
     * document drawn inside another (a code editor's results), whose ids
     * would else repeat its host's. */
    prefixForIds?: string;

    /** `DoenetViewer`'s overrides of what the document says, for an
     * instructor's view: every input disabled, correctness shown, every
     * solution shown. The cells worker takes them among the flags and draws
     * by them without the core (`ForceFlags` in the core API's bridge), so
     * state, saving and grading are as without them. Check work is always
     * shown on the cells core, so `forceUnsuppressCheckWork` changes
     * nothing. */
    forceDisable?: boolean;
    forceShowCorrectness?: boolean;
    forceShowSolution?: boolean;
    forceUnsuppressCheckWork?: boolean;

    /** Where an image's Doenet media lives (`DoenetViewer`'s default when
     * none): an image's `doenet:<id>` source is this and its id. */
    doenetImagesUrl?: string;

    /** The reader's style overrides (a palette, and styles by number), as
     * `DoenetViewer`'s: the document draws with them, and a change redraws
     * it without reloading (#2929). */
    styleOverrides?: ReaderStyleOverrides | null;
    /** `false` runs the core without drawing the document, as
     * `DoenetViewer`'s: the host still gets its callbacks (its document
     * structure, variant, diagnostics). */
    render?: boolean;
    /** Where the document's numbering starts, as `DoenetViewer`'s: the
     * number of its first division on a counter, by the type of a division
     * it counts. The sections share one, and the titled blocks another. A
     * change reloads the document (#3996). */
    initializeCounters?: Record<string, number>;
    /** @deprecated As in `DoenetViewer`: use `setDiagnosticsCallback`.
     * Called where it is, with the same diagnostics split into errors and
     * warnings. */
    setErrorsAndWarningsCallback?: (errorsAndWarnings: {
        errors: ErrorRecord[];
        warnings: WarningRecord[];
    }) => void;
    /** Called with the source range of what a Cmd/Ctrl+click in the
     * document landed on, as `DoenetViewer`'s (the editor moves its cursor
     * there). */
    onSourcePositionClick?: (position: SourcePosition) => void;
    /** A source offset to scroll the document to, as `DoenetViewer`'s: on
     * each change, so a host repeating a request passes null between. */
    scrollToSourceOffset?: number | null;
};

/** `DoenetViewer`'s force props (`DoenetMLProps`). */
export type ForceProps = Pick<
    DoenetMLProps,
    | "forceDisable"
    | "forceShowCorrectness"
    | "forceShowSolution"
    | "forceUnsuppressCheckWork"
>;

/**
 * The force props that are on, as the flags the cells worker takes them
 * among: only those set to `true`, so a document without them has the
 * flags (and the load) it had before.
 */
export function forceFlagsOf(props: ForceProps): ForceProps {
    return Object.fromEntries(
        Object.entries(props).filter(([, on]) => on === true),
    );
}

/**
 * The locale and catalogs the worker renders the document's words with:
 * none when the host names neither, for English. The worker resolves the
 * locale against a `<document lang>` (`resolveDocumentLocale`).
 */
export function localeDataFor(
    documentLocale?: string | null,
    localeResources?: Record<string, string> | null,
): LocaleData | undefined {
    const locale = documentLocale?.trim() ?? "";
    if (locale === "" && !localeResources) return undefined;
    return { locale: locale || "en", resources: localeResources ?? {} };
}

/**
 * Show a document. Each `DoenetML` has its own store, host settings and
 * core worker (`createDoenetStore`), so several can share a page; its
 * worker is ended when it unmounts.
 */
export function DoenetML(props: DoenetMLProps) {
    return <DoenetMLWithStore {...props} />;
}

/**
 * `DoenetML`, showing its document from `store` when one is given (as
 * `EditorViewer` does, to list the diagnostics of the same document), else
 * from a store of its own.
 */
export function DoenetMLWithStore({
    store: givenStore,
    doenetML,
    flags: specifiedFlags = {},
    activityId = "a",
    docId = "1",
    userId,
    attemptNumber = 1,
    requestedVariantIndex,
    initializeCounters,
    initialState,
    reportScoreAndStateCallback,
    setIsInErrorState,
    generatedVariantCallback,
    documentStructureCallback,
    initializedCallback,
    setDiagnosticsCallback: specifiedDiagnosticsCallback,
    setErrorsAndWarningsCallback,
    render = true,
    coreStartFailedCallback,
    onInit,
    mathjaxUrl,
    useExistingMathjax = false,
    darkMode,
    styleOverrides,
    documentLocale,
    localeResources,
    uiLocale,
    addVirtualKeyboard = true,
    externalVirtualKeyboardProvided = false,
    doenetViewerUrl = DEFAULT_DOENET_VIEWER_URL,
    prefixForIds = "",
    doenetImagesUrl,
    requestScrollTo,
    resolvedUiLocaleCallback,
    fetchExternalDoenetML,
    showAnswerResponseButton = false,
    answerResponseCounts,
    includeVariantSelector = false,
    onSourcePositionClick,
    scrollToSourceOffset,
    forceDisable,
    forceShowCorrectness,
    forceShowSolution,
    forceUnsuppressCheckWork,
}: DoenetMLProps & { store?: DoenetStore }) {
    const store = useDoenetStore(givenStore);
    // The deprecated `setErrorsAndWarningsCallback`, as `DoenetViewer` keeps
    // it: called beside `setDiagnosticsCallback`, with the errors and the
    // warnings among the diagnostics, after a warning that it is
    // deprecated.
    React.useEffect(() => {
        if (setErrorsAndWarningsCallback) {
            console.warn(
                "DoenetViewer: setErrorsAndWarningsCallback is deprecated. Use setDiagnosticsCallback instead.",
            );
        }
    }, []);
    const setDiagnosticsCallback = withErrorsAndWarnings(
        specifiedDiagnosticsCallback,
        setErrorsAndWarningsCallback,
    );
    // Click-to-navigate for the editor (`source-navigation.ts`): the
    // elements note their source nodes as they render, and the document's
    // root, from `onInit`, is where the clicks are heard.
    const [documentRoot, setDocumentRoot] = React.useState<HTMLElement | null>(
        null,
    );
    const onInitWithRoot = React.useCallback(
        (element: HTMLElement) => {
            setDocumentRoot(element);
            onInit?.(element);
        },
        [onInit],
    );
    const [sourceNodes] = React.useState<SourceNodes>(() => new Map());
    useSourceNavigation({
        root: documentRoot,
        nodes: sourceNodes,
        nodePosition: (node) =>
            dastNodePosition(store.getState().dast.dastFromSource, node),
        onSourcePositionClick,
        scrollToSourceOffset,
    });
    const flags: DoenetMLFlags = {
        ...defaultFlags,
        ...specifiedFlags,
        ...forceFlagsOf({
            forceDisable,
            forceShowCorrectness,
            forceShowSolution,
            forceUnsuppressCheckWork,
        }),
    };
    if (includeVariantSelector && flags.allowLoadState) {
        console.warn(
            "includeVariantSelector cannot be used with allowLoadState. Disabling includeVariantSelector.",
        );
        includeVariantSelector = false;
    }
    const variantSelector = useVariantSelector(
        includeVariantSelector,
        generatedVariantCallback,
    );
    // A host that keeps the saved work and passes none is asked for it
    // (`SPLICE.getState`), as `DoenetViewer` asks: only when the host sets
    // `allowLoadState` itself (`DoenetViewer`'s default is off) and passes
    // no `initialState` (`null` asks for none).
    const spliceSaved = useSpliceSavedState(
        specifiedFlags.allowLoadState === true && initialState === undefined,
        {
            doenetML,
            activityId,
            docId,
            attemptNumber,
            userId,
            messageParent: flags.messageParent,
        },
        store.instance,
        flags.allowSaveState,
    );
    const stateLoadNotice = React.useMemo(
        () => ({
            message: spliceSaved.notice,
            held: spliceSaved.held,
            onReplace: spliceSaved.replace,
        }),
        [spliceSaved.notice, spliceSaved.held, spliceSaved.replace],
    );
    const savesWork = flags.allowSaveState;
    const waitingForSavedWork = React.useMemo(
        () => ({
            waiting: spliceSaved.waiting,
            message: spliceSaved.waitMessage,
            saves: savesWork,
            onStart: spliceSaved.start,
        }),
        [
            spliceSaved.waiting,
            spliceSaved.waitMessage,
            savesWork,
            spliceSaved.start,
        ],
    );
    // `DoenetViewer`'s pick when the host requests no variant: one at
    // random, kept until the document or the reader changes (#3996). A
    // restored state loads at its own saved variant whatever is picked.
    const variantIndex = useVariantIndex(
        requestedVariantIndex,
        doenetML,
        activityId,
        userId,
    );
    const hostUiLocale = resolveHostUiLocale(uiLocale, documentLocale);
    const chromeCatalogs = useLocaleCatalogs([hostUiLocale], localeResources);
    const answerResponses = React.useMemo(
        () => ({
            showAnswerResponseButton,
            answerResponseCounts: answerResponseCounts ?? {},
        }),
        [showAnswerResponseButton, answerResponseCounts],
    );
    const hostUrls = React.useMemo(
        () => ({ doenetViewerUrl, requestScrollTo }),
        [doenetViewerUrl, requestScrollTo],
    );

    return (
        <Provider store={store}>
            <I18nProvider locale={hostUiLocale} resources={chromeCatalogs}>
                <Keyboard
                    addVirtualKeyboard={addVirtualKeyboard}
                    externalVirtualKeyboardProvided={
                        externalVirtualKeyboardProvided
                    }
                    sourceHasMathInput={sourceHasMathInput(doenetML)}
                >
                    <DocumentI18nProvider
                        uiLocale={uiLocale}
                        documentLocale={documentLocale}
                        localeResources={localeResources}
                        resolvedUiLocaleCallback={resolvedUiLocaleCallback}
                    >
                        {/* `DoenetViewer`'s MathJax, configured as it is: the
                            keyboard's tray typesets its keys with the same
                            one, and MathJax is the page's, so the two must
                            agree. */}
                        <LazyMathJaxContext
                            config={mathjaxConfig}
                            src={mathjaxUrl}
                            useExistingMathJax={useExistingMathjax}
                            eager={mayTypesetMath(doenetML)}
                        >
                            <HostUrlsProvider value={hostUrls}>
                                <IdPrefixContext.Provider value={prefixForIds}>
                                    <AnswerResponsesContext.Provider
                                        value={answerResponses}
                                    >
                                        {variantSelector.picker}
                                        <SourceNodesContext.Provider
                                            value={sourceNodes}
                                        >
                                            <StateLoadNoticeContext.Provider
                                                value={stateLoadNotice}
                                            >
                                                <WaitingForSavedWorkContext.Provider
                                                    value={waitingForSavedWork}
                                                >
                                                    <PageViewer
                                                        // A state the host answers
                                                        // with restarts the document
                                                        // from it.
                                                        key={
                                                            spliceSaved.state
                                                                ? "restored"
                                                                : "clean"
                                                        }
                                                        source={doenetML}
                                                        flags={flags}
                                                        darkMode={
                                                            darkMode || "system"
                                                        }
                                                        styleOverrides={
                                                            styleOverrides
                                                        }
                                                        attempt={{
                                                            activityId,
                                                            docId,
                                                            attemptNumber,
                                                            initializeCounters,
                                                            requestedVariantIndex:
                                                                includeVariantSelector
                                                                    ? variantSelector.index
                                                                    : variantIndex,
                                                            initialState:
                                                                initialState ??
                                                                spliceSaved.state,
                                                            localeData:
                                                                localeDataFor(
                                                                    documentLocale,
                                                                    localeResources,
                                                                ),
                                                        }}
                                                        render={render}
                                                        host={{
                                                            activityId,
                                                            docId,
                                                            attemptNumber,
                                                            userId,
                                                            messageParent:
                                                                flags.messageParent,
                                                            reportScoreAndStateCallback,
                                                            setIsInErrorState,
                                                            generatedVariantCallback:
                                                                variantSelector.generatedVariantCallback,
                                                            documentStructureCallback,
                                                            initializedCallback,
                                                            setDiagnosticsCallback,
                                                            coreStartFailedCallback,
                                                            onInit: onInitWithRoot,
                                                            fetchExternalDoenetML,
                                                            doenetImagesUrl,
                                                        }}
                                                    />
                                                </WaitingForSavedWorkContext.Provider>
                                            </StateLoadNoticeContext.Provider>
                                        </SourceNodesContext.Provider>
                                    </AnswerResponsesContext.Provider>
                                </IdPrefixContext.Provider>
                            </HostUrlsProvider>
                        </LazyMathJaxContext>
                    </DocumentI18nProvider>
                </Keyboard>
            </I18nProvider>
        </Provider>
    );
}

/**
 * `includeVariantSelector`'s state, as `DoenetViewer`'s: the variants the
 * document reports through `generatedVariantCallback` (passed on to the
 * host's), the one picked (from 1), and the picker while there is more
 * than one.
 */
function useVariantSelector(
    enabled: boolean,
    hostCallback: ((data: GeneratedVariant) => void) | undefined,
) {
    const [variants, setVariants] = React.useState<{
        index: number;
        allPossibleVariants: string[];
    }>({ index: 1, allPossibleVariants: [] });
    const hostRef = React.useRef(hostCallback);
    hostRef.current = hostCallback;
    const generatedVariantCallback = React.useCallback(
        (data: GeneratedVariant) => {
            hostRef.current?.(data);
            if (!enabled) return;
            const all = (data as { allPossibleVariants?: unknown })
                .allPossibleVariants;
            const index = (
                (data as { variantInfo?: unknown }).variantInfo as {
                    index?: unknown;
                } | null
            )?.index;
            if (!Array.isArray(all) || typeof index !== "number") return;
            setVariants((was) =>
                was.index === index &&
                was.allPossibleVariants.length === all.length &&
                all.every((v, i) => v === was.allPossibleVariants[i])
                    ? was
                    : { index, allPossibleVariants: all.map(String) },
            );
        },
        [enabled],
    );
    const picker =
        enabled && variants.allPossibleVariants.length > 1 ? (
            <ThemedVariantSelect
                array={variants.allPossibleVariants}
                syncIndex={variants.index}
                onChange={(index) =>
                    setVariants((was) => ({ ...was, index: index + 1 }))
                }
            />
        ) : null;
    return {
        index: variants.index,
        generatedVariantCallback:
            hostCallback || enabled ? generatedVariantCallback : undefined,
        picker,
    };
}

/** The variant picker, in the viewer's theme. */
function ThemedVariantSelect(
    props: Omit<React.ComponentProps<typeof VariantSelect>, "darkMode">,
) {
    const darkMode = useAppSelector(darkModeSelector);
    return <VariantSelect {...props} darkMode={darkMode ? "dark" : "light"} />;
}

/**
 * Whether the source writes a math input: then the keyboard's keys are drawn
 * as the tray mounts, before the document, rather than when the core's first
 * render brings the input, where their typesetting would queue behind the
 * document's own math.
 */
function sourceHasMathInput(source: string | undefined): boolean {
    return /<mathinput[\s/>]/i.test(source ?? "");
}

/** The virtual keyboard, in the viewer's theme and UI language. */
function Keyboard(
    props: React.PropsWithChildren<{
        addVirtualKeyboard: boolean;
        externalVirtualKeyboardProvided: boolean;
        sourceHasMathInput: boolean;
    }>,
) {
    const darkMode = useAppSelector(darkModeSelector);
    const translate = useT();
    const { dir } = useUiLocale();
    return (
        <WithVirtualKeyboard
            {...props}
            theme={darkMode ? "dark" : "light"}
            translate={translate}
            direction={dir}
        />
    );
}

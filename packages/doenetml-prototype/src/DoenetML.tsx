import React from "react";
import { MathJaxContext } from "@doenet/utils/mathjax";
import { mathjaxConfig } from "@doenet/utils";
import { PageViewer } from "./viewer/page-viewer";
import { Provider } from "react-redux";
import { store } from "./state/store";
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
    allowLocalState: boolean;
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
    allowLocalState: false,
    allowSaveEvents: true,
    messageParent: false,
    autoSubmit: false,
    maxNumAttempts: null,
};

/**
 * The props a host passes, with the names and types of `DoenetViewer`'s
 * (`packages/doenetml/src/doenetml.tsx`). The README's table says which of
 * `DoenetViewer`'s props this takes and what each does with each core.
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
    darkMode?: "dark" | "light" | "system" | (string & {});
    apiURLs?: {};
    /** The language of the document's words ("Problema 2"), unless its
     * `<document lang>` names another (#2945). */
    documentLocale?: string | null;
    /** FTL catalogs by locale, as `DoenetViewer` takes them; the prototype
     * loads none of its own, so a language without its catalog here
     * shows English. */
    localeResources?: Record<string, string> | null;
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
    /** Where to load MathJax from, as in `DoenetViewer`; its CDN by
     * default. */
    mathjaxUrl?: string;
    /** Use a MathJax the page already loaded, as in `DoenetViewer`. */
    useExistingMathjax?: boolean;
};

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

export function DoenetML({
    doenetML,
    flags: specifiedFlags = {},
    activityId = "a",
    docId = "1",
    userId,
    attemptNumber = 1,
    requestedVariantIndex,
    initialState,
    reportScoreAndStateCallback,
    setIsInErrorState,
    generatedVariantCallback,
    documentStructureCallback,
    initializedCallback,
    darkMode,
    documentLocale,
    localeResources,
    uiLocale,
    addVirtualKeyboard = true,
    externalVirtualKeyboardProvided = false,
    doenetViewerUrl = DEFAULT_DOENET_VIEWER_URL,
    mathjaxUrl,
    useExistingMathjax = false,
}: DoenetMLProps) {
    const flags: DoenetMLFlags = { ...defaultFlags, ...specifiedFlags };
    const hostUiLocale = resolveHostUiLocale(uiLocale, documentLocale);
    const chromeCatalogs = useLocaleCatalogs([hostUiLocale], localeResources);
    const hostUrls = React.useMemo(
        () => ({ doenetViewerUrl }),
        [doenetViewerUrl],
    );

    return (
        <Provider store={store}>
            <I18nProvider locale={hostUiLocale} resources={chromeCatalogs}>
                <Keyboard
                    addVirtualKeyboard={addVirtualKeyboard}
                    externalVirtualKeyboardProvided={
                        externalVirtualKeyboardProvided
                    }
                >
                    <DocumentI18nProvider
                        uiLocale={uiLocale}
                        documentLocale={documentLocale}
                        localeResources={localeResources}
                    >
                        {/* `DoenetViewer`'s MathJax, configured as it is: the
                            keyboard's tray typesets its keys with the same
                            one, and MathJax is the page's, so the two must
                            agree. */}
                        <MathJaxContext
                            config={mathjaxConfig}
                            version={4}
                            src={mathjaxUrl}
                            useExistingMathJax={useExistingMathjax}
                        >
                            <HostUrlsProvider value={hostUrls}>
                                <PageViewer
                                    source={doenetML}
                                    flags={flags}
                                    darkMode={darkMode || "system"}
                                    attempt={{
                                        activityId,
                                        docId,
                                        attemptNumber,
                                        requestedVariantIndex,
                                        initialState,
                                        localeData: localeDataFor(
                                            documentLocale,
                                            localeResources,
                                        ),
                                    }}
                                    host={{
                                        activityId,
                                        docId,
                                        attemptNumber,
                                        userId,
                                        messageParent: flags.messageParent,
                                        reportScoreAndStateCallback,
                                        setIsInErrorState,
                                        generatedVariantCallback,
                                        documentStructureCallback,
                                        initializedCallback,
                                    }}
                                />
                            </HostUrlsProvider>
                        </MathJaxContext>
                    </DocumentI18nProvider>
                </Keyboard>
            </I18nProvider>
        </Provider>
    );
}

/** The virtual keyboard, in the viewer's theme and UI language. */
function Keyboard(
    props: React.PropsWithChildren<{
        addVirtualKeyboard: boolean;
        externalVirtualKeyboardProvided: boolean;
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

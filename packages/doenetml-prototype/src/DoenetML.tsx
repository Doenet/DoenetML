import React from "react";
import { MathJaxContext } from "better-react-mathjax";
import { PageViewer } from "./viewer/page-viewer";
import { Provider } from "react-redux";
import { makeStore, type AppStore } from "./state/store";
import type {
    DocumentStructure,
    GeneratedVariant,
} from "@doenet/doenetml-worker";
import type { StateReport } from "./host";
import type { LocaleData } from "@doenet/i18n";
import { IdPrefixContext } from "./renderers/utils";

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
    /** The store to draw the document in: by default one of its own
     * (`makeStore`), so documents on one page keep apart. An
     * `EditorViewer` passes the one its panels read. */
    store?: AppStore;
    /** What the document's html ids start with, as `DoenetViewer`'s
     * `prefixForIds`: for a document drawn inside another, whose ids would
     * else repeat its host's. */
    prefixForIds?: string;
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
    store: givenStore,
    prefixForIds = "",
}: DoenetMLProps) {
    const flags: DoenetMLFlags = { ...defaultFlags, ...specifiedFlags };
    const [ownStore] = React.useState(() => (givenStore ? null : makeStore()));
    const store = givenStore ?? ownStore!;

    return (
        <Provider store={store}>
            <IdPrefixContext.Provider value={prefixForIds}>
                <MathJaxContext>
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
                </MathJaxContext>
            </IdPrefixContext.Provider>
        </Provider>
    );
}

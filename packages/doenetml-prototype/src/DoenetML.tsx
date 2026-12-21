import React from "react";
import { MathJaxContext } from "better-react-mathjax";
import { PageViewer } from "./viewer/page-viewer";
import { Provider } from "react-redux";
import type { DoenetStore } from "./state/store";
import { useDoenetStore } from "./state/use-doenet-store";
import type {
    DocumentStructure,
    GeneratedVariant,
} from "@doenet/doenetml-worker";
import type { StateReport } from "./host";
import type { LocaleData } from "@doenet/i18n";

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
    darkMode?: string;
    apiURLs?: {};
    /** The language of the document's words ("Problema 2"), unless its
     * `<document lang>` names another (#2945). */
    documentLocale?: string | null;
    /** FTL catalogs by locale, as `DoenetViewer` takes them; the prototype
     * loads none of its own, so a language without its catalog here
     * shows English. */
    localeResources?: Record<string, string> | null;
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
    initialState,
    reportScoreAndStateCallback,
    setIsInErrorState,
    generatedVariantCallback,
    documentStructureCallback,
    initializedCallback,
    darkMode,
    documentLocale,
    localeResources,
}: DoenetMLProps & { store?: DoenetStore }) {
    const store = useDoenetStore(givenStore);
    const flags: DoenetMLFlags = { ...defaultFlags, ...specifiedFlags };

    return (
        <Provider store={store}>
            <MathJaxContext>
                <PageViewer
                    source={doenetML}
                    flags={flags}
                    darkMode={darkMode || "auto"}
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
        </Provider>
    );
}

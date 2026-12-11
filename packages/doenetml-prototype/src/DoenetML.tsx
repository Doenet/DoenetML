import React from "react";
import { MathJaxContext } from "better-react-mathjax";
import { PageViewer } from "./viewer/page-viewer";
import { Provider } from "react-redux";
import { store } from "./state/store";
import type { CoreType } from "./state/redux-slices/core/slice";
import type {
    DocumentStructure,
    GeneratedVariant,
} from "@doenet/doenetml-worker";
import type { StateReport } from "./host";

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
    coreType?: CoreType;
};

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
    coreType = "rust",
}: DoenetMLProps) {
    const flags: DoenetMLFlags = { ...defaultFlags, ...specifiedFlags };

    return (
        <Provider store={store}>
            <MathJaxContext>
                <PageViewer
                    source={doenetML}
                    flags={flags}
                    darkMode={darkMode || "auto"}
                    coreType={coreType}
                    attempt={{
                        activityId,
                        docId,
                        attemptNumber,
                        requestedVariantIndex,
                        initialState,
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

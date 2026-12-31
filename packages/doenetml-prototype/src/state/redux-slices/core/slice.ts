import { createSlice } from "@reduxjs/toolkit";
import type { PayloadAction } from "@reduxjs/toolkit";
import type { RootState } from "../../store";
import { DoenetMLFlags } from "../../../DoenetML";

export interface CoreState {
    /**
     * Flags specifying the behavior of core
     */
    flags?: DoenetMLFlags;
    inErrorState: boolean;
    /**
     * Why the document could not be loaded, when the core failed to load
     * it: the page shows this in place of the document, as `DoenetViewer`
     * shows its core's message, rather than a blank page.
     */
    loadError: string | null;
    /**
     * `"document"` when `loadError` is the cause of a document that could
     * not be built (`isDocumentBuildError`): the page leads it with
     * `core-start-failed-document`, as `DocViewer` does.
     */
    loadErrorKind: "document" | null;
    /**
     * Set when the worker refused the saved state it was given because
     * another core or release of the core wrote it (`stateRestore`), so the
     * document started fresh (#1944), or because the core could not restore
     * it (ADR 0148): the page says so beside it, and `held` is whether the
     * reports are held back meanwhile (#2759).
     */
    savedStateRefused: SavedStateRefused | null;
}

/** Why the saved state was refused, and whether the reports are held. */
export type SavedStateRefused = {
    held: boolean;
    reason: "otherVersion" | "unrestorable";
};

// Define the initial state using that type
const initialState: CoreState = {
    flags: undefined,
    inErrorState: false,
    loadError: null,
    loadErrorKind: null,
    savedStateRefused: null,
};

const coreSlice = createSlice({
    name: "core",
    initialState,
    reducers: {
        _setFlags: (state, action: PayloadAction<DoenetMLFlags>) => {
            state.flags = action.payload;
        },
        _setInErrorState: (state, action: PayloadAction<boolean>) => {
            state.inErrorState = action.payload;
        },
        _setLoadError: (state, action: PayloadAction<string | null>) => {
            state.loadError = action.payload;
            state.loadErrorKind = null;
        },
        _setDocumentLoadError: (state, action: PayloadAction<string>) => {
            state.loadError = action.payload;
            state.loadErrorKind = "document";
        },
        _setSavedStateRefused: (
            state,
            action: PayloadAction<SavedStateRefused | null>,
        ) => {
            state.savedStateRefused = action.payload;
        },
    },
});

export const coreReducer = coreSlice.reducer;

/**
 * Synchronous actions that directly manipulate data in the store.
 */
export const _coreReducerActions = { ...coreSlice.actions };

export const selfSelector = (state: RootState) => state.core;

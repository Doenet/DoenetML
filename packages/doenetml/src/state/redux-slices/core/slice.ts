import { createSlice } from "@reduxjs/toolkit";
import type { PayloadAction } from "@reduxjs/toolkit";
import type { RootState } from "../../store";
import { DoenetMLFlags } from "../../../DoenetML";

/** What the page says of saved work the worker could not restore. */
export type SavedStateRefused = { held: boolean; older: boolean };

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
     * `core-start-failed-document`, as `DocViewer` does. `"file"` when it
     * says which file could not be loaded (`isMissingFileError`), which the
     * page leads with `core-start-missing-file`.
     */
    loadErrorKind: "document" | "file" | null;
    /**
     * Set when the worker could not restore the saved state it was given
     * (`stateRestore`: another core or release wrote it, or the core could
     * not follow it, ADR 0148), so the document started fresh (#1944): the
     * page says so beside it. `held` is whether the reports are held back
     * meanwhile (#2759), and `older` whether an earlier version of Doenet
     * saved the work.
     */
    savedStateRefused: SavedStateRefused | null;
    /** Whether a file the core needs is taking a while to download: the
     * page says so, rather than stay blank (#6009). */
    stillLoading: boolean;
}

// Define the initial state using that type
const initialState: CoreState = {
    flags: undefined,
    inErrorState: false,
    loadError: null,
    loadErrorKind: null,
    savedStateRefused: null,
    stillLoading: false,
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
        _setMissingFileError: (state, action: PayloadAction<string>) => {
            state.loadError = action.payload;
            state.loadErrorKind = "file";
        },
        _setStillLoading: (state, action: PayloadAction<boolean>) => {
            state.stillLoading = action.payload;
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

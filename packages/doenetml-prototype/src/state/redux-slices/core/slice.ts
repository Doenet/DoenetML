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
}

// Define the initial state using that type
const initialState: CoreState = {
    flags: undefined,
    inErrorState: false,
    loadError: null,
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
        },
    },
});

export const coreReducer = coreSlice.reducer;

/**
 * Synchronous actions that directly manipulate data in the store.
 */
export const _coreReducerActions = { ...coreSlice.actions };

export const selfSelector = (state: RootState) => state.core;

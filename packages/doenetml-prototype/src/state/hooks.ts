import React from "react";
import { useDispatch, useSelector, useStore } from "react-redux";
import { globalSubscription } from "./element-subscriptions";
import {
    darkModeSelector,
    renderModeSelector,
    renderingOnServerSelector,
} from "./redux-slices/global/slice";
import type { TypedUseSelectorHook } from "react-redux";
import type { RootState, AppDispatch, DoenetStore } from "./store";
import type { DoenetInstance } from "./instance";
import { AsyncThunkPayloadCreator, createAsyncThunk } from "@reduxjs/toolkit";

// Use throughout your app instead of plain `useDispatch` and `useSelector`
export const useAppDispatch: () => AppDispatch = useDispatch;
/** The store of the document being rendered (`createDoenetStore`). */
export const useAppStore: () => DoenetStore = useStore as any;

/** The selectors that read the `global` slice only. */
const GLOBAL_ONLY = new Set<(state: RootState) => unknown>([
    renderingOnServerSelector,
    darkModeSelector,
    renderModeSelector,
]);

/**
 * `useSelector`, but a selector of the `global` slice only is woken by
 * that slice alone (`globalSubscription`): with `useSelector`, every
 * renderer that asks whether it renders on a server ran its selector on
 * every update of the document, thousands of times a keystroke on a long
 * page. Whether a selector is one of them is fixed where it is called, so
 * a component always takes the same hooks.
 */
export const useAppSelector: TypedUseSelectorHook<RootState> = ((
    selector: (state: RootState) => unknown,
    equalityFn?: (a: unknown, b: unknown) => boolean,
) =>
    GLOBAL_ONLY.has(selector)
        ? useGlobalSelector(selector)
        : useSelector(selector, equalityFn)) as TypedUseSelectorHook<RootState>;

function useGlobalSelector(selector: (state: RootState) => unknown) {
    const store = useAppStore();
    const read = () => selector(store.getState());
    return React.useSyncExternalStore(globalSubscription(store), read, read);
}

/**
 * A wrapper around `createAsyncThunk` that logs to the console
 * when an error is thrown. Errors thrown in thunks created with `createAsyncThunk` are
 * throw silently. (You are expected to catch the `rejected` status to deal with the error.)
 *
 * The thunk's `extra` is the document's `DoenetInstance`: its host and its
 * worker.
 */
export const createLoggingAsyncThunk = <Returned, ThunkArg = void>(
    typePrefix: string,
    payloadCreator: AsyncThunkPayloadCreator<
        Returned,
        ThunkArg,
        { state: RootState; extra: DoenetInstance }
    >,
) => {
    const wrappedPayloadCreator: typeof payloadCreator = (async (...args) => {
        try {
            return await payloadCreator(...args);
        } catch (e) {
            console.warn(e);
            throw e;
        }
    }) as typeof payloadCreator;
    return createAsyncThunk(typePrefix, wrappedPayloadCreator);
};

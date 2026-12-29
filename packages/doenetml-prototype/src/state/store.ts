import { combineReducers, configureStore } from "@reduxjs/toolkit";
import { dastReducer } from "./redux-slices/dast";
import { coreReducer } from "./redux-slices/core";
import { globalReducer } from "./redux-slices/global";
import { analyticsReducer } from "./redux-slices/analytics";
import { createDoenetInstance } from "./instance";
import type { DoenetInstance } from "./instance";
import type { HostSettings } from "../host";

const rootReducer = combineReducers({
    dast: dastReducer,
    core: coreReducer,
    global: globalReducer,
    analytics: analyticsReducer,
});

/**
 * A Redux store for one document: its state, and (as `store.instance`, the
 * `extra` argument of its thunks) its host and its core's worker. Each
 * `DoenetML` makes its own, so documents on one page share nothing.
 */
export function createDoenetStore(options: { host?: HostSettings } = {}) {
    const instance = createDoenetInstance(options.host);
    const store = configureStore({
        reducer: rootReducer,
        middleware: (getDefaultMiddleware) =>
            getDefaultMiddleware({ thunk: { extraArgument: instance } }),
    });
    return Object.assign(store, { instance });
}

export type DoenetStore = ReturnType<typeof createDoenetStore>;
export type RootState = ReturnType<typeof rootReducer>;
export type AppDispatch = DoenetStore["dispatch"];
export type { DoenetInstance };

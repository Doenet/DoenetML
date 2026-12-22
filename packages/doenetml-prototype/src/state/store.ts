import { combineReducers, configureStore } from "@reduxjs/toolkit";
import { dastReducer } from "./redux-slices/dast";
import { coreReducer } from "./redux-slices/core";
import { globalReducer } from "./redux-slices/global";
import { analyticsReducer } from "./redux-slices/analytics";
import { Host } from "../host";

const rootReducer = combineReducers({
    dast: dastReducer,
    core: coreReducer,
    global: globalReducer,
    analytics: analyticsReducer,
});

/** What a store's thunks are handed beside its state: what one viewer
 * keeps outside the state, which holds no functions. */
export type StoreExtra = {
    /** Its host's attempt and callbacks. */
    host: Host;
    /** Stops following the OS's theme, when the document follows it. */
    stopWatchingSystemTheme?: () => void;
};

const hosts = new WeakMap<object, Host>();

/**
 * A store for one viewer: its document, its worker, its theme and its
 * host. Each `<DoenetML>` and each `EditorViewer` makes its own, so two
 * documents on one page keep apart.
 */
export function makeStore() {
    const extra: StoreExtra = { host: new Host() };
    const store = configureStore({
        reducer: rootReducer,
        middleware: (getDefaultMiddleware) =>
            getDefaultMiddleware({ thunk: { extraArgument: extra } }),
    });
    hosts.set(store, extra.host);
    return store;
}

/** The host of a store `makeStore` made. */
export function hostOf(store: AppStore): Host {
    return hosts.get(store)!;
}

export type AppStore = ReturnType<typeof makeStore>;
export type RootState = ReturnType<typeof rootReducer>;
export type AppDispatch = AppStore["dispatch"];

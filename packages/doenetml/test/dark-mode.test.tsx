// @vitest-environment jsdom
/**
 * The `darkMode` setting picks the document's theme, as in `DoenetViewer`
 * (#2929): "dark" and "light" pin it, and "system" follows the OS's
 * preference as it changes. The viewer's frame names the theme in
 * `data-theme`, which the document's colors (`layout.css`) follow.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import {
    darkModeSelector,
    followDarkModeSetting,
    globalActions,
} from "../src/state/redux-slices/global";
import { Element } from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";
// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

const packages = resolve(__dirname, "../..");

/** A stand-in for the OS's `prefers-color-scheme`, which can change. */
function fakeSystemTheme(dark: boolean) {
    const listeners = new Set<() => void>();
    const query = {
        matches: dark,
        addEventListener: (_: string, l: () => void) => listeners.add(l),
        removeEventListener: (_: string, l: () => void) => listeners.delete(l),
    };
    vi.stubGlobal("matchMedia", () => query);
    return {
        listeners,
        change(toDark: boolean) {
            query.matches = toDark;
            listeners.forEach((l) => l());
        },
    };
}

/** Follow `setting` as the page viewer does, after stopping the last. */
let stopFollowing = () => {};
async function follow(setting: string) {
    stopFollowing();
    stopFollowing = followDarkModeSetting(setting, (dark) =>
        store.dispatch(globalActions.setDarkMode(dark)),
    );
}

function documentTheme() {
    const html = renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
    return html.match(
        /<div data-theme="(\w+)"[^>]*><div class="doenet-viewer"[ >]/,
    )?.[1];
}

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast("<p>Hello</p>")),
    );
    store.dispatch(_dastReducerActions._setFlatDastRoot(bridge.flatDast()));
});

afterEach(() => {
    vi.unstubAllGlobals();
});

describe("the darkMode setting", () => {
    it('"dark" and "light" pin the theme, whatever the OS prefers', async () => {
        const system = fakeSystemTheme(false);
        await follow("dark");
        expect(darkModeSelector(store.getState())).toBe(true);
        expect(documentTheme()).toBe("dark");
        expect(system.listeners.size).toBe(0);

        fakeSystemTheme(true);
        await follow("light");
        expect(darkModeSelector(store.getState())).toBe(false);
        expect(documentTheme()).toBe("light");
    });

    it("leaves the host's page alone, `dark` class or not", async () => {
        const page = document.documentElement;
        await follow("dark");
        expect(page.className).toBe("");
        page.className = "dark";
        await follow("light");
        expect(page.className).toBe("dark");
        page.className = "";
    });

    it('"system" follows the OS as it changes, until the setting changes', async () => {
        const system = fakeSystemTheme(true);
        await follow("system");
        expect(documentTheme()).toBe("dark");

        system.change(false);
        expect(documentTheme()).toBe("light");
        system.change(true);
        expect(documentTheme()).toBe("dark");

        // Pinning the theme stops following the OS.
        await follow("light");
        expect(system.listeners.size).toBe(0);
        system.change(true);
        expect(documentTheme()).toBe("light");
    });
});

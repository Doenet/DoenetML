// @vitest-environment jsdom
/**
 * The prototype passes the host's `documentLocale` and `localeResources` to
 * the worker (#2945): its load path, driven with the real cells worker,
 * renders a section's heading in the document's language.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it } from "vitest";
import { store } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { _coreReducerActions } from "../src/state/redux-slices/core";
import { workerCache } from "../src/state/redux-slices/core/thunks";
import { Element } from "../src/renderers";
import { defaultFlags, localeDataFor } from "../src/DoenetML";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-worker/src/cells/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const packages = resolve(__dirname, "../..");
const SPANISH = readFileSync(
    resolve(packages, "i18n/locales/es/content.ftl"),
    "utf-8",
);

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

/** Load `source` through the prototype's own path, with the cells worker,
 * and render it. */
async function render(
    source: string,
    documentLocale?: string,
    localeResources?: Record<string, string>,
) {
    const worker = new CellsCoreWorker();
    workerCache.push({ worker: worker as any, coreType: "cells" });
    store.dispatch(
        _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
    );
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source,
            flags: defaultFlags,
            coreType: "cells",
            attempt: {
                localeData: localeDataFor(documentLocale, localeResources),
            },
        }),
    );
    return renderToString(
        <Provider store={store}>
            <Element id={0} ancestors="" annotation="original" />
        </Provider>,
    );
}

describe("the document's language in the prototype", () => {
    it("hands the worker no locale when the host names none", () => {
        expect(localeDataFor()).toBeUndefined();
        expect(localeDataFor("  ", null)).toBeUndefined();
        expect(localeDataFor("es", { es: "x" })).toEqual({
            locale: "es",
            resources: { es: "x" },
        });
        // Catalogs without a locale: English, which a `<document lang>`
        // can override.
        expect(localeDataFor(undefined, { es: "x" })).toEqual({
            locale: "en",
            resources: { es: "x" },
        });
    });

    it("renders a section's heading in the host's language", async () => {
        const source = `<problem><p>a</p></problem><text extend="$_problem1.title"/>`;
        const english = await render(source);
        expect(english).toContain("Problem");
        expect(english).not.toContain("Problema");
        const spanish = await render(source, "es", { es: SPANISH });
        expect(spanish).toContain("Problema 1");
    });

    it("lets a <document lang> override the host's language", async () => {
        const html = await render(
            `<document lang="es"><problem><p>a</p></problem></document>`,
            "en",
            { es: SPANISH },
        );
        expect(html).toContain("Problema");
    });
});

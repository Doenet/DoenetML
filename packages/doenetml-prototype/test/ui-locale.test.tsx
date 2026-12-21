// @vitest-environment jsdom
/**
 * The prototype's UI strings in the host's `uiLocale` (#2930): the chrome
 * follows `uiLocale`, else the document's language (its `<document lang>`,
 * else `documentLocale`), and the check-work button follows the document's
 * language, as in `DoenetViewer`.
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
import { defaultFlags } from "../src/DoenetML";
import { DocumentI18nProvider, authoredDocumentLang } from "../src/i18n";
import { CheckWorkButton } from "../src/renderers/doenet/_check-work";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const packages = resolve(__dirname, "../..");
const read = (file: string) =>
    readFileSync(resolve(packages, "i18n/locales/es", file), "utf-8");
const SPANISH = { es: [read("chrome.ftl"), read("content.ftl")].join("\n") };

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function load(source: string) {
    const worker = new CellsCoreWorker();
    workerCache.push({ worker: worker as any });
    store.dispatch(
        _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
    );
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source,
            flags: defaultFlags,
            attempt: {},
        }),
    );
}

function render(
    children: React.ReactNode,
    props: { uiLocale?: string; documentLocale?: string },
) {
    return renderToString(
        <Provider store={store}>
            <DocumentI18nProvider {...props} localeResources={SPANISH}>
                {children}
            </DocumentI18nProvider>
        </Provider>,
    );
}

const document = <Element id={0} ancestors="" annotation="original" />;

describe("the prototype's UI strings in the host's uiLocale", () => {
    it("are English without a locale", async () => {
        await load(`<p>a<footnote>b</footnote></p>`);
        expect(render(document, {})).toContain('title="Show footnote"');
    });

    it("are Spanish with a Spanish uiLocale", async () => {
        await load(`<p>a<footnote>b</footnote></p>`);
        expect(render(document, { uiLocale: "es" })).toContain(
            'title="Mostrar la nota al pie"',
        );
    });

    it("follow a <document lang> without a uiLocale", async () => {
        await load(
            `<document lang="es"><p>a<footnote>b</footnote></p></document>`,
        );
        expect(authoredDocumentLang(store.getState().dast.dastFromSource)).toBe(
            "es",
        );
        expect(render(document, {})).toContain(
            'title="Mostrar la nota al pie"',
        );
        // A uiLocale still wins.
        expect(render(document, { uiLocale: "en" })).toContain(
            'title="Show footnote"',
        );
    });

    it("draw the check-work button in the document's language", async () => {
        await load(`<p>a</p>`);
        const button = (
            <CheckWorkButton
                state="correct"
                label="Check Work"
                showText={true}
                numAttemptsLeft={2}
                pending={false}
                onSubmit={() => {}}
            />
        );
        // The reader's language does not reach it: its label is the
        // document's word.
        const readerSpanish = render(button, { uiLocale: "es" });
        expect(readerSpanish).toContain("Correct");
        expect(readerSpanish).toContain("2 attempts remaining");
        const documentSpanish = render(button, { documentLocale: "es" });
        expect(documentSpanish).toContain("Correcto");
        expect(documentSpanish).not.toContain("attempts remaining");
    });
});

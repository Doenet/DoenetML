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
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags, localeDataFor } from "../src/DoenetML";
import { DocumentI18nProvider, useChromeLangDir } from "../src/i18n";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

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
    store.instance.worker = worker as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source,
            flags: defaultFlags,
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

    // `DocViewer` writes the content's language, canonicalised, and its
    // direction on `div.doenet-viewer` (#2930).
    it("writes the content's language and direction on the viewer", async () => {
        const viewer = async (source: string, documentLocale?: string) => {
            await render(source, documentLocale);
            const html = renderToString(
                <Provider store={store}>
                    <DocumentI18nProvider documentLocale={documentLocale}>
                        <Element id={0} ancestors="" annotation="original" />
                    </DocumentI18nProvider>
                </Provider>,
            );
            return html.match(/<div class="doenet-viewer"([^>]*)>/)?.[1];
        };
        expect(
            await viewer(`<document lang="ES-mx"><p>hola</p></document>`),
        ).toBe(` lang="es-MX" dir="ltr"`);
        expect(await viewer(`<p>hi</p>`)).toBe(` lang="en" dir="ltr"`);
        expect(await viewer(`<p>marhaba</p>`, "ar")).toBe(
            ` lang="ar" dir="rtl"`,
        );
        expect(
            await viewer(`<document lang=""><p>x</p></document>`, "fr"),
        ).toBe(` lang="fr" dir="ltr"`);
    });

    // Chrome in the reader's language re-declares itself inside a document
    // written the other way, as `DoenetViewer`'s `useChromeLangDir` (#2930).
    it("declares the chrome's language only where its direction differs", async () => {
        function Probe() {
            return <span {...useChromeLangDir()} />;
        }
        const probe = (uiLocale: string, documentLocale: string) =>
            renderToString(
                <Provider store={store}>
                    <DocumentI18nProvider
                        uiLocale={uiLocale}
                        documentLocale={documentLocale}
                    >
                        <Probe />
                    </DocumentI18nProvider>
                </Provider>,
            );
        // A document with no `lang` of its own.
        await render("<p/>");
        expect(probe("en", "ar")).toBe(`<span lang="en" dir="ltr"></span>`);
        expect(probe("ar", "en")).toBe(`<span lang="ar" dir="rtl"></span>`);
        expect(probe("en", "fr")).toBe(`<span></span>`);
    });

    // And the frame around it, in the reader's language, as `DoenetViewer`'s
    // outer wrapper.
    it("writes the reader's language and direction on the frame", async () => {
        await render("<p>hi</p>");
        const html = renderToString(
            <Provider store={store}>
                <DocumentI18nProvider uiLocale="ar" documentLocale="es">
                    <Element id={0} ancestors="" annotation="original" />
                </DocumentI18nProvider>
            </Provider>,
        );
        expect(html).toMatch(
            /^<div data-theme="\w+" lang="ar" dir="rtl"><div class="doenet-viewer" lang="es" dir="ltr">/,
        );
    });
});

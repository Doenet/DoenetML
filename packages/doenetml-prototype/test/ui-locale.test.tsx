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
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { stripBidiIsolates } from "@doenet/i18n";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { defaultHost } from "../src/host";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { RendererErrorBoundary } from "../src/renderers/renderer-error-boundary";
import { loadFailedMessage } from "../src/viewer/page-viewer";
import { CORE_START_FAILED_MESSAGE } from "../src/state/boot";
import { DescriptionPopover } from "../src/renderers/doenet/_description";
import { defaultFlags } from "../src/DoenetML";
import { DocumentI18nProvider, authoredDocumentLang, useT } from "../src/i18n";
import { CheckWorkButton } from "../src/renderers/doenet/_check-work";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

const packages = resolve(__dirname, "../..");
const read = (file: string) =>
    readFileSync(resolve(packages, "i18n/locales/es", file), "utf-8");
const SPANISH = {
    es: [read("chrome.ftl"), read("content.ftl"), read("diagnostics.ftl")].join(
        "\n",
    ),
};

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

async function load(source: string) {
    const worker = new CellsCoreWorker();
    store.instance.worker = worker as any;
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
// A UI word drawn as an attribute, so a page drawn as HTML holds it: the
// info button of a description (a footnote's words are in a tooltip
// shown only on hover).
const description = <DescriptionPopover>d</DescriptionPopover>;

describe("the prototype's UI strings in the host's uiLocale", () => {
    it("are English without a locale", async () => {
        await load(`<p>a</p>`);
        expect(render(description, {})).toContain('title="more information"');
    });

    it("are Spanish with a Spanish uiLocale", async () => {
        await load(`<p>a</p>`);
        expect(render(description, { uiLocale: "es" })).toContain(
            'title="más información"',
        );
    });

    it("follow a <document lang> without a uiLocale", async () => {
        await load(`<document lang="es"><p>a</p></document>`);
        expect(authoredDocumentLang(store.getState().dast.dastFromSource)).toBe(
            "es",
        );
        expect(render(description, {})).toContain('title="más información"');
        // A uiLocale still wins.
        expect(render(description, { uiLocale: "en" })).toContain(
            'title="more information"',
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

    it("say why a load failed in the reader's language", () => {
        function Message({ loadError }: { loadError: string }) {
            const t = useT();
            return <>{loadFailedMessage(t, loadError)}</>;
        }
        const shown = (loadError: string, uiLocale?: string) =>
            stripBidiIsolates(
                render(<Message loadError={loadError} />, { uiLocale }),
            );
        expect(shown("")).toBe("The document could not be loaded.");
        expect(shown("", "es")).toBe("No se pudo cargar el documento.");
        expect(shown(CORE_START_FAILED_MESSAGE, "es")).toBe(
            "No se pudo iniciar el visor del documento. Recargar la página.",
        );
        // The core's or the worker's own words are shown as they are.
        expect(shown("bad source", "es")).toBe("bad source");
    });

    it("say which element could not be shown in the reader's language", async () => {
        function Throws(): React.ReactNode {
            throw new Error("no ink");
        }
        const container = window.document.createElement("div");
        const root = createRoot(container);
        const error = vi.spyOn(console, "error").mockImplementation(() => {});
        await act(async () => {
            root.render(
                <Provider store={store}>
                    <DocumentI18nProvider
                        uiLocale="es"
                        localeResources={SPANISH}
                    >
                        <RendererErrorBoundary node={{ name: "em" }}>
                            <Throws />
                        </RendererErrorBoundary>
                    </DocumentI18nProvider>
                </Provider>,
            );
        });
        error.mockRestore();
        const box = container.querySelector("[data-doenet-error]");
        expect(stripBidiIsolates(box?.textContent ?? "")).toContain(
            "No se pudo mostrar <em>: no ink",
        );
        await act(async () => root.unmount());
    });

    it("hand the host its diagnostics in the chrome's language (#3997)", async () => {
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        const setDiagnosticsCallback = vi.fn();
        store.instance.host = { ...defaultHost, setDiagnosticsCallback };
        const root = createRoot(window.document.createElement("div"));
        const mount = (uiLocale: string) =>
            act(() =>
                root.render(
                    <Provider store={store}>
                        <DocumentI18nProvider
                            uiLocale={uiLocale}
                            localeResources={SPANISH}
                        />
                    </Provider>,
                ),
            );
        const lastMessages = () =>
            (
                setDiagnosticsCallback.mock.lastCall![0] as {
                    message: string;
                }[]
            ).map((d) => stripBidiIsolates(d.message));

        await mount("es");
        await load(`<p>$nope</p>`);
        expect(lastMessages()).toContain(
            "No se encontró ningún referente para la referencia: `$nope`",
        );
        expect(setDiagnosticsCallback.mock.lastCall![1]).toBe(`<p>$nope</p>`);

        // A new language sends them again, in it.
        const calls = setDiagnosticsCallback.mock.calls.length;
        await mount("en");
        expect(setDiagnosticsCallback.mock.calls.length).toBe(calls + 1);
        expect(lastMessages().join("\n")).not.toContain("No se encontró");
        act(() => root.unmount());
        store.instance.host = defaultHost;
    });

    it("tell the host the chrome's language (resolvedUiLocaleCallback)", async () => {
        (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
        await load(`<document lang="es"><p>a</p></document>`);
        const resolvedUiLocaleCallback = vi.fn();
        const root = createRoot(window.document.createElement("div"));
        const mount = (uiLocale?: string) =>
            act(() =>
                root.render(
                    <Provider store={store}>
                        <DocumentI18nProvider
                            uiLocale={uiLocale}
                            localeResources={SPANISH}
                            resolvedUiLocaleCallback={resolvedUiLocaleCallback}
                        />
                    </Provider>,
                ),
            );
        await mount();
        expect(resolvedUiLocaleCallback.mock.calls).toEqual([["es"]]);
        await mount("fr");
        expect(resolvedUiLocaleCallback.mock.calls).toEqual([["es"], ["fr"]]);
        // The same again: no call.
        await mount("fr");
        expect(resolvedUiLocaleCallback).toHaveBeenCalledTimes(2);
        act(() => root.unmount());
    });
});

// @vitest-environment jsdom
/**
 * The in-document error box in the reader's language (#1568), ported from
 * `DoenetViewer.errorLocale.cy.tsx` (`packages/doenetml/test/cypress/
 * component`): the box says its diagnostic by its code, in the chrome's
 * language, as the host's diagnostics are, with the "found on line" line
 * under it; a code the reader's catalogs can't answer keeps the English on
 * the record. Its English case is `error-renderer.test.tsx`'s.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { stripBidiIsolates } from "@doenet/i18n";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags } from "../src/DoenetML";
import { DocumentI18nProvider } from "../src/i18n";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const store = createDoenetStore();

const packages = resolve(__dirname, "../..");
const read = (file: string) =>
    readFileSync(resolve(packages, "i18n/locales/es", file), "utf-8");
const SPANISH = {
    es: [read("chrome.ftl"), read("content.ftl"), read("diagnostics.ftl")].join(
        "\n",
    ),
};

/** A `<select>` that names a variant no `<option>` claims, so it is an
 * error box in place of the select. */
const SELECT_WITH_MISSING_VARIANT =
    '\n<variantControl variantNames="uno dos" />\n<select numToSelect="1">\n  <option selectForVariants="uno"><p>x</p></option>\n</select>';

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

/** The text of the error boxes of `source`, drawn with `uiLocale`. */
async function errorBoxes(source: string, uiLocale?: string) {
    store.instance.worker = new CellsCoreWorker() as any;
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source,
            flags: defaultFlags,
            attempt: {},
        }),
    );
    const html = renderToString(
        <Provider store={store}>
            <DocumentI18nProvider uiLocale={uiLocale} localeResources={SPANISH}>
                <Element id={0} ancestors="" annotation="original" />
            </DocumentI18nProvider>
        </Provider>,
    );
    const container = document.createElement("div");
    container.innerHTML = html;
    return [...container.querySelectorAll("[data-doenet-error]")].map((box) =>
        stripBidiIsolates(box.textContent ?? ""),
    );
}

describe("the in-document error box follows the reader's language", () => {
    it("renders a coded error in Spanish, location line and all", async () => {
        const [box, ...more] = await errorBoxes("\n<abc></abc>", "es");
        expect(more).toEqual([]);
        expect(box).toContain("Tipo de componente no válido");
        expect(box).toContain("Encontrado en la línea 2");
        // The English it replaced is gone rather than shown beside it.
        expect(box).not.toContain("Invalid component type");
        expect(box).not.toContain("Found on line");
    });

    it("renders the same error in English when no locale is set", async () => {
        const [box] = await errorBoxes("\n<abc></abc>");
        expect(box).toContain("Invalid component type");
        expect(box).toContain("Found on line 2");
    });

    it("says so when the error spans more than one line", async () => {
        const [box] = await errorBoxes("\n<abc\n></abc>", "es");
        expect(box).toContain("Encontrado en las líneas 2 a 3");
    });

    it("renders the box a `<select>` replaces itself with in Spanish too", async () => {
        const boxes = await errorBoxes(SELECT_WITH_MISSING_VARIANT, "es");
        const box = boxes.find((b) => b.includes("select"));
        expect(box, boxes.join(" | ")).toContain(
            "Se especifican variantes para select",
        );
        expect(box).toContain("Encontrado en");
        expect(box).not.toContain("Some variants are specified for select");
    });

    it("falls back to the English on the record when the catalog has no answer", async () => {
        // `qaa` is reserved for local use (ISO 639-3 qaa–qtz): no catalog
        // can claim it.
        const boxes = await errorBoxes(SELECT_WITH_MISSING_VARIANT, "qaa");
        expect(boxes.join(" | ")).toContain(
            "Some variants are specified for select",
        );
    });
});

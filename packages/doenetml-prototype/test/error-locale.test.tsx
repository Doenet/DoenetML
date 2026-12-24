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
import { withDiagnosticPolicy } from "../src/diagnostic-fallback";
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

    it("shows an English reader the core's message, not the catalog's English", async () => {
        // The catalog's English is the JavaScript core's wording ("No
        // referent found for reference"); the cells core's differs.
        const [box] = await errorBoxes("<p>$nope</p>");
        expect(box).toContain("unknown reference '$nope'");
        expect(box).not.toContain("No referent found");
    });

    it("shows a Spanish reader the Spanish entry when the core sent its values", async () => {
        const [box] = await errorBoxes("<p>$nope</p>", "es");
        expect(box).toContain("No se encontró ningún referente");
        expect(box).toContain("$nope");
        expect(box).not.toContain("unknown reference");
    });

    it("says so when the error spans more than one line", async () => {
        const [box] = await errorBoxes("\n<abc\n></abc>", "es");
        expect(box).toContain("Encontrado en las líneas 2 a 3");
    });

    it("renders the box a `<select>` replaces itself with in the core's English, the location line in Spanish", async () => {
        // The core sends this code without `variantName`, which its
        // message names, so the Spanish would read `{$variantName}`: the
        // core's English is shown instead, and the line it was found on
        // is still the reader's.
        const boxes = await errorBoxes(SELECT_WITH_MISSING_VARIANT, "es");
        const box = boxes.find((b) => b.includes("select"));
        expect(box, boxes.join(" | ")).toContain(
            "Some variants are specified for select but no options are specified for possible variant name: dos.",
        );
        expect(box).toContain("Encontrado en");
        expect(box).not.toMatch(/\{\s*\$/);
    });

    it("falls back to the English on the record when the catalog has no answer", async () => {
        // `qaa` is reserved for local use (ISO 639-3 qaa–qtz): no catalog
        // can claim it.
        const boxes = await errorBoxes(SELECT_WITH_MISSING_VARIANT, "qaa");
        expect(boxes.join(" | ")).toContain(
            "Some variants are specified for select",
        );
    });

    it("shows the core's English where a value its message names was not sent", async () => {
        // answers.md, "an index that is no position is an error, and one
        // past the end a blank": the core sends e0101 without the values
        // its catalog message names, which then read `{$reference}`.
        const source = `<answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice></choiceInput></answer>
<p>$a.submittedResponses.ci[0]</p><p>$a.currentResponses.ci[3]</p>`;
        for (const locale of [undefined, "es"]) {
            const shown = (await errorBoxes(source, locale)).join(" | ");
            expect(shown, locale).not.toMatch(/\{\s*\$/);
            expect(shown.length, locale).toBeGreaterThan(0);
        }
    });
});

describe("the diagnostics policy", () => {
    /** A policy whose English entry is `english`, the list `messageOnly`. */
    const policy = (messageOnly: string[] = []) => ({
        english: () => "the English entry",
        strip: (t: string) => t,
        messageOnly: new Set(messageOnly),
    });
    const d = (args: Record<string, string> = {}) =>
        ({
            code: "doenet-e0101",
            message: "the core's message",
            args,
        }) as any;

    it("gives the core's message where a value the entry names is missing", () => {
        const format = withDiagnosticPolicy(
            (x: any) =>
                `\`{$reference}\` names nothing: ${x.args?.x ?? "{$field}"}`,
            policy(),
        );
        expect(format(d())).toBe("the core's message");
    });

    it("gives the locale's entry when it is filled and not the English one", () => {
        const format = withDiagnosticPolicy(
            (x: any) => `nombra ${x.args.x}`,
            policy(),
        );
        expect(format(d({ x: "x" }))).toBe("nombra x");
    });

    it("gives the core's message where the entry is the English one", () => {
        const format = withDiagnosticPolicy(
            () => "the English entry",
            policy(),
        );
        expect(format(d({ x: "x" }))).toBe("the core's message");
    });

    it("gives the core's message for a listed code", () => {
        const format = withDiagnosticPolicy(
            () => "nombra x",
            policy(["doenet-e0101"]),
        );
        expect(format(d({ x: "x" }))).toBe("the core's message");
    });

    it("keeps a placeholder the core's own message has too", () => {
        const format = withDiagnosticPolicy(
            () => "escrito {$a} tal cual",
            policy(),
        );
        expect(
            format({ code: "doenet-e0101", message: "written {$a}" } as any),
        ).toBe("escrito {$a} tal cual");
    });
});

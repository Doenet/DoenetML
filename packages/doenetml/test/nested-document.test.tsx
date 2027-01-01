// @vitest-environment jsdom
/**
 * A `<document>` in a `<document>` (#5574): a block of its own, marked with
 * its language and direction where that isn't the one around it, without a
 * second frame or a second error banner, and with its own words.
 */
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
import { DocumentI18nProvider } from "../src/i18n";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const packages = resolve(__dirname, "../..");
const catalog = (lang: string) =>
    readFileSync(
        resolve(packages, `i18n/locales/${lang}/content.ftl`),
        "utf-8",
    );

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

/** What the viewer draws of `source`, in a page of no language. */
async function draw(source: string): Promise<HTMLElement> {
    const store = createDoenetStore();
    store.instance.worker = new CellsCoreWorker() as any;
    const resources = { ar: catalog("ar"), de: catalog("de") };
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source,
            flags: defaultFlags,
            attempt: { localeData: localeDataFor("en", resources) },
        }),
    );
    const page = document.createElement("div");
    page.innerHTML = renderToString(
        <Provider store={store}>
            <DocumentI18nProvider
                documentLocale="en"
                localeResources={resources}
            >
                <Element id={0} ancestors="" annotation="original" />
            </DocumentI18nProvider>
        </Provider>,
    );
    return page;
}

/** The block around the paragraph that says `text`. */
function around(page: HTMLElement, text: string): HTMLElement {
    const p = [...page.querySelectorAll(".para")].find(
        (p) => p.textContent === text,
    );
    return p!.parentElement!;
}

describe("a document in a document", () => {
    it("is marked with its language and direction, where they are its own", async () => {
        const page = await draw(
            `<document><document lang="ar"><p>one</p></document><document lang="DE"><p>two</p></document><document><p>three</p></document><document lang="en"><p>four</p></document></document>`,
        );
        const marks = ["one", "two", "three", "four"].map((text) => {
            const block = around(page, text);
            return [block.getAttribute("lang"), block.getAttribute("dir")];
        });
        expect(marks).toEqual([
            ["ar", "rtl"],
            ["de", "ltr"],
            [null, null],
            [null, null],
        ]);
    });

    it("has no frame and no error banner of its own", async () => {
        const page = await draw(
            `<document><document lang="de"><p>$nothing</p></document></document>`,
        );
        expect(page.querySelectorAll("[data-theme]")).toHaveLength(1);
        expect(page.querySelectorAll(".doenet-viewer")).toHaveLength(1);
        expect(page.querySelectorAll(".before-keyboard")).toHaveLength(1);
        const banners = page.textContent!.match(
            /This document contains errors!/g,
        );
        expect(banners).toHaveLength(1);
    });

    it("has its words in its own language, and the rest in the page's", async () => {
        const page = await draw(
            `<document><problem><p>a</p></problem><document lang="de"><problem><p>b</p></problem></document></document>`,
        );
        const headings = [...page.querySelectorAll("h1,h2,h3")].map(
            (h) => h.textContent,
        );
        expect(headings[0]).toContain("Problem");
        expect(headings[1]).toContain("Aufgabe");
    });
});

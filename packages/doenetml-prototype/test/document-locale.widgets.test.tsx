// @vitest-environment jsdom
/**
 * The words a document's widgets say in the document's language, and the
 * catalogs that brings, ported from `DoenetViewer`'s component specs
 * (`packages/doenetml/test/cypress/component`): checkWorkLocale,
 * paginatorLocale, captionSeparatorLocale, fetchedCatalog and loadedLocale.
 * The check-work button and its verdicts, the paginator's controls and a
 * caption's name follow the document's language (its `<document lang>`,
 * else `documentLocale`), whatever the reader's; the error box follows the
 * reader's; a language no bundled catalog carries is fetched through the
 * loaders a host installs, and is English when nothing can load it.
 *
 * Each case renders `DoenetML` on the cells core in a worker on this thread,
 * as `instances.test.tsx` does. Three are known failures on the cells core
 * (`it.fails`, each with its reason): its `submitLabel` and its captions'
 * names are English in a document in another language.
 */
import { vi } from "vitest";
// A page in a browser, so inputs are drawn as a reader sees them: the
// store reads this as it loads, before the imports below run.
vi.hoisted(() => {
    process.env.browser = "true";
});
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import * as Comlink from "comlink";
import { afterAll, afterEach, beforeAll, describe, expect, it } from "vitest";
// The copy of `@doenet/i18n` the prototype reads its loaders from.
import {
    fetchLocaleLoaders,
    setLocaleLoaders,
    stripBidiIsolates,
} from "@doenet/doenetml/i18n.js";
import { DoenetML } from "../src/DoenetML";
import { doenetGlobalConfig } from "../src/global-config";
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has no IntersectionObserver, which the visibility sensor uses.
(globalThis as any).IntersectionObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
};

/** A `Worker` running the cells core on this thread. */
class InProcessWorker {
    private port: MessagePort;
    private core = new CellsCoreWorker();
    constructor() {
        const { port1, port2 } = new MessageChannel();
        Comlink.expose(this.core, port2);
        this.port = port1;
    }
    postMessage(message: unknown, transfer?: Transferable[]) {
        this.port.postMessage(message, transfer ?? []);
    }
    addEventListener(type: string, listener: any) {
        this.port.addEventListener(type, listener);
        this.port.start();
    }
    removeEventListener(type: string, listener: any) {
        this.port.removeEventListener(type, listener);
    }
    terminate() {
        this.core._cancelReport();
        this.core._reporter = undefined;
        this.port.close();
    }
}

const originalWorker = globalThis.Worker;
const originalClose = (globalThis as any).close;
const originalUrl = doenetGlobalConfig.doenetCellsWorkerUrl;

beforeAll(async () => {
    await initCellsCore(
        readFileSync(
            resolve(__dirname, "../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
    (globalThis as any).Worker = InProcessWorker;
    (globalThis as any).close = () => {};
    doenetGlobalConfig.doenetCellsWorkerUrl = "cells-worker.js";
});

afterAll(() => {
    (globalThis as any).Worker = originalWorker;
    (globalThis as any).close = originalClose;
    doenetGlobalConfig.doenetCellsWorkerUrl = originalUrl;
});

let unmount: (() => Promise<void>) | undefined;
afterEach(async () => {
    await unmount?.();
    unmount = undefined;
    // Also empties the loaders' request cache.
    setLocaleLoaders(null);
    vi.unstubAllGlobals();
});

/** Render `doenetML` with `props` until it has loaded; its container. */
async function show(
    doenetML: string,
    props: { uiLocale?: string; documentLocale?: string } = {},
) {
    const container = document.createElement("div");
    document.body.append(container);
    const root = createRoot(container);
    const loaded = vi.fn();
    await act(async () => {
        root.render(
            <DoenetML
                doenetML={doenetML}
                addVirtualKeyboard={false}
                initializedCallback={loaded}
                {...props}
            />,
        );
    });
    await vi.waitFor(() => expect(loaded).toHaveBeenCalled(), {
        timeout: 10000,
    });
    unmount = async () => {
        await act(async () => root.unmount());
        container.remove();
    };
    return container;
}

const text = (container: HTMLElement, selector: string) =>
    stripBidiIsolates(container.querySelector(selector)?.textContent ?? "");

/** Wait until `selector`'s text in `container` contains `words`. */
async function shows(container: HTMLElement, selector: string, words: string) {
    await vi.waitFor(() => expect(text(container, selector)).toContain(words), {
        timeout: 10000,
    });
}

async function click(container: HTMLElement, selector: string) {
    await act(async () => {
        container.querySelector<HTMLElement>(selector)!.click();
    });
}

async function type(container: HTMLElement, selector: string, value: string) {
    const field = container.querySelector<HTMLInputElement>(selector)!;
    await act(async () => {
        Object.getOwnPropertyDescriptor(
            HTMLInputElement.prototype,
            "value",
        )!.set!.call(field, value);
        field.dispatchEvent(new Event("input", { bubbles: true }));
    });
}

const ANSWER = `<answer name="ans">x</answer>`;

describe("the check-work button speaks the document's language", () => {
    // Known failure (it.fails, self-checking: it fails the run once it
    // passes): the cells core gives `submitLabel` in English in a document in
    // another language ("Check Work" for `<document lang="es">`), where the
    // current core gives the content catalog's `answer-submit-label`;
    // CORE-REQUESTS row 216.
    it.fails(
        "stays Spanish through a submit, for an English reader",
        async () => {
            const c = await show(`<document lang="es">${ANSWER}</document>`, {
                uiLocale: "en",
            });
            await shows(c, ".check-work", "Revisar");
            await click(c, ".check-work");
            await shows(c, ".check-work", "Incorrecto");
        },
    );

    // Known failure (it.fails, self-checking: it fails the run once it
    // passes): the cells core gives `submitLabel` in English in a document in
    // another language ("Check Work" for `<document lang="es">`), where the
    // current core gives the content catalog's `answer-submit-label`;
    // CORE-REQUESTS row 216.
    it.fails(
        "names the button the same way the author's prose does",
        async () => {
            const c = await show(
                `<document lang="es"><answer name="ans">x</answer><p name="prose">$ans.submitLabel</p></document>`,
                { uiLocale: "en" },
            );
            await shows(c, "#prose", "Revisar");
            expect(text(c, ".check-work")).toContain(text(c, "#prose").trim());
        },
    );

    it("keeps an authored label and the prose naming it in step", async () => {
        const c = await show(
            `<document lang="es"><answer name="ans" submitLabel="¿Listo?">x</answer><p name="prose">$ans.submitLabel</p></document>`,
            { uiLocale: "en" },
        );
        await shows(c, "#prose", "¿Listo?");
        expect(text(c, "#prose")).toBe("¿Listo?");
        expect(text(c, ".check-work")).toContain("¿Listo?");
    });

    it("leaves the error box in the reader's language", async () => {
        const c = await show(`<document lang="es">\n<abc></abc></document>`, {
            uiLocale: "en",
        });
        await shows(c, "[data-doenet-error]", "Invalid component type");
        expect(c.textContent).not.toContain("Tipo de componente");
    });

    it("announces the verdict once, in one language", async () => {
        const c = await show(
            `<document lang="es"><answer name="ans"><textInput name="ti" /><award>hola</award></answer></document>`,
            { uiLocale: "en" },
        );
        await type(c, "#ti_input", "mal");
        await click(c, ".check-work");
        await shows(c, ".check-work", "Incorrecto");
        expect(c.querySelector("#ti_input")!.getAttribute("aria-label")).toBe(
            "(Incorrecto)",
        );
    });
});

const PAGINATOR = `
<paginatorControls name="pc" paginator="$pgn" />
<paginator name="pgn">
  <section><p>one</p></section>
  <section><p>two</p></section>
  <section><p>three</p></section>
</paginator>
`;

describe("the paginator's controls follow the document's language", () => {
    it("renders the status and both buttons in Spanish", async () => {
        const c = await show(PAGINATOR, { documentLocale: "es" });
        await vi.waitFor(() =>
            expect(stripBidiIsolates(c.textContent ?? "")).toContain(
                "Página 1 de 3",
            ),
        );
        expect(text(c, "#pc_previous")).toBe("Anterior");
        expect(text(c, "#pc_next")).toBe("Siguiente");
        expect(c.textContent).not.toContain("1 of 3");
    });

    it("renders it in English when the document declares no language", async () => {
        const c = await show(PAGINATOR);
        expect(stripBidiIsolates(c.textContent ?? "")).toContain("Page 1 of 3");
        expect(text(c, "#pc_previous")).toBe("Previous");
        expect(text(c, "#pc_next")).toBe("Next");
    });

    it("keeps an authored label inside the translated sentence", async () => {
        const c = await show(
            PAGINATOR.replace('name="pc"', 'name="pc" pageLabel="Hoja"'),
            { documentLocale: "es" },
        );
        await vi.waitFor(() =>
            expect(stripBidiIsolates(c.textContent ?? "")).toContain(
                "Hoja 1 de 3",
            ),
        );
    });
});

const CAPTIONED = `
<table name="t">
  <title>Resultados</title>
  <tabular><row><cell>1</cell></row></tabular>
</table>
<figure name="f">
  <image source="doenet:a" />
  <caption>Una imagen</caption>
</figure>
`;

describe("a table's and a figure's caption separator follows the document's language", () => {
    const flat = (c: HTMLElement) => stripBidiIsolates(c.textContent ?? "");
    const strongs = (c: HTMLElement) =>
        [...c.querySelectorAll("strong")].map((s) =>
            stripBidiIsolates(s.textContent ?? ""),
        );

    // Known failure (it.fails, self-checking): the cells core builds a
    // caption's name (`titlePrefix`) from an English word and an English
    // join ("Table 1: "), where the current core takes both from the content
    // catalog's `table-name` and `figure-name`; CORE-REQUESTS row
    // 217 (#4027).
    it.fails("punctuates the join from the catalog in Spanish", async () => {
        const c = await show(CAPTIONED, { documentLocale: "es" });
        await vi.waitFor(() =>
            expect(flat(c)).toContain("Tabla 1: Resultados"),
        );
        expect(flat(c)).toContain("Figura 2: Una imagen");
    });

    it("renders the same text as before when the document declares no language", async () => {
        const c = await show(CAPTIONED);
        expect(flat(c)).toContain("Table 1: Resultados");
        expect(flat(c)).toContain("Figure 2: Una imagen");
    });

    it("puts the separator inside the bold name", async () => {
        const c = await show(CAPTIONED);
        expect(strongs(c)).toEqual(
            expect.arrayContaining(["Table 1: ", "Figure 2: "]),
        );
    });

    it("leaves the name bare when nothing follows it", async () => {
        const c = await show(
            `<table name="t"><tabular><row><cell>1</cell></row></tabular></table>`,
        );
        expect(strongs(c)).toContain("Table 1");
    });
});

/** Where the catalogs are served from, as a host would lay them out. */
const CATALOG_BASE = "https://catalogs.test/locales/";

/** The paginator's controls in two pages: words the core computes, so a
 * catalog that reaches them reached the core. */
const CONTROLS = `
<paginatorControls name="pc" paginator="$pgn" />
<paginator name="pgn">
  <section><p>one</p></section>
  <section><p>two</p></section>
</paginator>
`;

/** Serve `qq`'s content catalog and nothing else, and count what was asked
 * for; the other namespaces 404, as a partly translated locale's would. */
function serveCatalogs(): string[] {
    const requested: string[] = [];
    vi.stubGlobal(
        "fetch",
        vi.fn(async (input: string | URL) => {
            const url = String(input);
            if (!url.startsWith(CATALOG_BASE)) {
                return new Response("", { status: 404 });
            }
            requested.push(url.slice(CATALOG_BASE.length));
            return url.endsWith("qq/content.ftl")
                ? new Response("paginator-previous = Zyxwv\n", { status: 200 })
                : new Response("", { status: 404 });
        }),
    );
    // `qq` is no language this repository ships, so it is named.
    setLocaleLoaders(fetchLocaleLoaders(CATALOG_BASE, ["qq"]));
    return requested;
}

describe("catalogs fetched from where a host serves them", () => {
    it("requests the catalog for a language the document declares", async () => {
        const requested = serveCatalogs();
        const c = await show(`<document lang="qq">${CONTROLS}</document>`);
        await shows(c, "#pc_previous", "Zyxwv");
        // What the catalog doesn't translate falls back to English.
        expect(text(c, "#pc_next")).toBe("Next");
        expect(requested).toContain("qq/content.ftl");
    });

    it("requests it for a language named by a prop", async () => {
        const requested = serveCatalogs();
        const c = await show(CONTROLS, { documentLocale: "qq" });
        await shows(c, "#pc_previous", "Zyxwv");
        expect(requested).toContain("qq/content.ftl");
    });

    it("asks for nothing when the document renders in English", async () => {
        const requested = serveCatalogs();
        const c = await show(CONTROLS);
        expect(text(c, "#pc_previous")).toBe("Previous");
        expect(requested).toEqual([]);
    });
});

describe("a language the bundle does not carry", () => {
    it("renders in English when nothing can load it", async () => {
        const c = await show(CONTROLS, { documentLocale: "qq" });
        expect(text(c, "#pc_previous")).toBe("Previous");
        expect(text(c, "#pc_next")).toBe("Next");
    });
});

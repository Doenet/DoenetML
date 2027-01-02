// @vitest-environment jsdom
/**
 * Every document the cells core renders through the prototype's renderers
 * renders on a server: loaded in Node through the cells bridge (ADR 0020 in
 * `packages/cells-core`), its flat DAST put in the viewer's store, and the
 * viewer rendered with `renderToString`. What a prerendered page shows before
 * its scripts arrive.
 *
 * In jsdom only so that JSXGraph, which the graph renderers import, can
 * load; `renderToString` runs no effect, so no board is made.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React from "react";
import { readFileSync, readdirSync } from "node:fs";
import { basename, resolve } from "node:path";
import { renderToString } from "react-dom/server";
import { Provider } from "react-redux";
import { afterAll, beforeAll, describe, expect, test, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { IdPrefixContext } from "../src/renderers/utils";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import {
    Element,
    loadAllLazyRenderers,
    loadGraphRenderers,
} from "../src/renderers";
// The bridge is not exported from the worker's build; it is read from its
// source, as the worker's own tests do.
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

const packages = resolve(__dirname, "../..");

function doenetFiles(dir: string) {
    return readdirSync(dir)
        .filter((f) => f.endsWith(".doenet"))
        .map((f) => resolve(dir, f));
}

/** Every component type the core has, in text and in a graph. */
const VOCABULARY = resolve(__dirname, "cells-vocabulary.doenet");

/** The cells core's golden documents, the benchmark's real documents, the
 * SIR model, the document the cells viewer's dev page opened with (kept
 * here when the viewer was removed), and the vocabulary. */
const documents = [
    ...doenetFiles(resolve(packages, "cells-core/crates/cells-bench/golden")),
    ...doenetFiles(resolve(packages, "benchmark/fixtures")),
    resolve(packages, "cells-core/fixtures/sir.doenet"),
    resolve(__dirname, "cells-test-code.doenet"),
    VOCABULARY,
].map((path) => [basename(path, ".doenet"), path] as const);

/** Component types no document places as a component of its own: an
 * element the core could not load, a point's constraints and a curve's
 * Bézier controls, which the core folds into what owns them. */
const NOT_PLACED = new Set([
    "_error",
    // What a `<callAction actionName="addChildren">` adds to its target
    // (ADR 0138): made by the action, never written.
    "_addedChildren",
    // What an option or a case holds as written, kept beside the one value
    // a reader of the whole takes: made by the core as it loads
    // (`dast/mixed_cases.rs`).
    "_parts",
    "constrainTo",
    "constrainToGrid",
    "attractTo",
    "attractToGrid",
    "constrainToGraph",
    "constrainToInterior",
    "constrainToAngles",
    "attractToAngles",
    "attractToConstraint",
    "constraintUnion",
    "bezierControls",
    "controlVectors",
    // A `<list>` settles at load as the typed list of its entries (the
    // vocabulary writes some): the core never places one as itself.
    "list",
    // Retired (`<group displayWithCommas>` in its place): a document that
    // writes one is refused at it, so the core never places one.
    "asList",
    // What `$c.conditionSatisfied` of a named `<case>` reads, made beside
    // its conditional by the outliner where something reads it: flagged
    // internal in the core (case_condition.rs), as `_error` is, so no tag
    // in a source makes one.
    "_caseCondition",
]);

/** The elements no prototype renderer draws, by name and constraint, from
 * the warning the renderer gives for each. */
const unrendered = new Set<string>();

async function loadDocument(path: string) {
    return loadSource(readFileSync(path, "utf8"));
}

function loadSource(source: string) {
    return loadCellsDocument(normalizeDocumentDast(lezerToDast(source)));
}

async function renderDocument(path: string) {
    return renderSource(readFileSync(path, "utf8"));
}

async function renderSource(source: string) {
    const bridge = await loadSource(source);
    const root = bridge.flatDast();
    store.dispatch(_dastReducerActions._setFlatDastRoot(root as any));
    const rootId = (root.children[0] as { id: number }).id;
    return renderToString(
        <Provider store={store}>
            <Element id={rootId} ancestors="" annotation="original" />
        </Provider>,
    );
}

beforeAll(async () => {
    // The graph renderers, and the others in chunks of their own
    // (`lazy-renderers.ts`), load when first drawn; this test draws at
    // once, so it loads them first.
    await loadGraphRenderers();
    await loadAllLazyRenderers();
    vi.spyOn(console, "warn").mockImplementation((message: unknown) => {
        const m = String(message).match(
            /^No component for element <(.+?)>(?: satisfying constraint "(\w+)")?/,
        );
        if (m) unrendered.add(m[2] ? `${m[1]} in ${m[2]}` : m[1]);
    });
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

afterAll(() => vi.restoreAllMocks());

describe("the cells core rendered to HTML by the prototype's renderers", () => {
    test.each(documents)("%s", async (_, path) => {
        const html = await renderDocument(path);
        // React may hoist a resource hint (an image's preload) before it.
        expect(html).toMatch(
            /^(<link [^>]*>)*<div data-theme="(light|dark)" lang="en" dir="ltr"><div class="doenet-viewer" lang="en" dir="ltr"><div role="status"><\/div><div class="doenet-document" id="[^"]+">/,
        );
    });

    test("a graph is its board's container, with its legend", async () => {
        const html = await renderDocument(
            resolve(packages, "cells-core/fixtures/sir.doenet"),
        );
        expect(html).toMatch(/<div class="jxgbox" id="[^"]+"/);
        // The legend is drawn on the board, in the browser; here it is
        // its anchor, after the board.
        expect(html).toMatch(/class="jxgbox"[^]*<span id="[^"]+"><\/span>/);
    });

    test("the vocabulary uses every component type of the core", async () => {
        const { table } = await loadDocument(VOCABULARY);
        const used = new Set<string>();
        for (let c = 0; c < table.length; c++) {
            used.add(table.componentType(c));
        }
        const unused = table.typeTags.filter(
            (type: string) => !used.has(type) && !NOT_PLACED.has(type),
        );
        expect(unused).toEqual([]);
    });

    test("the vocabulary loads without an error", async () => {
        const html = await renderDocument(VOCABULARY);
        expect(html).not.toContain("data-doenet-error");
    });

    test("every error shows as a box, a reference's in its place (DIAGNOSTICS-1.2)", async () => {
        const html = await renderSource(
            `<p>a $zz b</p>` +
                `<p>c <math foo="1">x</math> d</p>` +
                `<setup><number bar="2">1</number></setup>` +
                `<graph><point x="$nope"/></graph>`,
        );
        const boxes = [
            ...html.matchAll(
                /<div data-doenet-error="" style="[^"]*"><b>Error<\/b>: (?:<!-- -->)?(.*?)(?:<br\/>|<\/div>)/g,
            ),
        ].map((m) => m[1]);
        expect(boxes).toEqual([
            expect.stringMatching(/\$zz/),
            expect.stringMatching(/&#x27;foo&#x27;|'foo'/),
            expect.stringMatching(/&#x27;bar&#x27;|'bar'/),
            expect.stringMatching(/\$nope/),
        ]);
        // The reference's box stands in its place in the paragraph.
        expect(html).toMatch(
            /<div class="para" id="[^"]+" role="paragraph">a <div id="[^"]+"><div data-doenet-error=""[^>]*>.*?<\/div><\/div> b<\/div>/,
        );
    });

    // structure viewer group
    test("a paginator shows its page, with its controls; an animation and a module's attributes show nothing", async () => {
        const html = await renderSource(
            `<paginatorControls paginator="$pgn" previousLabel="Back"/>` +
                `<paginator name="pgn"><p>page one</p><p>page two</p></paginator>` +
                `<number name="k">1</number>` +
                `<animateFromSequence target="$k" from="1" to="3"/>` +
                `<module><moduleAttributes><text name="who">you</text></moduleAttributes><p>Hi $who</p></module>`,
        );
        expect(html).toMatch(
            /<div id="[^"]+"><div class="para" id="[^"]+" role="paragraph">page one<\/div><\/div>/,
        );
        expect(html).not.toContain("page two");
        expect(html).toMatch(/<button[^>]*disabled=""[^>]*>Back<\/button>/);
        expect(html).toContain("Page 1 of 2");
        expect(html).toMatch(/<button[^>]*>Next<\/button>/);
        expect(html).toMatch(
            /<div class="para" id="[^"]+" role="paragraph">Hi .*you.*<\/div>/,
        );
        // The module's attribute is shown only where it is referenced.
        expect(html.match(/you/g)).toHaveLength(1);
    });

    test("paginator controls are the current viewer's buttons, the status between them", async () => {
        const html = await renderSource(
            `<paginatorControls name="pc" paginator="$pgn"/>` +
                `<paginator name="pgn"><p>one</p><p>two</p></paginator>`,
        );
        expect(html).toMatch(
            /<div id="pc"><div style="display:inline-block;margin:12px 0"><button[^>]*id="pc_previous"[^>]*class="doenet-button"[^>]*>Previous<\/button><\/div> Page 1 of 2 <div style="display:inline-block;margin:12px 0"><button[^>]*id="pc_next"[^>]*>Next<\/button><\/div><\/div>/,
        );
        expect(html).toMatch(/<button[^>]*aria-disabled="true"[^>]*>Previous/);
    });

    test("a video is the current viewer's focusable box around its player", async () => {
        const html = await renderSource(
            `<video name="v" youtube="tJ4ypc5L6uU" width="400px"><shortDescription>A talk</shortDescription></video>` +
                `<video name="f" source="https://example.com/clip.mp4" displayMode="inline"><shortDescription>A clip</shortDescription></video>`,
        );
        expect(html).toMatch(
            /<div tabindex="0" class="video" id="v-container" style="display:flex;justify-content:center;margin:12px 0"><div style="width:100%"><div style="display:flex;justify-content:center;width:100%"><iframe id="v" style="max-width:100%;width:\d+px;aspect-ratio:[\d.]+" src="https:\/\/www.youtube.com\/embed\/tJ4ypc5L6uU\?enablejsapi=1&amp;rel=0" allow="autoplay; fullscreen" title="A talk"><\/iframe><\/div><\/div><\/div>/,
        );
        expect(html).toMatch(
            /<div tabindex="0" class="video" id="f-container" style="display:inline-block;vertical-align:middle;margin:12px 0"><div style="display:inline-flex;align-items:start"><video class="video" id="f" controls="" style="[^"]*" title="A clip"><source src="https:\/\/example.com\/clip.mp4" type="video\/mp4"\/>/,
        );
    });

    test("insert and delete mark their text", async () => {
        const html = await renderSource(
            `<p><delete name="d">gone</delete> <insert name="i">added</insert></p>`,
        );
        expect(html).toContain('<del id="d">gone</del>');
        expect(html).toContain('<ins id="i">added</ins>');
    });

    test("a ref to another activity links to the activity viewer (#3996)", async () => {
        const html = await renderSource(
            `<p><ref name="r" to="doenet:abc?cid=def">there</ref></p>`,
        );
        expect(html).toMatch(
            /<a[^>]*href="https:\/\/doenet.org\/activityViewer\/abc\?cid=def"[^>]*>there<\/a>/,
        );
    });

    test("prefixForIds goes before every element's id, and a ref's link to one (#3996)", async () => {
        const bridge = await loadSource(
            `<p name="p1">x</p><p><ref name="r" to="$p1">go</ref></p>`,
        );
        const root = bridge.flatDast();
        store.dispatch(_dastReducerActions._setFlatDastRoot(root as any));
        const rootId = (root.children[0] as { id: number }).id;
        const html = renderToString(
            <Provider store={store}>
                <IdPrefixContext.Provider value="d1::">
                    <Element id={rootId} ancestors="" annotation="original" />
                </IdPrefixContext.Provider>
            </Provider>,
        );
        expect(html).toContain('id="d1::p1"');
        expect(html).toMatch(/<a[^>]*href="#d1::p1"/);
        expect(html).not.toMatch(/id="(?!d1::)[^"]*"/);
    });

    // Last: every document above has been rendered.
    test("every element the bridge sends has a renderer", () => {
        expect([...unrendered].sort()).toEqual([]);
    });
});

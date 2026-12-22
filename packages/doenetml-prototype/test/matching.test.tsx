// @vitest-environment jsdom
/**
 * `<matching>` and `<cardSort>`, which the cells core does not have yet
 * (#3349), drawn by the prototype from the JavaScript core's flat DAST, as
 * `CoreWorker` sends it: the current viewer's markup, and each choice a
 * round trip through the core's actions.
 */
import "../src/index";
import fs from "node:fs";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { coreActions } from "../src/state/redux-slices/core";
import { Element } from "../src/renderers";
import { jsWasmPath, loadJsDocument } from "./jsDocument";
// This file's documents share one store, as one page's document does.
const store = createDoenetStore();

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// The JS core posts its diagnostics.
vi.stubGlobal("postMessage", vi.fn());

let container: HTMLDivElement;
let root: Root;
beforeEach(() => {
    container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
});
afterEach(() => {
    act(() => root.unmount());
    container.remove();
    vi.restoreAllMocks();
});

/** `doenetML` loaded in the JS core and drawn; each renderer action goes
 * to the core and its updates back to the store. */
async function draw(doenetML: string) {
    const doc = await loadJsDocument(doenetML);
    const flat = doc.flatDast();
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat as any));
    const sent: { actionName: string; args?: any }[] = [];
    vi.spyOn(coreActions, "dispatchAction").mockImplementation(
        ((action: any) =>
            (async (dispatch: any) => {
                sent.push(action);
                const updates = await doc.dispatch(action);
                dispatch(_dastReducerActions.processElementUpdates(updates));
            }) as any) as any,
    );
    // Drawn as in a browser, not as on a server (no Check Work there).
    const getState = store.getState.bind(store);
    vi.spyOn(store, "getState").mockImplementation(() => {
        const state = getState();
        return {
            ...state,
            global: { ...state.global, renderingOnServer: false },
        };
    });
    const rootId = (flat.children[0] as { id: number }).id;
    await act(async () =>
        root.render(
            <Provider store={store}>
                <Element id={rootId} ancestors="" annotation="original" />
            </Provider>,
        ),
    );
    return { doc, sent };
}

const $ = (selector: string) => container.querySelector<HTMLElement>(selector)!;
const $$ = (selector: string) =>
    Array.from(container.querySelectorAll<HTMLElement>(selector));

async function choose(select: HTMLElement, value: string) {
    await act(async () => {
        const s = select as HTMLSelectElement;
        s.value = value;
        s.dispatchEvent(new Event("change", { bubbles: true }));
    });
}
async function click(element: HTMLElement) {
    await act(async () => {
        element.click();
    });
    // The core's answer arrives after the click's dispatch.
    await act(async () => {});
}

describe.skipIf(!fs.existsSync(jsWasmPath))(
    "matching and cardSort on the JS core's flat DAST",
    () => {
        it("a matching is the current viewer's two columns; Match places a premise under its response", async () => {
            const { sent } = await draw(`
<matching name="m" shuffleOrder="false">
    <label>Match each event with its year</label>
    <match><premise>Louisiana Purchase</premise><response>1803</response></match>
    <match><premise>Battle of Gettysburg</premise><response>1863</response></match>
</matching>`);
            const rootEl = $('[data-test="matching-root"]');
            expect(rootEl.getAttribute("role")).toBe("group");
            expect($(".matching-label").textContent).toBe(
                "Match each event with its year",
            );
            expect(
                $$('[data-test="matching-premise"] .matching-card-content').map(
                    (e) => e.textContent,
                ),
            ).toEqual(["Louisiana Purchase", "Battle of Gettysburg"]);
            expect(
                $$('[data-test="matching-response"] .matching-letter').map(
                    (e) => e.textContent,
                ),
            ).toEqual(["A", "B"]);
            const options = $$(
                '[data-premise-slot="1"] [data-test="matching-select"] option',
            ).map((o) => o.textContent);
            expect(options).toEqual(["Not matched", "A: 1803", "B: 1863"]);

            await choose(
                $('[data-premise-slot="1"] [data-test="matching-select"]'),
                "1",
            );
            expect($('[data-test="matching-pending-note"]').textContent).toBe(
                "Not matched yet: press Match",
            );
            await click(
                $('[data-premise-slot="1"] [data-test="matching-apply"]'),
            );
            expect(sent.at(-1)).toMatchObject({
                actionName: "setMatch",
                args: { premiseSlot: 1, responseSlot: 1, matched: true },
            });
            // The core's answer: premise 1 now sits under response A.
            expect(
                $$('[data-response-slot="1"] [data-test="matching-chip"]').map(
                    (e) => e.getAttribute("data-chip-premise-slot"),
                ),
            ).toEqual(["1"]);
            expect($$('[data-test="matching-premise"]')).toHaveLength(1);
            expect($('[data-test="matching-live"]').textContent).toBe(
                "Louisiana Purchase matched to A, 1803.",
            );

            await click($('[data-test="matching-reset"]'));
            expect(sent.at(-1)).toMatchObject({ actionName: "clearMatches" });
            expect($$('[data-test="matching-premise"]')).toHaveLength(2);
        });

        it("Check Work submits the matching and colors it by its credit", async () => {
            const { sent } = await draw(`
<matching name="m" shuffleOrder="false" colorCorrectness>
    <match><premise>one</premise><response>uno</response></match>
    <match><premise>two</premise><response>dos</response></match>
</matching>`);
            await choose(
                $('[data-premise-slot="1"] [data-test="matching-select"]'),
                "1",
            );
            await click(
                $('[data-premise-slot="1"] [data-test="matching-apply"]'),
            );
            await choose(
                $('[data-premise-slot="2"] [data-test="matching-select"]'),
                "2",
            );
            await click(
                $('[data-premise-slot="2"] [data-test="matching-apply"]'),
            );
            const button = $(".matching-actions button:not([data-test])");
            expect(button.textContent).toContain("Check Work");
            await click(button);
            expect(sent.at(-1)).toMatchObject({ actionName: "submitAnswer" });
            await act(async () => {
                await new Promise((r) => setTimeout(r, 0));
            });
            expect($(".matching-columns").className).toContain(
                "matching-correct",
            );
        });

        it("a card sort shows its cards in the pool and makes a pile from a Move", async () => {
            const { sent } = await draw(`
<cardSort name="s" shuffleOrder="false">
    <label>Sort the cards by kind</label>
    <pile><card>apple</card><card>banana</card></pile>
    <pile><card>carrot</card></pile>
</cardSort>`);
            expect($('[data-test="matching-root"]')).not.toBeNull();
            expect(
                $$('[data-test="matching-premise"] .matching-card-content').map(
                    (e) => e.textContent,
                ),
            ).toEqual(["apple", "banana", "carrot"]);
            expect($('[data-test="cardsort-new-pile"]').textContent).toBe(
                "New pile",
            );
            await choose(
                $('[data-premise-slot="1"] [data-test="matching-select"]'),
                "new",
            );
            await click(
                $('[data-premise-slot="1"] [data-test="matching-apply"]'),
            );
            expect(sent.at(-1)).toMatchObject({
                actionName: "setMatch",
                args: { premiseSlot: 1, pile: "new", matched: true },
            });
            expect($$('[data-test="cardsort-pile"]')).toHaveLength(1);
            expect(
                $$(
                    '[data-test="cardsort-pile"] [data-test="matching-chip"]',
                ).map((e) => e.getAttribute("data-chip-premise-slot")),
            ).toEqual(["1"]);
        });
    },
);

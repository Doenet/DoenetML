// @vitest-environment jsdom
/**
 * `<matching>` and `<cardSort>`, which the cells core does not have yet
 * (#3349), drawn by the prototype from hand-written flat DAST: the current
 * viewer's markup, and each choice a round trip through a stand-in for the
 * core's actions.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Provider } from "react-redux";
import {
    afterEach,
    beforeAll,
    beforeEach,
    describe,
    expect,
    it,
    vi,
} from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { coreActions } from "../src/state/redux-slices/core";
import { Element, loadAllLazyRenderers } from "../src/renderers";
import { MATCHING_ID, matchingDocument } from "./matching-fixtures";
import { I18nProvider } from "../src/i18n";

const store = createDoenetStore();

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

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

/** The document drawn; each renderer action goes to the stand-in core and
 * its updates back to the store. */
async function draw(
    spec: Parameters<typeof matchingDocument>[0],
    locale = "en",
) {
    const { flat, core } = matchingDocument(spec);
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat as any));
    const sent: { actionName: string; args?: any }[] = [];
    vi.spyOn(coreActions, "dispatchAction").mockImplementation(
        ((action: any) =>
            (async (dispatch: any) => {
                sent.push(action);
                const updates = core.dispatch(action);
                dispatch(_dastReducerActions.processElementUpdates(updates));
            }) as any) as any,
    );
    // Drawn as in a browser, not as on a server (no Check Work there).
    // Not the last drawing's mock, which would call itself.
    vi.mocked(store.getState).mockRestore?.();
    const getState = store.getState.bind(store);
    vi.spyOn(store, "getState").mockImplementation(() => {
        const state = getState();
        return {
            ...state,
            global: { ...state.global, renderingOnServer: false },
        };
    });
    await act(async () =>
        root.render(
            <Provider store={store}>
                <I18nProvider locale={locale}>
                    <Element
                        id={MATCHING_ID}
                        ancestors=""
                        annotation="original"
                    />
                </I18nProvider>
            </Provider>,
        ),
    );
    return { sent };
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

// The matching renderer loads when first drawn (`lazy-renderers.ts`);
// these tests draw at once, so they load it first.
beforeAll(() => loadAllLazyRenderers());

describe("matching and cardSort on hand-written flat DAST", () => {
    it("a matching's own words are in the reader's language", async () => {
        await draw({
            matches: [
                ["Louisiana Purchase", "1803"],
                ["Battle of Gettysburg", "1863"],
            ],
        });
        const english = $('[data-test="matching-root"]').getAttribute(
            "aria-label",
        );
        expect(english).toBe("Match the items");
        // The pseudo-locale rewrites every chrome message, so a word
        // left in English would read as it was.
        await draw(
            {
                matches: [
                    ["Louisiana Purchase", "1803"],
                    ["Battle of Gettysburg", "1863"],
                ],
            },
            "en-XA",
        );
        const name = $('[data-test="matching-root"]').getAttribute(
            "aria-label",
        );
        expect(name).toBeTruthy();
        expect(name).not.toBe(english);
    });

    it("a matching is the current viewer's two columns; Match places a premise under its response", async () => {
        const { sent } = await draw({
            label: "Match each event with its year",
            matches: [
                ["Louisiana Purchase", "1803"],
                ["Battle of Gettysburg", "1863"],
            ],
        });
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
        await click($('[data-premise-slot="1"] [data-test="matching-apply"]'));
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
        const { sent } = await draw({
            matches: [
                ["one", "uno"],
                ["two", "dos"],
            ],
        });
        await choose(
            $('[data-premise-slot="1"] [data-test="matching-select"]'),
            "1",
        );
        await click($('[data-premise-slot="1"] [data-test="matching-apply"]'));
        await choose(
            $('[data-premise-slot="2"] [data-test="matching-select"]'),
            "2",
        );
        await click($('[data-premise-slot="2"] [data-test="matching-apply"]'));
        const button = $(".matching-actions button:not([data-test])");
        expect(button.textContent).toContain("Check Work");
        await click(button);
        expect(sent.at(-1)).toMatchObject({ actionName: "submitAnswer" });
        await act(async () => {
            await new Promise((r) => setTimeout(r, 0));
        });
        expect($(".matching-columns").className).toContain("matching-correct");
    });

    it("a card sort shows its cards in the pool and makes a pile from a Move", async () => {
        const { sent } = await draw({
            label: "Sort the cards by kind",
            piles: [["apple", "banana"], ["carrot"]],
        });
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
        await click($('[data-premise-slot="1"] [data-test="matching-apply"]'));
        expect(sent.at(-1)).toMatchObject({
            actionName: "setMatch",
            args: { premiseSlot: 1, pile: "new", matched: true },
        });
        expect($$('[data-test="cardsort-pile"]')).toHaveLength(1);
        expect(
            $$('[data-test="cardsort-pile"] [data-test="matching-chip"]').map(
                (e) => e.getAttribute("data-chip-premise-slot"),
            ),
        ).toEqual(["1"]);
    });

    it("a touch that drags from the handle is not ended by the handle's losing the pointer to the card", async () => {
        const { sent } = await draw({
            matches: [
                ["even", "two"],
                ["odd", "three"],
            ],
        });
        const handle = $(".matching-handle");
        const target = $('li[data-response-slot="2"]');
        target.getBoundingClientRect = () =>
            ({ left: 0, right: 100, top: 200, bottom: 240 }) as DOMRect;
        const fire = (type: string, x: number, y: number) =>
            act(async () => {
                const event = new MouseEvent(type, {
                    bubbles: true,
                    clientX: x,
                    clientY: y,
                });
                Object.assign(event, {
                    pointerId: 7,
                    pointerType: "touch",
                    isPrimary: true,
                });
                handle.dispatchEvent(event);
            });
        await fire("pointerdown", 10, 10);
        await fire("pointermove", 10, 40);
        // What a browser tells of, as the card captures the pointer.
        await fire("lostpointercapture", 10, 40);
        await fire("pointermove", 20, 220);
        await fire("pointerup", 20, 220);
        expect(sent.at(-1)).toMatchObject({
            actionName: "setMatch",
            args: { responseSlot: 2, matched: true },
        });
    });
});

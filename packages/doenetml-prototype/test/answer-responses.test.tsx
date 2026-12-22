// @vitest-environment jsdom
/**
 * The host's button for the responses to an answer
 * (`showAnswerResponseButton`, `answerResponseCounts`, #3996), as
 * `DoenetViewer` draws it: beside each answer, by the `rootName` its
 * submitted event carries (its element's html id); a click asks the host
 * for the responses.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { dastActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";
import { defaultFlags } from "../src/DoenetML";
import { defaultHost } from "../src/host";
import { AnswerResponsesContext } from "../src/renderers/doenet/_answer-responses";
// The cells worker is read from its source, as the worker's own tests do.
import { initCellsCore } from "../../doenetml-core/src/cells/bridge/loadCellsCore";
import { CellsCoreWorker } from "../../doenetml-worker/src/cells/worker";

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
    (globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
});

describe("the answer response button", () => {
    it("shows the host's count for each answer it can name, and asks for them", async () => {
        const store = createDoenetStore({
            host: { ...defaultHost, activityId: "act", docId: "doc" },
        });
        store.instance.worker = new CellsCoreWorker() as any;
        await store.dispatch(
            dastActions.setSourceAndStartWorker({
                source: `<p><answer name="a1">1</answer></p><p><answer>2</answer></p>`,
                flags: defaultFlags,
            }),
        );
        // A page in a browser.
        const browserStore = {
            ...store,
            getState: () => ({
                ...store.getState(),
                global: {
                    ...store.getState().global,
                    renderingOnServer: false,
                },
            }),
        };
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container);
        const draw = (showAnswerResponseButton: boolean) =>
            act(() =>
                root.render(
                    <Provider store={browserStore as any}>
                        <AnswerResponsesContext.Provider
                            value={{
                                showAnswerResponseButton,
                                answerResponseCounts: { a1: 3 },
                            }}
                        >
                            <Element
                                id={0}
                                ancestors=""
                                annotation="original"
                            />
                        </AnswerResponsesContext.Provider>
                    </Provider>,
                ),
            );

        await draw(false);
        expect(container.querySelector(".answer-response-button")).toBeNull();

        await draw(true);
        const buttons = [
            ...container.querySelectorAll(".answer-response-button"),
        ];
        // Every answer has one, keyed by its html id, the rootName its
        // submitted event carries: the named one's count, and none yet for
        // the other.
        expect(buttons.map((b) => b.textContent)).toEqual(["3", "0"]);

        const post = vi
            .spyOn(window, "postMessage")
            .mockImplementation(() => {});
        await act(() => (buttons[0] as HTMLElement).click());
        expect(post.mock.calls[0][0]).toMatchObject({
            subject: "requestAnswerResponses",
            answerId: "a1",
            activityId: "act",
            docId: "doc",
        });
        post.mockRestore();
        act(() => root.unmount());
    });
});

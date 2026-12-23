// @vitest-environment jsdom
/**
 * An error box says the line its error was found on, as `DoenetViewer`'s
 * does, when the document's diagnostics name exactly one error with its
 * message; never another error's line.
 */
// The prototype's entry first: its modules import one another in a cycle
// that only resolves in the order the entry sets.
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { expect, it } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const at = (line: number) => ({
    start: { line, column: 1, offset: 0 },
    end: { line, column: 9, offset: 8 },
});

it("names the line the view sends, else of the one error with its message", async () => {
    const store = createDoenetStore();
    const error = (id: number, message: string) => ({
        type: "error",
        message,
        data: { id },
    });
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [{ type: "element", id: 0 }],
            elements: [
                {
                    type: "element",
                    name: "document",
                    children: [1, 2, 3, 4].map((id) => ({
                        type: "element",
                        id,
                    })),
                    data: { id: 0, props: {} },
                },
                error(1, "unknown reference '$zz'"),
                error(2, "unsupported tag <bogus>"),
                error(3, "unsupported tag <bogus>"),
                // Its position sent by the view: drawn although another
                // error has the same message.
                {
                    ...error(4, "unsupported tag <bogus>"),
                    data: { id: 4, position: at(7) },
                },
            ],
            diagnostics: [
                {
                    type: "error",
                    message: "unknown reference '$zz'",
                    position: at(3),
                },
                {
                    type: "error",
                    message: "unsupported tag <bogus>",
                    position: at(2),
                },
                {
                    type: "error",
                    message: "unsupported tag <bogus>",
                    position: at(4),
                },
            ],
        } as any),
    );
    const container = document.createElement("div");
    const root = createRoot(container);
    await act(async () => {
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        );
    });
    const boxes = [...container.querySelectorAll("[data-doenet-error]")];
    expect(boxes.map((b) => b.textContent)).toEqual([
        "Error: unknown reference '$zz'Found on line 3.",
        // Two errors say this: which line is whose is not known.
        "Error: unsupported tag <bogus>",
        "Error: unsupported tag <bogus>",
        "Error: unsupported tag <bogus>Found on line 7.",
    ]);
    expect(boxes[0].querySelector("em")?.textContent).toBe("Found on line 3.");
    // As `DoenetViewer`'s: the box's id on its outer div, no class.
    expect(boxes[0].parentElement!.id).toBe("doenet-id-1");
    expect(boxes[0].className).toBe("");
    await act(async () => root.unmount());
});

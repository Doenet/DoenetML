// @vitest-environment jsdom
/**
 * What a graph places at an anchor: one that is `fixed` or has
 * `fixLocation` can't be dragged, whatever kind it is; a text of a larger
 * `layer` is stacked over one of a smaller (graph.painting-order), as an
 * image is, and under a control; a button is dragged by a press on it; and
 * an object's label is over an image or a shape of any layer. A cobweb polyline draws its `<label>`. From the
 * cells core's view.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { afterEach, beforeAll, describe, expect, test } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import JXG from "jsxgraph";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import {
    Element,
    loadAllLazyRenderers,
    loadGraphRenderers,
} from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;
for (const name of ["IntersectionObserver", "ResizeObserver"]) {
    (globalThis as any)[name] ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
}

const packages = resolve(__dirname, "../..");

beforeAll(async () => {
    await loadAllLazyRenderers();
    await loadGraphRenderers();
    await initCellsCore(
        readFileSync(resolve(packages, "cells-core/pkg/cells_wasm_bg.wasm")),
    );
});

let unmount: (() => void) | undefined;
afterEach(() => {
    unmount?.();
    unmount = undefined;
});

/** Send what `draw` last drew with its view altered. */
let sendAgain: (change: (elements: any[]) => void) => Promise<void>;

/** Draws `source`, as a page in a browser does, and gives what it is
 * drawn in; `change` alters the view first. */
async function draw(
    source: string,
    change?: (elements: any[]) => void,
): Promise<HTMLElement> {
    const bridge = await loadCellsDocument(
        normalizeDocumentDast(lezerToDast(source)),
    );
    const flat = bridge.flatDast();
    change?.(flat.elements);
    const store = createDoenetStore();
    store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
    sendAgain = async (change) => {
        const next = structuredClone(flat);
        change(next.elements);
        await act(async () => {
            store.dispatch(_dastReducerActions._setFlatDastRoot(next));
        });
    };
    const page = {
        ...store,
        getState: () => {
            const state = store.getState();
            return {
                ...state,
                global: { ...state.global, renderingOnServer: false },
            };
        },
    };
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    unmount = () => {
        act(() => root.unmount());
        host.remove();
    };
    await act(async () =>
        root.render(
            <Provider store={page as any}>
                {flat.children
                    .filter((child: any) => typeof child === "object")
                    .map((child: any) => (
                        <Element
                            key={child.id}
                            id={child.id}
                            ancestors=""
                            annotation="original"
                        />
                    ))}
            </Provider>,
        ),
    );
    return host;
}

/** The objects of type `elType` on the board of a graph of `body`. */
async function drawn(
    body: string,
    elType: string,
    change?: (elements: any[]) => void,
): Promise<any[]> {
    const before = new Set(Object.keys((JXG as any).boards));
    await draw(`<graph>${body}</graph>`, change);
    const id = Object.keys((JXG as any).boards).find((k) => !before.has(k));
    return (JXG as any).boards[id!].objectsList.filter(
        (o: any) => o.elType === elType,
    );
}

/** The kinds a drag moves: what each writes, given `attributes`, and what
 * JSXGraph object it is drawn as. */
const KINDS: [string, (attributes: string) => string, string][] = [
    ["text", (a) => `<text anchor="(1,2)" ${a}>T</text>`, "text"],
    ["math", (a) => `<math anchor="(1,2)" ${a}>x</math>`, "text"],
    ["number", (a) => `<number anchor="(1,2)" ${a}>3</number>`, "text"],
    [
        "image",
        (a) =>
            `<image anchor="(1,2)" ${a} source="https://doenet.org/a.png" decorative />`,
        "image",
    ],
    [
        "textInput",
        (a) => `<textInput anchor="(1,2)" ${a}><label>L</label></textInput>`,
        "text",
    ],
    [
        "updateValue",
        (a) =>
            `<updateValue anchor="(1,2)" ${a} target="$n" newValue="1" type="number"><label>L</label></updateValue>`,
        "text",
    ],
    [
        "triggerSet",
        (a) => `<triggerSet anchor="(1,2)" ${a}><label>L</label></triggerSet>`,
        "text",
    ],
];

/** Whether a press on what `selector` finds in a control at an anchor
 * reaches the board, which would start a drag. */
function pressReachesBoard(host: HTMLElement, selector: string): boolean {
    const text = host.querySelector<HTMLElement>(
        `.JXGtext:has(button, input)`,
    )!;
    let reached = false;
    const onPress = () => {
        reached = true;
    };
    text.parentElement!.addEventListener("pointerdown", onPress);
    text.querySelector(selector)!.dispatchEvent(
        new MouseEvent("pointerdown", { bubbles: true, cancelable: true }),
    );
    text.parentElement!.removeEventListener("pointerdown", onPress);
    return reached;
}

describe("an object at an anchor", () => {
    test.each(KINDS)("a %s is dragged unless it is held", async (_, of, el) => {
        // An axis's or an object's own label is a text of the board too.
        const at = async (attributes: string) =>
            (await drawn(of(attributes), el)).filter(
                (o) => el === "image" || (o.X() === 1 && o.Y() === 2),
            );
        for (const [attributes, fixed] of [
            ["", false],
            ["fixed", true],
            ["fixLocation", true],
            [`draggable="false"`, true],
        ] as const) {
            const objects = await at(attributes);
            expect(objects, attributes).toHaveLength(1);
            expect(objects[0].getAttribute("fixed"), attributes).toBe(fixed);
            unmount?.();
            unmount = undefined;
        }
    });

    // Its `positionFromAnchor` may change: it isn't drawn anew for that,
    // which would lose what is typed in it.
    test.each(KINDS.filter(([, , el]) => el === "text"))(
        "a %s moves to the side its positionFromAnchor now says",
        async (name, of) => {
            const [object] = (
                await drawn(of(`positionFromAnchor="upperright"`), "text")
            ).filter((o) => o.X() === 1 && o.Y() === 2);
            const side = () => [
                object.getAttribute("anchorX"),
                object.getAttribute("anchorY"),
            ];
            expect(side()).toEqual(["left", "bottom"]);
            await sendAgain((elements) => {
                elements.find(
                    (e) => e.name === name,
                ).data.props.positionFromAnchor = "lowerleft";
            });
            expect(side()).toEqual(["right", "top"]);
            expect(object.rendNode.isConnected).toBe(true);
        },
    );

    // The board would otherwise be panned by it, and the button clicked at
    // the end of that.
    test("a press on a button that stays put does not reach the board", async () => {
        for (const [attributes, reaches] of [
            ["", true],
            ["fixLocation", false],
            [`draggable="false"`, false],
        ] as const) {
            const host = await draw(
                `<graph><updateValue anchor="(1,2)" ${attributes} target="$n" newValue="1" type="number"/></graph>`,
            );
            expect(pressReachesBoard(host, "button"), attributes).toBe(reaches);
            unmount?.();
            unmount = undefined;
        }
    });

    test("a press on a boolean input drags its toggle button, and not its checkbox", async () => {
        for (const [attributes, within, reaches] of [
            ["asToggleButton", ".doenet-button", true],
            ["asToggleButton", ".doenet-button input", true],
            ["asToggleButton fixLocation", ".doenet-button input", false],
            ["", "input", false],
        ] as const) {
            const host = await draw(
                `<graph><booleanInput anchor="(1,2)" ${attributes}><label>L</label></booleanInput></graph>`,
            );
            expect(pressReachesBoard(host, within), attributes).toBe(reaches);
            unmount?.();
            unmount = undefined;
        }
    });

    // INHERITANCE-1.4: in a graph or in text, a checkbox or a toggle button.
    test.each([
        `<booleanInput disabled asToggleButton/>`,
        `<booleanInput disabled/>`,
        `<graph><booleanInput disabled asToggleButton anchor="(1,2)"/></graph>`,
    ])("%s takes no click", async (source) => {
        const host = await draw(source);
        const boxes = host.querySelectorAll<HTMLInputElement>(
            "input[type=checkbox][id$=_input]",
        );
        expect(boxes).toHaveLength(1);
        expect(boxes[0].disabled).toBe(true);
    });

    // JSXGraph takes the press's default, which is the focus.
    test("a click on a button gives it the focus", async () => {
        const host = await draw(
            `<graph><updateValue anchor="(1,2)" target="$n" newValue="1" type="number"/></graph>`,
        );
        const button = host.querySelector<HTMLElement>(".JXGtext button")!;
        await act(async () => button.click());
        expect(document.activeElement).toBe(button);
    });

    test("one of a larger layer is stacked over one of a smaller", async () => {
        const texts = await drawn(
            `<text anchor="(1,2)" layer="1">over</text><text anchor="(1,2)">under</text>` +
                `<label anchor="(1,2)" maskLabel>masked</label><text anchor="(1,2)" layer="-1">below 0</text>`,
            "text",
        );
        const z = (shown: string) =>
            Number(
                texts.find((t) => t.plaintext === shown).rendNode.style.zIndex,
            );
        expect(z("over")).toBeGreaterThan(z("masked"));
        expect(z("masked")).toBeGreaterThan(z("under"));
        expect(z("under")).toBeGreaterThan(z("below 0"));
    });
});

test("an image of a larger layer is drawn over what is on a smaller", async () => {
    const layerOf = async (attributes: string) =>
        (
            await drawn(
                `<image anchor="(1,2)" ${attributes} source="https://doenet.org/a.png" decorative />`,
                "image",
            )
        )[0].getAttribute("layer");
    expect(await layerOf("")).toBe(1);
    unmount?.();
    unmount = undefined;
    expect(await layerOf(`layer="1"`)).toBe(11);
});

test.each([
    `<image layer="1" anchor="(1,2)" source="https://doenet.org/a.png" decorative />`,
    `<polygon layer="3" filled vertices="(0,0) (4,0) (0,4)" />`,
])("an object's label is painted over %s", async (over) => {
    const [text] = (
        await drawn(`<point>(1,2)<label>name</label></point>${over}`, "text")
    ).filter((t) => t.plaintext === "name");
    const svg = text.rendNode.ownerSVGElement as SVGElement;
    const covering = [...svg.querySelectorAll("image, polygon")];
    expect(covering.length).toBeGreaterThan(0);
    for (const shape of covering) {
        expect(
            shape.compareDocumentPosition(text.rendNode) &
                Node.DOCUMENT_POSITION_FOLLOWING,
        ).toBeTruthy();
    }
});

// A text written after it would otherwise cover it and take its presses.
test.each([
    `<textInput anchor="(1,2)"/>`,
    `<booleanInput anchor="(1,2)"/>`,
    `<updateValue anchor="(1,2)" target="$n" newValue="1" type="number"/>`,
    `<point><label><m>x^2</m></label></point>`,
])("%s in a graph is over a text of layer 0", async (over) => {
    const texts = await drawn(
        `${over}<text anchor="(1,2)">under</text>`,
        "text",
    );
    const z = (t: any) => Number(t.rendNode.style.zIndex);
    const under = texts.find((t) => t.plaintext === "under");
    const label = texts.find((t) => t.plaintext?.includes("x^2"));
    const control = texts.find(
        (t) => t !== under && t.X() === 1 && t.Y() === 2,
    );
    expect(z(label ?? control)).toBeGreaterThan(z(under));
});

// The core doesn't send a cobweb's label yet (cobwebPolyline.md, #5535), so
// the view is given one.
test("a cobweb polyline draws its label", async () => {
    const labels = async (label: string) =>
        (
            await drawn(
                `<function name="f">x^2/4</function><cobwebPolyline function="$f" numPoints="3" />`,
                "curve",
                (elements) => {
                    elements.find(
                        (e) => e.name === "cobwebPolyline",
                    ).data.props.labelForGraph = label;
                },
            )
        )
            .filter((c) => c.hasLabel)
            .map((c) => c.label.plaintext);
    expect(await labels("web")).toEqual(["web"]);
    unmount?.();
    unmount = undefined;
    expect(await labels("")).toEqual([]);
});

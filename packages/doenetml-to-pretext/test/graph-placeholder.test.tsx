import React from "react";
import { describe, expect, it, vi } from "vitest";
import { Provider } from "react-redux";
import { configureStore } from "@reduxjs/toolkit";
import { toXml as xastToXml } from "xast-util-to-xml";
import { renderReactToXast } from "../src/utils/pretext/xast-reconciler";
import { dastReducer } from "../src/state/redux-slices/dast";
import { globalReducer } from "../src/state/redux-slices/global";
import { Graph } from "../src/renderers/pretext-xml/graph";

// A converter that draws none of the graph (a graph inside a graph, or an
// id that is no graph): the case the placeholder is left for.
vi.mock("@doenet/utils/prefigure", () => ({
    graphToPrefigure: () => ({
        xml: null,
        warnings: [],
        hasAuthorAnnotations: false,
    }),
}));

function xml(props: Record<string, unknown>) {
    const store = configureStore({
        reducer: { dast: dastReducer, global: globalReducer },
    });
    const node = {
        type: "element",
        name: "graph",
        children: [],
        data: { id: 1, props },
    } as any;
    return xastToXml(
        renderReactToXast(
            <Provider store={store}>
                <Graph node={node} />
            </Provider>,
        ),
    );
}

describe("a graph with no PreFigure XML", () => {
    it("is a placeholder named by its short description, as text", () => {
        expect(xml({ shortDescription: "x < y & z" })).toBe(
            "<p>[Graph: x &#x3C; y &#x26; z]</p>",
        );
    });

    it("is a placeholder saying it is not exported, without one", () => {
        expect(xml({})).toBe("<p>[Graph not exported]</p>");
        expect(xml({ shortDescription: "  " })).toBe(
            "<p>[Graph not exported]</p>",
        );
    });

    it("keeps the XML the core sends", () => {
        expect(xml({ prefigureXML: "<diagram></diagram>" })).toContain(
            "<diagram></diagram>",
        );
    });
});

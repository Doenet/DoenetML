// @vitest-environment jsdom
/**
 * The anchors of an aligned display's rows: the display typesets its rows, so
 * a `<ref>` to one goes to an empty element with the row's html id, as
 * `DoenetViewer`'s does.
 */
import "../src/index";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Provider } from "react-redux";
import { describe, expect, it } from "vitest";
import { M } from "../src/renderers/doenet/m";
import { IdPrefixContext } from "../src/renderers/utils";

const store = {
    getState: () => ({ global: { renderingOnServer: true } }),
    subscribe: () => () => {},
    dispatch: () => {},
} as any;

function draw(props: Record<string, unknown>) {
    const host = document.createElement("div");
    host.innerHTML = renderToStaticMarkup(
        <Provider store={store}>
            <IdPrefixContext.Provider value="doc-">
                <M
                    node={
                        {
                            type: "element",
                            name: "md",
                            attributes: {},
                            children: [],
                            data: {
                                id: 3,
                                props: {
                                    latex: "a=b\\\\c=d",
                                    renderMode: "align",
                                    ...props,
                                },
                            },
                        } as any
                    }
                    ancestors=""
                    htmlId="doc-d"
                />
            </IdPrefixContext.Provider>
        </Provider>,
    );
    return [...host.children].map((e) => e.id);
}

describe("an aligned display", () => {
    it("has an anchor before it for each of its rows", () => {
        expect(draw({ rowHtmlIds: ["r1", "r:2.r"] })).toEqual([
            "doc-r1",
            "doc-r:2.r",
            "doc-d",
        ]);
    });

    it("has none with no rows' ids", () => {
        expect(draw({})).toEqual(["doc-d"]);
    });
});

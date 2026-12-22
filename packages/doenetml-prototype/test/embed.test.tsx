// @vitest-environment jsdom
/**
 * `<embed>`, which the cells core does not have yet (#2920), drawn by the
 * prototype from hand-written flat DAST, with the current viewer's markup:
 * a GeoGebra material by its id in GeoGebra's iframe, or from its file in
 * the container its applet is injected into.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { Provider } from "react-redux";
import { describe, expect, it, vi } from "vitest";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import { Element } from "../src/renderers";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

/** A document of one embed with `props`, drawn; its html. */
async function draw(props: Record<string, unknown>) {
    const store = createDoenetStore();
    store.dispatch(
        _dastReducerActions._setFlatDastRoot({
            type: "root",
            children: [{ id: 0, annotation: "original" }],
            elements: [
                {
                    type: "element",
                    name: "embed",
                    attributes: {},
                    children: [],
                    data: { id: 0, htmlId: "e", props },
                },
            ],
            warnings: [],
        } as any),
    );
    const container = document.createElement("div");
    const root = createRoot(container);
    await act(async () =>
        root.render(
            <Provider store={store}>
                <Element id={0} ancestors="" annotation="original" />
            </Provider>,
        ),
    );
    const html = container.innerHTML;
    await act(async () => root.unmount());
    return html;
}

describe("embed", () => {
    it("shows a GeoGebra material by its id in GeoGebra's iframe", async () => {
        const html = await draw({
            geogebra: "abc123",
            width: { size: "500", isAbsolute: true },
            height: "300px",
        });
        expect(html).toBe(
            '<div class="geogebra" id="e"><iframe scrolling="no" title="" ' +
                'src="https://www.geogebra.org/material/iframe/id/abc123/width/500px/height/300px/border/888888/sfsb/true/smb/false/stb/false/stbh/false/ai/false/asb/false/sri/false/rc/false/ld/false/sdz/false/ctl/false" ' +
                'width="500px" height="300px" style="border: 0px;"> </iframe></div>',
        );
    });

    it("injects an applet of a GeoGebra file into its container", async () => {
        const inject = vi.fn();
        const setHTML5Codebase = vi.fn();
        const GGBApplet = vi.fn(function (
            _parameters: Record<string, unknown>,
        ) {
            return { inject, setHTML5Codebase };
        });
        vi.stubGlobal("GGBApplet", GGBApplet);
        try {
            const html = await draw({
                encodedGeogebraContent: " UEsDBA== ",
                width: "400px",
                height: "200px",
            });
            expect(html).toBe(
                '<div class="javascriptapplet" id="e"><div class="geogebrawebapplet" ' +
                    'id="container_e" style="min-width: 400px; min-height: 200px;"></div></div>',
            );
            expect(GGBApplet).toHaveBeenCalledTimes(1);
            expect(GGBApplet.mock.calls[0][0]).toMatchObject({
                id: "e",
                width: "400px",
                height: "200px",
                ggbBase64: "UEsDBA==",
            });
            expect(setHTML5Codebase).toHaveBeenCalledWith(
                "/geogebra/HTML5/5.0/web/",
                "true",
            );
            expect(inject).toHaveBeenCalledWith("container_e", "preferhtml5");
        } finally {
            vi.unstubAllGlobals();
        }
    });

    it("draws nothing when it names nothing, or is hidden", async () => {
        expect(await draw({})).toBe("");
        expect(await draw({ geogebra: "abc", hidden: true })).toBe("");
    });
});

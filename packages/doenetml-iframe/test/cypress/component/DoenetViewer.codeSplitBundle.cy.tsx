import React from "react";
import { DoenetEditor, DoenetViewer } from "../../../src/index";
import { CONTENT_TIMEOUT } from "./helpers";

/**
 * The iframe wrapper on `@doenet/standalone` as hosts load it, from a URL
 * with its chunks and worker beside it (`serveStandalonePlugin` in
 * cypress.config.ts). The other specs load the single-file variant from a
 * Blob URL, which has nothing beside it.
 */
const bundle = () => ({
    standaloneUrl: `${window.location.origin}/standalone/doenet-standalone.js`,
    cssUrl: `${window.location.origin}/standalone/style.css`,
});

/** The text of the body of the iframe inside `[data-test=<which>]`. */
function frameText(which: string) {
    return cy
        .get(`[data-test=${which}] iframe`)
        .its("0.contentDocument.body", { timeout: CONTENT_TIMEOUT })
        .should("not.be.empty")
        .then((body) => cy.wrap(body, { timeout: CONTENT_TIMEOUT }));
}

describe("DoenetViewer (iframe wrapper) on the code-split standalone bundle", () => {
    it("draws viewers and an editor on the cells core", () => {
        cy.mount(
            <div>
                <div data-test="first">
                    <DoenetViewer
                        doenetML={`<p>Two plus three is <number>2+3</number>.</p>`}
                        addVirtualKeyboard={false}
                        {...bundle()}
                    />
                </div>
                <div data-test="second">
                    <DoenetViewer
                        doenetML={`<list type="number" name="l">1.2 9.9 17.3</list><p>Sum = <sum>$l</sum></p>`}
                        addVirtualKeyboard={false}
                        {...bundle()}
                    />
                </div>
                <div data-test="editor">
                    <DoenetEditor
                        doenetML={`<p>Editor: <number>4*4</number></p>`}
                        height="400px"
                        viewerLocation="bottom"
                        addVirtualKeyboard={false}
                        {...bundle()}
                    />
                </div>
            </div>,
        );
        frameText("first").should("contain.text", "Two plus three is 5.");
        frameText("second").should("contain.text", "Sum = 28.4");
        frameText("editor")
            .find(".doenet-viewer", { timeout: CONTENT_TIMEOUT })
            .should("contain.text", "Editor: 16");
        frameText("editor").find(".cm-content").should("contain.text", "4*4");
        // Below the code, as the docs' `doenet-editor` blocks ask: the
        // editor's panels, one above the other.
        frameText("editor")
            .find(".doenet-resizable-panel-handle")
            .should("have.class", "vertical");
        frameText("editor")
            .find(".diagnostics-response-tabs-container")
            .should("exist");
    });
});

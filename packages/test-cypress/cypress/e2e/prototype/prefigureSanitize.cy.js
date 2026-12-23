/**
 * `prefigure/prefigureSanitize.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 *
 * The prototype has no PreFigure renderer yet (#2925), so a graph with
 * `renderer="prefigure"` asks for no build and each case that needs one
 * is a known failure.
 */
import { knownFailure } from "./prototype";
import {
    installPrefigureBuildIntercept,
    postDebounceTestDoenetML,
} from "../../support/prefigure";

describe(
    "Prototype PreFigure sanitization guards",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "sanitizes unsafe SVG and annotation markup from build response",
            () => {
                installPrefigureBuildIntercept(() => ({
                    svg: `<svg xmlns="http://www.w3.org/2000/svg" onload="alert('xss')" style="background:url(javascript:alert(1))"><script>alert('bad')</script><foreignObject><div>bad</div></foreignObject><a xlink:href="javascript:alert(2)"><text>unsafe-link</text></a><text id="ok-svg">safe-svg</text></svg>`,
                    annotationsXml: `<?xml version="1.0"?><annotations onclick="alert('xss')" style="color:red"><annotation href="javascript:alert(3)" style="color:blue" onclick="alert(4)">safe-cml</annotation></annotations>`,
                }));

                postDebounceTestDoenetML({ usePrototype: true });

                cy.get("#prefig")
                    .find(".svg")
                    .should("contain.text", "safe-svg");
                cy.get("#prefig")
                    .find(".svg [xlink\\:href^='javascript:']")
                    .should("not.exist");
                cy.get("#prefig")
                    .find(".svg")
                    .invoke("html")
                    .then((html) => {
                        expect(html).not.to.include(
                            "<script>alert('bad')</script>",
                        );
                        expect(html).not.to.include("<foreignObject>");
                        expect(html).not.to.include("alert('xss')");
                        expect(html).not.to.include("javascript:alert(2)");
                    });

                cy.get("#prefig").find(".cml [onclick]").should("not.exist");
                cy.get("#prefig").find(".cml [style]").should("not.exist");
                cy.get("#prefig")
                    .find(".cml [href^='javascript:']")
                    .should("not.exist");
                cy.get("#prefig")
                    .find(".cml")
                    .invoke("html")
                    .then((html) => {
                        expect(html).not.to.include("onclick=");
                        expect(html).not.to.include("style=");
                        expect(html).not.to.include("javascript:alert(3)");
                        expect(html).not.to.include("alert(4)");
                    });
            },
        );

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "preserves axis tick labels emitted through local <use> references",
            () => {
                installPrefigureBuildIntercept(() => ({
                    svg: `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><defs><g id="tick-label-neg1"><text>-1</text></g><g id="tick-label-zero"><text>0</text></g><g id="tick-label-pos1"><text>1</text></g></defs><g class="axis-ticks"><use xlink:href="#tick-label-neg1"/><use href="#tick-label-zero"/><use xlink:href="#tick-label-pos1"/></g></svg>`,
                    annotationsXml: "<annotations></annotations>",
                }));

                postDebounceTestDoenetML({ usePrototype: true });

                // Ensure the tick label text is present somewhere in the SVG.
                cy.get("#prefig").find(".svg").should("contain.text", "-1");
                cy.get("#prefig").find(".svg").should("contain.text", "0");
                cy.get("#prefig").find(".svg").should("contain.text", "1");

                // Critically, ensure local fragment references survive sanitization.
                // Browsers may normalize xlink:href into href in the live DOM.
                cy.get("#prefig")
                    .find(".svg use")
                    .then(($uses) => {
                        const refs = [...$uses].map(
                            (el) =>
                                el.getAttribute("href") ||
                                el.getAttribute("xlink:href") ||
                                "",
                        );

                        expect(refs).to.include("#tick-label-neg1");
                        expect(refs).to.include("#tick-label-zero");
                        expect(refs).to.include("#tick-label-pos1");
                    });
            },
        );

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "preserves math-like point label content emitted through local <use> references",
            () => {
                installPrefigureBuildIntercept(() => ({
                    svg: `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><defs><g id="point-label-math"><text>x_1 + y^2</text></g></defs><g class="point-label"><use href="#point-label-math"/></g></svg>`,
                    annotationsXml: "<annotations></annotations>",
                }));

                postDebounceTestDoenetML({ usePrototype: true });

                cy.get("#prefig")
                    .find(".svg")
                    .should("contain.text", "x_1 + y^2");
                cy.get("#prefig")
                    .find(".svg use[href='#point-label-math']")
                    .should("exist");
            },
        );

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "strips external <use> references",
            () => {
                installPrefigureBuildIntercept(() => ({
                    svg: `<svg xmlns="http://www.w3.org/2000/svg"><defs><g id="local-label"><text>local-label</text></g></defs><g><use href="#local-label"/><use href="https://evil.example/external.svg#label"/></g></svg>`,
                    annotationsXml: "<annotations></annotations>",
                }));

                postDebounceTestDoenetML({ usePrototype: true });

                // Expected policy: only fragment-local <use> targets should survive sanitization.
                cy.get("#prefig")
                    .find(".svg")
                    .should("contain.text", "local-label");
                cy.get("#prefig")
                    .find(".svg use[href='#local-label']")
                    .should("exist");
                cy.get("#prefig")
                    .find(
                        ".svg use[href^='https://'], .svg use[xlink\\:href^='https://']",
                    )
                    .should("not.exist");
            },
        );
    },
);

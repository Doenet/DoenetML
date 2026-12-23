/**
 * `prefigure/prefigureViewport.cy.js` ported to the prototype viewer on the cells core (#2934):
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
    "Prototype PreFigure responsive SVG viewport normalization",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "derives a viewBox and scales fixed-size SVG output to a narrow container",
            () => {
                installPrefigureBuildIntercept(() => ({
                    svg: `<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200"><rect id="outer-frame" x="0" y="0" width="400" height="200" fill="none" stroke="black" stroke-width="4"/><rect id="content-box" x="120" y="50" width="160" height="100" fill="tomato"/></svg>`,
                    annotationsXml: "<annotations></annotations>",
                }));

                postDebounceTestDoenetML({ usePrototype: true });

                cy.get("#prefig")
                    .find(".svg")
                    .as("svgWrapper")
                    .invoke("css", "width", "120px")
                    .invoke("css", "height", "60px")
                    .invoke("css", "overflow", "hidden");

                cy.get("@svgWrapper").find("svg").as("svgRoot");

                cy.get("@svgRoot")
                    .should("have.attr", "viewBox", "0 0 400 200")
                    .and("have.attr", "width", "100%")
                    .and("have.attr", "height", "100%")
                    .and("have.attr", "preserveAspectRatio", "xMidYMid meet");

                cy.get("@svgWrapper").then(($wrapper) => {
                    const wrapperRect = $wrapper[0].getBoundingClientRect();

                    cy.get("@svgRoot").then(($svg) => {
                        const svgRect = $svg[0].getBoundingClientRect();

                        expect(svgRect.width).to.be.closeTo(
                            wrapperRect.width,
                            1,
                        );
                        expect(svgRect.height).to.be.closeTo(
                            wrapperRect.height,
                            1,
                        );

                        cy.get("@svgRoot")
                            .find("#outer-frame")
                            .then(($frame) => {
                                const frameRect =
                                    $frame[0].getBoundingClientRect();

                                expect(frameRect.left).to.be.gte(
                                    svgRect.left - 1,
                                );
                                expect(frameRect.top).to.be.gte(
                                    svgRect.top - 1,
                                );
                                expect(frameRect.right).to.be.lte(
                                    svgRect.right + 1,
                                );
                                expect(frameRect.bottom).to.be.lte(
                                    svgRect.bottom + 1,
                                );
                            });
                    });
                });
            },
        );
    },
);

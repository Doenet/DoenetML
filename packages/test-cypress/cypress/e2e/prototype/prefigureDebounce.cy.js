/**
 * `prefigure/prefigureDebounce.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 *
 * The prototype draws a graph with `renderer="prefigure"`, and a chart,
 * through PreFigure (`doenet/prefigure.tsx`, #2925). Its diagram XML is a
 * stub until the view-to-XML converter lands, so a case that checks what
 * the XML says, or that it follows the document, is a known failure.
 */
import { dragInGraph, knownFailure } from "./prototype";
import {
    PREFIGURE_BUILD_DEBOUNCE_MS,
    REQUEST_SETTLE_BUFFER_MS,
    expectBuildRequestCount,
    installPrefigureBuildIntercept,
    postDebounceTestDoenetML,
    waitPastDebounceWindow,
} from "../../support/prefigure";

describe(
    "Prototype PreFigure debounce guards",
    { tags: ["@group3"] },
    function () {
        let requestTracker;

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("sends initial PreFigure build request immediately", () => {
            requestTracker = installPrefigureBuildIntercept();
            postDebounceTestDoenetML({ usePrototype: true });

            cy.wait(250);
            expectBuildRequestCount(requestTracker, 1);

            cy.wait(PREFIGURE_BUILD_DEBOUNCE_MS - 100);
            expectBuildRequestCount(requestTracker, 1);
        });

        knownFailure(
            "#2925",
            "the prototype's PreFigure XML does not follow the graph's points until the converter lands",
            "coalesces rapid point updates into one additional build",
            () => {
                requestTracker = installPrefigureBuildIntercept();
                postDebounceTestDoenetML({ usePrototype: true });

                waitPastDebounceWindow();
                expectBuildRequestCount(requestTracker, 1);

                // The original sent eight `movePoint`s with `callAction1`,
                // which the prototype has none of: here P is dragged on the
                // JSXGraph board the PreFigure graph extends, which moves it
                // as rapidly.
                dragInGraph("#g", [0, 0], [3.5, 3.5]);

                cy.wait(REQUEST_SETTLE_BUFFER_MS + 400);
                expectBuildRequestCount(requestTracker, 1);

                cy.wait(
                    PREFIGURE_BUILD_DEBOUNCE_MS -
                        650 +
                        REQUEST_SETTLE_BUFFER_MS,
                );
                expectBuildRequestCount(requestTracker, 2);
            },
        );

        knownFailure(
            "#2925",
            "the prototype's PreFigure XML does not follow the graph's points until the converter lands",
            "renders only the latest build when an older response arrives later",
            () => {
                requestTracker = installPrefigureBuildIntercept(
                    (requestNumber) => {
                        if (requestNumber === 1) {
                            return {
                                delay: 1800,
                                svg: `<svg xmlns=\"http://www.w3.org/2000/svg\"><text>older-response</text></svg>`,
                            };
                        }

                        return {
                            delay: 50,
                            svg: `<svg xmlns=\"http://www.w3.org/2000/svg\"><text>latest-response</text></svg>`,
                        };
                    },
                );

                postDebounceTestDoenetML({ usePrototype: true });

                waitPastDebounceWindow();
                expectBuildRequestCount(requestTracker, 1);

                dragInGraph("#g", [0, 0], [3, 3]);

                waitPastDebounceWindow();
                expectBuildRequestCount(requestTracker, 2);

                cy.get("#prefig").should("contain.text", "latest-response");
                cy.get("#prefig").should("not.contain.text", "older-response");
            },
        );

        it("reintroduced prefigure graph builds immediately after being absent", () => {
            requestTracker = installPrefigureBuildIntercept();

            postDebounceTestDoenetML({ usePrototype: true });
            cy.wait(250);
            expectBuildRequestCount(requestTracker, 1);

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="ready">ready</text>
<graph name="g">
  <point name="P">(0,0)</point>
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#ready").should("have.text", "ready");
            cy.wait(PREFIGURE_BUILD_DEBOUNCE_MS + REQUEST_SETTLE_BUFFER_MS);
            expectBuildRequestCount(requestTracker, 1);

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="ready">ready</text>
<graph name="g">
  <point name="P">(0,0)</point>
</graph>
<graph name="prefig" renderer="prefigure" extend="$g" />
`,
                    },
                    "*",
                );
            });

            cy.get("#ready").should("have.text", "ready");
            cy.wait(250);
            expectBuildRequestCount(requestTracker, 2);
        });
    },
);

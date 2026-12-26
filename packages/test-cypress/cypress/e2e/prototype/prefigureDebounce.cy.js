/**
 * `prefigure/prefigureDebounce.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 *
 * The prototype draws a graph with `renderer="prefigure"`, and a chart,
 * through PreFigure (`doenet/prefigure.tsx`, #2925), its diagram XML made
 * from the core's view by the shared converter (`@doenet/utils/prefigure`).
 */
import { dragInGraph } from "./prototype";
import {
    PREFIGURE_BUILD_DEBOUNCE_MS,
    REQUEST_SETTLE_BUFFER_MS,
    expectBuildRequestCount,
    holdDebouncedBuilds,
    installPrefigureBuildIntercept,
    loadDebounceTestDocument,
    postDebounceTestDoenetML,
    visitWithPrefigureRuntimeNeverReady,
    waitForBuildRequestCount,
    waitPastDebounceWindow,
} from "../../support/prefigure";

const OLDER_RESPONSE_DELAY_MS = 1800;

describe(
    "Prototype PreFigure debounce guards",
    { tags: ["@group3"] },
    function () {
        let requestTracker;

        beforeEach(() => {
            cy.clearIndexedDB();
            visitWithPrefigureRuntimeNeverReady();
        });

        it("sends initial PreFigure build request immediately", () => {
            requestTracker = installPrefigureBuildIntercept();
            holdDebouncedBuilds();
            postDebounceTestDoenetML({ usePrototype: true });

            waitForBuildRequestCount(requestTracker, 1);

            // nor does a second one come when the debounce window has passed
            cy.tick(PREFIGURE_BUILD_DEBOUNCE_MS);
            cy.wait(REQUEST_SETTLE_BUFFER_MS);
            expectBuildRequestCount(requestTracker, 1);
        });

        it("coalesces rapid point updates into one additional build", () => {
            requestTracker = installPrefigureBuildIntercept();
            postDebounceTestDoenetML({ usePrototype: true });

            waitForBuildRequestCount(requestTracker, 1);
            waitPastDebounceWindow();
            expectBuildRequestCount(requestTracker, 1);

            // The original sent eight `movePoint`s with `callAction1`,
            // which the prototype has none of: here P is dragged on the
            // JSXGraph board the PreFigure graph extends, which moves it
            // as rapidly.
            dragInGraph("#g", [0, 0], [3.5, 3.5]);

            cy.wait(REQUEST_SETTLE_BUFFER_MS + 400);
            expectBuildRequestCount(requestTracker, 1);

            waitForBuildRequestCount(requestTracker, 2);
        });

        it("renders only the latest build when an older response arrives later", () => {
            requestTracker = installPrefigureBuildIntercept((requestNumber) => {
                if (requestNumber === 1) {
                    return {
                        delay: OLDER_RESPONSE_DELAY_MS,
                        svg: `<svg xmlns=\"http://www.w3.org/2000/svg\"><text>older-response</text></svg>`,
                    };
                }

                return {
                    delay: 50,
                    svg: `<svg xmlns=\"http://www.w3.org/2000/svg\"><text>latest-response</text></svg>`,
                };
            });

            postDebounceTestDoenetML({ usePrototype: true });

            waitForBuildRequestCount(requestTracker, 1);

            dragInGraph("#g", [0, 0], [3, 3]);

            waitForBuildRequestCount(requestTracker, 2);

            cy.get("#prefig").should("contain.text", "latest-response");
            // the older response would arrive in this time
            cy.wait(OLDER_RESPONSE_DELAY_MS);
            cy.get("#prefig").should("contain.text", "latest-response");
            cy.get("#prefig").should("not.contain.text", "older-response");
        });

        it("reintroduced prefigure graph builds immediately after being absent", () => {
            requestTracker = installPrefigureBuildIntercept();

            loadDebounceTestDocument({
                marker: "first",
                extra: { usePrototype: true },
            });
            waitForBuildRequestCount(requestTracker, 1);

            loadDebounceTestDocument({
                marker: "second",
                withPrefigure: false,
                extra: { usePrototype: true },
            });
            waitPastDebounceWindow();
            expectBuildRequestCount(requestTracker, 1);

            holdDebouncedBuilds();
            loadDebounceTestDocument({
                marker: "third",
                extra: { usePrototype: true },
            });
            waitForBuildRequestCount(requestTracker, 2);
        });
    },
);

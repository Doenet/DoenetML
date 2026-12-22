/**
 * `prefigure/prefigureDebounce.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 *
 * The prototype has no PreFigure renderer yet (#2925), so a graph with
 * `renderer="prefigure"` asks for no build and each case that needs one
 * is a known failure. The points are still moved with `callAction1`, as in the
 * original: once the renderer exists, drive them through the page.
 */
import { knownFailure } from "./prototype";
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

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "sends initial PreFigure build request immediately",
            () => {
                requestTracker = installPrefigureBuildIntercept();
                postDebounceTestDoenetML({ usePrototype: true });

                cy.wait(250);
                expectBuildRequestCount(requestTracker, 1);

                cy.wait(PREFIGURE_BUILD_DEBOUNCE_MS - 100);
                expectBuildRequestCount(requestTracker, 1);
            },
        );

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "coalesces rapid point updates into one additional build",
            () => {
                requestTracker = installPrefigureBuildIntercept();
                postDebounceTestDoenetML({ usePrototype: true });

                waitPastDebounceWindow();
                expectBuildRequestCount(requestTracker, 1);

                cy.window().then(async (win) => {
                    const pointIdx = await win.resolvePath1("P");
                    const actions = [];

                    for (let ind = 0; ind < 8; ind++) {
                        actions.push(
                            win.callAction1({
                                actionName: "movePoint",
                                componentIdx: pointIdx,
                                args: {
                                    x: ind * 0.5,
                                    y: ind * 0.5,
                                    skippable: true,
                                },
                            }),
                        );
                    }

                    await Promise.all(actions);
                });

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
            "the prototype has no PreFigure renderer",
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

                cy.window().then(async (win) => {
                    await win.callAction1({
                        actionName: "movePoint",
                        componentIdx: await win.resolvePath1("P"),
                        args: { x: 3, y: 3, skippable: true },
                    });
                });

                waitPastDebounceWindow();
                expectBuildRequestCount(requestTracker, 2);

                cy.get("#prefig").should("contain.text", "latest-response");
                cy.get("#prefig").should("not.contain.text", "older-response");
            },
        );

        knownFailure(
            "#2925",
            "the prototype has no PreFigure renderer",
            "reintroduced prefigure graph builds immediately after being absent",
            () => {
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
            },
        );
    },
);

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
    "PreFigure debounce guards @group4",
    { tags: ["@group4"] },
    function () {
        let requestTracker;

        beforeEach(() => {
            cy.clearIndexedDB();
            visitWithPrefigureRuntimeNeverReady();
        });

        it("sends initial PreFigure build request immediately", () => {
            requestTracker = installPrefigureBuildIntercept();
            holdDebouncedBuilds();
            postDebounceTestDoenetML();

            waitForBuildRequestCount(requestTracker, 1);

            // nor does a second one come when the debounce window has passed
            cy.tick(PREFIGURE_BUILD_DEBOUNCE_MS);
            cy.wait(REQUEST_SETTLE_BUFFER_MS);
            expectBuildRequestCount(requestTracker, 1);
        });

        it("coalesces rapid point updates into one additional build", () => {
            requestTracker = installPrefigureBuildIntercept();
            postDebounceTestDoenetML();

            waitForBuildRequestCount(requestTracker, 1);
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

            postDebounceTestDoenetML();

            waitForBuildRequestCount(requestTracker, 1);

            cy.window().then(async (win) => {
                await win.callAction1({
                    actionName: "movePoint",
                    componentIdx: await win.resolvePath1("P"),
                    args: { x: 3, y: 3, skippable: true },
                });
            });

            waitForBuildRequestCount(requestTracker, 2);

            cy.get("#prefig").should("contain.text", "latest-response");
            // the older response would arrive in this time
            cy.wait(OLDER_RESPONSE_DELAY_MS);
            cy.get("#prefig").should("contain.text", "latest-response");
            cy.get("#prefig").should("not.contain.text", "older-response");
        });

        it("reintroduced prefigure graph builds immediately after being absent", () => {
            requestTracker = installPrefigureBuildIntercept();

            loadDebounceTestDocument({ marker: "first" });
            waitForBuildRequestCount(requestTracker, 1);

            loadDebounceTestDocument({
                marker: "second",
                withPrefigure: false,
            });
            waitPastDebounceWindow();
            expectBuildRequestCount(requestTracker, 1);

            holdDebouncedBuilds();
            loadDebounceTestDocument({ marker: "third" });
            waitForBuildRequestCount(requestTracker, 2);
        });
    },
);

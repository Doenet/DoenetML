/**
 * `doenetml`'s `DoenetViewer.failedRestoreHold.cy.tsx` (#2759) on the
 * prototype viewer, through the test page: a restore that fails must not
 * let autosave overwrite the saved state. The host's error is a notice
 * beside the document, and nothing is reported (not on the save debounce,
 * not on `SPLICE.flushState`, not on a page hide) until the reader replaces
 * the saved work or a later answer restores it.
 *
 * Saved work in a format the core can't read (#1944), here the JavaScript
 * core's, is held for in the same way, handed in as `initialState` or
 * answered to `SPLICE.getState`.
 */
import { loadPrototype } from "./prototype";

const DOC = `<p>Enter text: <textInput name="ti" /></p>
<p>You typed: <text name="tv" extend="$ti.value" /></p>`;

/** Longer than the save debounce, so an unheld save has had its turn. */
const SETTLE = 2500;

const REPLACE_BUTTON = "Replace saved work with this";

describe(
    "Prototype holds state saves after a failed restore",
    { tags: ["@group3"] },
    function () {
        let reports;
        let flushResponses;

        /** Answer each `SPLICE.getState` with `replies`, quoting its id,
         * `delay` ms apart; collect what is reported. */
        function host(replies) {
            cy.window().then((win) => {
                win.addEventListener("message", (e) => {
                    const subject = e.data?.subject;
                    if (subject === "SPLICE.getState") {
                        replies.forEach(({ delay = 0, ...reply }) =>
                            setTimeout(
                                () =>
                                    win.postMessage(
                                        {
                                            subject: "SPLICE.getState.response",
                                            message_id: e.data.message_id,
                                            ...reply,
                                        },
                                        "*",
                                    ),
                                delay,
                            ),
                        );
                    } else if (subject === "SPLICE.reportScoreAndState") {
                        reports.push(e.data);
                    } else if (subject === "SPLICE.flushState.response") {
                        flushResponses.push(e.data);
                    }
                });
            });
        }

        function allowLoadAndSave() {
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_allowLoadState").click();
            cy.get("#testRunner_allowSaveState").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();
        }

        function typeText(text) {
            cy.get("#ti_input").type(`{selectall}{backspace}${text}{enter}`);
            cy.get("#tv").should("have.text", text);
        }

        function flushState(id) {
            cy.window().then((win) =>
                win.postMessage(
                    { subject: "SPLICE.flushState", message_id: id },
                    "*",
                ),
            );
            cy.wrap(null).should(() => {
                const response = flushResponses.find(
                    (r) => r.message_id === id,
                );
                expect(response, `flush ${id} answered`).to.exist;
                expect(response.success).to.eq(true);
            });
        }

        const carrying = (text) =>
            reports.filter((r) => JSON.stringify(r.state).includes(text));

        function noReportCarries(text) {
            cy.wait(SETTLE);
            cy.then(() =>
                expect(
                    carrying(text),
                    `no report carried "${text}"`,
                ).to.have.length(0),
            );
        }

        function aReportCarries(text) {
            cy.wrap(null).should(() =>
                expect(
                    carrying(text).length,
                    `a report carried "${text}"`,
                ).to.be.greaterThan(0),
            );
        }

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            reports = [];
            flushResponses = [];
        });

        it("reports nothing after a host error until the reader replaces the saved work", () => {
            allowLoadAndSave();
            host([
                {
                    error: {
                        code: 500,
                        message: "Server error loading page state.",
                    },
                },
            ]);
            loadPrototype(DOC);
            cy.get("[role='status']").should(
                "contain.text",
                "Your saved work could not be loaded. Server error loading page state.",
            );
            cy.get("[role='status']").should(
                "contain.text",
                "nothing you do here is saved",
            );

            typeText("fresh work");
            noReportCarries("fresh work");

            // A flush the host asks for is still answered, and sends
            // nothing over the saved work.
            flushState("held-flush");
            noReportCarries("fresh work");

            // A page hide delivers nothing either.
            cy.window().then((win) => win.dispatchEvent(new Event("pagehide")));
            noReportCarries("fresh work");

            // The reader's choice ends the hold, and what they did while it
            // was up is saved at once.
            cy.contains("button", REPLACE_BUTTON).click();
            aReportCarries("fresh work");
            cy.contains("Server error loading page state.").should("not.exist");
            cy.contains("button", REPLACE_BUTTON).should("not.exist");

            // And saving goes on as usual from there.
            typeText("later work");
            flushState("released-flush");
            aReportCarries("later work");
        });

        const OLDER_FORMAT = {
            data_format_version: "0.7.0",
            coreState: "{}",
            coreInfo: "{}",
        };

        it("holds saves for state in an older format handed in as `initialState`", () => {
            allowLoadAndSave();
            host([]);
            cy.window().then((win) =>
                win.postMessage(
                    {
                        doenetML: DOC,
                        initialState: OLDER_FORMAT,
                    },
                    "*",
                ),
            );
            cy.get("[role='status']").should(
                "contain.text",
                "saved by an earlier version of Doenet",
            );

            typeText("fresh work");
            flushState("held-flush");
            noReportCarries("fresh work");

            cy.contains("button", REPLACE_BUTTON).click();
            aReportCarries("fresh work");
            cy.contains("saved by an earlier version of Doenet").should(
                "not.exist",
            );
        });

        it("holds saves for state in an older format answered to `SPLICE.getState`", () => {
            allowLoadAndSave();
            cy.window().then((win) => {
                win.addEventListener("message", (e) => {
                    if (e.data?.subject === "SPLICE.getState") {
                        win.postMessage(
                            {
                                subject: "SPLICE.getState.response",
                                message_id: e.data.message_id,
                                state: { cid: e.data.cid, ...OLDER_FORMAT },
                            },
                            "*",
                        );
                    }
                });
            });
            host([]);
            loadPrototype(DOC);
            cy.get("[role='status']").should(
                "contain.text",
                "saved by an earlier version of Doenet",
            );
            cy.contains("button", REPLACE_BUTTON).should("exist");

            typeText("fresh work");
            flushState("held-flush");
            noReportCarries("fresh work");
        });

        it("lets a later usable answer end the hold", () => {
            // A state saved by the prototype, the way a host would keep it; this
            // one has nothing saved yet, and says so (#5943).
            allowLoadAndSave();
            host([{ state: null }]);
            loadPrototype(DOC);
            typeText("earlier work");
            flushState("capture");
            aReportCarries("earlier work");

            cy.then(() => {
                const savedState = carrying("earlier work").at(-1).state;
                cy.reload();
                reports = [];
                flushResponses = [];
                // The test page keeps its flags across the reload.
                host([
                    { error: { code: 500, message: "storage hiccup" } },
                    // A second answerer, with the work, a moment later.
                    { delay: 1000, state: savedState },
                ]);
                loadPrototype(DOC);
            });
            cy.get("#tv").should("have.text", "earlier work");
            cy.contains("storage hiccup").should("not.exist");
            cy.contains("button", REPLACE_BUTTON).should("not.exist");

            typeText("restored then more");
            flushState("after-restore");
            aReportCarries("restored then more");
        });
    },
);

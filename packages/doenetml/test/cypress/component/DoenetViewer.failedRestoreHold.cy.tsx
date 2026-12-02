import React, { useState } from "react";
import { DoenetViewer } from "../../../src/doenetml-inline-worker";
import {
    captureReports,
    flushState,
    saveStateAfterTyping,
    TEXT_INPUT,
} from "./utils/splice";

// A restore that fails must not let autosave overwrite the saved state
// (Doenet/DoenetML#2759).
//
// The viewer does not wait for `SPLICE.getState`: it boots fresh and reboots
// from whatever usable state arrives. When what arrives is an error — or state
// this viewer cannot read — the fresh document stays on screen, and its first
// report used to replace the host's stored row with that fresh document. The
// row the host could not read was then gone for good, when it could otherwise
// have been repaired.
//
// So while such a document stands, nothing is reported: not on the save
// debounce, not on `SPLICE.flushState`, not on a page hide. The reader is
// offered the way out beside the notice, and only that — or a later answer that
// does restore the work, or a rebuild — ends the hold.

const DOC = `<p>Enter text: <textInput name="ti" /></p>
<p>You typed: $ti.value</p>`;

const VIEWER_TIMEOUT = 30_000;

/**
 * How long a report the viewer must NOT send is given to be sent. Longer than
 * the core's one-second save debounce, so an unthrottled save has had its turn.
 */
const SETTLE = 2500;

const REPLACE_BUTTON = "Replace saved work with this";

/** Answer the next `SPLICE.getState` with `reply`, quoting its id. */
function answerGetStateWith(reply: Record<string, unknown>) {
    return cy.window().then((win) => {
        const listener = (e: MessageEvent) => {
            if (e.data?.subject !== "SPLICE.getState") {
                return;
            }
            win.removeEventListener("message", listener);
            win.postMessage(
                {
                    subject: "SPLICE.getState.response",
                    message_id: e.data.message_id,
                    ...reply,
                },
                "*",
            );
        };
        win.addEventListener("message", listener);
    });
}

function mountRestoringViewer() {
    cy.mount(
        <DoenetViewer
            doenetML={DOC}
            addVirtualKeyboard={false}
            flags={{ allowLoadState: true }}
        />,
    );
}

function typeText(text: string) {
    cy.get(TEXT_INPUT).type(`{selectall}{backspace}${text}{enter}`);
    cy.contains(`You typed: ${text}`, { timeout: VIEWER_TIMEOUT }).should(
        "exist",
    );
}

/** No report carrying `text` has gone out, after giving one time to. */
function noReportCarries(reports: any[], text: string) {
    cy.wait(SETTLE);
    cy.then(() => {
        expect(
            reports.filter((r) => String(r.state?.coreState).includes(text)),
            `no report carried "${text}"`,
        ).to.have.length(0);
    });
}

function aReportCarries(reports: any[], text: string) {
    cy.wrap(null, { timeout: VIEWER_TIMEOUT }).should(() => {
        expect(
            reports.some((r) => String(r.state?.coreState).includes(text)),
            `a report carried "${text}"`,
        ).to.eq(true);
    });
}

describe("DoenetViewer holds state saves after a failed restore", () => {
    it("reports nothing after a host error until the reader replaces the saved work", () => {
        answerGetStateWith({
            error: { code: 500, message: "Server error loading page state." },
        });
        captureReports().then((reports) => {
            mountRestoringViewer();
            cy.contains("Server error loading page state.", {
                timeout: VIEWER_TIMEOUT,
            }).should("exist");
            cy.contains("nothing you do here is saved").should("exist");

            typeText("fresh work");
            noReportCarries(reports, "fresh work");

            // A flush a host asks for is still acknowledged, and still sends
            // nothing over the saved work.
            flushState("held-flush").then((response) => {
                expect(response.success).to.eq(true);
            });
            noReportCarries(reports, "fresh work");

            // A page hide delivers nothing either.
            cy.window().then((win) => {
                win.dispatchEvent(new Event("pagehide"));
            });
            cy.then(() => {
                expect(reports, "nothing reported on page hide").to.have.length(
                    0,
                );
            });

            // The reader's choice ends the hold, and what they did while it was
            // up is saved at once — not at their next change.
            cy.contains("button", REPLACE_BUTTON).click();
            aReportCarries(reports, "fresh work");
            cy.contains("Server error loading page state.").should("not.exist");
            cy.contains("button", REPLACE_BUTTON).should("not.exist");

            // And saving goes on as usual from there.
            typeText("later work");
            flushState("released-flush");
            aReportCarries(reports, "later work");
        });
    });

    it("lets a later usable answer end the hold", () => {
        // Capture a real payload first, the way a host would have stored it.
        captureReports().then((reports) => {
            cy.mount(
                <DoenetViewer doenetML={DOC} addVirtualKeyboard={false} />,
            );
            cy.contains("Enter text:", { timeout: VIEWER_TIMEOUT }).should(
                "exist",
            );
            saveStateAfterTyping(
                reports,
                "earlier work",
                "capture-state",
                VIEWER_TIMEOUT,
            ).as("savedState");
        });

        cy.get<Record<string, unknown>>("@savedState").then((savedState) => {
            cy.window().then((win) => {
                const listener = (e: MessageEvent) => {
                    if (e.data?.subject !== "SPLICE.getState") {
                        return;
                    }
                    win.removeEventListener("message", listener);
                    const messageId = e.data.message_id;
                    win.postMessage(
                        {
                            subject: "SPLICE.getState.response",
                            message_id: messageId,
                            error: { code: 500, message: "storage hiccup" },
                        },
                        "*",
                    );
                    // A second answerer, with the work, a moment later.
                    setTimeout(() => {
                        win.postMessage(
                            {
                                subject: "SPLICE.getState.response",
                                message_id: messageId,
                                state: savedState,
                            },
                            "*",
                        );
                    }, 1000);
                };
                win.addEventListener("message", listener);
            });

            captureReports().then((reports) => {
                mountRestoringViewer();
                cy.contains("You typed: earlier work", {
                    timeout: VIEWER_TIMEOUT,
                }).should("exist");
                cy.contains("storage hiccup").should("not.exist");
                cy.contains("button", REPLACE_BUTTON).should("not.exist");

                typeText("restored then more");
                flushState("after-restore");
                aReportCarries(reports, "restored then more");
            });
        });
    });

    it("holds saves for state in an older format handed in as `initialState`", () => {
        captureReports().then((reports) => {
            cy.mount(
                <DoenetViewer
                    doenetML={DOC}
                    addVirtualKeyboard={false}
                    flags={{ allowLoadState: true }}
                    initialState={{
                        data_format_version: "0.7.0",
                        coreState: "{}",
                        coreInfo: "{}",
                    }}
                />,
            );
            cy.contains("saved by an earlier version of Doenet", {
                timeout: VIEWER_TIMEOUT,
            }).should("exist");

            typeText("fresh work");
            flushState("held-flush");
            noReportCarries(reports, "fresh work");

            cy.contains("button", REPLACE_BUTTON).click();
            aReportCarries(reports, "fresh work");
        });
    });

    it("holds saves for state in an older format answered to `SPLICE.getState`", () => {
        cy.window().then((win) => {
            const listener = (e: MessageEvent) => {
                if (e.data?.subject !== "SPLICE.getState") {
                    return;
                }
                win.removeEventListener("message", listener);
                win.postMessage(
                    {
                        subject: "SPLICE.getState.response",
                        message_id: e.data.message_id,
                        state: {
                            cid: e.data.cid,
                            data_format_version: "0.7.0",
                            coreState: "{}",
                            coreInfo: "{}",
                        },
                    },
                    "*",
                );
            };
            win.addEventListener("message", listener);
        });
        captureReports().then((reports) => {
            mountRestoringViewer();
            cy.contains("saved by an earlier version of Doenet", {
                timeout: VIEWER_TIMEOUT,
            }).should("exist");
            cy.contains("button", REPLACE_BUTTON).should("exist");

            typeText("fresh work");
            flushState("held-flush");
            noReportCarries(reports, "fresh work");
        });
    });

    it("does not hold on an LTI platform code, even one carrying a message", () => {
        answerGetStateWith({
            error: {
                code: "unsupported_subject",
                message: "Not supported inside Rich Content Editor",
            },
        });
        captureReports().then((reports) => {
            mountRestoringViewer();
            cy.contains("Enter text:", { timeout: VIEWER_TIMEOUT }).should(
                "exist",
            );
            cy.wait(SETTLE);
            cy.contains("button", REPLACE_BUTTON).should("not.exist");

            typeText("platform work");
            flushState("platform-flush");
            aReportCarries(reports, "platform work");
        });
    });

    it("ends the hold on a rebuild that is not answered with an error", () => {
        let requests = 0;
        cy.window().then((win) => {
            const listener = (e: MessageEvent) => {
                if (e.data?.subject !== "SPLICE.getState") {
                    return;
                }
                requests++;
                if (requests > 1) {
                    // The rebuilt document's request: nothing saved for it.
                    win.removeEventListener("message", listener);
                    return;
                }
                win.postMessage(
                    {
                        subject: "SPLICE.getState.response",
                        message_id: e.data.message_id,
                        error: { code: 500, message: "storage hiccup" },
                    },
                    "*",
                );
            };
            win.addEventListener("message", listener);
        });

        function Rebuildable() {
            const [attempt, setAttempt] = useState(1);
            return (
                <div>
                    <button
                        data-test="new-attempt"
                        onClick={() => setAttempt((a) => a + 1)}
                    >
                        new attempt
                    </button>
                    <DoenetViewer
                        doenetML={DOC}
                        attemptNumber={attempt}
                        addVirtualKeyboard={false}
                        flags={{ allowLoadState: true }}
                    />
                </div>
            );
        }

        captureReports().then((reports) => {
            cy.mount(<Rebuildable />);
            cy.contains("button", REPLACE_BUTTON, {
                timeout: VIEWER_TIMEOUT,
            }).should("exist");

            cy.get('[data-test="new-attempt"]').click();
            cy.wrap(null, { timeout: VIEWER_TIMEOUT }).should(() => {
                expect(requests, "the rebuild asked again").to.eq(2);
            });
            cy.contains("storage hiccup").should("not.exist");
            cy.contains("button", REPLACE_BUTTON).should("not.exist");

            typeText("rebuilt work");
            flushState("rebuilt-flush");
            aReportCarries(reports, "rebuilt work");
        });
    });

    it("holds every viewer with a request open on an unaddressed error", () => {
        // An error quoting no `message_id` is taken by whichever request is
        // open, on every viewer on the page — so each of them holds.
        let requests = 0;
        cy.window().then((win) => {
            const listener = (e: MessageEvent) => {
                if (e.data?.subject !== "SPLICE.getState") {
                    return;
                }
                requests++;
                if (requests < 2) {
                    return;
                }
                win.removeEventListener("message", listener);
                win.postMessage(
                    {
                        subject: "SPLICE.getState.response",
                        message_id: null,
                        error: { code: 500, message: "storage unavailable" },
                    },
                    "*",
                );
            };
            win.addEventListener("message", listener);
        });
        cy.mount(
            <div>
                <DoenetViewer
                    doenetML={DOC}
                    activityId="A"
                    addVirtualKeyboard={false}
                    flags={{ allowLoadState: true }}
                />
                <DoenetViewer
                    doenetML={DOC}
                    activityId="B"
                    addVirtualKeyboard={false}
                    flags={{ allowLoadState: true }}
                />
            </div>,
        );
        cy.contains("storage unavailable", {
            timeout: VIEWER_TIMEOUT,
        }).should("exist");
        cy.get(`button:contains('${REPLACE_BUTTON}')`).should("have.length", 2);
    });

    it("offers no hold when the viewer saves no state", () => {
        answerGetStateWith({
            error: { code: 500, message: "storage unavailable" },
        });
        cy.mount(
            <DoenetViewer
                doenetML={DOC}
                addVirtualKeyboard={false}
                flags={{ allowLoadState: true, allowSaveState: false }}
            />,
        );
        cy.contains("storage unavailable", {
            timeout: VIEWER_TIMEOUT,
        }).should("exist");
        cy.contains("button", REPLACE_BUTTON).should("not.exist");
        cy.contains("nothing you do here is saved").should("not.exist");
    });
});

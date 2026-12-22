/**
 * `DocViewer/saveLoadState.cy.js` and `DocViewer/flushStateOnPageHide.cy.js`
 * ported to the prototype viewer on the cells core (#2934).
 *
 * The originals move the point with `callAction1` (`movePoint`). Here the
 * point is moved through a `<mathInput>` bound to it, so the change is made
 * as a reader makes it; what is saved and reloaded is the same point.
 *
 * The prototype does not ask the host for saved state (`SPLICE.getState`);
 * it restores what its `initialState` prop holds (its README). The reload
 * through `SPLICE.getState` is a known failure, and one more case reloads
 * through `initialState`.
 */
import { toMathJaxString } from "../../../src/util/mathDisplay";
import { loadPrototype, knownFailure } from "./prototype";

describe(
    "Prototype Save and Load State Tests",
    { tags: ["@group3"] },
    function () {
        let savedState = null;

        function setUpStateListeners() {
            cy.window().then((win) => {
                win.addEventListener("message", (e) => {
                    if (e.data.subject === "SPLICE.getState") {
                        if (savedState !== null) {
                            win.postMessage(
                                {
                                    subject: "SPLICE.getState.response",
                                    message_id: e.data.message_id,
                                    state: savedState,
                                },
                                "*",
                            );
                        }
                    } else if (
                        e.data.subject === "SPLICE.reportScoreAndState"
                    ) {
                        savedState = e.data.state;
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

        function load(doenetML) {
            setUpStateListeners();
            loadPrototype(doenetML);
        }

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");

            savedState = null;
        });

        const doenetML = `
    <graph>
        <point name="A" />
    </graph>
    <point name="A2" extend="$A" />
    <mathInput name="Ain" bindValueTo="$A" />
    <answer name="ans">x</answer>
    <math name="sr" extend="$ans.submittedResponse" />
    <number name="credit" extend="$ans.creditAchieved" />
  `;

        function moveAndAnswer() {
            cy.get("#A2").should("contain.text", "(0,0)");
            cy.get("#sr").should("have.text", "\uff3f");
            cy.get("#credit").should("have.text", "0");

            cy.get("#Ain textarea").type("{ctrl+a}{backspace}(3,9){enter}", {
                force: true,
            });
            cy.get("#A2").should("contain.text", "(3,9)");

            cy.get("#ans textarea").type("x{enter}", { force: true });
            cy.get("#credit").should("have.text", "1");
        }

        knownFailure(
            "#3996",
            "the prototype posts no SPLICE.getState, so a reload loads fresh",
            "successfully reload state",
            () => {
                allowLoadAndSave();
                load(doenetML);
                moveAndAnswer();

                cy.reload();

                load(doenetML);

                cy.get("#A2").should("contain.text", "(3,9)");
                cy.get("#sr").should("have.text", toMathJaxString("x"));
                cy.get("#credit").should("have.text", "1");
            },
        );

        // The prototype restores saved state from its `initialState` prop, not
        // from `SPLICE.getState`: the same reload, with the state handed back
        // that way.
        it("successfully reload state passed as initialState", () => {
            allowLoadAndSave();
            load(doenetML);
            moveAndAnswer();

            cy.wrap(null).should(() => {
                expect(JSON.stringify(savedState ?? "")).to.include("3");
            });

            cy.reload();

            cy.then(() => {
                setUpStateListeners();
                cy.window().then((win) => {
                    win.postMessage(
                        {
                            doenetML,
                            initialState: savedState,
                            usePrototype: true,
                        },
                        "*",
                    );
                });
            });

            cy.get("#A2").should("contain.text", "(3,9)");
            cy.get("#sr").should("have.text", toMathJaxString("x"));
            cy.get("#credit").should("have.text", "1");
        });

        it("do not reload state if DoenetML changed", () => {
            allowLoadAndSave();
            load(doenetML);
            moveAndAnswer();

            cy.reload();

            load(doenetML + "hello");

            cy.get("#A2").should("contain.text", "(0,0)");
            cy.get("#sr").should("have.text", "\uff3f");
            cy.get("#credit").should("have.text", "0");
        });

        // `DocViewer/flushStateOnPageHide.cy.js` (#1726): work typed inside the
        // 60-second save throttle is reported when the page goes away.
        knownFailure(
            "#3996",
            "the prototype reports no state when a document loads",
            "navigating away saves work done inside the throttle window",
            () => {
                const doc = `
    <p>Enter text: <textInput name="ti" /></p>
    <p>You typed: <text name="tv" extend="$ti.value" /></p>
  `;
                function saved() {
                    return JSON.stringify(savedState ?? "");
                }

                allowLoadAndSave();
                load(doc);
                cy.get("#tv").should("exist");

                cy.wrap(null).should(() => {
                    expect(savedState, "initial save reported").to.not.eq(null);
                });

                cy.get("#ti_input").type("work after last save{enter}");
                cy.get("#tv").should("have.text", "work after last save");

                cy.wait(3000);
                cy.then(() => {
                    expect(
                        saved().includes("work after last save"),
                        "typed work reported before the page hid (should not be)",
                    ).to.eq(false);
                });

                cy.reload();

                cy.then(() => {
                    expect(
                        saved().includes("work after last save"),
                        "hiding the page reported the pending work",
                    ).to.eq(true);
                });

                load(doc);
                cy.get("#tv").should("have.text", "work after last save");
                cy.get("#ti_input").should(
                    "have.value",
                    "work after last save",
                );
            },
        );
    },
);

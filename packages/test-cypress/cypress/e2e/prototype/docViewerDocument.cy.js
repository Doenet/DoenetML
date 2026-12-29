/**
 * Three DocViewer specs about the frame around a document, ported to the
 * prototype viewer on the cells core (#2934):
 * `DocViewer/documentLang.cy.js`, `DocViewer/viewerScrolling.cy.js` and
 * `DocViewer/documentBuildFailure.cy.js`.
 *
 * The prototype draws the same frame as `DoenetViewer`: a
 * `div.doenet-viewer` around the `div.doenet-document`, and a failed load as
 * a `[role=alert]` pane in place of the document.
 *
 * Not ported here: the two build-failure cases that inject the failure
 * through `doenetGlobalConfig.__doenetTestCoreInitHook`, `DocViewer`'s
 * test-only seam. The prototype has no such seam, so they are known
 * failures (#3996) that run as written; the control case, which needs no
 * failure, is a plain case.
 */
import { knownFailure, loadPrototype } from "./prototype";

describe("Prototype document frame Tests", { tags: ["@group3"] }, function () {
    function renderDoenetML(doenetML, documentLocale) {
        cy.window().then((win) => {
            win.postMessage(
                { doenetML, documentLocale, usePrototype: true },
                "*",
            );
        });
    }

    describe("Document language", function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("labels the rendered container with an authored lang", () => {
            renderDoenetML(
                `<document lang="es-MX"><p name="p">hola</p></document>`,
            );

            cy.get("#p").should("have.text", "hola");
            cy.get(".doenet-viewer").should("have.attr", "lang", "es-MX");
        });

        it("canonicalizes a hand-typed tag", () => {
            renderDoenetML(
                `<document lang="ES-mx"><p name="p">hola</p></document>`,
            );

            cy.get("#p").should("have.text", "hola");
            cy.get(".doenet-viewer").should("have.attr", "lang", "es-MX");
        });

        it("labels an undeclared document English", () => {
            renderDoenetML(`<p name="p">hello</p>`);

            cy.get("#p").should("have.text", "hello");
            cy.get(".doenet-viewer").should("have.attr", "lang", "en");
        });

        it("falls through a blank lang to the host's locale", () => {
            renderDoenetML(
                `<document lang="  "><p name="p">hallo</p></document>`,
                "de",
            );

            cy.get("#p").should("have.text", "hallo");
            cy.get(".doenet-viewer").should("have.attr", "lang", "de");
        });

        it("exposes the language in effect as the document's locale property", () => {
            renderDoenetML(
                `<document name="doc" lang="fr"><p name="p">bonjour</p><p name="loc">$doc.locale</p></document>`,
            );

            cy.get("#p").should("have.text", "bonjour");
            cy.get("#loc").should("have.text", "fr");
        });
    });

    describe("Viewer scrolling", function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("is not vertically scrollable even when its content overflows", () => {
            loadPrototype(`<p name="p">hello</p>`);
            cy.get("#p").should("have.text", "hello");

            cy.get(".doenet-viewer").then(($viewer) => {
                const viewer = $viewer[0];
                const poke = viewer.ownerDocument.createElement("div");
                poke.style.cssText =
                    "position: relative; top: 20px; height: 1px";
                viewer.appendChild(poke);
                expect(viewer.scrollHeight).to.be.greaterThan(
                    viewer.clientHeight,
                );
            });

            cy.get(".doenet-viewer")
                .should("have.css", "overflow-y", "hidden")
                .and("have.css", "overflow-x", "auto");
        });
    });

    describe("A document that cannot be built", function () {
        const FAIL_TIMEOUT = 20_000;
        const DOCUMENT_BUILD_ERROR_NAME = "DoenetDocumentBuildError";
        const CAUSE = "simulated build failure from the test seam";

        beforeEach(() => {
            cy.clearIndexedDB();
        });

        function visitWithFailureAt(failingPhase) {
            cy.visit("/", {
                onBeforeLoad(win) {
                    win.__phasesSeen = [];
                    win.doenetGlobalConfig = {
                        __doenetTestCoreInitHook: (phase) => {
                            win.__phasesSeen.push(phase);
                            if (phase !== failingPhase) {
                                return;
                            }
                            const err = new win.Error(CAUSE);
                            err.name = DOCUMENT_BUILD_ERROR_NAME;
                            throw err;
                        },
                    };
                },
            });
        }

        function expectFailurePaneWithCauseAndNoRetry() {
            cy.get("[role='alert']", { timeout: FAIL_TIMEOUT }).should(
                (pane) => {
                    const text = pane.text();
                    expect(text).to.contain("could not be built");
                    expect(text).to.contain(CAUSE);
                    expect(text).to.not.contain("Reload");
                    expect(text).to.not.contain("could not be started");
                },
            );
            cy.get("[role='alert']").find("button").should("not.exist");
        }

        knownFailure(
            "#3996",
            "the prototype has no __doenetTestCoreInitHook seam",
            "reports a failure raised during the handshake, without retrying it",
            () => {
                visitWithFailureAt("handshake");
                loadPrototype(`<p name="p">hello</p>`);

                expectFailurePaneWithCauseAndNoRetry();

                cy.window()
                    .its("__phasesSeen")
                    .should((phases) => {
                        expect(
                            phases.filter((p) => p === "handshake"),
                        ).to.have.length(1);
                    });
            },
        );

        knownFailure(
            "#3996",
            "the prototype has no __doenetTestCoreInitHook seam",
            "reports a failure raised during evaluation",
            () => {
                visitWithFailureAt("generate");
                loadPrototype(`<p name="p">hello</p>`);

                expectFailurePaneWithCauseAndNoRetry();

                cy.window()
                    .its("__phasesSeen")
                    .should((phases) => {
                        expect(phases).to.include("handshake");
                        expect(phases).to.include("generate");
                    });
            },
        );

        it("renders a document when the seam does not fail", () => {
            visitWithFailureAt("never");
            loadPrototype(`<p name="ok">hello</p>`);

            cy.get("#ok").should("have.text", "hello");
            cy.get("[role='alert']").should("not.exist");
        });
    });

    describe("A document whose core won't start", function () {
        const FAIL_TIMEOUT = 20_000;

        beforeEach(() => {
            cy.clearIndexedDB();
        });

        /** Every handshake hangs while `win.__stalled`, and each try gets
         * a second, so the one try a load makes runs out at once. */
        function visitStalled() {
            cy.visit("/", {
                onBeforeLoad(win) {
                    win.__stalled = true;
                    win.doenetGlobalConfig = {
                        coreBootMaxAttempts: 1,
                        coreHandshakeWatchdogMs: 1000,
                        __doenetTestCoreInitHook: (phase) =>
                            phase === "handshake" && win.__stalled
                                ? new win.Promise(() => {})
                                : undefined,
                    };
                },
            });
        }

        it("offers Try again once, which starts the document over (#1712)", () => {
            visitStalled();
            loadPrototype(`<p name="p">hello</p>`);

            cy.get("[role='alert']", { timeout: FAIL_TIMEOUT }).should(
                (pane) => {
                    expect(pane.text()).to.contain("could not be started");
                    expect(pane.text()).to.not.contain("reload");
                },
            );
            cy.window().then((win) => {
                win.__stalled = false;
            });
            cy.get("[role='alert']").contains("button", "Try again").click();

            cy.get("#p", { timeout: FAIL_TIMEOUT }).should(
                "have.text",
                "hello",
            );
            cy.get("[role='alert']").should("not.exist");
        });

        it("says to reload, with no button, when the retry fails too", () => {
            visitStalled();
            loadPrototype(`<p name="p">hello</p>`);

            cy.get("[role='alert']", { timeout: FAIL_TIMEOUT })
                .contains("button", "Try again")
                .click();

            cy.get("[role='alert']", { timeout: FAIL_TIMEOUT }).should(
                (pane) => {
                    expect(pane.text()).to.contain("Please reload the page");
                },
            );
            cy.get("[role='alert']").find("button").should("not.exist");
        });
    });
});

/**
 * `DoenetEditor.refreshKeyboardShortcut.cy.tsx` and
 * `DoenetEditor.updateRenderedViewRef.cy.tsx`
 * (`packages/doenetml-legacy/test/cypress/component`) ported to the prototype's
 * `DoenetEditor`, the legacy editor around the prototype's viewer (#2934):
 * the contracts that depend on the viewer, which the prototype now draws.
 * Ctrl/Cmd+S pressed in the rendered document refreshes the viewer as
 * Update does and keeps the browser's save dialog away, and only that
 * chord does; the host's `updateRenderedView()` flushes pending edits, so
 * `diagnosticsSummaryCallback` reports the new source, and does nothing
 * with nothing pending.
 *
 * Run on the test app's editor (`showEditor`), whose summary calls
 * `returnDiagnosticsSummaryCallbackCalls` gives and whose editor handle
 * `updateRenderedView` calls.
 *
 * Not ported: "warns and does not throw when showViewer is false", the
 * legacy editor's own warning about a viewer it doesn't draw, the same code
 * whichever viewer it would draw.
 */

const SAMPLE_DOENETML = "<p>hello</p>";

const INTERACTIVE_DOENETML = `
<p>What is 1+1? <answer name="ans">2</answer></p>
<p>Submitted response: <math name="sr" extend="$ans.submittedResponse" /></p>
`;

function showEditorWith(doenetML) {
    cy.get("#testRunner_toggleControls").click();
    cy.get("#testRunner_showEditor").click();
    cy.wait(100);
    cy.get("#testRunner_toggleControls").click();
    cy.window().then((win) => {
        win.postMessage({ usePrototype: true, doenetML }, "*");
    });
}

/** Retry `check` on the summary calls the editor has made since the
 * source was posted, until it passes. */
function summaryCallsShould(check) {
    return cy
        .window()
        .should((win) => check(win.returnDiagnosticsSummaryCallbackCalls()));
}

/** The number of summary calls so far. */
function summaryCallCount() {
    return cy
        .window()
        .then((win) => win.returnDiagnosticsSummaryCallbackCalls().length);
}

/** Once the first render has reported, the number of calls so far. */
function settledCallCount(source) {
    summaryCallsShould((calls) => {
        expect(calls.length).to.be.greaterThan(0);
        expect(calls.at(-1).doenetML).to.equal(source);
    });
    return summaryCallCount();
}

/** Append plain text (no `<` or `=`, which would open autocomplete) to the
 * buffer. It is pending: the editor refreshes the viewer 3 s after an edit. */
function appendExtraTextToEditor() {
    cy.get(".cm-content")
        .click()
        .type("{ctrl}{end}", { force: true })
        .type(" EXTRA", { force: true });
}

/**
 * A keydown of `S` on the rendered document, with Ctrl and Cmd both (so it
 * is the shortcut on any platform) or neither, and Shift or not; asserts
 * the browser's default was prevented only for the shortcut.
 */
function pressSOnViewer({ withModifier, withShift = false }) {
    cy.get(".viewer").then(($viewer) => {
        const event = new KeyboardEvent("keydown", {
            code: "KeyS",
            key: "s",
            ctrlKey: withModifier,
            metaKey: withModifier,
            shiftKey: withShift,
            bubbles: true,
            cancelable: true,
        });
        $viewer[0].dispatchEvent(event);
        expect(event.defaultPrevented).to.equal(withModifier && !withShift);
    });
}

describe(
    "Prototype DoenetEditor: Ctrl/Cmd+S and updateRenderedView",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("refreshes the viewer (like Update) when fired from the rendered document and prevents the browser save dialog", () => {
            showEditorWith(SAMPLE_DOENETML);
            settledCallCount(SAMPLE_DOENETML).then((initialCount) => {
                appendExtraTextToEditor();
                cy.get('[data-test="Viewer Update Button"]')
                    .invoke("attr", "title")
                    .should("match", /^Update Viewer (cmd|ctrl)\+s$/);

                pressSOnViewer({ withModifier: true });

                summaryCallsShould((calls) => {
                    expect(calls.length).to.be.greaterThan(initialCount);
                    expect(calls.at(-1).doenetML).to.contain("EXTRA");
                });
                cy.get(".viewer").should("contain.text", "hello EXTRA");
                cy.get('[data-test="Viewer Update Button"]').should(
                    "be.disabled",
                );
                cy.get('[data-test="Viewer Update Button"]').should(
                    "have.attr",
                    "title",
                    "Update Viewer",
                );
            });
        });

        it("does not reset the viewer when the rendered document has been interacted with but no code changes are pending", () => {
            showEditorWith(INTERACTIVE_DOENETML);
            settledCallCount(INTERACTIVE_DOENETML);
            cy.get("#ans textarea").type("2{enter}", { force: true });
            cy.get("#sr").should("contain.text", "2");
            cy.get('[data-test="Viewer Update Button"]').should(
                "contain.text",
                "Reset",
            );
            cy.get('[data-test="Viewer Update Button"]').should(
                "have.attr",
                "title",
                "Reset Viewer",
            );
            summaryCallCount().then((before) => {
                // The save dialog is still kept away, but with no edit
                // pending the reader's work stays.
                pressSOnViewer({ withModifier: true });
                cy.wait(500);
                cy.get("#sr").should("contain.text", "2");
                cy.get('[data-test="Viewer Update Button"]').should(
                    "not.be.disabled",
                );
                summaryCallsShould((calls) =>
                    expect(calls).to.have.length(before),
                );
            });
        });

        it("does not refresh or prevent default for a plain 'S' keydown without the modifier", () => {
            showEditorWith(SAMPLE_DOENETML);
            settledCallCount(SAMPLE_DOENETML).then((initialCount) => {
                appendExtraTextToEditor();
                pressSOnViewer({ withModifier: false });
                cy.wait(500);
                summaryCallsShould((calls) =>
                    expect(calls).to.have.length(initialCount),
                );
                cy.get('[data-test="Viewer Update Button"]').should(
                    "not.be.disabled",
                );
            });
        });

        it("does not refresh or prevent default for Ctrl/Cmd+Shift+S (Save As)", () => {
            showEditorWith(SAMPLE_DOENETML);
            settledCallCount(SAMPLE_DOENETML).then((initialCount) => {
                appendExtraTextToEditor();
                pressSOnViewer({ withModifier: true, withShift: true });
                cy.wait(500);
                summaryCallsShould((calls) =>
                    expect(calls).to.have.length(initialCount),
                );
                cy.get('[data-test="Viewer Update Button"]').should(
                    "not.be.disabled",
                );
            });
        });

        it("updateRenderedView flushes pending edits and fires diagnosticsSummaryCallback with the new source", () => {
            showEditorWith(SAMPLE_DOENETML);
            settledCallCount(SAMPLE_DOENETML).then((initialCount) => {
                appendExtraTextToEditor();
                cy.window().then((win) => win.updateRenderedView());
                summaryCallsShould((calls) => {
                    expect(calls.length).to.be.greaterThan(initialCount);
                    expect(calls.at(-1).doenetML).to.contain("EXTRA");
                });
                cy.get(".viewer").should("contain.text", "hello EXTRA");
            });
        });

        it("updateRenderedView is a no-op when nothing has changed", () => {
            showEditorWith(SAMPLE_DOENETML);
            settledCallCount(SAMPLE_DOENETML).then((initialCount) => {
                cy.window().then((win) => win.updateRenderedView());
                cy.wait(500);
                summaryCallsShould((calls) =>
                    expect(calls).to.have.length(initialCount),
                );
            });
        });
    },
);

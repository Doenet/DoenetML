/**
 * Helpers shared by the specs ported to the prototype viewer on the cells
 * core (#2934). Not a spec itself: Cypress runs only `*.cy.js` files.
 */

/** Load `doenetML` into the prototype viewer. */
export function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

/** What a known failure throws when it got to its end without failing. */
const PASSED = "known failure passed";

/**
 * A ported case that fails on the prototype for a reason recorded in an
 * issue, as a spec case's `expectedFailures: cells:` marker records it: the
 * case runs, and its run passes while it fails and fails once it passes, so
 * a fix that makes it pass has to remove the marker (call `it` instead).
 *
 * `issue` is the issue that tracks the gap, `#NNNN`; `reason` what fails.
 * Both are in the case's title, so a run lists them. A known failure waits
 * 8 s, not 30, for what it doesn't find, to keep its cost down in CI.
 */
export function knownFailure(issue, reason, title, fn) {
    it(
        `${title} [known failure, ${issue}: ${reason}]`,
        { defaultCommandTimeout: 8000, retries: 0 },
        function () {
            cy.on("fail", (err) => {
                if (err.message.includes(PASSED)) {
                    throw err;
                }
                cy.log(`Fails as recorded (${issue}): ${err.message}`);
                return false;
            });
            fn.call(this);
            cy.then(() => {
                throw new Error(
                    `${PASSED}: "${title}" no longer fails, so ${issue} may be fixed. Make it an \`it\`.`,
                );
            });
        },
    );
}

/** The menu of the inline choice input that is open. */
export function openInlineChoiceMenu() {
    return cy.get('[id^="react-select-"][id$="-listbox"]:visible').last();
}

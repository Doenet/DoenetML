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
 * 8 s, not 30, for what it doesn't find, to keep its cost down in CI. An
 * error the page throws uncaught while the case runs counts as the case
 * failing.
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
            // An error the page throws on its own (an unhandled rejection)
            // fails a case past the reach of the `fail` handler: hold it,
            // and fail with it once the case's steps are done.
            let uncaught = null;
            cy.on("uncaught:exception", (err) => {
                uncaught ??= err;
                return false;
            });
            fn.call(this);
            cy.then(() => {
                if (uncaught) {
                    throw uncaught;
                }
            });
            cy.then(() => {
                throw new Error(
                    `${PASSED}: "${title}" no longer fails, so ${issue} may be fixed. Make it an \`it\`.`,
                );
            });
        },
    );
}

/**
 * Let the page throw `pattern`, an uncaught error recorded in `issue`, without
 * failing the case; any other uncaught error still fails it. For an error that
 * comes on some runs and not others, which a `knownFailure` can't hold: the
 * case's own checks still run. Call it first in the case.
 */
export function tolerateUncaught(issue, pattern) {
    cy.on("uncaught:exception", (err) => {
        if (pattern.test(err.message)) {
            Cypress.log({
                name: "tolerated",
                message: `${issue}: ${err.message}`,
            });
            return false;
        }
    });
}

/** The menu of the inline choice input that is open. */
export function openInlineChoiceMenu() {
    return cy.get('[id^="react-select-"][id$="-listbox"]:visible').last();
}

/**
 * Drag with the pointer on the board `selector` (a graph's `.jxgbox`, `#g`
 * for a graph named `g`) from `from` to `to`, `[x, y]` in the graph's
 * coordinates, as a reader drags a point there. `bounds` are the board's
 * `[xmin, ymin, xmax, ymax]`, the graph's default unless the document sets
 * them. The prototype has no `callAction1`, so this is how a spec moves an
 * object in a graph.
 *
 * JSXGraph hears the pointer go down and move on the board and come up on
 * the document, drops a move that comes too soon after the last one, and
 * keeps nothing of the first move but the start of the drag; so the events
 * are sent there, apart, and the first move is to where the pointer went
 * down.
 */
export function dragInGraph(selector, from, to, bounds = [-10, -10, 10, 10]) {
    cy.get(selector).then(($board) => {
        const board = $board[0];
        const rect = board.getBoundingClientRect();
        const left = rect.left + board.clientLeft;
        const top = rect.top + board.clientTop;
        const [xmin, ymin, xmax, ymax] = bounds;
        const toPixels = ([x, y]) => [
            left + ((x - xmin) / (xmax - xmin)) * board.clientWidth,
            top + ((ymax - y) / (ymax - ymin)) * board.clientHeight,
        ];
        const [x0, y0] = toPixels(from);
        const [x1, y1] = toPixels(to);
        const pointer = (x, y, buttons) => ({
            pointerId: 1,
            pointerType: "mouse",
            isPrimary: true,
            button: 0,
            buttons,
            clientX: x,
            clientY: y,
            force: true,
        });
        cy.wrap($board).trigger("pointerdown", pointer(x0, y0, 1));
        for (const t of [0, 0.5, 1]) {
            cy.wait(50);
            cy.wrap($board).trigger(
                "pointermove",
                pointer(x0 + t * (x1 - x0), y0 + t * (y1 - y0), 1),
            );
        }
        cy.wait(50);
        cy.document().trigger("pointerup", pointer(x1, y1, 0));
    });
}

/**
 * Turn on a flag of the test runner by its checkbox, `#testRunner_<flag>`
 * (`allowLocalState`, `readOnly`, `autoSubmit`, …), as the original specs
 * do before they load a document.
 */
export function setRunnerFlag(flag) {
    cy.get("#testRunner_toggleControls").click();
    cy.get(`#testRunner_${flag}`).click();
    cy.wait(100);
    cy.get("#testRunner_toggleControls").click();
}

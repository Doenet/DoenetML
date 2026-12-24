// Ported to the prototype viewer on the cells core from
// `DocViewer/documentStopped.cy.js` (#2934). Its first case checked
// DoenetViewer's pane in place of a stopped document, which the spec rules
// out: a cycle is an error (e0005) at a component on it, and the rest renders
// (DIAGNOSTICS, `docs/principles/diagnostics.md`; the JS core's stop is its
// known violation #3071). So that case checks for that error, and is marked an
// accepted divergence: by NAMES-1.7 the cells core finds no cycle in it, as
// n's `hide` isn't made from n's content, and shows n as 0 (#4793). The
// control case is as it was.
//
// E2E for what a reader sees when something they do creates a circular
// dependency in a document that loaded fine (#2137).
//
// The core used to catch the error, report the action as failed with an empty
// message, and carry on with a cycle in its graph until evaluating it ran the
// worker out of memory. It now stops the document and tells the viewer, which
// shows the cause in place of the document. The worker side is covered in
// `circularReferences.test.ts`; this is the join between the two.
//
// Unlike `documentBuildFailure.cy.js`, this uses a real document: a number that
// reads its own value is an authoring error, not a bug we intend to fix, so it
// will go on creating a cycle when it is switched on. It reads a property of
// itself that the check at load does not list (`$n.hide`): a cycle through
// what is written, a property such as `$n.value`, an input's `prefill` or a
// function evaluated at it (`$$f($n)`) is found when the document loads, in
// every case, and is an error in place of the reference rather than a stopped
// document (Doenet/DoenetML#2515). If that check comes to find this one too,
// this needs another, as `circularReferences.test.ts` does. The number has
// `convertBoolean`, the one way it reads a boolean (VALUES-1.4): without
// it, `$n.hide` would be a blank and no cycle.

import { knownFailure } from "./prototype";

const FAIL_TIMEOUT = 20_000;

describe(
    "Prototype DocViewer: a document stopped by a circular dependency",
    { tags: ["@group5"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        function renderDoenetML(doenetML) {
            cy.window().then((win) => {
                win.postMessage({ doenetML, usePrototype: true }, "*");
            });
        }

        knownFailure(
            "#4793",
            "an accepted divergence: by NAMES-1.7 a property reads what it is made from, so `$n.hide` in n's content is no cycle, and n shows 0 (CORE-REQUESTS row 215)",
            "a cycle an action makes is an error at it, and the rest still works",
            () => {
                renderDoenetML(`
<p><booleanInput name="b"/></p>
<p name="p">before</p>
<conditionalContent condition="$b"><number name="n" convertBoolean>$n.hide</number></conditionalContent>
`);

                cy.get("#p").should("have.text", "before");
                cy.get("[data-doenet-error]").should("not.exist");

                cy.get("#b").click();

                // An error box where the cycle is, naming it; the document
                // is not stopped.
                cy.get("[data-doenet-error]", { timeout: FAIL_TIMEOUT }).should(
                    ($box) => {
                        expect($box.text()).to.match(/circular|cycle/i);
                    },
                );
                cy.get("#p").should("have.text", "before");
                cy.get("[role='alert']").should("not.exist");

                // And it still responds: switched off, the cycle goes.
                cy.get("#b").click();
                cy.get("[data-doenet-error]").should("not.exist");
                cy.get("#p").should("have.text", "before");
            },
        );

        it("keeps running when the same switch creates no cycle", () => {
            // The control: without it the test above would also pass if any
            // conditionalContent switch raised the pane.
            renderDoenetML(`
<p><booleanInput name="b"/></p>
<p name="p">before</p>
<conditionalContent condition="$b"><p>shown</p></conditionalContent>
`);

            cy.get("#p").should("have.text", "before");
            cy.get("#b").click();
            cy.contains(".para", "shown").should("be.visible");
            cy.get("[role='alert']").should("not.exist");
        });
    },
);

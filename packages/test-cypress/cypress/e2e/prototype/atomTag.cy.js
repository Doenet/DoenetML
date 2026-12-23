/**
 * `chemistry/atom.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 */
import { toMathJaxString } from "../../../src/util/mathDisplay";

describe("Prototype Atom tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("");
    });

    it("Electron configuration displays correctly", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
<atom name="helium" atomicNumber="2"/>
<p name="p">The electron configuration for helium is $helium.electronConfiguration.</p>
  `,
                },
                "*",
            );
        });

        cy.get("#p").should(
            "have.text",
            `The electron configuration for helium is ${toMathJaxString("1s2")}.`,
        );
    });
});

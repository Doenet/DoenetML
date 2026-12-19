/**
 * `tagSpecific/hint.cy.js`, ported to the prototype viewer on the cells
 * core (#2934, family 3 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352); a hint's heading is
 * `[data-test=hint-heading]`, as in `DoenetViewer`.
 *
 * Not ported here, each with its reason:
 * - "copy and overwrite title": it finds the copied hint's parts by
 *   qualified names (`#revised.title2`), which the cells bridge does not
 *   give yet (#3352, contract item 1).
 * - "Can open hint in read only mode": the read-only flag is the host's,
 *   family 7.
 */

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

describe("Prototype hint tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("hints with and without title", () => {
        loadPrototype(`
      <hint name="hint1">
        <p name="p1">Hello</p>
      </hint>

      <hint name="hint2">
        <title name="title1">Hint 2</title>
        <p name="p2">Good day!</p>
      </hint>
    `);

        const heading1 = "#hint1 [data-test=hint-heading]";
        const heading2 = "#hint2 [data-test=hint-heading]";
        const headings = () => {
            cy.get(heading1).should("contain.text", "Hint");
            cy.get(heading2).should("contain.text", "Hint 2");
            cy.get("#title1").should("have.text", "Hint 2");
        };

        headings();
        cy.get("#p1").should("not.exist");
        cy.get("#p2").should("not.exist");

        cy.get(heading1).click();
        cy.get("#p1").should("have.text", "Hello");
        cy.get("#p2").should("not.exist");
        headings();

        cy.get(heading2).click();
        cy.get("#p2").should("have.text", "Good day!");
        cy.get("#p1").should("have.text", "Hello");
        headings();

        cy.get(heading1).click();
        cy.get("#p1").should("not.exist");
        cy.get("#p2").should("have.text", "Good day!");
        headings();

        cy.get(heading2).click();
        cy.get("#p1").should("not.exist");
        cy.get("#p2").should("not.exist");
        headings();
    });
});

/**
 * `tagSpecific/parsons.cy.js`, ported whole to the prototype viewer on the
 * cells core (#2934): the same cases, each load sent to the prototype.
 */
describe("Prototype Parsons Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("the problem is named by its label or its short description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <parsons name="labelOnly">
      <label>Order the days</label>
      <block>Monday</block>
      <block>Tuesday</block>
    </parsons>
    <parsons name="descriptionOnly">
      <shortDescription>Days of the week</shortDescription>
      <block>Monday</block>
      <block>Tuesday</block>
    </parsons>
    <parsons name="both">
      <label>Order the days</label>
      <shortDescription>Days of the week</shortDescription>
      <block>Monday</block>
      <block>Tuesday</block>
    </parsons>
    `,
                },
                "*",
            );
        });

        cy.get("#labelOnly")
            .should("have.attr", "role", "group")
            .and("have.attr", "aria-labelledby", "labelOnly-label")
            .and("not.have.attr", "aria-label");
        cy.get("#labelOnly").should("not.have.attr", "aria-description");
        cy.get("#labelOnly-label").should("have.text", "Order the days");

        cy.get("#descriptionOnly")
            .should("have.attr", "role", "group")
            .and("have.attr", "aria-label", "Days of the week")
            .and("not.have.attr", "aria-labelledby");

        cy.get("#both")
            .should("have.attr", "aria-labelledby", "both-label")
            .and("have.attr", "aria-description", "Days of the week")
            .and("not.have.attr", "aria-label");
    });

    it("blocks moved with the keyboard are graded", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <parsons name="p" shuffle="false">
      <shortDescription>Days of the week</shortDescription>
      <block>Monday</block>
      <block>Tuesday</block>
      <block>Wednesday</block>
    </parsons>
    <p>Correct: <boolean name="correct" extend="$p.correct" /></p>
    `,
                },
                "*",
            );
        });

        cy.get("#correct").should("have.text", "false");

        // Enter moves a block to the solution and focuses the next unused one.
        cy.get("#p .parsons-block").first().focus().type("{enter}");
        cy.focused().should("have.text", "Tuesday").type("{enter}");
        cy.focused().should("have.text", "Wednesday").type("{enter}");

        cy.get("#p .parsons-solution .parsons-block").should("have.length", 3);
        cy.get("#correct").should("have.text", "true");

        cy.log("moving a block up makes it incorrect");
        cy.get("#p .parsons-solution .parsons-block")
            .last()
            .focus()
            .type("{uparrow}");
        cy.get("#correct").should("have.text", "false");
    });
});

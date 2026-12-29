/**
 * What the document refused of a reader's action (ADR 0120 step D): told
 * at the element they acted on, for a moment, as a note, not an error box,
 * and kept nowhere (`refusal-note.tsx`).
 */

describe("Prototype refusal notes", () => {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("a change too large to make is told at the input, and goes", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <numberInput name="n" value="2"><label>n</label></numberInput>
    <repeatForSequence name="a" length="$n" maxNumber="1e9">
      <repeatForSequence name="b" length="$n" maxNumber="1e9"><number>1</number></repeatForSequence>
    </repeatForSequence>
    <p name="shown">$n</p>
    `,
                },
                "*",
            );
        });

        cy.get("#shown").should("have.text", "2");
        cy.get("#n input").type("{selectall}3000{enter}", { force: true });

        cy.get(".doenet-refusal-note")
            .should("have.length", 1)
            .and("have.attr", "role", "status")
            .and("have.attr", "data-refusal-reason", "tooLarge")
            .invoke("text")
            .should("match", /^A change was refused/);
        // Not an error box, and the document as it was.
        cy.get(".dast-error").should("not.exist");
        cy.get("#shown").should("have.text", "2");

        // It goes after a few seconds.
        cy.get(".doenet-refusal-note", { timeout: 10000 }).should("not.exist");

        // A change that can be made refuses nothing.
        cy.get("#n input").type("{selectall}3{enter}", { force: true });
        cy.get("#shown").should("have.text", "3");
        cy.get(".doenet-refusal-note").should("not.exist");
    });
});

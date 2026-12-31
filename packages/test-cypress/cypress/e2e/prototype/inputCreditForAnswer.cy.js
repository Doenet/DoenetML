/**
 * An input outside the answer that names it with `forAnswer` shows that
 * answer's correctness once it is submitted, as an input inside an answer
 * does (#3879, decided on #3777): its border colored.
 */

/** The page's value of the CSS color variable `name`, as a computed color. */
function cssColor(win, name) {
    const probe = win.document.createElement("span");
    probe.style.color = `var(${name})`;
    win.document.querySelector(".doenet-document").append(probe);
    const color = win.getComputedStyle(probe).color;
    probe.remove();
    return color;
}

describe("Prototype input credit for forAnswer", { tags: ["@group3"] }, () => {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("an input named by forAnswer is colored by its answer's correctness", () => {
        cy.window().then((win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><mathInput name="mi" forAnswer="$a"/></p>
    <p><answer name="a"><award><when>$mi=x</when></award></answer></p>
    `,
                },
                "*",
            );
        });

        const field = () => cy.get("#mi .mq-editable-field");
        const borderIs = (variable) =>
            cy.window().then((win) =>
                field().should(($f) => {
                    expect(getComputedStyle($f[0]).borderTopColor).to.equal(
                        cssColor(win, variable),
                    );
                }),
            );

        // Not colored before a submission.
        field().should("be.visible");
        borderIs("--canvasText");

        cy.get("#mi textarea").type("x", { force: true });
        cy.get("#mi textarea").blur();
        cy.get("#a button.check-work").click();
        cy.get("#a button.check-work-correct").should("exist");
        borderIs("--mainGreen");
        // Wrong, and submitted again.
        cy.get("#mi textarea").type("{end}{backspace}y", { force: true });
        cy.get("#mi textarea").blur();
        // Edited after the submission: not colored until it is submitted.
        borderIs("--canvasText");
        cy.get("#a button.check-work").click();
        cy.get("#a button.check-work-incorrect").should("exist");
        borderIs("--mainRed");
    });
});

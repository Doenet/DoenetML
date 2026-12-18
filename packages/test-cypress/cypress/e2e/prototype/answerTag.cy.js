/**
 * `tagSpecific/answer.cy.js`, the text-answer cases, ported to the
 * prototype viewer on the cells core (#2934, family 2 of
 * `doenetml-prototype/docs/cypress-specs.md`). Elements are found by
 * author name (#3352). An input an answer makes for itself has no name,
 * so it is found inside its answer: `#answer1 input`, and its check-work
 * button `#answer1 button.check-work`. A button's verdict is read from its
 * class (`check-work-correct`, `-incorrect`, `-partialcorrect`,
 * `-unvalidated`), since the compact button keeps "Check Work" as text for
 * a screen reader whatever it shows.
 *
 * On the cells core an answer counts as changed once what is typed is
 * entered (Enter, or the input losing focus); `DoenetViewer`'s turns back
 * to "Check Work" at the first keystroke. So each change here is entered
 * before the button is read. A spec case for the keystroke is proposed in
 * the PR.
 *
 * Not ported here, each with its reason:
 * - The math-answer cases ("integrated submit buttons", "submit buttons
 *   with two answer blanks", "immediate value used for submit button"):
 *   the prototype's math input sends what is typed only when it is
 *   committed, so a keystroke does not yet turn the button back to "Check
 *   Work" (#2928, #2996).
 * - Attempts, disable after correct, credit factor by attempt, auto
 *   submit, labels and button sizes, descriptions and border colors: next
 *   in this family, once these two run.
 * - Reload: family 7 (host). The pending cases are `it.skip` in the
 *   original.
 */

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

/** The button `selector` shows `kind`: `correct`, `incorrect`,
 * `partialcorrect` or `unvalidated` ("Check Work"). */
function shows(selector, kind) {
    cy.get(selector).should("have.class", `check-work-${kind}`);
}

describe("Prototype answer tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("integrated submit buttons, text", () => {
        loadPrototype(`
  <text name="a">a</text>
  <p><answer type="text" name="answer1">
    <award><text>hello there</text></award>
    <award credit="0.3215"><text>bye</text></award>
  </answer></p>
  `);

        cy.get("#a").should("have.text", "a"); // loaded
        const input = "#answer1 input";
        const button = "#answer1 button.check-work";

        cy.get(input).should("have.value", "");
        shows(button, "unvalidated");

        cy.log("Type the correct answer, then Enter");
        cy.get(input).type("hello there");
        shows(button, "unvalidated");
        cy.get(input).type("{enter}");
        cy.get(input).should("have.value", "hello there");
        shows(button, "correct");

        cy.log("A letter added, then deleted: no longer what was checked");
        cy.get(input).type("z").blur();
        cy.get(input).should("have.value", "hello therez");
        shows(button, "unvalidated");
        cy.get(input).type("{backspace}").blur();
        cy.get(input).should("have.value", "hello there");
        shows(button, "unvalidated");

        cy.log("Enter checks it again");
        cy.get(input).type("{enter}");
        shows(button, "correct");

        cy.log("A trailing space is still correct");
        cy.get(input).type(" ").blur();
        shows(button, "unvalidated");
        cy.get(input).type("{enter}");
        cy.get(input).should("have.value", "hello there ");
        shows(button, "correct");

        cy.log("Enter on the button");
        cy.get(input).type("{backspace}{backspace}{backspace}").blur();
        cy.get(input).should("have.value", "hello the");
        shows(button, "unvalidated");
        cy.get(button).type("{enter}", { force: true });
        shows(button, "incorrect");

        cy.log("Cleared and retyped: not the one checked");
        cy.get(input).clear().blur();
        shows(button, "unvalidated");
        cy.get(input).type("hello the").blur();
        shows(button, "unvalidated");
        cy.get(input).type("{enter}");
        shows(button, "incorrect");

        cy.log("Partially correct, by its button");
        cy.get(input).clear().type("bye").blur();
        shows(button, "unvalidated");
        cy.get(button).click();
        cy.get(input).should("have.value", "bye");
        shows(button, "partialcorrect");
        cy.get(button).should("contain.text", "32% Correct");

        cy.log("Changed and changed back: checked again by its button");
        cy.get(input).type("z").blur();
        shows(button, "unvalidated");
        cy.get(input).type("{backspace}").blur();
        shows(button, "unvalidated");
        cy.get(button).click();
        shows(button, "partialcorrect");
    });

    it("submit buttons with two text answer blanks", () => {
        loadPrototype(`
        <p>Enter rain and snow in either order: <textInput name="ti1" /> <textInput name="ti2" />
        <answer name="answer1">
        <award><when><text><text isResponse extend="$ti1" /> <text isResponse extend="$ti2" /></text> = <text>rain snow</text></when></award>
        <award><when><text>$ti1 $ti2</text> = <text>snow rain</text></when></award>
        <award credit="0.5"><when>$ti1 = rain</when></award>
        <award credit="0.5"><when>$ti1 = snow</when></award>
        <award credit="0.5"><when>$ti2 = rain</when></award>
        <award credit="0.5"><when>$ti2 = snow</when></award>
        </answer></p>
  `);

        cy.get("#ti1_input").should("have.value", "");
        cy.get("#ti2_input").should("have.value", "");
        shows("#answer1_button", "unvalidated");
        cy.get("#answer1_button").should("contain.text", "Check Work");

        cy.log("A correct answer, submitted");
        cy.get("#ti1_input").type("rain");
        cy.get("#ti2_input").type("snow").blur();
        shows("#answer1_button", "unvalidated");
        cy.get("#answer1_button").click();
        shows("#answer1_button", "correct");

        cy.log("A letter typed in either input, then deleted");
        cy.get("#ti1_input").type("z").blur();
        shows("#answer1_button", "unvalidated");
        cy.get("#ti1_input").type("{backspace}").blur();
        shows("#answer1_button", "unvalidated");
        cy.get("#ti2_input").type("q").blur();
        shows("#answer1_button", "unvalidated");
        cy.get("#ti2_input").type("{backspace}").blur();
        shows("#answer1_button", "unvalidated");

        cy.log("The other order is correct too");
        cy.get("#ti1_input").clear().type("snow");
        cy.get("#ti2_input").clear().type("rain").blur();
        cy.get("#answer1_button").click();
        shows("#answer1_button", "correct");

        cy.log("One right word is half credit");
        cy.get("#ti2_input").clear().type("hail").blur();
        cy.get("#answer1_button").click();
        shows("#answer1_button", "partialcorrect");
        cy.get("#answer1_button").should("contain.text", "50% Correct");

        cy.log("None right is incorrect");
        cy.get("#ti1_input").clear().type("sleet").blur();
        cy.get("#answer1_button").click();
        shows("#answer1_button", "incorrect");
    });
});

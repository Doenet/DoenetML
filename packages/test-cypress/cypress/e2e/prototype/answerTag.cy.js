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
 * - Auto submit and the submit label without correctness: these are
 *   flags of the host, family 7.
 * - Reload: family 7 (host). The pending cases are `it.skip` in the
 *   original.
 */

import { knownFailure, loadPrototype, openInlineChoiceMenu } from "./prototype";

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

    /**
     * One answer of each kind of input, as the attempts and disable cases
     * write them: `doenetML(name, attrs)` is the answer, `enter(name,
     * correct)` enters a correct or an incorrect response and submits it,
     * and `field(name)` is what the reader types into or picks.
     */
    const kinds = {
        math: {
            doenetML: (name, attrs) =>
                `<answer name="${name}" ${attrs}>x</answer>`,
            enter: (name, correct) =>
                cy
                    .get(`#${name} textarea`)
                    .type(`{end}{backspace}${correct ? "x" : "y"}{enter}`, {
                        force: true,
                    }),
            field: (name) => `#${name} textarea`,
        },
        text: {
            doenetML: (name, attrs) =>
                `<answer name="${name}" type="text" ${attrs}>hello</answer>`,
            enter: (name, correct) =>
                cy
                    .get(`#${name} input`)
                    .clear()
                    .type(`${correct ? "hello" : "bye"}{enter}`),
            field: (name) => `#${name} input`,
        },
        choice: {
            doenetML: (name, attrs) => `<answer name="${name}" ${attrs}>
    <choiceInput>
      <choice credit="1">yes</choice>
      <choice>no</choice>
    </choiceInput>
  </answer>`,
            enter: (name, correct) => {
                cy.get(`#${name} label`)
                    .contains(correct ? "yes" : "no")
                    .click();
                cy.get(`#${name} button.check-work`).click();
            },
            field: (name) => `#${name} input`,
        },
        inlineChoice: {
            doenetML: (name, attrs) => `<answer name="${name}" ${attrs}>
    <choiceInput inline>
      <choice credit="1">yes</choice>
      <choice>no</choice>
    </choiceInput>
  </answer>`,
            enter: (name, correct) => {
                cy.get(`#${name} .custom-select`).click();
                openInlineChoiceMenu()
                    .contains(correct ? "yes" : "no")
                    .click({ force: true });
                cy.get(`#${name} button.check-work`).click();
            },
            field: (name) => `#${name} input`,
        },
        boolean: {
            doenetML: (name, attrs) =>
                `<answer name="${name}" type="boolean" ${attrs}>true</answer>`,
            enter: (name, correct) => {
                if (correct) {
                    cy.get(`#${name} input[type=checkbox]`).check({
                        force: true,
                    });
                } else {
                    cy.get(`#${name} input[type=checkbox]`).uncheck({
                        force: true,
                    });
                }
                cy.get(`#${name} button.check-work`).click();
            },
            field: (name) => `#${name} input[type=checkbox]`,
        },
    };

    // A choice input draws the answer's disabled state; the other inputs
    // don't yet.
    const drawsDisabled = new Set(["choice", "inlineChoice"]);
    /** An `it`, or a known failure of `issue` for the kinds not yet drawn. */
    const testOf = (kind, issue, reason) =>
        drawsDisabled.has(kind)
            ? it
            : (title, fn) => knownFailure(issue, reason, title, fn);

    for (const [kind, { doenetML, enter, field }] of Object.entries(kinds)) {
        testOf(
            kind,
            "#3305",
            "an answer out of attempts doesn't disable its input and button",
        )(`maximum number of attempts, ${kind}`, () => {
            loadPrototype(`
  <text name="a">a</text>
  <p>${doenetML("free", "")}</p>
  <p>${doenetML("two", 'maxNumAttempts="2"')}</p>
  <p>${doenetML("twoFull", 'maxNumAttempts="2" forceFullCheckWorkButton')}</p>
  `);
            cy.get("#a").should("have.text", "a"); // loaded

            for (const name of ["free", "two", "twoFull"]) {
                // An incorrect response first, so that the boolean's is a
                // change.
                enter(name, true);
                shows(`#${name} button.check-work`, "correct");
                enter(name, false);
                shows(`#${name} button.check-work`, "incorrect");
            }

            cy.log("Two attempts used: the input and its button are disabled");
            for (const name of ["two", "twoFull"]) {
                cy.get(field(name)).should("be.disabled");
                cy.get(`#${name} button.check-work`).should("be.disabled");
            }
            cy.get(field("free")).should("not.be.disabled");
            enter("free", true);
            shows("#free button.check-work", "correct");
            shows("#two button.check-work", "incorrect");
        });

        testOf(
            kind,
            "#2991",
            "an answer has no disableAfterCorrect on the cells core",
        )(`disable after correct, ${kind}`, () => {
            loadPrototype(`
  <text name="a">a</text>
  <p>${doenetML("free", "")}</p>
  <p>${doenetML("once", "disableAfterCorrect")}</p>
  <p>${doenetML("onceFull", "disableAfterCorrect forceFullCheckWorkButton")}</p>
  `);
            cy.get("#a").should("have.text", "a"); // loaded

            for (const name of ["free", "once", "onceFull"]) {
                enter(name, false);
                shows(`#${name} button.check-work`, "incorrect");
            }

            cy.log("An incorrect response leaves them enabled");
            for (const name of ["once", "onceFull"]) {
                cy.get(field(name)).should("not.be.disabled");
            }

            for (const name of ["free", "once", "onceFull"]) {
                enter(name, true);
                shows(`#${name} button.check-work`, "correct");
            }

            cy.log("Correct: disabled, but the plain answer is not");
            for (const name of ["once", "onceFull"]) {
                cy.get(field(name)).should("be.disabled");
                cy.get(`#${name} button.check-work`).should("be.disabled");
            }
            cy.get(field("free")).should("not.be.disabled");
            enter("free", false);
            shows("#free button.check-work", "incorrect");
            shows("#once button.check-work", "correct");
        });
    }

    it("disable after correct, depends on external", () => {
        loadPrototype(`
  <p>Enter x: <mathInput name="mi" /></p>
  <p>Correct if x is <mathInput name="target" prefill="x" /></p>
  <p><answer name="ans" disableAfterCorrect>
    <award><when>$mi = $target</when></award>
  </answer></p>
  `);

        cy.get("#mi textarea").type("y{enter}", { force: true });
        cy.get("#ans_button").click();
        shows("#ans_button", "incorrect");

        cy.log("Changing what is correct makes the response correct");
        cy.get("#target textarea").type("{end}{backspace}y{enter}", {
            force: true,
        });
        shows("#ans_button", "unvalidated");
        cy.get("#ans_button").click();
        shows("#ans_button", "correct");
        cy.get("#ans_button").should("be.disabled");
    });

    knownFailure(
        "#2991",
        "an answer has no inline on the cells core",
        "inline and block answers with choices",
        () => {
            loadPrototype(`
      <text name="a">a</text>
      <answer inline name="answer1">
        <choiceInput shuffleOrder>
        <choice credit="0.5">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
        </choiceInput>
      </answer>
      <answer name="answer2">
        <choiceInput shuffleOrder>
        <choice credit="0.5">cat</choice>
        <choice credit="1">dog</choice>
        <choice>monkey</choice>
        </choiceInput>
      </answer>
  `);

            cy.get("#a").should("have.text", "a"); // loaded
            const inlineButton = "#answer1 button.check-work";
            const blockButton = "#answer2 button.check-work";

            cy.log("the inline answer is a menu");
            cy.get("#answer1 input").should("be.visible");
            shows(inlineButton, "unvalidated");
            cy.get("#answer1 .custom-select").click();
            openInlineChoiceMenu().contains("dog").click({ force: true });
            shows(inlineButton, "unvalidated");
            cy.get(inlineButton).click();
            shows(inlineButton, "correct");

            cy.log("the block answer is a list of choices");
            cy.get("#answer2 input[type=radio]").should("have.length", 3);
            shows(blockButton, "unvalidated");
            cy.get("#answer2 label").contains("cat").click();
            shows(blockButton, "unvalidated");
            cy.get(blockButton).click();
            shows(blockButton, "partialcorrect");
            cy.get(blockButton).should("contain.text", "50% Correct");
            shows(inlineButton, "correct");

            cy.log("Picking another choice turns the button back");
            cy.get("#answer2 label").contains("dog").click();
            shows(blockButton, "unvalidated");
            cy.get(blockButton).click();
            shows(blockButton, "correct");
        },
    );

    it("submit label", () => {
        loadPrototype(`
  <text name="a">a</text>
  <p><answer name="ans1" forceFullCheckWorkButton>x</answer></p>
  <p><answer name="ans2" forceFullCheckWorkButton submitLabel="Hit it!">x</answer></p>
  <p><answer name="ans3" forceFullCheckWorkButton submitLabelNoCorrectness="Guess">x</answer></p>
  <p><answer name="ans4" forceFullCheckWorkButton submitLabel="Hit it!" submitLabelNoCorrectness="Guess">x</answer></p>
  `);

        cy.get("#a").should("have.text", "a"); // loaded

        // One `submitLabel`, used whether or not correctness is shown;
        // `submitLabelNoCorrectness` is read as it (#349).
        cy.get("#ans1 button").should("contain.text", "Check Work");
        cy.get("#ans2 button").should("contain.text", "Hit it!");
        cy.get("#ans3 button").should("contain.text", "Guess");
        cy.get("#ans4 button").should("contain.text", "Hit it!");

        for (const name of ["ans1", "ans2", "ans3", "ans4"]) {
            cy.get(`#${name} textarea`).type("x{enter}", { force: true });
            cy.get(`#${name} button`).should("contain.text", "Correct");
        }
    });

    it("submit label, choiceInput", () => {
        loadPrototype(`
  <text name="a">a</text>
  <p><answer name="ans1">
    <choiceInput name="choiceInput1">
      <choice credit="1">yes</choice>
      <choice>no</choice>
    </choiceInput>
  </answer></p>
  <p><answer name="ans2" submitLabel="Hit it!">
    <choiceInput name="choiceInput2">
      <choice credit="1">yes</choice>
      <choice>no</choice>
    </choiceInput>
  </answer></p>
  <p><answer name="ans3" submitLabelNoCorrectness="Guess">
    <choiceInput name="choiceInput3">
      <choice credit="1">yes</choice>
      <choice>no</choice>
    </choiceInput>
  </answer></p>
  <p><answer name="ans4" submitLabel="Hit it!" submitLabelNoCorrectness="Guess">
    <choiceInput name="choiceInput4">
      <choice credit="1">yes</choice>
      <choice>no</choice>
    </choiceInput>
  </answer></p>
  `);

        cy.get("#a").should("have.text", "a"); // loaded

        cy.get("#choiceInput1_button").should("contain.text", "Check Work");
        cy.get("#choiceInput2_button").should("contain.text", "Hit it!");
        cy.get("#choiceInput3_button").should("contain.text", "Guess");
        cy.get("#choiceInput4_button").should("contain.text", "Hit it!");

        for (const n of [1, 2, 3, 4]) {
            cy.get(`#choiceInput${n}`).contains("yes").click();
            cy.get(`#choiceInput${n}_button`).click();
            cy.get(`#choiceInput${n}_button`).should("contain.text", "Correct");
        }
    });

    knownFailure(
        "#3760",
        "creditByAttempt and disableWrongChoices are unsupported on the cells core",
        "credit factor by attempt and disable wrong choices",
        () => {
            loadPrototype(`
  <p><answer name="answer1" inline creditByAttempt="1 0.6 0.4" disableWrongChoices>
    <choiceInput name="choiceInput1">
      <choice credit="1">A</choice>
      <choice>B</choice>
      <choice>C</choice>
      <choice>D</choice>
    </choiceInput>
  </answer></p>
  <p><answer name="answer2" inline creditByAttempt="1 0.6 0.4" disableWrongChoices forceFullCheckWorkButton>
    <choiceInput name="choiceInput2">
      <choice credit="1">A</choice>
      <choice>B</choice>
      <choice>C</choice>
      <choice>D</choice>
    </choiceInput>
  </answer></p>
  `);

            const buttons = [
                "#choiceInput1_button",
                "#answer2 button.check-work",
            ];
            const submit = (choice) => {
                for (const n of [1, 2]) {
                    cy.get(`#choiceInput${n}`).click();
                    openInlineChoiceMenu()
                        .contains(choice)
                        .click({ force: true });
                }
                for (const button of buttons) {
                    cy.get(button).click();
                }
            };
            const maxCredit = (percent) => {
                for (const n of [1, 2]) {
                    cy.get(`#answer${n}`).should(
                        "contain.text",
                        `Max credit available: ${percent}%`,
                    );
                }
            };
            const disabled = (choices) => {
                for (const n of [1, 2]) {
                    cy.get(`#choiceInput${n}`).click();
                    for (const choice of choices) {
                        openInlineChoiceMenu()
                            .contains(choice)
                            .closest('[role="option"]')
                            .should("have.attr", "aria-disabled", "true");
                    }
                    cy.get(`#choiceInput${n}`).click();
                }
            };

            maxCredit(100);

            cy.log("Submit correct answers");
            submit("A");
            buttons.forEach((button) => shows(button, "correct"));
            maxCredit(100);

            cy.log("Submit incorrect answers");
            submit("B");
            buttons.forEach((button) => shows(button, "incorrect"));
            maxCredit(60);
            disabled(["B"]);

            cy.log("Submit correct answers for reduced credit");
            submit("A");
            buttons.forEach((button) =>
                cy.get(button).should("contain.text", "60% Credit"),
            );
            maxCredit(60);
            disabled(["B"]);

            cy.log("Submit second incorrect answers");
            submit("D");
            buttons.forEach((button) => shows(button, "incorrect"));
            maxCredit(40);
            disabled(["B", "D"]);

            cy.log("Submit correct answers for further reduced credit");
            submit("A");
            buttons.forEach((button) =>
                cy.get(button).should("contain.text", "40% Credit"),
            );
            maxCredit(40);

            cy.log("Submit third incorrect answers: credit can't fall further");
            submit("C");
            buttons.forEach((button) => shows(button, "incorrect"));
            maxCredit(40);
            disabled(["B", "C", "D"]);
        },
    );

    it("does nothing when clicking or pressing enter after validation", () => {
        loadPrototype(`
        <text name="a">a</text>
        <p>
            <answer name="answerClickValidated" symbolicEquality expandOnCompare>
                <mathInput name="miClickValidated" prefill="x+1" />
                <math>x+1</math>
            </answer>
        </p>
        <p>
            <answer name="answerEnterValidated" symbolicEquality expandOnCompare>
                <mathInput name="miEnterValidated" prefill="y+2" />
                <math>y+2</math>
            </answer>
        </p>
        `);

        cy.get("#a").should("have.text", "a");

        const clickButton = "#miClickValidated_button";
        const enterButton = "#miEnterValidated_button";
        const enterTextarea = "#miEnterValidated textarea";

        shows(clickButton, "unvalidated");
        cy.get(clickButton).click();
        shows(clickButton, "correct");
        cy.get(clickButton).should("not.have.attr", "aria-disabled");

        cy.get(clickButton).click();
        cy.wait(800);
        shows(clickButton, "correct");
        cy.get(clickButton).should("not.contain.text", "Checking");
        cy.get(clickButton).should("not.have.attr", "aria-disabled");

        shows(enterButton, "unvalidated");
        cy.get(enterTextarea).focus().type("{enter}", { force: true });
        shows(enterButton, "correct");
        cy.get(enterButton).should("not.have.attr", "aria-disabled");

        cy.get(enterTextarea).focus().type("{enter}", { force: true });
        cy.wait(800);
        shows(enterButton, "correct");
        cy.get(enterButton).should("not.contain.text", "Checking");
        cy.get(enterButton).should("not.have.attr", "aria-disabled");
    });
});

/**
 * `tagSpecific/problem.cy.js`, the section- and document-wide check work
 * cases, ported to the prototype viewer on the cells core (#2934, family 2
 * of `doenetml-prototype/docs/cypress-specs.md`). Elements are found by
 * author name (#3352). An input an answer makes for itself is found inside
 * its answer, `#twox textarea`, and its button as `#twox button.check-work`;
 * a section's button is `#theProblem_button`. A button's verdict is read
 * from its class, as in `answerTag.cy.js`.
 *
 * Not ported here, each with its reason:
 * - "maintain state while reloading problem": family 7 (host).
 * - The list numbering and alignment cases: family 6 (layout).
 * - The submit label without correctness: a flag of the host, family 7.
 */
import { knownFailure, loadPrototype } from "./prototype";

function shows(selector, kind) {
    cy.get(selector).should("have.class", `check-work-${kind}`);
}

/** The four answers every check-work case here holds. */
const answers = `
        <p>2x: <answer name="twox">2x</answer></p>

        <p>hello: <answer type="text" name="hello">hello</answer></p>

        <p>banana:
        <answer name="fruit">
          <choiceInput shuffleOrder name="fruitInput">
            <choice credit="1">banana</choice>
            <choice>apple</choice>
            <choice>orange</choice>
          </choiceInput>
        </answer>
        </p>

        <p>Numbers that add to 3: <mathInput name="n1" /> <mathInput name="n2" />
        <answer name="sum3">
          <award referencesAreResponses="$n1 $n2">
            <when>$n1+$n2=3</when>
          </award>
        </answer></p>`;

const twox = "#twox textarea";
const twoxButton = "#twox button.check-work";
const hello = "#hello input";
const helloButton = "#hello button.check-work";

/** Answer all four correctly, each by its own button. */
function answerEach() {
    shows(twoxButton, "unvalidated");
    cy.get(twox).type("2x{enter}", { force: true });
    shows(twoxButton, "correct");

    shows(helloButton, "unvalidated");
    cy.get(hello).type("hello{enter}");
    shows(helloButton, "correct");

    shows("#fruitInput_button", "unvalidated");
    cy.get("#fruitInput").contains("banana").click();
    cy.get("#fruitInput_button").click();
    shows("#fruitInput_button", "correct");

    shows("#sum3_button", "unvalidated");
    cy.get("#n1 textarea").type("2{enter}", { force: true });
    cy.get("#n2 textarea").type("1{enter}", { force: true });
    shows("#sum3_button", "unvalidated");
    cy.get("#sum3_button").click();
    shows("#sum3_button", "correct");
}

/** With the section's button `button` in charge: the answers' own buttons
 * are gone, and two wrong answers bring it to 50%. */
function checkBySection(button) {
    cy.get(twoxButton).should("not.exist");
    cy.get(helloButton).should("not.exist");
    cy.get("#fruitInput_button").should("not.exist");
    cy.get("#sum3_button").should("not.exist");

    // DoenetViewer's button shows the answers' verdict at once; the cells
    // core's waits for the section's own submission: its own known failure
    // below (#3973).
    shows(button, "unvalidated");
    cy.get(button).click();
    shows(button, "correct");

    cy.get(twox).type("{end}{backspace}y{enter}", { force: true });
    cy.get(twoxButton).should("not.exist");
    shows(button, "unvalidated");
    cy.get(button).click();
    cy.get(button).should("contain.text", "75% Correct");

    cy.get(hello).type("2{enter}");
    cy.get(helloButton).should("not.exist");
    cy.get(button).should("be.visible");
    cy.get(button).click();
    cy.get(button).should("contain.text", "50% Correct");
}

/** Back to each answer's own button: each shows its own verdict. */
function checkEachAgain(button) {
    shows(twoxButton, "incorrect");
    shows(helloButton, "incorrect");
    shows("#fruitInput_button", "correct");
    shows("#sum3_button", "correct");
    // The section's button stays on the cells core: its own known failure
    // below (#3973).
}

describe("Prototype problem tag Tests", { tags: ["@group2"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("section wide check work in problem", () => {
        loadPrototype(`
        <p>Section wide check work: <booleanInput name="swcw" /></p>
        <problem sectionWideCheckWork="$swcw" name="theProblem">
        <title>Problem 1</title>
        ${answers}
        </problem>
    `);

        cy.get("#swcw_input").should("not.be.checked");
        cy.get("#theProblem_button").should("not.exist");
        answerEach();

        cy.log("switch to section wide check work");
        cy.get("#swcw_input").click({ force: true });
        cy.get("#swcw_input").should("be.checked");
        checkBySection("#theProblem_button");

        cy.log("turn off section wide check work");
        cy.get("#swcw_input").click({ force: true });
        cy.get("#swcw_input").should("not.be.checked");
        checkEachAgain("#theProblem_button");
    });

    it("section wide check work in section", () => {
        loadPrototype(`
        <p>Section wide check work: <booleanInput name="swcw" /></p>
        <section aggregateScores sectionWideCheckWork="$swcw" name="theProblem">
        <title>Problem 1</title>
        ${answers}
        </section>
    `);

        cy.get("#swcw_input").should("not.be.checked");
        cy.get("#theProblem_button").should("not.exist");
        answerEach();

        cy.get("#swcw_input").click({ force: true });
        cy.get("#swcw_input").should("be.checked");
        checkBySection("#theProblem_button");

        cy.get("#swcw_input").click({ force: true });
        checkEachAgain("#theProblem_button");
    });

    it("document wide check work", () => {
        loadPrototype(`
        <document documentWideCheckWork="$dwcw" name="theDocument">
        <title>The problem</title>
        <p>Document wide check work: <booleanInput name="dwcw" /></p>
        ${answers}
        </document>
    `);

        cy.get("#dwcw_input").should("not.be.checked");
        cy.get("#theDocument_button").should("not.exist");
        answerEach();

        cy.get("#dwcw_input").click({ force: true });
        cy.get("#dwcw_input").should("be.checked");
        checkBySection("#theDocument_button");

        cy.get("#dwcw_input").click({ force: true });
        checkEachAgain("#theDocument_button");
    });

    it("section wide check work with maxNumAttempts disables answers when exhausted", () => {
        loadPrototype(`
        <problem sectionWideCheckWork maxNumAttempts="2" name="theProblem">
        <title>Problem 1</title>
        <p>2x: <answer name="twox">2x</answer></p>
        <p>3x: <answer name="threex">3x</answer></p>
      </problem>
    `);

        const button = "#theProblem_button";
        shows(button, "unvalidated");
        cy.get(button).should("not.be.disabled");

        cy.log("A first submission leaves one attempt");
        cy.get(twox).type("y{enter}", { force: true });
        cy.get("#threex textarea").type("y{enter}", { force: true });
        cy.get(button).click();
        shows(button, "incorrect");
        cy.get(button).should("not.be.disabled");

        cy.log("A change, submitted, uses the last attempt");
        cy.get(twox).type("{backspace}z{enter}", { force: true });
        shows(button, "unvalidated");
        cy.get(button).click();
        cy.get(button).should("be.disabled");
        cy.get("[data-test=attempts-remaining]").should(
            "contain.text",
            "no attempts remaining",
        );
    });

    knownFailure(
        "#3305",
        "an answer out of attempts doesn't disable its input",
        "section wide check work out of attempts disables the answers' inputs",
        () => {
            loadPrototype(`
        <problem sectionWideCheckWork maxNumAttempts="1" name="theProblem">
        <p>2x: <answer name="twox">2x</answer></p>
        <p>3x: <answer name="threex">3x</answer></p>
      </problem>
    `);

            cy.get(twox).type("y{enter}", { force: true });
            cy.get("#theProblem_button").click();
            cy.get("#theProblem_button").should("be.disabled");
            cy.get(twox).should("be.disabled");
            cy.get("#threex textarea").should("be.disabled");
        },
    );

    knownFailure(
        "#3973",
        "turned off, the section's check-work button stays",
        "section wide check work turned off takes the section's button away",
        () => {
            loadPrototype(`
        <p>Section wide check work: <booleanInput name="swcw" /></p>
        <problem sectionWideCheckWork="$swcw" name="theProblem">
        <p>2x: <answer name="twox">2x</answer></p>
        </problem>
    `);

            cy.get("#theProblem_button").should("not.exist");
            cy.get("#swcw_input").click({ force: true });
            shows("#theProblem_button", "unvalidated");
            cy.get(twoxButton).should("not.exist");
            cy.get("#swcw_input").click({ force: true });
            shows(twoxButton, "unvalidated");
            cy.get("#theProblem_button").should("not.exist");
        },
    );

    knownFailure(
        "#3973",
        "turned on, the section's button shows Check Work until it is pressed",
        "section wide check work turned on shows the verdict of answers already checked",
        () => {
            loadPrototype(`
        <p>Section wide check work: <booleanInput name="swcw" /></p>
        <problem sectionWideCheckWork="$swcw" name="theProblem">
        <title>Problem 1</title>
        ${answers}
        </problem>
    `);

            answerEach();
            cy.get("#swcw_input").click({ force: true });
            cy.get(twoxButton).should("not.exist");
            shows("#theProblem_button", "correct");
        },
    );

    knownFailure(
        "#3973",
        "pressing a checked section's button again uses an attempt",
        "pressing a section's checked button again submits nothing more",
        () => {
            loadPrototype(`
        <problem sectionWideCheckWork maxNumAttempts="2" name="theProblem">
        <p>2x: <answer name="twox">2x</answer></p>
        <p>3x: <answer name="threex">3x</answer></p>
      </problem>
    `);

            const button = "#theProblem_button";
            cy.get(twox).type("y{enter}", { force: true });
            cy.get("#threex textarea").type("y{enter}", { force: true });
            cy.get(button).click();
            shows(button, "incorrect");
            cy.get("[data-test=attempts-remaining]").should(
                "contain.text",
                "1 attempt remaining",
            );

            cy.get(button).click();
            cy.wait(500);
            shows(button, "incorrect");
            cy.get("[data-test=attempts-remaining]").should(
                "contain.text",
                "1 attempt remaining",
            );
            cy.get(button).should("not.be.disabled");
        },
    );

    it("section wide check work shows the attempts remaining", () => {
        loadPrototype(`
        <problem sectionWideCheckWork maxNumAttempts="2" name="theProblem">
        <p>2x: <answer name="twox">2x</answer></p>
      </problem>
    `);

        cy.get("[data-test=attempts-remaining]").should(
            "contain.text",
            "2 attempts remaining",
        );
        cy.get(twox).type("y{enter}", { force: true });
        cy.get("#theProblem_button").click();
        cy.get("[data-test=attempts-remaining]").should(
            "contain.text",
            "1 attempt remaining",
        );
        cy.get(twox).type("{backspace}z{enter}", { force: true });
        cy.get("#theProblem_button").click();
        cy.get("[data-test=attempts-remaining]").should(
            "contain.text",
            "no attempts remaining",
        );
    });

    it("section wide check work buttons render for ordered and unordered lists", () => {
        loadPrototype(`
        <ol name="ordered" sectionWideCheckWork>
          <li>1: <answer name="orderedAnswer">1</answer></li>
        </ol>
        <ul name="unordered" sectionWideCheckWork>
          <li>2: <answer name="unorderedAnswer">2</answer></li>
        </ul>
    `);

        shows("#ordered_button", "unvalidated");
        shows("#unordered_button", "unvalidated");

        cy.get("#orderedAnswer textarea").type("1{enter}", { force: true });
        cy.get("#ordered_button").click();
        shows("#ordered_button", "correct");

        cy.get("#unorderedAnswer textarea").type("2{enter}", { force: true });
        cy.get("#unordered_button").click();
        shows("#unordered_button", "correct");
    });

    it("outer section wide check work supersedes inner section", () => {
        loadPrototype(`
        <p>Section wide check work: <booleanInput name="swcw" /></p>
        <section aggregateScores sectionWideCheckWork="$swcw" name="theProblem">
        <title>Problem 1</title>

        <p>2x: <answer name="twox">2x</answer></p>

        <p>hello: <answer type="text" name="hello">hello</answer></p>

        <subsection aggregateScores sectionWideCheckWork name="subProblem">
          <title>Sub problem a</title>
          <p>banana:
          <answer name="fruit">
            <choiceInput shuffleOrder name="fruitInput">
              <choice credit="1">banana</choice>
              <choice>apple</choice>
              <choice>orange</choice>
            </choiceInput>
          </answer>
          </p>

          <p>Numbers that add to 3: <mathInput name="n1" /> <mathInput name="n2" />
          <answer name="sum3">
            <award referencesAreResponses="$n1 $n2">
              <when>$n1+$n2=3</when>
            </award>
          </answer></p>
        </subsection>

      </section>
    `);

        cy.get("#swcw_input").should("not.be.checked");
        cy.get("#theProblem_button").should("not.exist");

        shows(twoxButton, "unvalidated");
        cy.get(twox).type("2x{enter}", { force: true });
        shows(twoxButton, "correct");
        shows(helloButton, "unvalidated");
        cy.get(hello).type("hello{enter}");
        shows(helloButton, "correct");

        cy.log("The subsection checks its own two answers");
        cy.get("#fruitInput_button").should("not.exist");
        cy.get("#sum3_button").should("not.exist");
        shows("#subProblem_button", "unvalidated");
        cy.get("#fruitInput").contains("banana").click();
        cy.get("#subProblem_button").click();
        cy.get("#subProblem_button").should("contain.text", "50% Correct");

        cy.get("#n1 textarea").type("2{enter}", { force: true });
        cy.get("#n2 textarea").type("1{enter}", { force: true });
        shows("#subProblem_button", "unvalidated");
        cy.get("#subProblem_button").click();
        shows("#subProblem_button", "correct");

        cy.log("switch to section wide check work");
        cy.get("#swcw_input").click({ force: true });
        cy.get("#swcw_input").should("be.checked");
        cy.get(twoxButton).should("not.exist");
        cy.get(helloButton).should("not.exist");
        cy.get("#subProblem_button").should("not.exist");
        cy.get("#theProblem_button").click();
        shows("#theProblem_button", "correct");

        cy.get(twox).type("{end}{backspace}y{enter}", { force: true });
        shows("#theProblem_button", "unvalidated");
        cy.get("#theProblem_button").click();
        cy.get("#theProblem_button").should("contain.text", "67% Correct");

        cy.get(hello).type("2{enter}");
        shows("#theProblem_button", "unvalidated");
        cy.get("#theProblem_button").click();
        cy.get("#theProblem_button").should("contain.text", "33% Correct");

        cy.log("turn off section wide check work");
        cy.get("#swcw_input").click({ force: true });
        cy.get("#swcw_input").should("not.be.checked");
        shows(twoxButton, "incorrect");
        shows(helloButton, "incorrect");
        cy.get("#fruitInput_button").should("not.exist");
        cy.get("#sum3_button").should("not.exist");
        shows("#subProblem_button", "correct");
    });

    it("section wide check work, submit label", () => {
        loadPrototype(`
      <text name="a">a</text>
      <problem sectionWideCheckWork name="prob1">
        <answer name="ans1">x</answer>
      </problem>
      <problem sectionWideCheckWork name="prob2" submitLabel="Hit it!">
        <answer name="ans2">x</answer>
      </problem>
      <problem sectionWideCheckWork name="prob3" submitLabelNoCorrectness="Guess">
        <answer name="ans3">x</answer>
      </problem>
      <problem sectionWideCheckWork name="prob4" submitLabel="Hit it!" submitLabelNoCorrectness="Guess">
        <answer name="ans4">x</answer>
      </problem>
    `);

        cy.get("#a").should("have.text", "a"); // loaded

        cy.get("#prob1_button").should("contain.text", "Check Work");
        cy.get("#prob2_button").should("contain.text", "Hit it!");
        cy.get("#prob3_button").should("contain.text", "Guess");
        cy.get("#prob4_button").should("contain.text", "Hit it!");

        for (const n of [1, 2, 3, 4]) {
            cy.get(`#ans${n} textarea`).type("x{enter}", { force: true });
            cy.get(`#prob${n}_button`).click();
            shows(`#prob${n}_button`, "correct");
        }
    });

    it("document wide check work, submit label", () => {
        loadPrototype(`
      <document documentWideCheckWork submitLabel="Hit it!" name="doc">
      <text name="a">a</text>
      <answer name="ans1">x</answer>
      </document>
    `);

        cy.get("#a").should("have.text", "a"); // loaded
        cy.get("#doc_button").should("contain.text", "Hit it!");
        cy.get("#ans1 textarea").type("x{enter}", { force: true });
        cy.get("#doc_button").click();
        shows("#doc_button", "correct");
    });
});

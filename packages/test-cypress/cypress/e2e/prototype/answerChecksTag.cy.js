/**
 * More of `tagSpecific/answer.cy.js`, ported to the prototype viewer on the
 * cells core (#2934, family 2 of `doenetml-prototype/docs/cypress-specs.md`):
 * the cases whose selectors already name what they read (`#ans1_button`,
 * `#mi textarea`), so they run as written, loaded into the prototype. A
 * case that fails for a recorded reason is a known failure naming its issue.
 */
import { toMathJaxString } from "../../../src/util/mathDisplay";
import { knownFailure, loadPrototype, openInlineChoiceMenu } from "./prototype";

const getOpenInlineChoiceMenu = openInlineChoiceMenu;

describe("Prototype answer checks Tests", { tags: ["@group2"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    knownFailure(
        "#2928",
        "a keystroke in a math input turns the button back to Check Work only once entered",
        "submit buttons with two answer blanks",
        () => {
            loadPrototype(`
  <p>Enter values that sum to <m>3x</m>: <mathInput name="mi1"/> <mathInput name="mi2" />
  <answer name="answer1">
  <award><when><math><math isResponse extend="$mi1" />+<math isResponse extend="$mi2" /></math> = <math>3x</math></when></award>
  <award credit="0.5"><when><math>$mi1+$mi2</math> = <math>3</math></when></award>
  </answer></p>

  `);

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Enter correct answer");
            cy.get("#mi1" + " textarea").type(`x+y`, {
                force: true,
            });
            cy.get("#mi2" + " textarea").type(`2x-y`, {
                force: true,
            });

            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "2x−y",
            );

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#mi2" + " textarea").blur();
            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "Correct");

            cy.log("Type letter in input1");
            cy.get("#mi1" + " textarea").type("{end}z", {
                force: true,
            });

            cy.get("#mi1" + " .mq-editable-field").should(
                "contain.text",
                "x+yz",
            );

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Delete letter (no longer goes back to saying correct)");
            cy.get("#mi1" + " textarea").type("{end}{backspace}", {
                force: true,
            });

            cy.get("#mi1" + " .mq-editable-field").should(
                "not.contain.text",
                "x+yz",
            );

            cy.get("#mi1" + " .mq-editable-field").should(
                "contain.text",
                "x+y",
            );

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Type letter in input2");
            cy.get("#mi1" + " textarea").blur();
            cy.get("#mi2" + " textarea").type("{end}q", {
                force: true,
            });

            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "2x−yq",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Delete letter (no longer goes back to saying correct)");
            cy.get("#mi2" + " textarea").type("{end}{backspace}", {
                force: true,
            });

            cy.get("#mi2" + " .mq-editable-field").should(
                "not.contain.text",
                "2x−yq",
            );
            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "2x−y",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "Correct");

            cy.log("Type letter in input1");
            cy.get("#mi1" + " textarea").type("{end}z", {
                force: true,
            });
            cy.get("#mi1" + " .mq-editable-field").should(
                "contain.text",
                "x+yz",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Type letter in input2");
            cy.get("#mi1" + " textarea").blur();
            cy.get("#mi2" + " textarea").type("{end}q", {
                force: true,
            });

            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "2x−yq",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Delete letter in input1");
            cy.get("#mi1" + " textarea").type("{end}{backspace}", {
                force: true,
            });
            cy.get("#mi1" + " .mq-editable-field").should(
                "not.contain.text",
                "x+yz",
            );
            cy.get("#mi1" + " .mq-editable-field").should(
                "contain.text",
                "x+y",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log(
                "Don't go back to saying correct if return to previous answer",
            );
            cy.get("#mi1" + " textarea").blur();
            cy.get("#mi2" + " textarea")
                .type("{end}{backspace}", { force: true })
                .blur();

            cy.get("#mi2" + " .mq-editable-field").should(
                "not.contain.text",
                "2x−yq",
            );
            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "2x−y",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "Correct");

            cy.log("Enter partially correct answer");
            cy.get("#mi1" + " textarea")
                .type(`{ctrl+home}{shift+end}{backspace}x`, { force: true })
                .blur();
            cy.get("#mi2" + " textarea")
                .type(`{ctrl+home}{shift+end}{backspace}3-x`, { force: true })
                .blur();

            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "3−x",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "50% Correct");

            cy.log("Delete letter in input1");
            cy.get("#mi1" + " textarea").type("{end}{backspace}", {
                force: true,
            });
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log(
                "Add letter back (no longer goes back to saying partially correct)",
            );
            cy.get("#mi1" + " textarea").type("{end}x", {
                force: true,
            });

            cy.get("#mi1" + " .mq-editable-field").should("contain.text", "x");
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "50% Correct");

            cy.log("Enter incorrect answer");
            cy.get("#mi1" + " textarea")
                .type(`{end}{backspace}y`, { force: true })
                .blur();
            cy.get("#mi1" + " .mq-editable-field").should("contain.text", "y");
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").type("{enter}", { force: true });
            cy.get("#answer1_button").should("contain.text", "Incorrect");

            cy.log("Delete letter in input2");
            cy.get("#mi2" + " textarea").type("{end}{backspace}", {
                force: true,
            });

            cy.get("#mi2" + " .mq-editable-field").should(
                "not.contain.text",
                "3−x",
            );
            cy.get("#mi2" + " .mq-editable-field").should("contain.text", "3−");
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Add letter back (no longer goes back to saying incorrect)");
            cy.get("#mi2" + " textarea").type("{end}x", {
                force: true,
            });
            cy.get("#mi2" + " .mq-editable-field").should(
                "contain.text",
                "3−x",
            );
            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").type("{enter}", { force: true });
            cy.get("#answer1_button").should("contain.text", "Incorrect");
        },
    );

    knownFailure(
        "#2928",
        "a keystroke in a math input turns the button back to Check Work only once entered",
        "submit button with external inputs",
        () => {
            loadPrototype(`
    <text name="a">a</text>
    <p>Favorite variable: <mathInput name="var" prefill="x"/></p>
    <p>Second favorite variable: <mathInput name="var2" prefill="y"/></p>
    <p>Enter variable:
    <answer>
      <mathInput name="ans"/>
      <award><when><math extend="$ans" isResponse /> = $var</when></award>
      <award credit="0.5"><when>$ans = $var2</when></award>
    </answer>
    </p>
  `);

            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Type correct answer in");
            cy.get("#ans" + " textarea").type(`x`, { force: true });
            cy.get("#ans" + " .mq-editable-field").should("contain.text", "x");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button").should("contain.text", "Correct");

            cy.log("Change correct answer");
            cy.get("#var" + " textarea").type(`{end}{backspace}u{enter}`, {
                force: true,
            });
            cy.get("#var" + " .mq-editable-field").should("contain.text", "u");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button").should("contain.text", "Incorrect");

            cy.log("Change to new correct answer");
            cy.get("#ans" + " textarea").type(`{end}{backspace}u`, {
                force: true,
            });
            cy.get("#ans" + " .mq-editable-field").should("contain.text", "u");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button").should("contain.text", "Correct");

            cy.log("Change partial credit answer");
            cy.get("#var2" + " textarea").type(`{end}{backspace}v{enter}`, {
                force: true,
            });
            cy.get("#var2" + " .mq-editable-field").should("contain.text", "y");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button").should("contain.text", "Correct");

            cy.log("Change to new partial correct answer");
            cy.get("#ans" + " textarea").type(`{end}{backspace}v`, {
                force: true,
            });
            cy.get("#ans" + " .mq-editable-field").should("contain.text", "v");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button")
                .should("contain.text", "50 %")
                .should("contain.text", "50% Correct");

            cy.log("Change correct answer");
            cy.get("#var" + " textarea").type(`{end}{backspace}w{enter}`, {
                force: true,
            });
            cy.get("#var" + " .mq-editable-field").should("contain.text", "w");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button")
                .should("contain.text", "50 %")
                .should("contain.text", "50% Correct");

            cy.log("Change to new correct answer");
            cy.get("#ans" + " textarea").type(`{end}{backspace}w`, {
                force: true,
            });
            cy.get("#ans" + " .mq-editable-field").should("contain.text", "w");
            cy.get("#ans_button").should("contain.text", "Check Work");

            cy.log("Press enter");
            cy.get("#ans" + " textarea").type(`{enter}`, { force: true });
            cy.get("#ans_button").should("contain.text", "Correct");
        },
    );

    // actually test the interface of block versus inline choice inputs.
    // An `<answer>`'s `inline` is literal (decided at load, a reference
    // there is `doenet-e0090`), so an inline answer and a block one are
    // written side by side rather than switched.

    knownFailure(
        "#3960",
        "a math in a paragraph shows its LaTeX, not its typeset text",
        "immediate value used for submit button",
        () => {
            loadPrototype(`
        <p>Enter value larger than 3: <mathInput name="val" /></p>
        
        <answer name="a"> 
        <award referencesAreResponses="$val"><when>$val > 3</when></award>
        </answer>
        
        <p>Current response: <math extend="$a.currentResponses" name="cr" /></p>
        <p>Submitted response: <math extend="$a.submittedResponses" name="sr" /></p>
        <p>Credit: <number extend="$a.creditAchieved" name="ca" /></p>
 `);

            let button = "#a_button";

            cy.get(button).should("contain.text", "Check Work");
            cy.get(`#cr`).should("contain.text", "＿");
            cy.get(`#sr`).should("contain.text", "＿");
            cy.get(`#ca`).should("have.text", "0");

            cy.get("#val" + " textarea").type("3{enter}", { force: true });
            cy.get("#val" + " .mq-editable-field").should("contain.text", "3");
            cy.get(`#cr`).should("have.text", "3");
            cy.get(`#sr`).should("contain.text", "＿");
            cy.get(`#ca`).should("have.text", "0");
            cy.get(button).should("contain.text", "Check Work");

            cy.get("#a_button").click();
            cy.get(button).should("contain.text", "Incorrect");
            cy.get(`#cr`).should("have.text", "3");
            cy.get(`#sr`).should("have.text", "3");
            cy.get(`#ca`).should("have.text", "0");

            cy.get("#val" + " textarea").type("{end}{backspace}4", {
                force: true,
            });
            cy.get("#val" + " .mq-editable-field").should("contain.text", "4");
            cy.get(button).should("contain.text", "Check Work");
            cy.get(`#cr`).should("have.text", "3");
            cy.get(`#sr`).should("have.text", "3");
            cy.get(`#ca`).should("have.text", "0");

            cy.get("#val" + " textarea").type("{end}{backspace}3", {
                force: true,
            });
            cy.get("#val" + " .mq-editable-field").should("contain.text", "3");
            cy.get(button).should("contain.text", "Check Work");
            cy.get(`#cr`).should("have.text", "3");
            cy.get(`#sr`).should("have.text", "3");
            cy.get(`#ca`).should("have.text", "0");

            cy.get("#a_button").click();
            cy.get(button).should("contain.text", "Incorrect");
            cy.get(`#cr`).should("have.text", "3");
            cy.get(`#sr`).should("have.text", "3");
            cy.get(`#ca`).should("have.text", "0");

            cy.get("#val" + " textarea").type("{end}{backspace}5", {
                force: true,
            });
            cy.get("#val" + " .mq-editable-field").should("contain.text", "5");
            cy.get(button).should("contain.text", "Check Work");
            cy.get(`#cr`).should("have.text", "3");
            cy.get(`#sr`).should("have.text", "3");
            cy.get(`#ca`).should("have.text", "0");

            cy.get("#val" + " textarea").blur();
            cy.get(`#cr`).should("have.text", "5");
            cy.get(`#sr`).should("have.text", "3");
            cy.get(`#ca`).should("have.text", "0");
            cy.get(button).should("contain.text", "Check Work");

            cy.get("#a_button").click();
            cy.get(button).should("contain.text", "Correct");
            cy.get(`#cr`).should("have.text", "5");
            cy.get(`#sr`).should("have.text", "5");
            cy.get(`#ca`).should("have.text", "1");
        },
    );

    knownFailure(
        "#3352",
        "the input an answer makes is named `<answer>:1`, so the spec's `#${ariaDetailsId}` is no valid selector",
        "with description, math",
        () => {
            loadPrototype(`
    <answer name="ans">
        x
        <shortDescription>Enter something</shortDescription>
        <description>
            <p>Type what you like.</p>
            <p>Including math: <m name="m">x^2+1</m></p>
        </description>
    </answer>

    `);

            cy.get("#ans [data-test='Description Button']").should(
                "be.visible",
            );
            cy.get("#ans [data-test='Description']").should("not.be.visible");
            cy.get("#m").should("not.be.visible");
            cy.get("#ans textarea")
                .should("have.attr", "aria-details")
                .then((ariaDetailsId) => {
                    cy.get(`#${ariaDetailsId}`).should(
                        "contain.text",
                        "Type what you like.",
                    );
                });

            cy.get("#ans [data-test='Description Button']").click();

            cy.get("#ans [data-test='Description']").should(
                "contain.text",
                "Type what you like.",
            );

            cy.get("#m").should("have.text", toMathJaxString("x2+1"));

            cy.get("#ans textarea").focus();
            cy.get("#ans [data-test='Description']").should("not.be.visible");
            cy.get("#m").should("not.be.visible");
        },
    );

    knownFailure(
        "#3352",
        "the input an answer makes is named `<answer>:1`, so the spec's `#${ariaDetailsId}` is no valid selector",
        "with description, text",
        () => {
            loadPrototype(`
    <answer name="ans" type="text">
        x
        <shortDescription>Enter something</shortDescription>
        <description>
            <p>Type what you like.</p>
        </description>
    </answer>

    `);

            cy.get("#ans [data-test='Description Button']").should(
                "be.visible",
            );
            cy.get("#ans [data-test='Description']").should("not.be.visible");
            cy.get("#ans input")
                .should("have.attr", "aria-details")
                .then((ariaDetailsId) => {
                    cy.get(`#${ariaDetailsId}`).should(
                        "contain.text",
                        "Type what you like.",
                    );
                });
            cy.get("#ans [data-test='Description Button']").click();

            cy.get("#ans [data-test='Description']").should(
                "contain.text",
                "Type what you like.",
            );

            cy.get("#ans input").focus();
            cy.get("#ans [data-test='Description']").should("not.be.visible");
        },
    );

    knownFailure(
        "#3352",
        "the input an answer makes is named `<answer>:1`, so the spec's `#${ariaDetailsId}` is no valid selector",
        "with description, boolean",
        () => {
            loadPrototype(`
    <answer name="ans" type="boolean">
        true
        <shortDescription>Click something</shortDescription>
        <description>
            <p>Click when you like.</p>
        </description>
    </answer>

    `);

            cy.get("#ans [data-test='Description Button']").should(
                "be.visible",
            );
            cy.get("#ans [data-test='Description']").should("not.be.visible");
            cy.get("#ans input")
                .should("have.attr", "aria-details")
                .then((ariaDetailsId) => {
                    cy.get(`#${ariaDetailsId}`).should(
                        "contain.text",
                        "Click when you like.",
                    );
                });

            cy.get("#ans [data-test='Description Button']").click();

            cy.get("#ans [data-test='Description']").should(
                "contain.text",
                "Click when you like.",
            );

            cy.get("#ans input").focus();
            cy.get("#ans [data-test='Description']").should("not.be.visible");
        },
    );

    knownFailure(
        "#3352",
        "the input an answer makes is named `<answer>:1`, so the spec's `#${ariaDetailsId}` is no valid selector",
        "with description, choices",
        () => {
            loadPrototype(`
    <answer name="ans">
        <shortDescription>Select something</shortDescription>
        <choice>a</choice>
        <choice>b</choice>
        <description>
            <p>Select what you like.</p>
        </description>
    </answer>

    `);

            cy.get("#ans [data-test='Description Button']").should(
                "be.visible",
            );
            cy.get("#ans [data-test='Description']").should("not.be.visible");
            cy.get("#ans fieldset")
                .should("have.attr", "aria-details")
                .then((ariaDetailsId) => {
                    cy.get(`#${ariaDetailsId}`).should(
                        "contain.text",
                        "Select what you like.",
                    );
                });

            cy.get("#ans [data-test='Description Button']").click();

            cy.get("#ans [data-test='Description']").should(
                "contain.text",
                "Select what you like.",
            );

            cy.get("#ans input").eq(0).focus();
            cy.get("#ans [data-test='Description']").should("not.be.visible");
        },
    );

    knownFailure(
        "#3352",
        "the input an answer makes is named `<answer>:1`, so the spec's `#${ariaDetailsId}` is no valid selector",
        "with description, choices, inline",
        () => {
            loadPrototype(`
    <answer name="ans" inline>
        <shortDescription>Select something</shortDescription>
        <choice>a</choice>
        <choice>b</choice>
        <description>
            <p>Select what you like.</p>
        </description>
    </answer>

    `);

            cy.get("#ans [data-test='Description Button']").should(
                "be.visible",
            );
            cy.get("#ans [data-test='Description']").should("not.be.visible");
            cy.get("#ans input")
                .should("have.attr", "aria-details")
                .then((ariaDetailsId) => {
                    cy.get(`#${ariaDetailsId}`).should(
                        "contain.text",
                        "Select what you like.",
                    );
                });

            cy.get("#ans [data-test='Description Button']").click();

            cy.get("#ans [data-test='Description']").should(
                "contain.text",
                "Select what you like.",
            );

            cy.get("#ans input").focus();
            cy.get("#ans [data-test='Description']").should("not.be.visible");
        },
    );

    it("with description, full answer button", () => {
        loadPrototype(`
    <answer name="ans" inline>
        <shortDescription>Click something</shortDescription>
        <award><when>true</when></award>
        <description>
            <p>Click when you like.</p>
        </description>
    </answer>

    `);

        cy.get("#ans [data-test='Description Button']").should("be.visible");
        cy.get("#ans [data-test='Description']").should("not.be.visible");
        cy.get("#ans [data-test='Details Associated")
            .should("have.attr", "aria-details")
            .then((ariaDetailsId) => {
                cy.get(`#${ariaDetailsId}`).should(
                    "contain.text",
                    "Click when you like.",
                );
            });

        cy.get("#ans [data-test='Description Button']").click();

        cy.get("#ans [data-test='Description']").should(
            "contain.text",
            "Click when you like.",
        );

        cy.get("#ans_button").focus();
        cy.get("#ans [data-test='Description']").should("not.be.visible");
    });

    it("without description, full answer button", () => {
        loadPrototype(`
    <answer name="ans" inline>
        <shortDescription>Click something</shortDescription>
        <award><when>true</when></award>
    </answer>

    `);

        cy.get("#ans_button").should("be.visible");

        cy.get("#ans [data-test='Description Button']").should("not.exist");
        cy.get("#ans [data-test='Description']").should("not.exist");
        cy.get("#ans [data-test='Details Associated").should("not.exist");
    });

    knownFailure(
        "#3960",
        "an answer holding a block choice input isn't drawn as a block",
        "answer display mode changes with block choiceInput children",
        () => {
            loadPrototype(`
    <answer name="ans1" inline>
        <choice>a</choice>
        <choice>b</choice>
    </answer>
    <answer name="ans2">
        <choice>1</choice>
        <choice>2</choice>
    </answer>
    <answer name="ans3">
        <choiceInput inline>
            <choice>x</choice>
            <choice>y</choice>
        </choiceInput>
    </answer>
    <answer name="ans4">
        <choiceInput>
            <choice>m</choice>
            <choice>n</choice>
        </choiceInput>
    </answer>
    <answer name="ans5" inline>
        <choiceInput inline="false">
            <choice>m</choice>
            <choice>n</choice>
        </choiceInput>
    </answer>
    <answer name="ans6">x</answer>

    `);

            cy.get("#ans1").should("have.css", "display", "inline");
            cy.get("#ans2").should("have.css", "display", "flex");
            cy.get("#ans3").should("have.css", "display", "inline");
            cy.get("#ans4").should("have.css", "display", "flex");
            cy.get("#ans5").should("have.css", "display", "inline");
            cy.get("#ans6").should("have.css", "display", "inline");
        },
    );

    knownFailure(
        "#3960",
        "an input's border isn't DoenetViewer's gray",
        "input's border color changes with correctness by default",
        () => {
            loadPrototype(`
    <answer name="ansMath">
        <shortDescription>What is x?</shortDescription>
        <award>x</award>
        <award credit="0.5">y</award>
    </answer>
    <answer name="ansText" type="text">
        <label>Say hello:</label>
        <award>hello</award>
        <award credit="0.5">bye</award>
    </answer>
    <answer name="ansChoiceInline" inline>
        <shortDescription>Pick the right color</shortDescription>
        <choice credit="1">red</choice>
        <choice>green</choice>
        <choice credit="0.5">blue</choice>
    </answer>
    `);

            cy.window().then((win) => {
                // Get CSS variable values from the root element
                const correctColor = getCSSVariableAsRGB(win, "--mainGreen");
                const incorrectColor = getCSSVariableAsRGB(win, "--mainRed");

                const defaultColor = "rgb(0, 0, 0)"; // black
                const partialColor = getCSSVariableAsRGB(win, "--mainOrange");

                // Math answer
                cy.get("#ansMath textarea").as("mathInput");
                cy.get("#ansMath .mq-editable-field").as("mathInputField");

                function checkMathInputLabelText(expectedText) {
                    cy.get("@mathInput")
                        .should("have.attr", "aria-labelledby")
                        .then((ariaLabelledBy) => {
                            const labelIds = ariaLabelledBy.split(" ");
                            cy.document().then((doc) => {
                                const hasExpectedLabel = labelIds.some(
                                    (labelId) => {
                                        const labelElement =
                                            doc.getElementById(labelId);
                                        return (
                                            labelElement &&
                                            labelElement.textContent.includes(
                                                expectedText,
                                            )
                                        );
                                    },
                                );
                                expect(hasExpectedLabel).eq(true);
                            });
                        });
                }

                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                checkMathInputLabelText("What is x?");

                cy.get("@mathInput").type("x{enter}", { force: true });
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    correctColor,
                );
                checkMathInputLabelText("What is x? (Correct)");

                cy.get("@mathInput").type("{backspace}y{enter}", {
                    force: true,
                });
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    partialColor,
                );
                checkMathInputLabelText("What is x? (Partially correct)");

                cy.get("@mathInput").type("{backspace}z{enter}", {
                    force: true,
                });
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    incorrectColor,
                );
                checkMathInputLabelText("What is x? (Incorrect)");

                // Text answer
                cy.get("#ansText input").as("textInput");
                cy.get("@textInput")
                    .should("have.css", "border-color", defaultColor)
                    .should("not.have.attr", "aria-label");
                cy.get("@textInput")
                    .type("hello{enter}", { force: true })
                    .blur();
                cy.get("@textInput")
                    .should("have.css", "border-color", correctColor)
                    .should("have.attr", "aria-description", "(Correct)");
                cy.get("@textInput")
                    .clear()
                    .type("bye{enter}", { force: true });
                cy.get("@textInput")
                    .should("have.css", "border-color", partialColor)
                    .should(
                        "have.attr",
                        "aria-description",
                        "(Partially correct)",
                    );
                cy.get("@textInput").clear().type("hi{enter}", { force: true });
                cy.get("@textInput")
                    .should("have.css", "border-color", incorrectColor)
                    .should("have.attr", "aria-description", "(Incorrect)");

                // choice inline answer
                cy.get("#ansChoiceInline .custom-select").as(
                    "choiceInlineSelect",
                );
                cy.get("#ansChoiceInline .custom-select input").as(
                    "choiceInlineSelectInput",
                );
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceInlineSelectInput").should(
                    "have.attr",
                    "aria-label",
                    "Pick the right color",
                );

                cy.get("#ansChoiceInline button").click(); // to submit without selection
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    incorrectColor,
                );
                cy.get("@choiceInlineSelectInput").should(
                    "have.attr",
                    "aria-label",
                    "Pick the right color (Incorrect)",
                );

                cy.get("@choiceInlineSelect").click();
                getOpenInlineChoiceMenu()
                    .contains("red")
                    .click({ force: true });
                cy.get("#ansChoiceInline button").click();
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    correctColor,
                );
                cy.get("@choiceInlineSelectInput").should(
                    "have.attr",
                    "aria-label",
                    "Pick the right color (Correct)",
                );

                cy.get("@choiceInlineSelect").click();
                getOpenInlineChoiceMenu()
                    .contains("green")
                    .click({ force: true });
                cy.get("#ansChoiceInline button").click();
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    incorrectColor,
                );
                cy.get("@choiceInlineSelectInput").should(
                    "have.attr",
                    "aria-label",
                    "Pick the right color (Incorrect)",
                );

                cy.get("@choiceInlineSelect").click();
                getOpenInlineChoiceMenu()
                    .contains("blue")
                    .click({ force: true });
                cy.get("#ansChoiceInline button").click();
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    partialColor,
                );
                cy.get("@choiceInlineSelectInput").should(
                    "have.attr",
                    "aria-label",
                    "Pick the right color (Partially correct)",
                );
            });
        },
    );

    knownFailure(
        "#3960",
        "an input's border isn't DoenetViewer's gray",
        "input's border color does not change if colorCorrectness is false",
        () => {
            loadPrototype(`
    <answer name="ansMath" colorCorrectness="false">
        <award>x</award>
        <award credit="0.5">y</award>
    </answer>
    <answer name="ansText" type="text" colorCorrectness="false">
        <award>hello</award>
        <award credit="0.5">bye</award>
    </answer>
    <answer name="ansBool" type="boolean" colorCorrectness="false">true</answer>
    <answer name="ansChoice" colorCorrectness="false">
        <choice credit="1">apple</choice>
        <choice>banana</choice>
        <choice credit="0.5">cherry</choice>
    </answer>
    <answer name="ansChoiceInline" inline colorCorrectness="false">
        <choice credit="1">red</choice>
        <choice>green</choice>
        <choice credit="0.5">blue</choice>
    </answer>
    `);

            cy.window().then((win) => {
                const defaultColor = "rgb(0, 0, 0)"; // black

                // Math answer
                cy.get("#ansMath textarea").as("mathInput");
                cy.get("#ansMath .mq-editable-field").as("mathInputField");
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@mathInput").type("x{enter}", { force: true });
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@mathInput").type("{backspace}y{enter}", {
                    force: true,
                });
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@mathInput").type("{backspace}z{enter}", {
                    force: true,
                });
                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                // Text answer
                cy.get("#ansText input").as("textInput");
                cy.get("@textInput").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@textInput")
                    .type("hello{enter}", { force: true })
                    .blur();
                cy.get("@textInput").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@textInput")
                    .clear()
                    .type("bye{enter}", { force: true });
                cy.get("@textInput").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@textInput").clear().type("hi{enter}", { force: true });
                cy.get("@textInput").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                // Boolean answer
                cy.get("#ansBool input").as("boolInput");
                cy.get("#ansBool .checkmark").as("boolCheckmark");
                cy.get("@boolCheckmark").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@boolInput").check({ force: true });
                cy.get("#ansBool button").click(); // to submit
                cy.get("@boolCheckmark").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@boolInput").uncheck({ force: true });
                cy.get("#ansBool button").click(); // to submit
                cy.get("@boolCheckmark").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                // choice answer
                cy.get("#ansChoice .radio-checkmark").as("choiceRadios");
                cy.get("@choiceRadios").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("#ansChoice button").click(); // to submit without selection
                cy.get("@choiceRadios").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceRadios").eq(0).click({ force: true });
                cy.get("#ansChoice button").click(); // to submit
                cy.get("@choiceRadios").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceRadios").eq(1).click({ force: true });
                cy.get("#ansChoice button").click(); // to submit
                cy.get("@choiceRadios").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceRadios").eq(2).click({ force: true });
                cy.get("#ansChoice button").click(); // to submit
                cy.get("@choiceRadios").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                // choice inline answer
                cy.get("#ansChoiceInline .custom-select").as(
                    "choiceInlineSelect",
                );
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("#ansChoiceInline button").click(); // to submit without selection
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceInlineSelect").click();
                getOpenInlineChoiceMenu()
                    .contains("red")
                    .click({ force: true });
                cy.get("#ansChoiceInline button").click();
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceInlineSelect").click();
                getOpenInlineChoiceMenu()
                    .contains("green")
                    .click({ force: true });
                cy.get("#ansChoiceInline button").click();
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
                cy.get("@choiceInlineSelect").click();
                getOpenInlineChoiceMenu()
                    .contains("blue")
                    .click({ force: true });
                cy.get("#ansChoiceInline button").click();
                cy.get("@choiceInlineSelect").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );
            });
        },
    );

    knownFailure(
        "#3960",
        "an input's border isn't DoenetViewer's gray",
        "mathInput with forAnswer colors border and determines response",
        () => {
            // Also test that bug where current responses was not rendering correctly.
            // Since update renderer calls were in the wrong order,
            // the change to one current response was getting overwritten by the original calculation of two responses.
            loadPrototype(`
<p>
    Enter <math name="a">x</math>: <mathInput name="b" forAnswer="$ans" />
    <answer name="ans"><award><when>$b = $a</when></award></answer>
</p>

<p name="pNum">Number of responses: $ans.numResponses</p>
<p name="pCur">Current responses: $ans.currentResponses</p>
<p name="pSub">Submitted responses: $ans.submittedResponses</p>

<p name="pText">$pCur.text</p>
    `);

            cy.window().then((win) => {
                // Get CSS variable values from the root element
                const correctColor = getCSSVariableAsRGB(win, "--mainGreen");
                const incorrectColor = getCSSVariableAsRGB(win, "--mainRed");

                const defaultColor = "rgb(0, 0, 0)"; // black

                cy.get("#b textarea").as("mathInput");
                cy.get("#b .mq-editable-field").as("mathInputField");

                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                cy.get("#pNum").should("have.text", "Number of responses: 1");
                cy.get("#pCur").should(
                    "have.text",
                    "Current responses: \uff3f",
                );
                cy.get("#pSub").should("have.text", "Submitted responses: ");
                cy.get("#pText").should(
                    "have.text",
                    "Current responses: \uff3f",
                );

                cy.get("@mathInput").type("x{enter}", { force: true });

                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                cy.get("#pNum").should("have.text", "Number of responses: 1");
                cy.get("#pCur").should(
                    "have.text",
                    `Current responses: ${toMathJaxString("x")}`,
                );
                cy.get("#pSub").should("have.text", "Submitted responses: ");
                cy.get("#pText").should("have.text", "Current responses: x");

                cy.get("#ans").click(); // submit answer

                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    correctColor,
                );

                cy.get("#pNum").should("have.text", "Number of responses: 1");
                cy.get("#pCur").should(
                    "have.text",
                    `Current responses: ${toMathJaxString("x")}`,
                );
                cy.get("#pSub").should(
                    "have.text",
                    `Submitted responses: ${toMathJaxString("x")}`,
                );
                cy.get("#pText").should("have.text", "Current responses: x");

                cy.get("@mathInput").type("{end}{backspace}y{enter}", {
                    force: true,
                });

                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    defaultColor,
                );

                cy.get("#pNum").should("have.text", "Number of responses: 1");
                cy.get("#pCur").should(
                    "have.text",
                    `Current responses: ${toMathJaxString("y")}`,
                );
                cy.get("#pSub").should(
                    "have.text",
                    `Submitted responses: ${toMathJaxString("x")}`,
                );
                cy.get("#pText").should("have.text", "Current responses: y");

                cy.get("#ans").click(); // submit answer

                cy.get("@mathInputField").should(
                    "have.css",
                    "border-color",
                    incorrectColor,
                );

                cy.get("#pNum").should("have.text", "Number of responses: 1");
                cy.get("#pCur").should(
                    "have.text",
                    `Current responses: ${toMathJaxString("y")}`,
                );
                cy.get("#pSub").should(
                    "have.text",
                    `Submitted responses: ${toMathJaxString("y")}`,
                );
                cy.get("#pText").should("have.text", "Current responses: y");
            });
        },
    );

    it("forceSmallCheckWorkButton attribute forces small check work button", () => {
        loadPrototype(`
    <p>
        <mathInput name="mi1" forAnswer="ans1"><label>1+1=</label></mathInput>
        <answer name="ans1" forceSmallCheckWorkButton>
            <award symbolicEquality><when>$mi1 = 2</when></award>
            <award credit="0.5"><when>$mi1 = 2</when></award>
        </answer>
    </p>
    
    <p>
        <mathInput name="mi2" forAnswer="ans2"><label>2+2=</label></mathInput>
        <answer name="ans2">
            <award symbolicEquality><when>$mi2 = 4</when></award>
            <award credit="0.5"><when>$mi2 = 4</when></award>
        </answer>
    </p>
    
    `);

        cy.get("#ans1_button").should("contain.text", "Check Work");
        cy.get("#ans2_button").should("contain.text", "Check Work");

        // Check that ans1 does not have a visible "Check Work" text node, while ans2 does,
        // which indicates that ans1 is using the small check work button and ans2 is using the full check work button.
        // (Both components have "Check Work" in the title of the SVG and in the visually hidden text for screen readers.)
        cy.get("#ans1_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Check Work")).to.equal(false);
        });
        cy.get("#ans2_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Check Work")).to.equal(true);
        });

        cy.get("#mi1 textarea").type("2", { force: true });
        cy.get("#mi2 textarea").type("4", { force: true });

        cy.get("#ans1_button").click();
        cy.get("#ans2_button").click();

        cy.get("#ans1_button").should("contain.text", "Correct");
        cy.get("#ans2_button").should("contain.text", "Correct");

        cy.get("#ans1_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Correct")).to.equal(false);
        });
        cy.get("#ans2_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Correct")).to.equal(true);
        });

        cy.get("#mi1 textarea").type("{end}{backspace}3", { force: true });
        cy.get("#mi2 textarea").type("{end}{backspace}5", { force: true });

        cy.get("#ans1_button").click();
        cy.get("#ans2_button").click();

        cy.get("#ans1_button").should("contain.text", "Incorrect");
        cy.get("#ans2_button").should("contain.text", "Incorrect");

        cy.get("#ans1_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Incorrect")).to.equal(false);
        });
        cy.get("#ans2_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Incorrect")).to.equal(true);
        });

        cy.get("#mi1 textarea").type("{end}{backspace}1+1", { force: true });
        cy.get("#mi2 textarea").type("{end}{backspace}2+2", { force: true });

        cy.get("#ans1_button").click();
        cy.get("#ans2_button").click();

        cy.get("#ans1_button").should("contain.text", "50% Correct");
        cy.get("#ans2_button").should("contain.text", "50% Correct");

        cy.get("#ans1_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "50% Correct")).to.equal(false);
            expect(hasDirectText($el[0], "50 %")).to.equal(true);
        });
        cy.get("#ans2_button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "50% Correct")).to.equal(true);
            expect(hasDirectText($el[0], "50 %")).to.equal(false);
        });
    });

    it("forceFullCheckWorkButton attribute forces large check work button", () => {
        loadPrototype(`
    <p>
        <answer name="ans1">
            <label>1+1=</label>
            2
        </answer>
    </p>
    
    <p>
        <answer name="ans2" forceFullCheckWorkButton>
            <label>2+2=</label>
            4
        </answer>
    </p>
    
    `);

        cy.get("#ans1 button").should("contain.text", "Check Work");
        cy.get("#ans2 button").should("contain.text", "Check Work");

        // Check that ans1 does not have a visible "Check Work" text node, while ans2 does,
        // which indicates that ans1 is using the small check work button and ans2 is using the full check work button.
        // (Both components have "Check Work" in the title of the SVG and in the visually hidden text for screen readers.)
        cy.get("#ans1 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Check Work")).to.equal(false);
        });
        cy.get("#ans2 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Check Work")).to.equal(true);
        });

        cy.get("#ans1 textarea").type("2{enter}", { force: true });
        cy.get("#ans2 textarea").type("4{enter}", { force: true });

        cy.get("#ans1 button").should("contain.text", "Correct");
        cy.get("#ans2 button").should("contain.text", "Correct");

        cy.get("#ans1 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Correct")).to.equal(false);
        });
        cy.get("#ans2 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Correct")).to.equal(true);
        });

        cy.get("#ans1 textarea").type("{end}{backspace}3{enter}", {
            force: true,
        });
        cy.get("#ans2 textarea").type("{end}{backspace}5{enter}", {
            force: true,
        });

        cy.get("#ans1 button").should("contain.text", "Incorrect");
        cy.get("#ans2 button").should("contain.text", "Incorrect");

        cy.get("#ans1 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Incorrect")).to.equal(false);
        });
        cy.get("#ans2 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Incorrect")).to.equal(true);
        });
    });

    it("forceFullCheckWorkButton overrides forceSmallCheckWorkButton", () => {
        loadPrototype(`
    <p>
        <answer name="ans1" forceSmallCheckWorkButton forceFullCheckWorkButton>
            <label>1+1=</label>
            2
        </answer>
    </p>

    <p>
        <mathInput name="mi2" forAnswer="ans2"><label>2+2=</label></mathInput>
        <answer name="ans2" forceSmallCheckWorkButton forceFullCheckWorkButton>
            <award><when>$mi2 = 4</when></award>
        </answer>
    </p>
    `);

        cy.get("#ans1 button").should("contain.text", "Check Work");
        cy.get("#ans2 button").should("contain.text", "Check Work");

        // Check that both ans1 and ans2 have a visible "Check Work" text node, which indicates that both are using the full check work button.
        // (Both components have "Check Work" in the title of the SVG and in the visually hidden text for screen readers.)
        cy.get("#ans1 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Check Work")).to.equal(true);
        });
        cy.get("#ans2 button [aria-hidden='true']").then(($el) => {
            expect(hasDirectText($el[0], "Check Work")).to.equal(true);
        });
    });

    // Skipped: this asserts the button passes through `Checking answer` /
    // `Submitting answer` on the way to its verdict, and holds it there with a
    // deliberately slow comparison (`symbolicEquality expandOnCompare`). The
    // Rust/WASM math engine grades faster than React paints, so the button reads
    // `Correct` by the time the assertion runs. See the note on
    // `accessibility/answerPendingAccessibility.cy.js`.
});

function getCSSVariableAsRGB(win, varName) {
    const el = win.document.createElement("div");
    el.style.color = `var(${varName})`;
    win.document.body.appendChild(el);
    const rgbValue = win.getComputedStyle(el).color;
    el.remove();
    return rgbValue;
}

/**
 * Returns true when an element has a direct text-node child matching text.
 * Ignores text that appears only in deeper descendants.
 */
function hasDirectText(element, text) {
    return Array.from(element.childNodes).some(
        (node) =>
            node.nodeType === Node.TEXT_NODE &&
            node.textContent.trim() === text,
    );
}

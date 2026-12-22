/**
 * `tagSpecific/paginator.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352); an input an answer
 * makes for itself is found inside its answer (`#answer1 textarea`,
 * `#answer1 button.check-work`), where the original built `#_id_<idx>` from
 * state variables. A button's verdict is read from its class.
 *
 * The cells core doesn't give the document its automatic name
 * (`$_document1`), which the original reads the document's credit through,
 * so here the document is named, `<document name="doc">`, and its credit is
 * `$doc.creditAchieved`; the automatic name is a known failure of its own in
 * `answerTag.cy.js`.
 *
 * Not ported here: the three cases `it.skip` in the original ("With external
 * and internal copies", "External and internal copies, with variantcontrols
 * in document and problem", "Variants stay consistent with external
 * copies").
 */
import me from "math-expressions";
import { cesc } from "@doenet/utils";

import { knownFailure, loadPrototype, setRunnerFlag } from "./prototype";

/** The check-work button `selector` shows `kind`: `correct`,
 * `incorrect`, `partialcorrect` or `unvalidated` ("Check Work"). */
function shows(selector, kind) {
    cy.get(selector).should("have.class", `check-work-${kind}`);
}

describe("Prototype Paginator Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    knownFailure(
        "#2934",
        "with sections in a paginator, the document's credit counts each section as one item (1/3 where the JS core gives 1/4; CORE-REQUESTS row 52)",
        "Multiple sections in paginator",
        () => {
            let doenetML = `<document name="doc">
    <text name="a">a</text>
  
    <paginatorControls paginator="$pgn" name="pcontrols" />
  
    <paginator name="pgn">
      <section name="section1">
        <title name="title1">Page 1</title>
        <p name="p1">What is 1+1? <answer name="answer1">$two</answer></p>
        <math hide name="two">2</math>
      </section>
      <section name="section2">
        <p name="p2">What is your name? <textInput name="name" /></p>
        <p name="p3">Hello, $name!</p>
      </section>
      <section name="section3">
        <title name="title2">Page 3</title>
        <math hide name="twox">2x</math>
        <p name="p">What is <m name="mxx">x+x</m>? <answer name="answer2">$twox</answer></p>
        <p name="p">What is <m name="myy">y+y</m>? <answer name="answer3">2y</answer></p>
      </section>
    </paginator>
    <p name="p4">
    <callAction name="prevPage" disabled="$pageNum = 1" actionName="setPage" target="$pgn" number="$pageNum -1"  >
      <label>prev</label>
    </callAction>
    Page <number extend="$pgn.currentPage" name="pageNum" />
    of <number extend="$pgn.numPages" name="numPages" />
    <callAction name="nextPage" disabled="$pageNum = $numPages" actionName="setPage" target="$pgn" number="$pageNum +1"  >
      <label>next</label>
    </callAction>
    
    </p>
    <p name="p5">What is 2+2? <answer name="answer4">4</answer></p>
  
    <p name="p6">Credit achieved: <number extend="$doc.creditAchieved" name="ca" /></p>
    </document>`;

            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_allowLocalState").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "a"); //wait for page to load

            cy.window().then(async (win) => {
                let mathInput1Anchor = "#answer1 textarea";
                let mathInput1DisplayAnchor = "#answer1 .mq-editable-field";
                let answer1Button = "#answer1 button.check-work";
                let mathInput4Anchor = "#answer4 textarea";
                let mathInput4DisplayAnchor = "#answer4 .mq-editable-field";
                let answer4Button = "#answer4 button.check-work";

                cy.get("#ca").should("have.text", "0");
                cy.get("#title1").should("have.text", "Page 1");
                cy.get("#section2_title").should("not.exist");
                cy.get("#title2").should("not.exist");

                cy.get(mathInput4Anchor).type("4{enter}", { force: true });

                shows(answer4Button, "correct");
                cy.get("#ca").should("have.text", "0.25");

                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                cy.get(mathInput1Anchor).type("2{enter}", { force: true });

                shows(answer1Button, "correct");
                cy.get("#ca").should("have.text", "0.5");
                cy.get(mathInput1DisplayAnchor).should("contain.text", "2");

                cy.log("move to page 2");
                cy.get("#pcontrols_next").click();
                cy.get("#title1").should("not.exist");
                cy.get("#section2_title").should("have.text", "Section 2");
                cy.get("#title2").should("not.exist");

                shows(answer4Button, "correct");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                cy.get("#ca").should("have.text", "0.5");

                cy.get("#name_input").type("Me{enter}");
                cy.get("#p3").should("have.text", "Hello, Me!");
                cy.get("#ca").should("have.text", "0.5");
                cy.get("#name_input").should("have.value", "Me");

                cy.get(mathInput1Anchor).should("not.exist");

                cy.get(mathInput4Anchor).type("{end}{backspace}3", {
                    force: true,
                });
                shows(answer4Button, "unvalidated");
                cy.get(mathInput4Anchor).type("{enter}", { force: true });
                shows(answer4Button, "incorrect");
                cy.get("#ca").should("have.text", "0.25");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "3");

                cy.log("back to page 1");
                cy.get("#pcontrols_previous").click();
                cy.get("#title1").should("have.text", "Page 1");
                cy.get("#section2_title").should("not.exist");
                cy.get("#title2").should("not.exist");

                shows(answer1Button, "correct");
                cy.get("#ca").should("have.text", "0.25");
                cy.get(mathInput1DisplayAnchor).should("contain.text", "2");

                cy.get("#name").should("not.exist");

                cy.log("back to second page");
                cy.get("#nextPage_button").click();
                cy.get("#title1").should("not.exist");
                cy.get("#section2_title").should("have.text", "Section 2");
                cy.get("#title2").should("not.exist");

                cy.get("#name_input").should("have.value", "Me");
                cy.get("#p3").should("have.text", "Hello, Me!");

                shows(answer4Button, "incorrect");
                cy.get("#ca").should("have.text", "0.25");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "3");

                cy.get(mathInput4Anchor).type("{end}{backspace}4", {
                    force: true,
                });
                shows(answer4Button, "unvalidated");
                cy.get(mathInput4Anchor).type("{enter}", { force: true });

                shows(answer4Button, "correct");
                cy.get("#ca").should("have.text", "0.5");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                cy.log("on to third page");
                cy.get("#pcontrols_next").click();
                cy.get("#title1").should("not.exist");
                cy.get("#section2_title").should("not.exist");
                cy.get("#title2").should("have.text", "Page 3");

                shows(answer4Button, "correct");
                cy.get("#ca").should("have.text", "0.5");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                // cy.get('#mxx' + ' .mjx-mrow').should('contain.text', 'x+x')
                // cy.get('#myy' + ' .mjx-mrow').should('contain.text', 'y+y')

                cy.window().then(async (win) => {
                    let mathInput2Anchor = "#answer2 textarea";
                    let mathInput2DisplayAnchor = "#answer2 .mq-editable-field";
                    let answer2Button = "#answer2 button.check-work";
                    let mathInput3Anchor = "#answer3 textarea";
                    let mathInput3DisplayAnchor = "#answer3 .mq-editable-field";
                    let answer3Button = "#answer3 button.check-work";

                    cy.get(mathInput2Anchor).type("2x{enter}", { force: true });
                    shows(answer2Button, "correct");
                    cy.get("#ca").should("have.text", "0.75");
                    cy.get(mathInput2DisplayAnchor).should(
                        "contain.text",
                        "2x",
                    );

                    cy.get(mathInput3Anchor).type("2y{enter}", { force: true });
                    shows(answer3Button, "correct");
                    cy.get("#ca").should("have.text", "1");
                    cy.get(mathInput3DisplayAnchor).should(
                        "contain.text",
                        "2y",
                    );

                    cy.get(mathInput2Anchor).type("{end}{backspace}z", {
                        force: true,
                    });
                    shows(answer2Button, "unvalidated");
                    cy.get(mathInput2Anchor).type("{enter}", { force: true });
                    shows(answer2Button, "incorrect");
                    cy.get("#ca").should("have.text", "0.75");
                    cy.get(mathInput2DisplayAnchor).should(
                        "contain.text",
                        "2z",
                    );

                    cy.log("back to second page");
                    cy.get("#prevPage_button").click();
                    cy.get("#title1").should("not.exist");
                    cy.get("#section2_title").should("have.text", "Section 2");
                    cy.get("#title2").should("not.exist");

                    cy.get("#name_input").should("have.value", "Me");
                    cy.get("#p3").should("have.text", "Hello, Me!");

                    shows(answer4Button, "correct");
                    cy.get("#ca").should("have.text", "0.75");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                    cy.log("back to third page");
                    cy.get("#pcontrols_next").click();
                    cy.get("#title1").should("not.exist");
                    cy.get("#section2_title").should("not.exist");
                    cy.get("#title2").should("have.text", "Page 3");

                    shows(answer4Button, "correct");
                    cy.get("#ca").should("have.text", "0.75");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                    shows(answer2Button, "incorrect");
                    cy.get(mathInput2DisplayAnchor).should(
                        "contain.text",
                        "2z",
                    );

                    shows(answer3Button, "correct");
                    cy.get(mathInput3DisplayAnchor).should(
                        "contain.text",
                        "2y",
                    );

                    cy.get("#ca").should("have.text", "0.75");

                    cy.log("back to second page");
                    cy.get("#prevPage_button").click();
                    cy.get("#title1").should("not.exist");
                    cy.get("#section2_title").should("have.text", "Section 2");
                    cy.get("#title2").should("not.exist");

                    cy.get("#name_input").should("have.value", "Me");
                    cy.get("#p3").should("have.text", "Hello, Me!");

                    shows(answer4Button, "correct");
                    cy.get("#ca").should("have.text", "0.75");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "4");
                });
            });

            cy.wait(2000); // make sure 1 second debounce is satisfied
            cy.reload();

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "a"); //wait for page to load

            cy.log("on page two");

            cy.get("#title1").should("not.exist");
            cy.get("#section2_title").should("have.text", "Section 2");
            cy.get("#title2").should("not.exist");

            cy.window().then(async (win) => {
                let mathInput4Anchor = "#answer4 textarea";
                let mathInput4DisplayAnchor = "#answer4 .mq-editable-field";
                let answer4Button = "#answer4 button.check-work";

                cy.get("#name_input").should("have.value", "Me");
                cy.get("#p3").should("have.text", "Hello, Me!");

                shows(answer4Button, "correct");
                cy.get("#ca").should("have.text", "0.75");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                cy.get("#name_input").clear().type("You{enter}");
                cy.get("#name_input").should("have.value", "You");
                cy.get("#p3").should("have.text", "Hello, You!");

                shows(answer4Button, "correct");
                cy.get("#ca").should("have.text", "0.75");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                cy.log("to third page");
                cy.get("#pcontrols_next").click();
                cy.get("#title1").should("not.exist");
                cy.get("#section2_title").should("not.exist");
                cy.get("#title2").should("have.text", "Page 3");

                shows(answer4Button, "correct");
                cy.get("#ca").should("have.text", "0.75");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "4");

                cy.window().then(async (win) => {
                    let mathInput2Anchor = "#answer2 textarea";
                    let mathInput2DisplayAnchor = "#answer2 .mq-editable-field";
                    let answer2Button = "#answer2 button.check-work";
                    let mathInput3Anchor = "#answer3 textarea";
                    let mathInput3DisplayAnchor = "#answer3 .mq-editable-field";
                    let answer3Button = "#answer3 button.check-work";

                    shows(answer2Button, "incorrect");
                    cy.get(mathInput2DisplayAnchor).should(
                        "contain.text",
                        "2z",
                    );
                    shows(answer3Button, "correct");
                    cy.get(mathInput3DisplayAnchor).should(
                        "contain.text",
                        "2y",
                    );

                    cy.get(mathInput3Anchor).type("{end}{backspace}q", {
                        force: true,
                    });
                    shows(answer3Button, "unvalidated");
                    cy.get(mathInput3Anchor).type("{enter}", { force: true });
                    shows(answer3Button, "incorrect");
                    cy.get("#ca").should("have.text", "0.5");
                    cy.get(mathInput3DisplayAnchor).should(
                        "contain.text",
                        "2q",
                    );

                    cy.get(mathInput4Anchor).type("{end}{backspace}3", {
                        force: true,
                    });
                    shows(answer4Button, "unvalidated");
                    cy.get(mathInput4Anchor).type("{enter}", { force: true });
                    shows(answer4Button, "incorrect");
                    cy.get("#ca").should("have.text", "0.25");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "3");

                    cy.get(mathInput2Anchor).type("{end}{backspace}x", {
                        force: true,
                    });
                    shows(answer2Button, "unvalidated");
                    cy.get(mathInput2Anchor).type("{enter}", { force: true });
                    shows(answer2Button, "correct");
                    cy.get("#ca").should("have.text", "0.5");
                    cy.get(mathInput2DisplayAnchor).should(
                        "contain.text",
                        "2x",
                    );

                    cy.log("back to second page");
                    cy.get("#pcontrols_previous").click();
                    cy.get("#title1").should("not.exist");
                    cy.get("#section2_title").should("have.text", "Section 2");
                    cy.get("#title2").should("not.exist");

                    cy.get("#name_input").should("have.value", "You");
                    cy.get("#p3").should("have.text", "Hello, You!");

                    shows(answer4Button, "incorrect");
                    cy.get("#ca").should("have.text", "0.5");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "3");

                    cy.log("to first page");
                    cy.get("#pcontrols_previous").click();
                    cy.get("#title1").should("have.text", "Page 1");
                    cy.get("#section2_title").should("not.exist");
                    cy.get("#title2").should("not.exist");

                    shows(answer4Button, "incorrect");
                    cy.get("#ca").should("have.text", "0.5");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "3");

                    cy.window().then(async (win) => {
                        let mathInput1Anchor = "#answer1 textarea";
                        let mathInput1DisplayAnchor =
                            "#answer1 .mq-editable-field";
                        let answer1Button = "#answer1 button.check-work";

                        shows(answer1Button, "correct");
                        cy.get(mathInput1DisplayAnchor).should(
                            "contain.text",
                            "2",
                        );

                        cy.get(mathInput1Anchor).type("{end}-", {
                            force: true,
                        });
                        shows(answer1Button, "unvalidated");
                        cy.get(mathInput1Anchor).type("{enter}", {
                            force: true,
                        });
                        shows(answer1Button, "incorrect");
                        cy.get(mathInput1DisplayAnchor).should(
                            "contain.text",
                            "2−",
                        );
                        cy.get("#ca").should("have.text", "0.25");

                        cy.log("back to second page");
                        cy.get("#pcontrols_next").click();
                        cy.get("#title1").should("not.exist");
                        cy.get("#section2_title").should(
                            "have.text",
                            "Section 2",
                        );
                        cy.get("#title2").should("not.exist");

                        cy.log("back to first page");
                        cy.get("#pcontrols_previous").click();
                        cy.get("#title1").should("have.text", "Page 1");
                        cy.get("#section2_title").should("not.exist");
                        cy.get("#title2").should("not.exist");

                        shows(answer1Button, "incorrect");
                        cy.get(mathInput1DisplayAnchor).should(
                            "contain.text",
                            "2−",
                        );

                        cy.log("to third page");

                        cy.get("#pcontrols_next").click();
                        cy.get("#title1").should("not.exist");
                        cy.get("#section2_title").should(
                            "have.text",
                            "Section 2",
                        );
                        cy.get("#title2").should("not.exist");

                        cy.get("#pcontrols_next").click();
                        cy.get("#title1").should("not.exist");
                        cy.get("#section2_title").should("not.exist");
                        cy.get("#title2").should("have.text", "Page 3");

                        shows(answer3Button, "incorrect");
                        cy.get(mathInput3DisplayAnchor).should(
                            "contain.text",
                            "2q",
                        );

                        shows(answer4Button, "incorrect");
                        cy.get(mathInput4DisplayAnchor).should(
                            "contain.text",
                            "3",
                        );

                        shows(answer2Button, "correct");
                        cy.get(mathInput2DisplayAnchor).should(
                            "contain.text",
                            "2x",
                        );
                        cy.get("#ca").should("have.text", "0.25");

                        cy.get(mathInput2Anchor)
                            .type("{end}:", { force: true })
                            .blur();
                        shows(answer2Button, "unvalidated");
                        cy.get(mathInput2DisplayAnchor).should(
                            "contain.text",
                            "2x:",
                        );
                        cy.get("#ca").should("have.text", "0.25");

                        cy.log("to second page");
                        cy.get("#pcontrols_previous").click();
                        cy.get("#title1").should("not.exist");
                        cy.get("#section2_title").should(
                            "have.text",
                            "Section 2",
                        );
                        cy.get("#title2").should("not.exist");

                        cy.log("back to third page");
                        cy.get("#pcontrols_next").click();
                        cy.get("#title1").should("not.exist");
                        cy.get("#section2_title").should("not.exist");
                        cy.get("#title2").should("have.text", "Page 3");

                        shows(answer2Button, "unvalidated");
                        cy.get(mathInput2DisplayAnchor).should(
                            "contain.text",
                            "2x:",
                        );
                        shows(answer3Button, "incorrect");
                        cy.get(mathInput3DisplayAnchor).should(
                            "contain.text",
                            "2q",
                        );
                        shows(answer4Button, "incorrect");
                        cy.get(mathInput4DisplayAnchor).should(
                            "contain.text",
                            "3",
                        );
                        cy.get("#ca").should("have.text", "0.25");
                    });
                });
            });

            cy.wait(2000); // wait for 1 second debounce
            cy.reload();

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "a"); //wait for page to load

            cy.log("on third page without first and second defined");
            cy.get("#title1").should("not.exist");
            cy.get("#section2_title").should("not.exist");
            cy.get("#title2").should("have.text", "Page 3");

            cy.window().then(async (win) => {
                let mathInput2Anchor = "#answer2 textarea";
                let mathInput2DisplayAnchor = "#answer2 .mq-editable-field";
                let answer2Button = "#answer2 button.check-work";
                let mathInput3Anchor = "#answer3 textarea";
                let mathInput3DisplayAnchor = "#answer3 .mq-editable-field";
                let answer3Button = "#answer3 button.check-work";
                let mathInput4Anchor = "#answer4 textarea";
                let mathInput4DisplayAnchor = "#answer4 .mq-editable-field";
                let answer4Button = "#answer4 button.check-work";

                shows(answer2Button, "unvalidated");
                cy.get(mathInput2DisplayAnchor).should("contain.text", "2x:");
                shows(answer3Button, "incorrect");
                cy.get(mathInput3DisplayAnchor).should("contain.text", "2q");
                shows(answer4Button, "incorrect");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "3");
                cy.get("#ca").should("have.text", "0.25");

                cy.log("to second page");
                cy.get("#pcontrols_previous").click();
                cy.get("#title1").should("not.exist");
                cy.get("#section2_title").should("have.text", "Section 2");
                cy.get("#title2").should("not.exist");

                cy.get("#name_input").should("have.value", "You");
                cy.get("#p3").should("have.text", "Hello, You!");

                shows(answer4Button, "incorrect");
                cy.get("#ca").should("have.text", "0.25");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "3");

                cy.log("back to third page");
                cy.get("#pcontrols_next").click();
                shows(answer2Button, "unvalidated");
                cy.get(mathInput2DisplayAnchor).should("contain.text", "2x:");
                shows(answer3Button, "incorrect");
                cy.get(mathInput3DisplayAnchor).should("contain.text", "2q");
                shows(answer4Button, "incorrect");
                cy.get(mathInput4DisplayAnchor).should("contain.text", "3");
                cy.get("#ca").should("have.text", "0.25");

                cy.log("to first page");
                cy.get("#pcontrols_previous").click();
                cy.get("#title1").should("not.exist");
                cy.get("#section2_title").should("have.text", "Section 2");
                cy.get("#title2").should("not.exist");

                cy.get("#pcontrols_previous").click();
                cy.get("#title1").should("have.text", "Page 1");
                cy.get("#section2_title").should("not.exist");
                cy.get("#title2").should("not.exist");

                cy.window().then(async (win) => {
                    let mathInput1Anchor = "#answer1 textarea";
                    let mathInput1DisplayAnchor = "#answer1 .mq-editable-field";
                    let answer1Button = "#answer1 button.check-work";

                    shows(answer1Button, "incorrect");
                    cy.get(mathInput1DisplayAnchor).should(
                        "contain.text",
                        "2−",
                    );
                    cy.get("#ca").should("have.text", "0.25");

                    shows(answer4Button, "incorrect");
                    cy.get(mathInput4DisplayAnchor).should("contain.text", "3");
                });
            });
        },
    );

    it("With weights", () => {
        let doenetML = `<document name="doc">
    <text name="a">a</text>
  
    <paginatorControls paginator="$pgn" name="pcontrols" />
  
    <paginator name="pgn">
      <problem name="problem1">
        <answer name="answer1" type="text">a</answer>
      </problem>
      <problem name="problem2" weight="2">
        <answer name="answer2" type="text">b</answer>
      </problem>
      <problem name="problem3" weight="3">
        <answer name="answer3" type="text">c</answer>
      </problem>
    </paginator>
  
    <p>Credit achieved: <number extend="$doc.creditAchieved" name="ca" /></p>
    </document>`;

        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowLocalState").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#a").should("have.text", "a"); //wait for page to load

        cy.window().then(async (win) => {
            let textInput1Anchor = "#answer1 input";
            let textInput1DisplayAnchor = "#answer1 .mq-editable-field";
            let answer1Button = "#answer1 button.check-work";

            cy.get("#problem1_title").should("have.text", "Problem 1");

            cy.get("#ca").should("have.text", "0");

            cy.get(textInput1Anchor).type("a{enter}");

            shows(answer1Button, "correct");
            cy.get("#ca").should("have.text", "0.167");

            cy.get("#pcontrols_next").click();
            cy.get("#problem2_title").should("have.text", "Problem 2");
            cy.get("#ca").should("have.text", "0.167");

            cy.wait(200);

            cy.window().then(async (win) => {
                let textInput2Anchor = "#answer2 input";
                let textInput2DisplayAnchor = "#answer2 .mq-editable-field";
                let answer2Button = "#answer2 button.check-work";

                shows(answer2Button, "unvalidated");

                cy.get("#pcontrols_next").click();
                cy.get("#problem3_title").should("have.text", "Problem 3");
                cy.get("#ca").should("have.text", "0.167");

                cy.window().then(async (win) => {
                    let textInput3Anchor = "#answer3 input";
                    let textInput3DisplayAnchor = "#answer3 .mq-editable-field";
                    let answer3Button = "#answer3 button.check-work";

                    shows(answer3Button, "unvalidated");

                    cy.get("#pcontrols_previous").click();
                    cy.get("#problem2_title").should("have.text", "Problem 2");
                    cy.get("#ca").should("have.text", "0.167");

                    cy.get(textInput2Anchor).type("b{enter}");

                    shows(answer2Button, "correct");
                    cy.get("#ca").should("have.text", "0.5");

                    cy.get("#pcontrols_previous").click();
                    cy.get("#problem1_title").should("have.text", "Problem 1");
                    cy.get("#ca").should("have.text", "0.5");

                    shows(answer1Button, "correct");

                    cy.get(textInput1Anchor).clear();
                    shows(answer1Button, "unvalidated");
                    cy.get(textInput1Anchor).type("{enter}");
                    shows(answer1Button, "incorrect");
                    cy.get("#ca").should("have.text", "0.333");

                    cy.get("#pcontrols_next").click();
                    cy.get("#problem2_title").should("have.text", "Problem 2");
                    cy.get("#ca").should("have.text", "0.333");

                    shows(answer2Button, "correct");

                    cy.get("#pcontrols_next").click();
                    cy.get("#problem3_title").should("have.text", "Problem 3");
                    cy.get("#ca").should("have.text", "0.333");

                    cy.get(textInput3Anchor).clear().type("c{enter}");
                    shows(answer3Button, "correct");
                    cy.get("#ca").should("have.text", "0.833");

                    cy.get("#pcontrols_previous").click();
                    cy.get("#problem2_title").should("have.text", "Problem 2");
                    cy.get("#ca").should("have.text", "0.833");

                    shows(answer2Button, "correct");
                });
            });
        });

        cy.wait(2000); // wait for 1 second debounce
        cy.reload();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#a").should("have.text", "a"); //wait for page to load

        cy.get("#problem2_title").should("have.text", "Problem 2");
        cy.get("#ca").should("have.text", "0.833");

        cy.get("#pcontrols_previous").click();
        cy.get("#problem1_title").should("have.text", "Problem 1");
        cy.get("#ca").should("have.text", "0.833");

        cy.get("#pcontrols_next").click();
        cy.get("#problem2_title").should("have.text", "Problem 2");
        cy.get("#ca").should("have.text", "0.833");

        cy.get("#pcontrols_next").click();
        cy.get("#problem3_title").should("have.text", "Problem 3");
        cy.get("#ca").should("have.text", "0.833");
    });

    knownFailure(
        "#2934",
        "with the readOnly flag, the paginator controls are disabled, where DoenetViewer keeps them",
        "Paginator controls ignore read only flag",
        () => {
            let doenetML = `<document name="doc">
    <paginatorControls paginator="$pgn" name="pcontrols" />
  
    <paginator name="pgn">
      <problem>
        <title name="title1">Problem 1</title>
        <p>1: <answer type="text"><textInput name="ti1"/><award>1</award></answer></p>
      </problem>
      <problem>
        <title name="title2">Problem 2</title>
        <p>2: <answer type="text"><textInput name="ti2"/><award>2</award></answer></p>
      </problem>
    </paginator>
    <p>Credit achieved: <number extend="$doc.creditAchieved" name="ca" /></p>
    </document>`;

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#title1").should("have.text", "Problem 1");

            cy.get("#ti1_input").type("1{enter}");
            cy.get("#ti1_input").should("have.value", "1");

            shows("#ti1_button", "correct");
            cy.get("#ca").should("have.text", "0.5");

            cy.get("#pcontrols_next").click();
            cy.get("#title2").should("have.text", "Problem 2");

            cy.get("#ti2_input").type("2");
            cy.get("#ti2_input").should("have.value", "2");
            shows("#ti2_button", "unvalidated");
            cy.get("#ca").should("have.text", "0.5");

            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_readOnly").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            cy.get("#title1").should("have.text", "Problem 1");

            cy.get("#ti1_input").should("be.disabled");
            cy.get("#ti1_button").should("be.disabled");

            cy.get("#pcontrols_next").click();
            cy.get("#title2").should("have.text", "Problem 2");

            cy.get("#ti2_input").should("be.disabled");
            cy.get("#ti2_button").should("be.disabled");

            cy.get("#pcontrols_previous").click();
            cy.get("#title1").should("have.text", "Problem 1");
            cy.get("#ti1_input").should("be.disabled");
            cy.get("#ti1_button").should("be.disabled");
        },
    );

    it("Conditional content data is saved", () => {
        const doenetML = `
    <paginatorControls paginator="$pgn" name="pcontrols" />

    <paginator name="pgn">

    <problem name="problem1">

      <setup>
        <selectFromSequence from="1" to="2" name="n" />
      </setup>

      <conditionalContent name="cc">
        <case condition="$n=1">
        <p>Answer x: <answer name="answer">x</answer></p>
        </case>
        <case condition="$n=2">
        <p>Answer y: <answer name="answer">y</answer></p>
        </case>
      </conditionalContent>

      <conditionalContent condition="$n=1" name="cc1">
        <p>Answer 2x: <answer name="a">2x</answer></p>
      </conditionalContent>
      <conditionalContent condition="$n=2" name="cc2">
        <p>Answer 2y: <answer name="a">2y</answer></p>
      </conditionalContent>
    </problem>

    <problem name="problem2">

      <setup>
        <number name="n">1</number>
      </setup>

      <conditionalContent name="cc1">
        <case condition="$n=1">
        <p>Answer 1: <answer name="answer">1</answer></p>
        </case>
        <else>
        <p>Answer 1b: <answer name="answer">1b</answer></p>
        </else>
      </conditionalContent>

      <conditionalContent condition="$n=1" name="cc2">
        <p>Answer 2: <answer name="answer">2</answer></p>
      </conditionalContent>

    </problem>
    </paginator>

    <p>Credit achieved: <number extend="$doc.creditAchieved" name="ca" /></p>
    `;

        // The answers inside the shown page, in order. The original looked
        // their inputs up by qualified name (`problem1.cc.answer`) in the
        // core's state; the prototype's ids for them name the case drawn
        // (`cc:2.answer`), so they are found by order instead.
        const field = (page, i) => cy.get(`#${page} textarea`).eq(i);
        const shown = (page, i) => cy.get(`#${page} .mq-editable-field`).eq(i);
        const button = (page, i) => cy.get(`#${page} button.check-work`).eq(i);
        const verdict = (page, i, kind) =>
            button(page, i).should("have.class", `check-work-${kind}`);

        function checkPage1(correctAnswer) {
            shown("problem1", 0).should("contain.text", correctAnswer);
            verdict("problem1", 0, "correct");
            shown("problem1", 1).should("contain.text", `2${correctAnswer}`);
            verdict("problem1", 1, "correct");
        }
        function checkPage2() {
            shown("problem2", 0).should("contain.text", "1");
            verdict("problem2", 0, "correct");
            shown("problem2", 1).should("contain.text", "2");
            verdict("problem2", 1, "correct");
        }

        setRunnerFlag("allowLocalState");
        loadPrototype(`<document name="doc">${doenetML}</document>`);

        cy.get("#problem1_title").should("have.text", "Problem 1");
        cy.get("#ca").should("have.text", "0");

        // Which case `n` selected is read from the prompt drawn.
        cy.get("#problem1").should("contain.text", "Answer 2");
        cy.get("#problem1")
            .invoke("text")
            .then((text) => {
                const correctAnswer = text.includes("Answer 2x") ? "x" : "y";

                field("problem1", 0).type(correctAnswer, { force: true });
                shown("problem1", 0).should("contain.text", correctAnswer);
                button("problem1", 0).click();
                cy.get("#ca").should("have.text", "0.25");

                field("problem1", 1).type(`2${correctAnswer}`, {
                    force: true,
                });
                shown("problem1", 1).should(
                    "contain.text",
                    `2${correctAnswer}`,
                );
                button("problem1", 1).click();
                cy.get("#ca").should("have.text", "0.5");

                cy.get("#pcontrols_next").click();
                cy.get("#problem2_title").should("have.text", "Problem 2");
                cy.get("#ca").should("have.text", "0.5");

                cy.get("#pcontrols_previous").click();
                cy.get("#problem1_title").should("have.text", "Problem 1");
                cy.get("#ca").should("have.text", "0.5");
                checkPage1(correctAnswer);

                cy.get("#pcontrols_next").click();
                cy.get("#problem2_title").should("have.text", "Problem 2");
                cy.get("#ca").should("have.text", "0.5");

                field("problem2", 0).type("1{enter}", { force: true });
                shown("problem2", 0).should("contain.text", "1");
                verdict("problem2", 0, "correct");
                cy.get("#ca").should("have.text", "0.75");

                field("problem2", 1).type("2{enter}", { force: true });
                shown("problem2", 1).should("contain.text", "2");
                verdict("problem2", 1, "correct");
                cy.get("#ca").should("have.text", "1");

                cy.get("#pcontrols_previous").click();
                cy.get("#problem1_title").should("have.text", "Problem 1");
                cy.get("#ca").should("have.text", "1");
                checkPage1(correctAnswer);

                cy.get("#pcontrols_next").click();
                cy.get("#problem2_title").should("have.text", "Problem 2");
                cy.get("#ca").should("have.text", "1");
                checkPage2();

                cy.wait(2000); // the local state is saved after a debounce

                cy.log("Load another document, then this one again");
                loadPrototype("<text name='b'>b</text>");
                cy.get("#b").should("have.text", "b");
                loadPrototype(`<document name="doc">${doenetML}</document>`);

                cy.get("#problem2_title").should("have.text", "Problem 2");
                cy.get("#ca").should("have.text", "1");
                checkPage2();

                cy.get("#pcontrols_previous").click();
                cy.get("#problem1_title").should("have.text", "Problem 1");
                cy.get("#ca").should("have.text", "1");
                checkPage1(correctAnswer);
            });
    });
});

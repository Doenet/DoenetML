/**
 * `variants/specifysinglevariant.cy.js` ported to the prototype viewer on
 * the cells core (#2934): each load is sent to the prototype
 * (`usePrototype`), with local state on (`allowLocalState`), so a reload
 * restores the variant of the attempt from IndexedDB.
 *
 * The original reads what each variant selected from
 * `returnAllStateVariables1` (a select's value, a choice input's
 * `choiceOrder` and `choiceTexts`, a sequence's `selectedIndices`). Here it
 * is read from what is drawn: the selected text or number, and a choice
 * input's choices in the order shown (a block input's labels, an inline
 * input's menu). The order and the texts together stand for `choiceOrder`
 * and `choiceTexts`, and a selected value for its index.
 *
 * Author-visible ids: what a `<select name="item">` or a
 * `<selectFromSequence name="m">` selects is `#item:1` or `#m:1` in the
 * prototype, where `DoenetViewer` gives the select's own name; a `<p
 * name="par">` inside the selected option is `#par` (`DoenetViewer`:
 * `#p.par`). The math input an `<answer name="ans">` makes for itself is
 * `#ans:1` and its button `#ans:1_button`; `DoenetViewer` gives them its
 * internal `_id_` ids, which the original finds through the core.
 */
import { cesc } from "@doenet/utils";
import { knownFailure, openInlineChoiceMenu } from "./prototype";

/** The choices of the choice input `name`, in the order shown. */
function choicesShown(name, inline) {
    if (!inline) {
        return cy
            .get(`#${name} label`)
            .should("have.length", 5)
            .then(($labels) => [...$labels].map((l) => l.innerText.trim()));
    }
    cy.get(`#${name}`).click();
    let texts;
    openInlineChoiceMenu()
        .find('[role="option"]')
        .should("have.length", 5)
        .then(($options) => {
            texts = [...$options].map((o) => o.innerText.trim());
        });
    cy.get("body").type("{esc}");
    return cy.then(() => texts);
}

/** The four choice inputs' choices, in the order shown, as one list. */
function allChoicesShown() {
    const all = [];
    for (const [name, inline] of [
        ["c1", false],
        ["c2", true],
        ["c3", false],
        ["c4", true],
    ]) {
        choicesShown(name, inline).then((texts) => {
            all.push(...texts);
        });
    }
    return cy.wrap(all);
}

function newAttemptAndReload() {
    cy.get("#testRunner_toggleControls").click();
    cy.get("#testRunner_newAttempt").click();
    cy.wait(100);
    cy.get("#testRunner_toggleControls").click();
    cy.reload();
}

function allowLocalState() {
    cy.get("#testRunner_toggleControls").click();
    cy.get("#testRunner_allowLocalState").click();
    cy.wait(100);
    cy.get("#testRunner_toggleControls").click();
}

function load(doenetML, requestedVariantIndex) {
    cy.window().then((win) => {
        win.postMessage(
            { doenetML, requestedVariantIndex, usePrototype: true },
            "*",
        );
    });
}

describe(
    "Prototype Specifying single variant document tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        const nestedSelects = `
    <variantControl numVariants="100" uniqueVariants="false"/>

    <select name="p">
      <option><p name="par">Favorite color:
        <select name="item">
          <option><text>red</text></option>
          <option><text>orange</text></option>
          <option><text>green</text></option>
          <option><text>white</text></option>
          <option><text>chartreuse</text></option>
        </select>
      </p></option>
      <option><p name="par">Selected number:
        <select name="item">
          <option><text><selectFromSequence from="1000" to="2000" /></text></option>
          <option><text><selectFromSequence from="-1000" to="-900" /></text></option>
        </select>
      </p></option>
      <option><p name="par">Chosen letter: <select name="item"><option><selectFromSequence type="letters" to="g" /></option></select></p></option>
      <option><p name="par">Variable: <select type="text" name="item">u v w x z y</select></p></option>
    </select>
    <p>Enter item $item as text: <answer><textInput name="textInput1"/><award><text>$(p.item)</text></award></answer></p>
    `;

        knownFailure(
            "CORE-REQUESTS row 71",
            "the cells core refuses $item, which is a text in one option and a selectFromSequence in another",
            "nested selects, reload",
            () => {
                allowLocalState();

                const firstStringsToInd = {
                    "Favorite color:": 0,
                    "Selected number:": 1,
                    "Chosen letter:": 2,
                    "Variable:": 3,
                };

                for (let ind = 1; ind <= 5; ind++) {
                    if (ind > 1) {
                        newAttemptAndReload();
                    }
                    const doenetML = `<text name="a">${ind}</text>${nestedSelects}`;
                    load(doenetML, 3 * ind);
                    cy.get("#a").should("have.text", `${ind}`);

                    let variantInd, secondValue;
                    cy.get("#par")
                        .invoke("text")
                        .then((text) => {
                            variantInd =
                                firstStringsToInd[
                                    text.trim().split(":")[0] + ":"
                                ];
                            expect(variantInd).not.eq(undefined);
                        });
                    cy.get("#item\\:1")
                        .invoke("text")
                        .then((text) => {
                            secondValue = text.trim();
                            if (variantInd === 0) {
                                expect([
                                    "red",
                                    "orange",
                                    "green",
                                    "white",
                                    "chartreuse",
                                ]).to.include(secondValue);
                            } else if (variantInd === 1) {
                                const num = Number(secondValue);
                                expect(Number.isInteger(num)).eq(true);
                                if (num > 0) {
                                    expect(num).gte(1000).lte(2000);
                                } else {
                                    expect(num).gte(-1000).lte(-900);
                                }
                            } else if (variantInd === 2) {
                                expect([
                                    "a",
                                    "b",
                                    "c",
                                    "d",
                                    "e",
                                    "f",
                                    "g",
                                ]).to.include(secondValue);
                            } else {
                                expect([
                                    "u",
                                    "v",
                                    "w",
                                    "x",
                                    "z",
                                    "y",
                                ]).to.include(secondValue);
                            }
                            cy.get("#textInput1_input").type(
                                `${secondValue}{enter}`,
                            );
                        });
                    cy.get("#textInput1_button").should(
                        "contain.text",
                        "Correct",
                    );

                    cy.wait(2000); // the save debounce
                    cy.reload();

                    // No variant requested: the attempt's is loaded from
                    // IndexedDB.
                    load(doenetML);
                    cy.get("#a").should("have.text", `${ind}`);
                    cy.get("#textInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#par")
                        .invoke("text")
                        .then((text) => {
                            expect(
                                firstStringsToInd[
                                    text.trim().split(":")[0] + ":"
                                ],
                            ).eq(variantInd);
                        });
                    cy.get("#item\\:1")
                        .invoke("text")
                        .then((text) => expect(text.trim()).eq(secondValue));

                    cy.get("#textInput1_input").type(`{end}X`);
                    cy.get("#textInput1_button").click();
                    cy.get("#textInput1_button").should(
                        "contain.text",
                        "Incorrect",
                    );
                    cy.get("#textInput1_input").type(`{end}{backspace}`);
                    cy.get("#textInput1_button").click();
                    cy.get("#textInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                }
            },
        );

        knownFailure(
            "CORE-REQUESTS row 79",
            "a choice holding a <lorem> has an empty selectedValue; a reload with no variant requested picks a new one (#3996)",
            "choiceInputs, reload",
            () => {
                allowLocalState();

                const lorem =
                    `<choice><lorem generateWords="3" /></choice>`.repeat(5);
                const choiceDoc = `
    <variantControl numVariants="100"/>
    <p><choiceInput shuffleOrder name="c1">${lorem}</choiceInput></p>
    <p><choiceInput shuffleOrder inline name="c2">${lorem}</choiceInput></p>
    <p><choiceInput name="c3">${lorem}</choiceInput></p>
    <p><choiceInput inline name="c4">${lorem}</choiceInput></p>
    <p><text extend="$c1.selectedValue" name="c1v" /></p>
    `;

                let originalChoices;

                for (let ind = 1; ind <= 4; ind++) {
                    if (ind > 1) {
                        newAttemptAndReload();
                    }
                    const doenetML = `<text name="text1">${ind}</text>${choiceDoc}`;
                    load(doenetML, ind);
                    cy.get("#text1").should("have.text", `${ind}`);

                    let shown;
                    allChoicesShown().then((all) => {
                        expect(all).not.eqls(originalChoices);
                        originalChoices = all;
                        shown = all;
                    });

                    // Select a choice, so that the state is saved to IndexedDB.
                    cy.get("#c1 input").eq(0).click();
                    cy.then(() => cy.get("#c1v").should("have.text", shown[0]));
                    cy.get("#c1 input").eq(0).should("be.checked");

                    cy.wait(2000); // the save debounce
                    cy.reload();

                    // No variant requested: the attempt's is loaded from
                    // IndexedDB.
                    load(doenetML);
                    cy.get("#text1").should("have.text", `${ind}`);

                    allChoicesShown().then((all) => {
                        expect(all).eqls(originalChoices);
                    });

                    cy.get("#c1 input").eq(0).should("be.checked");
                    cy.get("#c1 input").eq(1).click();
                    cy.then(() => cy.get("#c1v").should("have.text", shown[1]));
                    cy.get("#c1 input").eq(0).should("not.be.checked");
                    cy.get("#c1 input").eq(1).should("be.checked");
                }
            },
        );

        knownFailure(
            "#3996",
            "a reload with local state and no variant requested picks a new variant",
            "excluded sequence items, reload",
            () => {
                allowLocalState();

                for (let ind = 1; ind <= 4; ind++) {
                    const doenetML = `
      <text name="text1">${ind}</text>
      <variantControl numVariants="100"/>
      <selectFromSequence from="1" to="2000000000" exclude="2000000000 3000000000 4000000000 5000000000 6000000000 8000000000 9000000000 1100000000 1200000000 1300000000 1400000000 1500000000 1600000000 1700000000 1900000000" name="m" />
      <selectFromSequence from="1" to="20" exclude="2 3 4 5 6 8 9 11 12 13 14 15 16 17 19" name="n" />
      <p>Enter $m: <answer><mathInput name="mathInput1" /><award>$m</award></answer></p>
      <p>Enter $n: <answer><mathInput name="mathInput2" /><award>$n</award></answer></p>

      `;
                    if (ind > 1) {
                        newAttemptAndReload();
                    }
                    load(doenetML, ind);
                    cy.get("#text1").should("have.text", `${ind}`);

                    let m, n;
                    cy.get("#m\\:1")
                        .invoke("text")
                        .then((text) => {
                            m = text.trim();
                        });
                    cy.get("#n\\:1")
                        .invoke("text")
                        .then((text) => {
                            n = text.trim();
                            expect(["1", "7", "10", "18", "20"]).to.include(n);
                        });
                    cy.then(() => {
                        cy.get("#mathInput1 textarea").type(`${m}{enter}`, {
                            force: true,
                        });
                        cy.get("#mathInput2 textarea").type(`${n}{enter}`, {
                            force: true,
                        });
                    });
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Correct",
                    );

                    cy.wait(2000); // the save debounce
                    cy.reload();

                    // No variant requested: the attempt's is loaded from
                    // IndexedDB.
                    load(doenetML);
                    cy.get("#text1").should("have.text", `${ind}`);

                    cy.then(() => {
                        cy.get("#m\\:1").should("have.text", m);
                        cy.get("#n\\:1").should("have.text", n);
                    });
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Correct",
                    );

                    cy.get("#mathInput1 textarea").type(`{end}X`, {
                        force: true,
                    });
                    cy.get("#mathInput2 textarea").type(`{end}X`, {
                        force: true,
                    });
                    cy.get("#mathInput1_button").click();
                    cy.get("#mathInput2_button").click();
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Incorrect",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Incorrect",
                    );

                    cy.get("#mathInput1 textarea").type(`{end}{backspace}`, {
                        force: true,
                    });
                    cy.get("#mathInput2 textarea").type(`{end}{backspace}`, {
                        force: true,
                    });
                    cy.get("#mathInput1_button").click();
                    cy.get("#mathInput2_button").click();
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Correct",
                    );
                }
            },
        );

        knownFailure(
            "CORE-REQUESTS row 75",
            "the answer of a group copied with extend draws no input (#g2.ans has a button and no math input)",
            "replacements of composites are not included in generated variant info, reload",
            () => {
                allowLocalState();

                const groupsDoc = `
    <group name="g">
      <choiceInput shuffleOrder name="ci">
        <choice>a</choice>
        <choice>b</choice>
        <choice>c</choice>
      </choiceInput>
      <p name="p1">Selected value: $ci</p>
      <p name="p2">Enter <selectFromSequence name="n" />. <answer name="ans">$n</answer></p>
    </group>

    <group extend="$g" name="g2" />

    <group copyWithState="$g" name="g3" />

    <p name="p3">Enter <selectFromSequence name="m" />. <answer name="ans">$m</answer></p>
    `;
                const doenetML = `
      <text name="text1">1</text>${groupsDoc}`;

                // The math input an answer makes for itself, and its button:
                // `#<answer>:1` and `#<answer>:1_button` in the prototype.
                const answers = ["g.ans", "g2.ans", "g3.ans", "p3.ans"];
                const input = (i) => cesc(`#${answers[i]}:1`) + " textarea";
                const button = (i) => cesc(`#${answers[i]}:1_button`);
                const choiceInput = (group, i) =>
                    cesc(`#${group}ci_choice${i}_input`);

                load(doenetML, 1);
                cy.get("#text1").should("have.text", "1");

                let order, n, m;
                cy.get(choiceInput("", 1))
                    .parent()
                    .then(($labels) => {
                        order = [1, 2, 3].map((i) =>
                            Cypress.$(choiceInput("", i)).parent().text(),
                        );
                        expect([...order].sort()).eqls(["a", "b", "c"]);
                    });
                cy.get(cesc("#n:1"))
                    .invoke("text")
                    .then((t) => {
                        n = Number(t);
                    });
                cy.get(cesc("#m:1"))
                    .invoke("text")
                    .then((t) => {
                        m = Number(t);
                    });

                function checkChoiceOrders() {
                    cy.then(() => {
                        for (const group of ["", "g2.", "g3."]) {
                            for (let i = 1; i <= 3; i++) {
                                cy.get(choiceInput(group, i))
                                    .parent()
                                    .should("have.text", order[i - 1]);
                            }
                        }
                        cy.get("#p2").should("contain.text", `Enter ${n}`);
                        cy.get(cesc("#g2.p2")).should(
                            "contain.text",
                            `Enter ${n}`,
                        );
                        cy.get(cesc("#g3.p2")).should(
                            "contain.text",
                            `Enter ${n}`,
                        );
                        cy.get("#p3").should("contain.text", `Enter ${m}`);
                    });
                }

                function checkSelections() {
                    cy.then(() => {
                        cy.get(choiceInput("", 2)).should("be.checked");
                        cy.get(choiceInput("g2.", 2)).should("be.checked");
                        cy.get(choiceInput("g3.", 1)).should("be.checked");
                        cy.get("#p1").should(
                            "have.text",
                            `Selected value: ${order[1]}`,
                        );
                        cy.get(cesc("#g2.p1")).should(
                            "have.text",
                            `Selected value: ${order[1]}`,
                        );
                        cy.get(cesc("#g3.p1")).should(
                            "have.text",
                            `Selected value: ${order[0]}`,
                        );
                    });
                }

                checkChoiceOrders();

                cy.get(choiceInput("", 2)).click();
                cy.get(choiceInput("", 2)).should("be.checked");
                cy.get(choiceInput("g2.", 2)).should("be.checked");
                cy.get(choiceInput("g3.", 2)).should("not.be.checked");
                cy.then(() => {
                    cy.get("#p1").should(
                        "have.text",
                        `Selected value: ${order[1]}`,
                    );
                    cy.get(cesc("#g2.p1")).should(
                        "have.text",
                        `Selected value: ${order[1]}`,
                    );
                    cy.get(cesc("#g3.p1")).should(
                        "have.text",
                        `Selected value: ＿`,
                    );
                });

                cy.get(choiceInput("g3.", 1)).click();
                checkSelections();

                cy.then(() => {
                    cy.get(input(1)).type(`${n}{enter}`, { force: true });
                });
                cy.get(button(0)).should("contain.text", "Correct");
                cy.get(button(1)).should("contain.text", "Correct");
                cy.get(button(2)).should("contain.text", "Check Work");
                cy.get(button(3)).should("contain.text", "Check Work");
                cy.then(() => {
                    cy.get(input(2)).type(`${n}{enter}`, { force: true });
                });
                cy.get(button(2)).should("contain.text", "Correct");
                cy.then(() => {
                    cy.get(input(3)).type(`${m}{enter}`, { force: true });
                });
                cy.get(button(3)).should("contain.text", "Correct");

                cy.wait(2000); // the save debounce
                cy.reload();

                load(doenetML, 1);
                cy.get("#text1").should("have.text", "1");

                checkChoiceOrders();
                checkSelections();

                for (let i = 0; i < 4; i++) {
                    cy.get(button(i)).should("contain.text", "Correct");
                }

                cy.then(() => {
                    cy.get(input(0)).type(
                        `{end}{backspace}{backspace}${n + 1}`,
                        { force: true },
                    );
                    cy.get(button(1)).click();
                    cy.get(button(0)).should("contain.text", "Incorrect");
                    cy.get(button(1)).should("contain.text", "Incorrect");
                    cy.get(input(1)).type(`{end}{backspace}{backspace}${n}`, {
                        force: true,
                    });
                    cy.get(button(0)).click();
                    cy.get(button(0)).should("contain.text", "Correct");
                    cy.get(button(1)).should("contain.text", "Correct");

                    cy.get(input(2)).type(
                        `{end}{backspace}{backspace}${n + 1}`,
                        { force: true },
                    );
                    cy.get(button(2)).click();
                    cy.get(button(2)).should("contain.text", "Incorrect");
                    cy.get(input(2)).type(`{end}{backspace}{backspace}${n}`, {
                        force: true,
                    });
                    cy.get(button(2)).click();
                    cy.get(button(2)).should("contain.text", "Correct");

                    cy.get(input(3)).type(
                        `{end}{backspace}{backspace}${m + 1}`,
                        { force: true },
                    );
                    cy.get(button(3)).click();
                    cy.get(button(3)).should("contain.text", "Incorrect");
                    cy.get(input(3)).type(`{end}{backspace}{backspace}${m}`, {
                        force: true,
                    });
                    cy.get(button(3)).click();
                    cy.get(button(3)).should("contain.text", "Correct");
                });
            },
        );
    },
);

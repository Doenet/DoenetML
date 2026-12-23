/**
 * `tagSpecific/choiceinput.cy.js`, ported to the prototype viewer on the
 * cells core (#2934, family 3 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352). A block choice input's fields
 * are found inside it, `#ci input`, in the order shown; the shuffled order is
 * read from what is drawn, not from the core's state. The original's
 * `.doenet-viewer`, the viewer's scroll container, is the prototype's
 * `.doenet-document`.
 */
import { knownFailure, loadPrototype, openInlineChoiceMenu } from "./prototype";

/** The choices of the block choice input `name`, in the order shown. */
function blockChoiceTexts(name) {
    return cy
        .get(`#${name} label`)
        .should("have.length.at.least", 1)
        .then(($labels) => [...$labels].map((label) => label.innerText.trim()));
}

/** Open the inline choice input `name` and pick the choice `text`. */
function pickInline(name, text) {
    cy.get(`#${name}`).click();
    openInlineChoiceMenu().within(() => {
        cy.contains(text).click({ force: true });
    });
}

const getOpenInlineChoiceMenu = openInlineChoiceMenu;

describe("Prototype choiceInput tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    knownFailure(
        "#3722",
        "with nothing chosen the value is an empty text, and selectedValues a blank (#3691)",
        "with nothing chosen, the value and index are blank and the lists empty",
        () => {
            loadPrototype(`
    <choiceInput name="ci1" inline placeHolder="Choose animal">
      <choice>cat</choice>
      <choice>dog</choice>
    </choiceInput>
    <choiceInput name="ci2" selectMultiple>
      <choice>cat</choice>
      <choice>dog</choice>
    </choiceInput>

    <p name="p1">Selected value: $ci1.selectedValue</p>
    <p name="p2">Selected index: $ci1.selectedIndex</p>
    <p name="p3">Selected values: $ci2.selectedValues</p>
    <p name="p4">Selected indices: $ci2.selectedIndices</p>
    `);

            cy.get("#p1").should("have.text", "Selected value: ＿");
            cy.get("#p2").should("have.text", "Selected index: ＿");
            cy.get("#p3").should("have.text", "Selected values: ");
            cy.get("#p4").should("have.text", "Selected indices: ");
        },
    );

    knownFailure(
        "#3693",
        "a choice has no disabled on the cells core",
        "disabled choice with inline choiceInput",
        () => {
            loadPrototype(`
    <choiceInput name="choiceInput1" inline placeHolder="Choose animal">
      <choice name="choice1">cat</choice>
      <choice name="choice2">dog</choice>
      <choice name="choice3" disabled>monkey</choice>
      <choice name="choice4">mouse</choice>
    </choiceInput>

    <p name="p1">Selected value: $choiceInput1.selectedValue</p>
    <p name="p2">Selected index: $choiceInput1.selectedIndex</p>
    `);

            const choices = ["cat", "dog", "monkey", "mouse"];

            for (let i = 0; i < 4; i++) {
                if (i === 2) {
                    cy.get("#choiceInput1").click();
                    openInlineChoiceMenu().within(() => {
                        cy.contains(choices[i])
                            .closest('[role="option"]')
                            .should("have.attr", "aria-disabled", "true");
                    });
                    cy.get("#choiceInput1").click();
                } else {
                    pickInline("choiceInput1", choices[i]);
                    cy.get("#p1").should(
                        "have.text",
                        "Selected value: " + choices[i],
                    );
                    cy.get("#p2").should(
                        "have.text",
                        "Selected index: " + (i + 1),
                    );
                }
            }
        },
    );

    knownFailure(
        "#3693",
        "a choice has no hide on the cells core",
        "hidden choice with inline choiceInput",
        () => {
            loadPrototype(`
    <choiceInput name="choiceInput1" inline placeHolder="Choose animal">
      <choice name="choice1">cat</choice>
      <choice name="choice2">dog</choice>
      <choice name="choice3" hide>monkey</choice>
      <choice name="choice4">mouse</choice>
    </choiceInput>

    <p name="p1">Selected value: $choiceInput1.selectedValue</p>
    <p name="p2">Selected index: $choiceInput1.selectedIndex</p>
    `);

            const choices = ["cat", "dog", "monkey", "mouse"];

            for (let i = 0; i < 4; i++) {
                if (i === 2) {
                    cy.get("#choiceInput1").click();
                    openInlineChoiceMenu().within(() => {
                        cy.contains(choices[i]).should("not.exist");
                    });
                    cy.get("#choiceInput1").click();
                } else {
                    pickInline("choiceInput1", choices[i]);
                    cy.get("#p1").should(
                        "have.text",
                        "Selected value: " + choices[i],
                    );
                    cy.get("#p2").should(
                        "have.text",
                        "Selected index: " + (i + 1),
                    );
                }
            }
        },
    );

    knownFailure(
        "#3693",
        "a choice has no disabled on the cells core",
        "disabled choice with block choiceInput",
        () => {
            loadPrototype(`
    <choiceInput name="choiceInput1">
      <choice name="choice1">cat</choice>
      <choice name="choice2">dog</choice>
      <choice name="choice3" disabled>monkey</choice>
      <choice name="choice4">mouse</choice>
    </choiceInput>

    <p name="p1">Selected value: $choiceInput1.selectedValue</p>
    <p name="p2">Selected index: $choiceInput1.selectedIndex</p>
    `);

            const choices = ["cat", "dog", "monkey", "mouse"];
            blockChoiceTexts("choiceInput1").should("eql", choices);

            for (let i = 0; i < 4; i++) {
                if (i === 2) {
                    cy.get("#choiceInput1 input").eq(i).should("be.disabled");
                } else {
                    cy.get("#choiceInput1 input").eq(i).click();
                    cy.get("#p1").should(
                        "have.text",
                        "Selected value: " + choices[i],
                    );
                    cy.get("#p2").should(
                        "have.text",
                        "Selected index: " + (i + 1),
                    );
                    cy.get("#choiceInput1 input").eq(i).should("be.checked");
                }
            }
        },
    );

    knownFailure(
        "#3693",
        "a choice has no hide on the cells core",
        "hidden choice with block choiceInput",
        () => {
            loadPrototype(`
    <choiceInput name="choiceInput1">
      <choice name="choice1">cat</choice>
      <choice name="choice2">dog</choice>
      <choice name="choice3" hide>monkey</choice>
      <choice name="choice4">mouse</choice>
    </choiceInput>

    <p name="p1">Selected value: $choiceInput1.selectedValue</p>
    <p name="p2">Selected index: $choiceInput1.selectedIndex</p>
    `);

            blockChoiceTexts("choiceInput1").should("eql", [
                "cat",
                "dog",
                "mouse",
            ]);

            // The hidden choice keeps its index: mouse is the fourth.
            const shown = [
                ["cat", 1],
                ["dog", 2],
                ["mouse", 4],
            ];
            shown.forEach(([text, index], i) => {
                cy.get("#choiceInput1 input").eq(i).click();
                cy.get("#p1").should("have.text", "Selected value: " + text);
                cy.get("#p2").should("have.text", "Selected index: " + index);
            });
        },
    );

    it("embedded textInputs stay visible inside non-inline choices", () => {
        loadPrototype(`
    <choiceInput name="radioCi">
      <choice><textInput name="radioTi" prefill="alpha" /></choice>
      <choice>dog</choice>
    </choiceInput>

    <choiceInput name="checkboxCi" selectMultiple>
      <choice><textInput name="checkboxTi" prefill="beta" /></choice>
      <choice>cat</choice>
    </choiceInput>
    `);

        cy.get("#radioTi_input")
            .should("be.visible")
            .should("have.value", "alpha");
        cy.get("#checkboxTi_input")
            .should("be.visible")
            .should("have.value", "beta");

        cy.get("#radioTi_input").click();
        cy.get("#radioTi_input").should("be.focused");
        cy.get("#radioCi input").first().should("not.be.checked");

        cy.get("#checkboxTi_input").click();
        cy.get("#checkboxTi_input").should("be.focused");
        cy.get("#checkboxCi input").first().should("not.be.checked");

        cy.get("#radioTi_input").type("{end}1");
        cy.get("#checkboxTi_input").type("{end}2");

        cy.get("#radioTi_input").should("have.value", "alpha1");
        cy.get("#checkboxTi_input").should("have.value", "beta2");
        cy.get("#radioCi input").first().should("not.be.checked");
        cy.get("#checkboxCi input").first().should("not.be.checked");
    });

    it("clicking embedded mathInputs does not activate non-inline choices", () => {
        loadPrototype(`
    <choiceInput name="radioCi">
      <choice><mathInput name="radioMi" /></choice>
      <choice>dog</choice>
    </choiceInput>

    <choiceInput name="checkboxCi" selectMultiple>
      <choice><mathInput name="checkboxMi" /></choice>
      <choice>cat</choice>
    </choiceInput>
    `);

        cy.get("#radioMi .mq-editable-field").click();
        cy.get("#radioMi textarea")
            .should("be.focused")
            .type("x", { force: true });
        cy.get("#radioMi .mq-editable-field").should("contain.text", "x");
        cy.get("#radioCi input[type=radio]").first().should("not.be.checked");

        cy.get("#checkboxMi .mq-editable-field").click();
        cy.get("#checkboxMi textarea")
            .should("be.focused")
            .type("y", { force: true });
        cy.get("#checkboxMi .mq-editable-field").should("contain.text", "y");
        cy.get("#checkboxCi input[type=checkbox]")
            .first()
            .should("not.be.checked");
    });

    it("clicking embedded booleanInputs does not activate non-inline choices", () => {
        loadPrototype(`
    <choiceInput name="radioCi">
      <choice><booleanInput name="radioBi" /></choice>
      <choice>dog</choice>
    </choiceInput>

    <choiceInput name="checkboxCi" selectMultiple>
      <choice><booleanInput name="checkboxBi" /></choice>
      <choice>cat</choice>
    </choiceInput>
    `);

        cy.get("#radioBi").click();
        cy.get("#radioBi_input").should("be.checked");
        cy.get("#radioCi input[type=radio]").first().should("not.be.checked");

        cy.get("#checkboxBi").click();
        cy.get("#checkboxBi_input").should("be.checked");
        cy.get("#checkboxCi input[type=checkbox]")
            .not("#checkboxBi_input")
            .first()
            .should("not.be.checked");
    });

    knownFailure(
        "#3691",
        "the cells core shows an empty selectedIndices as a blank, ＿, not as nothing",
        "clicking embedded inline choiceInputs does not activate non-inline choices",
        () => {
            loadPrototype(`
<choiceInput name="radioCi">
  <choice>
    <choiceInput inline name="radioInlineCi">
      <choice>red</choice>
      <choice>blue</choice>
    </choiceInput>
  </choice>
  <choice>dog</choice>
</choiceInput>

<choiceInput name="checkboxCi" selectMultiple>
  <choice>
    <choiceInput inline name="checkboxInlineCi">
      <choice>cat</choice>
      <choice>mouse</choice>
    </choiceInput>
  </choice>
  <choice>bird</choice>
</choiceInput>

<p name="p1">$radioInlineCi.selectedValue, $radioCi.selectedIndex</p>
<p name="p2">$checkboxInlineCi.selectedValue, $checkboxCi.selectedIndices</p>
`);

            pickInline("radioInlineCi", "red");
            cy.get("#p1").should("have.text", "red, ＿");
            cy.get("#radioCi input[type=radio]")
                .first()
                .should("not.be.checked");

            pickInline("checkboxInlineCi", "mouse");
            cy.get("#p2").should("have.text", "mouse, ");
            cy.get("#checkboxCi input[type=checkbox]")
                .first()
                .should("not.be.checked");
        },
    );

    knownFailure(
        "#3691",
        "selectedValues shows only the first choice chosen, and a blank when none is",
        "select multiple with block choiceInput",
        () => {
            loadPrototype(`
    <choiceInput name="choiceInput1" shuffleOrder selectMultiple>
      <choice name="choice1">cat</choice>
      <choice name="choice2">dog</choice>
      <choice name="choice3">monkey</choice>
      <choice name="choice4">mouse</choice>
    </choiceInput>

    <p name="p1">Selected values: $choiceInput1.selectedValues</p>
    <p name="p2">Selected indices: $choiceInput1.selectedIndices</p>
    `);

            const indices = (from, to) =>
                [...Array(to - from).keys()]
                    .map((x) => x + from + 1)
                    .join(", ");

            blockChoiceTexts("choiceInput1").then((choices) => {
                expect([...choices].sort()).eql([
                    "cat",
                    "dog",
                    "monkey",
                    "mouse",
                ]);

                cy.log("select options in order");
                for (let i = 0; i < 4; i++) {
                    cy.get("#choiceInput1 input").eq(i).click();
                    cy.get("#p1").should(
                        "have.text",
                        "Selected values: " +
                            choices.slice(0, i + 1).join(", "),
                    );
                    cy.get("#p2").should(
                        "have.text",
                        "Selected indices: " + indices(0, i + 1),
                    );
                }

                cy.log("deselect options in order");
                for (let i = 0; i < 4; i++) {
                    cy.get("#choiceInput1 input").eq(i).click();
                    cy.get("#p1").should(
                        "have.text",
                        "Selected values: " + choices.slice(i + 1).join(", "),
                    );
                    cy.get("#p2").should(
                        "have.text",
                        "Selected indices: " + indices(i + 1, 4),
                    );
                }

                cy.log("select options in reverse order");
                for (let i = 3; i >= 0; i--) {
                    cy.get("#choiceInput1 input").eq(i).click();
                    cy.get("#p1").should(
                        "have.text",
                        "Selected values: " + choices.slice(i).join(", "),
                    );
                    cy.get("#p2").should(
                        "have.text",
                        "Selected indices: " + indices(i, 4),
                    );
                }
            });
        },
    );

    knownFailure(
        "#3691",
        "selectedValues shows only the first choice chosen, and a blank when none is",
        "select multiple with inline choiceInput",
        () => {
            loadPrototype(`
    <choiceInput name="choiceInput1" inline selectMultiple>
      <choice name="choice1">cat</choice>
      <choice name="choice2">dog</choice>
      <choice name="choice3">monkey</choice>
      <choice name="choice4">mouse</choice>
    </choiceInput>

    <p name="p1">Selected values: $choiceInput1.selectedValues</p>
    <p name="p2">Selected indices: $choiceInput1.selectedIndices</p>
    `);

            const choices = ["cat", "dog", "monkey", "mouse"];

            const openMenu = () =>
                cy
                    .get("#choiceInput1")
                    .find('svg[aria-hidden="true"]')
                    .last() // the dropdown arrow, not a remove button
                    .click();

            cy.log("select options in order");
            for (let i = 0; i < 4; i++) {
                openMenu();
                openInlineChoiceMenu().within(() => {
                    cy.contains(choices[i]).click({ force: true });
                });
                cy.get("#p1").should(
                    "have.text",
                    "Selected values: " + choices.slice(0, i + 1).join(", "),
                );
                cy.get("#p2").should(
                    "have.text",
                    "Selected indices: " +
                        [...Array(i + 1).keys()].map((x) => x + 1).join(", "),
                );
            }

            cy.log("deselect options in order");
            for (let i = 0; i < 4; i++) {
                cy.get(
                    `#choiceInput1 [role="button"][aria-label="Remove ${choices[i]}"]`,
                ).click();
                cy.get("#p1").should(
                    "have.text",
                    "Selected values: " + choices.slice(i + 1).join(", "),
                );
            }
        },
    );

    it("block choiceInput uses external labels for fieldset labelling", () => {
        loadPrototype(`
    <p><label name="animalLabel" for="$ci1">Favorite animal:</label></p>
    <p>
        <choiceInput name="ci1">
            <choice>dog</choice>
            <choice>cat</choice>
        </choiceInput>
    </p>

    <p><label name="animalsLabel" for="$ci2">Favorite animals:</label></p>
    <p>
        <choiceInput name="ci2" selectMultiple>
            <choice>dog</choice>
            <choice>cat</choice>
        </choiceInput>
    </p>
    `);

        cy.get("#animalLabel").should("contain.text", "Favorite animal:");
        cy.get("#animalsLabel").should("contain.text", "Favorite animals:");

        cy.get("#ci1")
            .should("have.prop", "tagName", "FIELDSET")
            .should("have.attr", "aria-labelledby", "animalLabel")
            .and("not.have.attr", "aria-label");

        cy.get("#ci2")
            .should("have.prop", "tagName", "FIELDSET")
            .should("have.attr", "aria-labelledby", "animalsLabel")
            .and("not.have.attr", "aria-label");
    });

    it("with description", () => {
        loadPrototype(`
    <choiceInput name="ci">
        <choice>a</choice>
        <choice>b</choice>
        <shortDescription>Select</shortDescription>
        <description>
            <p>Select what you like.</p>
        </description>
    </choiceInput>
    `);

        cy.get("#ci [data-test='Description Button']").should("be.visible");
        cy.get("#ci [data-test='Description']").should("not.be.visible");
        cy.get("#ci").should("have.attr", "aria-label", `Select`);
        cy.get("#ci").should(
            "have.attr",
            "aria-details",
            `ci-description-content`,
        );
        cy.get("#ci [data-test='Description Button']").click();
        cy.get("#ci [data-test='Description']").should(
            "contain.text",
            "Select what you like.",
        );
    });

    it("without description", () => {
        loadPrototype(`
    <choiceInput name="ci">
        <choice>a</choice>
        <choice>b</choice>
        <shortDescription>Select</shortDescription>
    </choiceInput>
    `);

        cy.get("#ci").should("be.visible");
        cy.get("#ci").should("have.attr", "aria-label", "Select");
        cy.get("#ci [data-test='Description Button']").should("not.exist");
        cy.get("#ci").should("not.have.attr", "aria-details");
    });

    it("without description, inline", () => {
        loadPrototype(`
    <choiceInput name="ci" inline>
        <choice>a</choice>
        <choice>b</choice>
        <shortDescription>Select</shortDescription>
    </choiceInput>
    `);

        cy.get("#ci").should("be.visible");
        cy.get("#ci input").should("have.attr", "aria-label", "Select");
        cy.get("#ci [data-test='Description Button']").should("not.exist");
        cy.get("#ci input").should("not.have.attr", "aria-details");
    });

    it("inline labelPosition start and end", () => {
        loadPrototype(`
    <p>Start label:
    <choiceInput name="cil" inline labelPosition="start">
      <label>start</label>
      <choice>a</choice>
      <choice>b</choice>
    </choiceInput>
    </p>

    <p>End label:
    <choiceInput name="cir" inline labelPosition="end">
      <label>end</label>
      <choice>a</choice>
      <choice>b</choice>
    </choiceInput>
    </p>
    `);

        // As DoenetViewer's spec (tagSpecific/choiceinput.cy.js): the
        // label, `<id>-label`, before the input row, or after it.
        cy.get("#cil-container")
            .children()
            .eq(0)
            .should("have.attr", "id", "cil-label");
        cy.get("#cir-container")
            .children()
            .last()
            .should("have.attr", "id", "cir-label");
    });

    knownFailure(
        "#3677",
        "a choice input has no focused prop on the cells core",
        "focused state variable updates on focus and blur (inline)",
        () => {
            loadPrototype(`
    <p><choiceInput name="ci" inline>
      <label>pick one</label>
      <choice>cat</choice>
      <choice>dog</choice>
    </choiceInput></p>
    <p name="fv">focused: <boolean extend="$ci.focused" /></p>
    `);

            cy.get("#fv").should("have.text", "focused: false");
            cy.get("#ci_input").focus();
            cy.get("#fv").should("have.text", "focused: true");
            cy.get("#ci_input").blur();
            cy.get("#fv").should("have.text", "focused: false");
        },
    );

    it("inline choiceInput options use their style text color", () => {
        loadPrototype(`
    <setup>
        <styleDefinition styleNumber="2" textColor="green" />
        <styleDefinition styleNumber="3" textColor="red" />
    </setup>

    <choiceInput name="ci" inline placeHolder="Choose fruit">
      <choice><text styleNumber="2">apple</text></choice>
      <choice><text styleNumber="3">banana</text></choice>
      <choice><text>cherry</text></choice>
    </choiceInput>
    `);

        const green = "rgb(0, 128, 0)";
        const red = "rgb(255, 0, 0)";
        const black = "rgb(0, 0, 0)";

        cy.get("#ci").click();
        openInlineChoiceMenu().within(() => {
            cy.contains("apple").should("have.css", "color", green);
            cy.contains("banana").should("have.css", "color", red);
            cy.contains("cherry").should("have.css", "color", black);
        });
        openInlineChoiceMenu().within(() => {
            cy.contains("apple").click({ force: true });
        });
        cy.get('#ci [class*="-single-value"], #ci [class*="-singleValue"]')
            .contains("apple")
            .should("have.css", "color", green);
    });

    it("inline choiceInput exposes choice text to assistive technology", () => {
        loadPrototype(`
    <choiceInput name="ci" inline placeHolder="Choose word">
      <choice>inline</choice>
      <choice>choice</choice>
      <choice>input</choice>
    </choiceInput>
    `);

        // Typeahead filters on the choice text, not on '[object Object]'.
        cy.get("#ci").click();
        cy.get("#ci_input").type("cho");
        openInlineChoiceMenu().within(() => {
            cy.contains("choice").should("exist");
            cy.contains("inline").should("not.exist");
            cy.contains("input").should("not.exist");
        });

        // Selecting a choice announces its text in the live region.
        openInlineChoiceMenu().within(() => {
            cy.contains("choice").click({ force: true });
        });
        cy.get("#ci #aria-selection").should(
            "have.text",
            "option choice, selected.",
        );
        cy.get(
            '#ci [class*="-single-value"], #ci [class*="-singleValue"]',
        ).should("have.text", "choice");
    });

    it("inline selectMultiple choiceInput names its remove buttons by choice text", () => {
        loadPrototype(`
<choiceInput name="ci" inline selectMultiple placeHolder="Choose fruit">
  <choice><text>apple</text></choice>
  <choice><text>banana</text></choice>
</choiceInput>
`);

        pickInline("ci", "banana");
        cy.get("#ci #aria-selection").should(
            "have.text",
            "option banana, selected.",
        );
        cy.get('#ci [role="button"][aria-label]').should(
            "have.attr",
            "aria-label",
            "Remove banana",
        );
    });

    knownFailure(
        "#3693",
        "a choice has no hide on the cells core",
        "inline choiceInput displays the selected choice when an earlier choice is hidden",
        () => {
            loadPrototype(`
    <choiceInput name="ci" inline placeHolder="Choose animal">
      <choice hide>cat</choice>
      <choice>dog</choice>
      <choice>mouse</choice>
    </choiceInput>

    <p name="p1">Selected value: $ci.selectedValue</p>
    `);

            const shown =
                '#ci [class*="-single-value"], #ci [class*="-singleValue"]';
            pickInline("ci", "dog");
            cy.get("#p1").should("have.text", "Selected value: dog");
            cy.get(shown).should("have.text", "dog");

            pickInline("ci", "mouse");
            cy.get("#p1").should("have.text", "Selected value: mouse");
            cy.get(shown).should("have.text", "mouse");
        },
    );

    it("inline choiceInput survives being hidden and shown again", () => {
        loadPrototype(`
    <booleanInput name="b" />
    <choiceInput name="ci" inline hide="$b" placeHolder="Choose animal">
      <choice>cat</choice>
      <choice>dog</choice>
    </choiceInput>
    `);

        // The checkbox is drawn by its span, the real one hidden, as in
        // DoenetViewer, whose own tests click it with force too.
        cy.get("#ci").should("exist");
        cy.get("#b_input").click({ force: true });
        cy.get("#ci").should("not.exist");
        cy.get("#b_input").click({ force: true });

        pickInline("ci", "dog");
        cy.get(
            '#ci [class*="-single-value"], #ci [class*="-singleValue"]',
        ).should("have.text", "dog");
    });

    it("clicking embedded non-inline choiceInput controls does not activate outer choices", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <choiceInput name="outerRadioCi">
      <choice>
        <choiceInput name="innerRadioCi">
          <choice>red</choice>
          <choice>blue</choice>
        </choiceInput>
      </choice>
      <choice>dog</choice>
    </choiceInput>

    <choiceInput name="outerCheckboxCi" selectMultiple>
      <choice>
        <choiceInput name="innerCheckboxCi" selectMultiple>
          <choice>cat</choice>
          <choice>mouse</choice>
        </choiceInput>
      </choice>
      <choice>bird</choice>
    </choiceInput>
    `,
                },
                "*",
            );
        });

        cy.get("#innerRadioCi").contains("red").click();
        cy.get("#innerRadioCi_choice1_input").should("be.checked");
        cy.get("#outerRadioCi_choice1_input").should("not.be.checked");

        cy.get("#innerCheckboxCi").contains("mouse").click();
        cy.get("#innerCheckboxCi_choice2_input").should("be.checked");
        cy.get("#outerCheckboxCi_choice1_input").should("not.be.checked");
    });

    it("inline choiceInput menu stays within viewport near bottom", () => {
        cy.viewport(900, 420);

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p>
      <choiceInput inline name="choiceInputBottom" placeHolder="Choose letter">
        <choice>a</choice>
        <choice>b</choice>
        <choice>c</choice>
      </choiceInput>
    </p>
    `,
                },
                "*",
            );
        });

        cy.get("#choiceInputBottom").scrollIntoView({ block: "end" }).click();

        getOpenInlineChoiceMenu().should("exist");

        cy.window().then((win) => {
            getOpenInlineChoiceMenu().then(($menu) => {
                const rect = $menu[0].getBoundingClientRect();
                expect(rect.top).to.be.at.least(0);
                expect(rect.bottom).to.be.at.most(win.innerHeight);
            });
        });
    });

    it("inline choiceInput menu with math choices stays visible once typeset", () => {
        // In an iframe sized to its content, nothing below the frame can be
        // scrolled into view. Choices that are math are typeset only after the
        // menu opens, and grow as they are, so a menu that fit below the
        // control when it opened may no longer fit once typeset (#2298).
        cy.viewport(900, 800);

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p>
      <choiceInput inline name="choiceInputMath" placeHolder="Choose">
        <choice><m>\\frac{1}{2}</m></choice>
        <choice><m>\\frac{1}{3}</m></choice>
        <choice><m>\\frac{1}{4}</m></choice>
        <choice><m>\\frac{1}{5}</m></choice>
        <choice><m>\\frac{1}{6}</m></choice>
      </choiceInput>
    </p>
    `,
                },
                "*",
            );
        });

        cy.get("#choiceInputMath").should("be.visible");

        // Leave less room below the control than the typeset menu needs, but
        // more than the menu needs before its choices are typeset, and clip
        // the page at the bottom of the window as the iframe would.
        cy.get("#choiceInputMath").then(($control) => {
            const controlBottom = $control[0].getBoundingClientRect().bottom;
            cy.viewport(900, Math.ceil(controlBottom) + 130);
        });
        cy.document().then((doc) => {
            for (const element of [doc.documentElement, doc.body]) {
                element.style.overflow = "hidden";
                element.style.height = "100%";
            }
        });

        cy.get("#choiceInputMath").click();

        getOpenInlineChoiceMenu()
            .find("mjx-container")
            .should("have.length", 5);

        cy.window().then((win) => {
            getOpenInlineChoiceMenu()
                .find('[role="option"]')
                .should(($options) => {
                    expect($options).to.have.length(5);
                    for (const option of $options.toArray()) {
                        const rect = option.getBoundingClientRect();
                        expect(rect.top).to.be.at.least(0);
                        expect(rect.bottom).to.be.at.most(win.innerHeight);
                    }
                });
        });
    });

    it("inline choiceInput menu placed again after growing twice before rendering", () => {
        // Choices may grow again before the request to place the menu again
        // has been rendered, as when typesetting keeps the page busy. The
        // menu must still be placed from its final height.
        cy.viewport(900, 800);

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p>
      <choiceInput inline name="choiceInputGrow" placeHolder="Choose">
        <choice>x</choice>
        <choice>y</choice>
      </choiceInput>
    </p>
    `,
                },
                "*",
            );
        });

        cy.get("#choiceInputGrow").should("be.visible");

        cy.get("#choiceInputGrow").then(($control) => {
            const controlBottom = $control[0].getBoundingClientRect().bottom;
            cy.viewport(900, Math.ceil(controlBottom) + 130);
        });
        cy.document().then((doc) => {
            for (const element of [doc.documentElement, doc.body]) {
                element.style.overflow = "hidden";
                element.style.height = "100%";
            }
        });

        cy.get("#choiceInputGrow").click();
        getOpenInlineChoiceMenu()
            .find('[role="option"]')
            .should("have.length", 2);

        // Grow the first choice a little, so the menu still fits below, then,
        // after a long task that lets the page draw before React renders,
        // grow the second so that it no longer does.
        cy.window().then(
            (win) =>
                new Cypress.Promise((resolve) => {
                    const options = win.document.querySelectorAll(
                        '[id$="-listbox"] [role="option"]',
                    );
                    win.requestAnimationFrame(() => {
                        options[0].style.height = "50px";
                        const channel = new win.MessageChannel();
                        channel.port1.onmessage = () => {
                            const start = win.performance.now();
                            while (win.performance.now() - start < 200) {
                                // keep the page busy
                            }
                            options[1].style.height = "100px";
                            resolve();
                        };
                        channel.port2.postMessage(null);
                    });
                }),
        );

        cy.window().then((win) => {
            getOpenInlineChoiceMenu().should(($menu) => {
                const rect = $menu[0].getBoundingClientRect();
                expect(rect.top).to.be.at.least(0);
                expect(rect.bottom).to.be.at.most(win.innerHeight);
            });
        });
    });

    it("inline choiceInput menu above the control stays above as it grows", () => {
        // Choices may keep growing after the menu has moved above the
        // control, as when their math is typeset in more than one pass.
        cy.viewport(900, 800);

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p>
      <choiceInput inline name="choiceInputAbove" placeHolder="Choose">
        <choice>x</choice>
        <choice>y</choice>
      </choiceInput>
    </p>
    `,
                },
                "*",
            );
        });

        cy.get("#choiceInputAbove").should("be.visible");

        cy.get("#choiceInputAbove").then(($control) => {
            const controlBottom = $control[0].getBoundingClientRect().bottom;
            cy.viewport(900, Math.ceil(controlBottom) + 130);
        });
        cy.document().then((doc) => {
            for (const element of [doc.documentElement, doc.body]) {
                element.style.overflow = "hidden";
                element.style.height = "100%";
            }
        });

        cy.get("#choiceInputAbove").click();
        getOpenInlineChoiceMenu()
            .find('[role="option"]')
            .should("have.length", 2);

        // Grow the menu past the room below, so that it moves above.
        cy.window().then((win) => {
            win.document.querySelectorAll(
                '[id$="-listbox"] [role="option"]',
            )[1].style.height = "100px";
        });
        cy.get("#choiceInputAbove").then(($control) => {
            const controlTop = $control[0].getBoundingClientRect().top;
            getOpenInlineChoiceMenu().should(($menu) => {
                expect($menu[0].getBoundingClientRect().bottom).to.be.at.most(
                    controlTop,
                );
            });
        });

        // Grow it again while it is above, and follow where it is drawn for
        // the next ten frames, long enough for any re-placement to render.
        cy.window()
            .then(
                (win) =>
                    new Cypress.Promise((resolve) => {
                        const control =
                            win.document.getElementById("choiceInputAbove");
                        const listbox =
                            win.document.querySelector('[id$="-listbox"]');
                        listbox.querySelector('[role="option"]').style.height =
                            "60px";
                        const samples = [];
                        const sample = () => {
                            const menu = listbox.parentElement;
                            samples.push({
                                menu: menu.getBoundingClientRect(),
                                controlTop: control.getBoundingClientRect().top,
                            });
                            if (samples.length < 10) {
                                win.requestAnimationFrame(sample);
                            } else {
                                resolve(samples);
                            }
                        };
                        win.requestAnimationFrame(sample);
                    }),
            )
            .then((samples) => {
                cy.window().then((win) => {
                    for (const { menu, controlTop } of samples) {
                        expect(menu.top).to.be.at.least(0);
                        expect(menu.bottom).to.be.at.most(controlTop);
                        expect(menu.bottom).to.be.at.most(win.innerHeight);
                    }
                });
            });
    });

    it("inline choiceInput menu escapes a scroll-clipped viewer container", () => {
        cy.viewport(900, 700);

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p><text>a</text></p>
    <p>
      <choiceInput inline name="choiceInputClipped" placeHolder="Choose letter">
        <choice>a</choice>
        <choice>b</choice>
        <choice>c</choice>
      </choiceInput>
    </p>
    `,
                },
                "*",
            );
        });

        cy.get(".doenet-document").then(($viewer) => {
            $viewer[0].style.height = "180px";
            $viewer[0].style.overflow = "auto";
            $viewer[0].style.position = "relative";
        });

        cy.get(".doenet-document").scrollTo("bottom");
        cy.get("#choiceInputClipped").click();
        getOpenInlineChoiceMenu()
            .parents(".doenet-document")
            .should("have.length", 0);

        cy.get(".doenet-document").then(($viewer) => {
            const viewerRect = $viewer[0].getBoundingClientRect();

            cy.get("#choiceInputClipped").then(($control) => {
                const controlRect = $control[0].getBoundingClientRect();

                getOpenInlineChoiceMenu().then(($menu) => {
                    const menuRect = $menu[0].getBoundingClientRect();
                    expect($viewer[0].contains($menu[0])).to.equal(false);

                    expect(controlRect.bottom).to.be.greaterThan(
                        viewerRect.bottom - 60,
                    );
                    expect(menuRect.top).to.be.at.least(controlRect.bottom - 2);
                    expect(menuRect.bottom).to.be.greaterThan(
                        viewerRect.bottom + 10,
                    );

                    const sampleX = Math.min(
                        menuRect.left + 20,
                        menuRect.right - 10,
                    );
                    const sampleY = viewerRect.bottom + 10;

                    cy.document().then((doc) => {
                        const hit = doc.elementFromPoint(sampleX, sampleY);
                        expect(hit).to.not.equal(null);
                        expect($menu[0].contains(hit)).to.equal(true);
                    });
                });
            });
        });
    });

    knownFailure(
        "#3960",
        "a choiceInput has no focused prop (CORE-REQUESTS row 42)",
        "focused state variable updates on focus and blur (non-inline radio)",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <choiceInput name="ci">
      <label>pick one</label>
      <choice>cat</choice>
      <choice>dog</choice>
    </choiceInput>
    <p name="fv">focused: <boolean extend="$ci.focused" /></p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#fv").should("have.text", "focused: false");

            cy.log("Focus the first radio input: focused becomes true");
            cy.get("#ci_choice1_input").focus();
            cy.get("#fv").should("have.text", "focused: true");

            cy.log("Tab to second radio: focused stays true");
            cy.get("#ci_choice1_input").tab();
            cy.get("#fv").should("have.text", "focused: true");

            cy.log("Blur the second radio input: focused becomes false");
            cy.get("#ci_choice2_input").blur();
            cy.get("#fv").should("have.text", "focused: false");
        },
    );
});

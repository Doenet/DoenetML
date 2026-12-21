/**
 * `tagSpecific/choiceinput.cy.js`, ported to the prototype viewer on the
 * cells core (#2934, family 3 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352). A block choice input's fields
 * are found inside it, `#ci input`, in the order shown; the shuffled order is
 * read from what is drawn, not from the core's state.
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
        "#3972",
        "picking in an inline choice input inside a block choice chooses the outer choice",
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

    knownFailure(
        "#2927",
        "a label in a paragraph isn't drawn, and a block choice input is no fieldset",
        "block choiceInput uses external labels for fieldset labelling",
        () => {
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
        },
    );

    knownFailure(
        "#2927",
        "the prototype draws no description",
        "with description",
        () => {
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
        },
    );

    knownFailure(
        "#2927",
        "the prototype puts no shortDescription on a block choice input",
        "without description",
        () => {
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
        },
    );

    knownFailure(
        "#2927",
        "the prototype puts no shortDescription on an inline choice input",
        "without description, inline",
        () => {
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
        },
    );

    knownFailure(
        "#3348",
        "the prototype has no labelPosition",
        "inline labelPosition start and end",
        () => {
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

            cy.get("#cil")
                .children()
                .first()
                .should("have.attr", "id", "cil_label");
            cy.get("#cir")
                .children()
                .last()
                .should("have.attr", "id", "cir_label");
        },
    );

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

    knownFailure(
        "#2983",
        "a choice's style color doesn't reach the prototype's menu",
        "inline choiceInput options use their style text color",
        () => {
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
        },
    );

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

    knownFailure(
        "#3972",
        "a remove button is named [object Object]",
        "inline selectMultiple choiceInput names its remove buttons by choice text",
        () => {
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
        },
    );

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

        cy.get("#ci").should("exist");
        cy.get("#b_input").click();
        cy.get("#ci").should("not.exist");
        cy.get("#b_input").click();

        pickInline("ci", "dog");
        cy.get(
            '#ci [class*="-single-value"], #ci [class*="-singleValue"]',
        ).should("have.text", "dog");
    });
});

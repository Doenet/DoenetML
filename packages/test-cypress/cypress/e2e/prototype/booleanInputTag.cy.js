/**
 * `tagSpecific/booleaninput.cy.js`, ported to the prototype viewer on the
 * cells core (#2934, family 3 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352): `#bi_input` is the checkbox of
 * `<booleanInput name="bi">`. What the core holds is read from the page, not
 * from state variables.
 *
 * Not ported here, each with its reason:
 * - "boolean input with math in label", "with labelIsName", "with
 *   description", "without description", "labelPosition start and end":
 *   family 6 (layout) and family 5 (accessibility).
 * - "label reaches the checkbox…", "label lines up with plain text…",
 *   "clicking container span focuses checkbox input": they measure
 *   `DoenetViewer`'s markup (`#bi-label`, `#bi-container`, `.checkmark`),
 *   which the prototype's checkbox does not have.
 * - "focused state variable updates on focus and blur": the prototype sends
 *   no `focused` yet.
 * - "checking the box does not flash back off while core catches up": it
 *   holds `DoenetViewer`'s core messages.
 */

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

describe(
    "Prototype booleanInput tag Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("boolean input as toggle button", () => {
            loadPrototype(`
    <p><booleanInput name="atb" >
      <label>As Toggle</label>
    </booleanInput></p>
    <p><booleanInput name="bi" asToggleButton="$atb">
      <label>hello</label>
    </booleanInput></p>
    <boolean extend="$bi.value" name="v1" />
    <boolean extend="$v1" name="v2" />
    `);

            cy.get("#atb_input").should("not.be.checked");
            cy.get("#bi_input").should("not.be.checked");
            cy.get("#v1").should("have.text", "false");
            cy.get("#v2").should("have.text", "false");

            cy.log("check the box");
            cy.get("#bi").click();
            cy.get("#atb_input").should("not.be.checked");
            cy.get("#bi_input").should("be.checked");
            cy.get("#v1").should("have.text", "true");
            cy.get("#v2").should("have.text", "true");

            cy.log("set as toggle button");
            cy.get("#atb").click();
            cy.get("#atb_input").should("be.checked");
            cy.get("#v1").should("have.text", "true");
            cy.get("#v2").should("have.text", "true");

            cy.log("turn off via toggle button");
            cy.get("#bi_input").click({ force: true });
            cy.get("#atb_input").should("be.checked");
            cy.get("#v1").should("have.text", "false");
            cy.get("#v2").should("have.text", "false");
        });

        it("checking a box the document keeps false puts it back", () => {
            loadPrototype(`
    <boolean name="stuck">can't <text>update</text> <text>me</text></boolean>
    <p><booleanInput name="bi" bindValueTo="$stuck">
      <label>hello</label>
    </booleanInput></p>
    `);

            cy.get("#bi_input").should("not.be.checked");
            cy.get("#bi").click();
            cy.get("#bi_input").should("not.be.checked");
        });
    },
);

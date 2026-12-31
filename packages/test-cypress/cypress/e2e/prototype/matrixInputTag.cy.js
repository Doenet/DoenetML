/**
 * `tagSpecific/matrixinput.cy.js`, the cases that run as written, ported to the
 * prototype viewer on the cells core (#2934). Elements are found by author
 * name (#3352). A case that fails for a recorded reason is a known failure
 * naming its issue (`knownFailure` in `./prototype.js`).
 *
 * Not ported here, by the reason the original can't run on the prototype
 * as written (state variables and internal ids, host flags, reload):
 * - "set value from immediateValue on reload": host flags
 */
import { toMathJaxString } from "../../../src/util/mathDisplay";
import { knownFailure, loadPrototype, openInlineChoiceMenu } from "./prototype";

const getOpenInlineChoiceMenu = openInlineChoiceMenu;

describe("Prototype matrixInput tag Tests", { tags: ["@group2"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("with description", () => {
        loadPrototype(`
        <matrixInput name="mi">
            <shortDescription>Enter something</shortDescription>
            <description>
                <p>Type what you like.</p>
                <p>Including math: <m name="m">x^2+1</m></p>
            </description>
        </matrixInput>
    
        `);

        cy.get("#mi-container [data-test='Description Button']").should(
            "be.visible",
        );
        cy.get("#mi-container [data-test='Description']").should(
            "not.be.visible",
        );
        cy.get("#m").should("not.be.visible");

        cy.get("#mi table").should(
            "have.attr",
            "aria-details",
            `mi-description-content`,
        );
        cy.get(`#mi-description-content`).should(
            "contain.text",
            "Type what you like.",
        );

        cy.get("#mi-container [data-test='Description Button']").click();

        cy.get("#mi-container [data-test='Description']").should(
            "contain.text",
            "Type what you like.",
        );

        cy.get("#m").should("have.text", toMathJaxString("x2+1"));

        cy.get("#mi-container textarea").focus();
        cy.get("#mi-container [data-test='Description']").should(
            "not.be.visible",
        );
        cy.get("#m").should("not.be.visible");
    });

    it("without description", () => {
        loadPrototype(`
    <matrixInput name="mi">
        <shortDescription>Enter something</shortDescription>
    </matrixInput>

    `);

        cy.get("#mi").should("be.visible");
        cy.get("#mi [data-test='Description Button']").should("not.exist");
        cy.get("#mi [data-test='Description']").should("not.exist");
        cy.get("#mi table").should("not.have.attr", "aria-details");
    });

    it("matrixInput uses external labels and shortDescription fallback for table labelling", () => {
        loadPrototype(`
    <p><label name="matrixExternalLabel" for="$matExternal">Matrix A</label></p>
    <p><matrixInput name="matExternal" /></p>

    <p>
        <matrixInput name="matFallback">
            <shortDescription>Matrix B</shortDescription>
        </matrixInput>
    </p>

    `);

        cy.get("#matrixExternalLabel").should("contain.text", "Matrix A");

        cy.get("#matExternal table")
            .should("have.attr", "aria-labelledby", "matrixExternalLabel")
            .and("not.have.attr", "aria-label");

        cy.get("#matFallback table")
            .should("have.attr", "aria-label", "Matrix B")
            .and("not.have.attr", "aria-labelledby");
    });

    it("a matrixInput's table is named by a <label for> written apart from it", () => {
        loadPrototype(`
    <p><label name="matrixExternalLabel" for="$matExternal">Matrix A</label></p>
    <p><matrixInput name="matExternal" /></p>
    `);

        cy.get("#matrixExternalLabel").should("contain.text", "Matrix A");
        cy.get("#matExternal table")
            .should("have.attr", "aria-labelledby", "matrixExternalLabel")
            .and("not.have.attr", "aria-label");
    });

    it("labelPosition start and end", () => {
        loadPrototype(`
    <p>
    <matrixInput name="ml" labelPosition="start">
      <label>start</label>
    </matrixInput>
    </p>

    <p>
    <matrixInput name="mr" labelPosition="end">
      <label>end</label>
    </matrixInput>
    </p>
    `);

        cy.log("Start matrixInput: label before matrix input row");
        cy.get("#ml-container")
            .children()
            .eq(0)
            .should("have.attr", "id", "ml-label");

        cy.log("End matrixInput: label after matrix input row");
        cy.get("#mr-container")
            .children()
            .last()
            .should("have.attr", "id", "mr-label");
    });

    it("a reader's focus on any box is the matrix input's (#3677)", () => {
        loadPrototype(`
    <matrixInput name="mat" numRows="2" numColumns="2"><label>Enter a matrix</label></matrixInput>
    <p name="pFocused">focused: $mat.focused</p>
    <p><textInput name="other"><label>Other</label></textInput></p>
    `);
        cy.get("#pFocused").should("have.text", "focused: false");
        cy.get("#mat textarea").should("have.length", 4);
        for (const box of [0, 3]) {
            cy.get("#mat textarea").eq(box).focus();
            cy.get("#pFocused").should("have.text", "focused: true");
            cy.get("body").should("not.contain.text", "has no action");
            cy.get("#other_input").focus();
            cy.get("#pFocused").should("have.text", "focused: false");
        }
        cy.get("body").should("not.contain.text", "has no action");
    });
});

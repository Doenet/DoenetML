import React from "react";
import { DoenetViewer } from "../../../src/doenetml-inline-worker";

// A choice whose line is taller than usual (tall math here) must keep its
// radio button or checkbox at the middle of that line, not at its top (#401).
// Each choice is a block whose only line is its text and math, so the choice's
// own box is that line: the marker's centre should agree with the box's centre
// whatever the height of the line.

const VIEWER_TIMEOUT = 15_000;

/** Largest allowed gap, in pixels, between the marker's and the line's centres. */
const TOLERANCE = 3;

/** A line this many pixels tall is well beyond a line of plain text. */
const TALL_LINE = 40;

const CHOICE_DOC = `
<choiceInput>
  <choice>it is <m>\\displaystyle \\frac{\\frac{1}{2}}{\\frac{3}{4}}</m></choice>
  <choice>it is <m>\\displaystyle \\frac{1}{2}</m></choice>
</choiceInput>
`;

const CHECKBOX_DOC = `
<choiceInput selectMultiple>
  <choice>it is <m>\\displaystyle \\frac{\\frac{1}{2}}{\\frac{3}{4}}</m></choice>
  <choice>it is <m>\\displaystyle \\frac{1}{2}</m></choice>
</choiceInput>
`;

/**
 * Gap between the vertical centre of the first choice's marker and the
 * vertical centre of the choice's line. Both are read from the layout, so the
 * test fails on any layout that leaves the marker at the top of a tall line.
 */
function markerLineCentreGap(
    containerSelector: string,
    markerSelector: string,
): Cypress.Chainable<number> {
    return cy
        .get(`.${containerSelector}`)
        .first()
        .then(($container) => {
            const line = $container[0].getBoundingClientRect();
            const marker = $container[0]
                .querySelector(`.${markerSelector}`)!
                .getBoundingClientRect();
            const markerCentre = marker.top + marker.height / 2;
            const lineCentre = line.top + line.height / 2;
            return Math.abs(markerCentre - lineCentre);
        });
}

/** Waits until MathJax has typeset the math, so the line is as tall as it will be. */
function waitForTallLine(containerSelector: string) {
    cy.get(`.${containerSelector}`, { timeout: VIEWER_TIMEOUT })
        .first()
        .should(($container) => {
            expect(
                $container[0].getBoundingClientRect().height,
            ).to.be.greaterThan(TALL_LINE);
        });
}

describe("choice marker vertical alignment on a tall line (#401)", () => {
    it("centres each radio button on the line of its choice", () => {
        cy.mount(
            <DoenetViewer doenetML={CHOICE_DOC} addVirtualKeyboard={false} />,
        );
        cy.get(".radio-checkmark", { timeout: VIEWER_TIMEOUT }).should("exist");
        waitForTallLine("radio-container");
        markerLineCentreGap("radio-container", "radio-checkmark").should(
            "be.lessThan",
            TOLERANCE,
        );
    });

    it("centres each checkbox on the line of its choice", () => {
        cy.mount(
            <DoenetViewer doenetML={CHECKBOX_DOC} addVirtualKeyboard={false} />,
        );
        cy.get(".checkbox-checkmark", { timeout: VIEWER_TIMEOUT }).should(
            "exist",
        );
        waitForTallLine("checkbox-container");
        markerLineCentreGap("checkbox-container", "checkbox-checkmark").should(
            "be.lessThan",
            TOLERANCE,
        );
    });
});

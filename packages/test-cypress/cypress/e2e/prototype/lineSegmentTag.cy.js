/**
 * `tagSpecific/linesegment.cy.js`, ported whole to the prototype viewer on the cells
 * core (#2934): the same cases, each load sent to the prototype. A case that
 * fails for a recorded reason is a known failure naming its issue
 * (`knownFailure` in `./prototype.js`).
 */
import { knownFailure } from "./prototype";
import { toMathJaxString } from "../../../src/util/mathDisplay";

describe("Prototype Line Tag Tests", { tags: ["@group4"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    knownFailure(
        "#3373",
        "a complex coordinate is drawn as NaN",
        "complex endpoint doesn't crash renderer",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <graph>
        <lineSegment name="ls" endpoints="(1,0) (1,2i)"  />
    </graph>
    <p name="p">Endpoints: <point name="P1" extend="$ls.endpoint1" />, <point name="P2" extend="$ls.endpoint2" /></p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#P1").should("have.text", toMathJaxString("(1,0)"));
            cy.get("#P2").should("have.text", toMathJaxString("(1,2i)"));
        },
    );
});

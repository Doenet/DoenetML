/**
 * `tagSpecific/line.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). The points are dragged with the pointer (`dragInGraph`) where the
 * original called `movePoint`, and their coordinates are read from the page,
 * where the original also read state variables.
 */
import { dragInGraph, setRunnerFlag } from "./prototype";

describe("Prototype Line Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    // Testing bug in saving essential state set in definition
    it("reload line", () => {
        let doenetML = `
    <graph name="g">
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <line name="l" through="$A $B" />
    </graph>
    <p><math extend="$A.coords" name="Ac" />, <math extend="$B.coords" name="Bc" /></p>
    <p><math extend="$l.equation" name="le" /></p>
    `;

        setRunnerFlag("allowLocalState");

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#Ac").should("contain.text", "(1,2)");
        cy.get("#Bc").should("contain.text", "(3,4)");

        dragInGraph("#g", [1, 2], [9, 8]);
        dragInGraph("#g", [3, 4], [6, 7]);

        cy.get("#Ac").should("contain.text", "(9,8)");
        cy.get("#Bc").should("contain.text", "(6,7)");

        cy.wait(2000); // wait for 1 second debounce

        cy.log("reload page");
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

        cy.get("#Ac").should("contain.text", "(9,8)");

        cy.get("#Ac").should("contain.text", "(9,8)");
        cy.get("#Bc").should("contain.text", "(6,7)");

        dragInGraph("#g", [9, 8], [0.5, 3.5]);

        cy.get("#Ac").should("contain.text", "(0.5,3.5)");
        cy.get("#Bc").should("contain.text", "(6,7)");

        cy.wait(2000); // wait for 1 second debounce

        cy.log("reload page");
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

        cy.get("#Ac").should("contain.text", "(0.5,3.5)");

        cy.get("#Ac").should("contain.text", "(0.5,3.5)");
        cy.get("#Bc").should("contain.text", "(6,7)");

        dragInGraph("#g", [0.5, 3.5], [8.5, 1.5]);

        cy.get("#Ac").should("contain.text", "(8.5,1.5)");
        cy.get("#Bc").should("contain.text", "(6,7)");
    });
});

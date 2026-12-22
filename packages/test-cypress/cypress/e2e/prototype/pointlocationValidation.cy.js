/**
 * `answerValidation/pointlocation.cy.js`, ported to the prototype viewer on
 * the cells core (#2934). The point is dragged with the pointer
 * (`dragInGraph`) where the original called `movePoint`, and its coordinates
 * and the answer's credit are read from the page, where the original read
 * state variables. The local store keeps what was submitted across reloads.
 */
import { dragInGraph, setRunnerFlag } from "./prototype";

describe(
    "Prototype Point location validation tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        const doenetML = `
    <text name="a">a</text>
    <p>Move point to first quadrant</p>
    <graph name="g"><point name="point1">(-3.9,4.5)</point></graph>
    <p><answer name="answer1">
      <award><when>
        $point1.x > 0 and
        $point1.y > 0
      </when></award>
      <considerAsResponses>$point1</considerAsResponses>
    </answer></p>
    <p>Credit for answer: <number name="credit" extend="$answer1.creditAchieved" /></p>
    <p>Point: <math name="pc" extend="$point1.coords" /></p>
    `;

        function load() {
            cy.window().then((win) => {
                win.postMessage({ doenetML, usePrototype: true }, "*");
            });
            cy.get("#a").should("have.text", "a"); // to wait for page to load
        }

        function reload() {
            cy.wait(2000); // wait for 1 second debounce
            cy.reload();
            load();
        }

        it("point in first quadrant, remember submitted on reload", () => {
            setRunnerFlag("allowLocalState");
            load();
            cy.get("#pc").should("contain.text", "(−3.9,4.5)");

            cy.log("Move point to correct quadrant and move again");
            // The original moves the point twice, for a bug that showed when
            // the math's expressionWithCodes didn't change.
            dragInGraph("#g", [-3.9, 4.5], [5.9, 3.5]);
            cy.get("#pc").should("contain.text", "(5.9,3.5)");
            dragInGraph("#g", [5.9, 3.5], [5.9, 3.4]);
            cy.get("#pc").should("contain.text", "(5.9,3.4)");

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.log("Submit answer");
            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "Correct");
            cy.get("#credit").should("have.text", "1");

            cy.log("Reload page");
            reload();

            cy.get("#answer1_button").should("contain.text", "Correct");
            cy.get("#pc").should("contain.text", "(5.9,3.4)");
            cy.get("#credit").should("have.text", "1");

            cy.log("Move point to second quadrant and submit");
            dragInGraph("#g", [5.9, 3.4], [-8.8, 1.3]);
            cy.get("#pc").should("contain.text", "(−8.8,1.3)");
            cy.get("#credit").should("have.text", "1");

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "Incorrect");
            cy.get("#credit").should("have.text", "0");

            cy.log("Reload page");
            reload();

            cy.get("#answer1_button").should("contain.text", "Incorrect");
            cy.get("#pc").should("contain.text", "(−8.8,1.3)");
            cy.get("#credit").should("have.text", "0");

            cy.log("Move point to third quadrant and submit");
            dragInGraph("#g", [-8.8, 1.3], [-9.4, -5.1]);
            cy.get("#pc").should("contain.text", "(−9.4,−5.1)");
            dragInGraph("#g", [-9.4, -5.1], [-9.5, -5.1]);
            cy.get("#pc").should("contain.text", "(−9.5,−5.1)");
            cy.get("#credit").should("have.text", "0");

            cy.get("#answer1_button").should("contain.text", "Check Work");

            cy.get("#answer1_button").click();
            cy.get("#answer1_button").should("contain.text", "Incorrect");
            cy.get("#credit").should("have.text", "0");

            cy.log("Reload page");
            reload();

            cy.get("#answer1_button").should("contain.text", "Incorrect");
            cy.get("#pc").should("contain.text", "(−9.5,−5.1)");
            cy.get("#credit").should("have.text", "0");
        });
    },
);

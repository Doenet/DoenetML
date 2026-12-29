/**
 * `SPLICE.submitAllAnswers`, as `DocViewer` answers it: every answer of the
 * document is submitted, and `SPLICE.submitAllAnswers.response` says the
 * action succeeded. No `DocViewer` spec covers it; this one is the
 * prototype's.
 */
import { loadPrototype } from "./prototype";

describe(
    "Prototype SPLICE.submitAllAnswers",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("submits every answer and answers the host", () => {
            const responses = [];
            cy.window().then((win) => {
                win.addEventListener("message", (e) => {
                    if (
                        e.data?.subject === "SPLICE.submitAllAnswers.response"
                    ) {
                        responses.push(e.data);
                    }
                });
            });
            loadPrototype(`
            <p>Two: <answer name="a1"><mathInput name="mi1"/><award>2</award></answer></p>
            <p>Three: <answer name="a2"><mathInput name="mi2"/><award>3</award></answer></p>
            <p name="credits">$a1.creditAchieved $a2.creditAchieved</p>
        `);
            cy.get("#credits").should("have.text", "0 0");

            cy.get("#mi1 textarea").type("2", { force: true });
            cy.get("#mi2 textarea").type("4", { force: true });
            // Typed, not submitted.
            cy.get("#credits").should("have.text", "0 0");

            cy.window().then((win) =>
                win.postMessage({ subject: "SPLICE.submitAllAnswers" }, "*"),
            );
            cy.get("#credits").should("have.text", "1 0");
            cy.wrap(responses).should("deep.equal", [
                { subject: "SPLICE.submitAllAnswers.response", success: true },
            ]);
        });
    },
);

/**
 * `tagSpecific/collectsortshuffle.cy.js`, ported to the prototype viewer on the cells core (#2934).
 * The values are read from the page, as in the original. The copy of the
 * collect (`$c`) and the write to a sorted entry are their own cases, known
 * failures, so the rest still runs.
 */
import { toMathJaxString } from "../../../src/util/mathDisplay";
import { knownFailure } from "./prototype";

describe(
    "Prototype Collect, sort and shuffle rendering",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("draws the values, leaving out hidden ones, and follows changes", () => {
            let doenetML = `
    <text name="a">a</text>
    <mathInput name="mi" prefill="4" />
    <booleanInput name="h" />
    <section name="s">
      <math>y</math>
      <math hide="$h">z</math>
      <math displayDigits="2">3.14159</math>
    </section>
    <p name="pc">Collected: <collect componentType="math" from="$s" name="c" />.</p>
    <p name="ps">Sorted: <sort name="srt">5 $mi 1</sort>.</p>
    <p name="pt">Texts: <sort type="text">kiwi apple fig</sort>.</p>
    <p name="psh">Shuffled: <shuffle name="sh">x y z</shuffle>.</p>
    `;

            cy.window().then(async (win) => {
                win.postMessage({ usePrototype: true, doenetML }, "*");
            });

            cy.get("#a").should("have.text", "a"); //wait for page to load

            const maths = (values) => values.map(toMathJaxString).join(", ");

            cy.get("#pc").should(
                "have.text",
                `Collected: ${maths(["y", "z", "3.1"])}.`,
            );
            cy.get("#ps").should("have.text", "Sorted: 1, 4, 5.");
            cy.get("#pt").should("have.text", "Texts: apple, fig, kiwi.");
            cy.get("#psh")
                .invoke("text")
                .then((text) => {
                    expect(text.startsWith("Shuffled: ")).eq(true);
                    const values = text.slice(10, -1).split(", ");
                    expect(values.length).eq(3);
                });

            // a hidden value is left out, with its comma
            cy.get("#h").click();
            cy.get("#pc").should(
                "have.text",
                `Collected: ${maths(["y", "3.1"])}.`,
            );

            // a changed value is sorted into its place
            cy.get("#mi textarea").type("{end}{backspace}7{enter}", {
                force: true,
            });
            cy.get("#ps").should("have.text", "Sorted: 1, 5, 7.");
        });

        knownFailure(
            "#2934",
            "a bare copy of a collect is refused (CORE-REQUESTS row 97)",
            "a copy of a collect draws the values collected, leaving out hidden ones",
            () => {
                let doenetML = `
    <booleanInput name="h" />
    <section name="s">
      <math>y</math>
      <math hide="$h">z</math>
      <math displayDigits="2">3.14159</math>
    </section>
    <p name="pc">Collected: <collect componentType="math" from="$s" name="c" />.</p>
    <p name="pcRef">Again: $c.</p>
    `;

                cy.window().then(async (win) => {
                    win.postMessage({ usePrototype: true, doenetML }, "*");
                });

                const maths = (values) =>
                    values.map(toMathJaxString).join(", ");

                cy.get("#pc").should(
                    "have.text",
                    `Collected: ${maths(["y", "z", "3.1"])}.`,
                );
                cy.get("#pcRef").should(
                    "have.text",
                    `Again: ${maths(["y", "z", "3.1"])}.`,
                );

                cy.get("#h").click();
                cy.get("#pcRef").should(
                    "have.text",
                    `Again: ${maths(["y", "3.1"])}.`,
                );
            },
        );

        knownFailure(
            "#2934",
            "a value written to a sorted entry doesn't reach its source (CORE-REQUESTS row 99)",
            "a value written to a sorted entry goes to its source and is sorted again",
            () => {
                let doenetML = `
    <mathInput name="mi" prefill="4" />
    <p name="ps">Sorted: <sort name="srt">5 $mi 1</sort>.</p>
    <mathInput name="mi2" bindValueTo="$srt[3]" />
    `;

                cy.window().then(async (win) => {
                    win.postMessage({ usePrototype: true, doenetML }, "*");
                });

                cy.get("#ps").should("have.text", "Sorted: 1, 4, 5.");
                // with $mi at 7 the third entry is $mi, so a write there goes to it
                cy.get("#mi textarea").type("{end}{backspace}7{enter}", {
                    force: true,
                });
                cy.get("#ps").should("have.text", "Sorted: 1, 5, 7.");
                cy.get("#mi2 textarea").type("{end}{backspace}0{enter}", {
                    force: true,
                });
                cy.get("#ps").should("have.text", "Sorted: 0, 1, 5.");
            },
        );
    },
);

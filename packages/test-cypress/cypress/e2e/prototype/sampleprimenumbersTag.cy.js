/**
 * `tagSpecific/sampleprimenumbers.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352); an input an answer
 * makes for itself is found inside its answer (`#answer1 textarea`,
 * `#answer1 button.check-work`), where the original built `#_id_<idx>` from
 * state variables. The samples the original read from state variables are read
 * from the numbers the paragraph draws.
 */
import { knownFailure, setRunnerFlag } from "./prototype";

/** The numbers a paragraph draws, in order. */
function readNumbers(text) {
    return (text.match(/-?\d+(\.\d+)?(e-?\d+)?/g) ?? []).map(Number);
}

describe(
    "Prototype SamplePrimeNumbers Tag Tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        knownFailure(
            "#3996",
            "without saved state, a reload draws the same variant, so the samples repeat",
            `different numbers when reload page if don't save state`,
            () => {
                let doenetML = `
    <text name="a">a</text>
    <p name="p1"><repeatForSequence length="100">
      <samplePrimeNumbers />
    </repeatForSequence></p>

    `;

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML,
                        },
                        "*",
                    );
                });

                cy.get("#a").should("have.text", "a"); //wait for page to load

                let samples = [];

                cy.get("#p1")
                    .invoke("text")
                    .then((text) => {
                        samples = readNumbers(text);

                        expect(samples.length).eq(100);

                        for (let sample of samples) {
                            expect(
                                [
                                    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37,
                                    41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
                                    89, 97,
                                ].includes(sample),
                            ).eq(true);
                        }
                    });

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

                cy.get("#a").should("have.text", "a"); //wait for page to load

                cy.get("#p1")
                    .invoke("text")
                    .then((text) => {
                        let samples2 = readNumbers(text);

                        expect(samples2.length).eq(100);

                        for (let sample of samples2) {
                            expect(
                                [
                                    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37,
                                    41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
                                    89, 97,
                                ].includes(sample),
                            ).eq(true);
                        }
                        expect(samples2).not.eqls(samples);
                    });
            },
        );

        it("same numbers when reload if save state", () => {
            let doenetML = `
    <text name="a">a</text>
    <p name="p1"><repeatForSequence length="100">
      <samplePrimeNumbers />
    </repeatForSequence></p>

    <booleanInput name="bi" /><boolean name="b2" extend="$bi" />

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

            cy.get("#a").should("have.text", "a"); //wait for page to load

            let samples = [];

            cy.get("#p1")
                .invoke("text")
                .then((text) => {
                    samples = readNumbers(text);

                    expect(samples.length).eq(100);

                    for (let sample of samples) {
                        expect(
                            [
                                2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41,
                                43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
                            ].includes(sample),
                        ).eq(true);
                    }
                });

            cy.log("interact so changes will be saved to database");
            cy.get("#bi").click();
            cy.get("#b2").should("have.text", "true");

            cy.log("wait for debounce");
            cy.wait(1500);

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

            cy.log("make sure core is up and running");
            cy.get("#bi").click();
            cy.get("#b2").should("have.text", "false");

            cy.log("check that values are unchanged");
            cy.get("#p1")
                .invoke("text")
                .then((text) => {
                    let samples2 = readNumbers(text);

                    expect(samples2).eqls(samples);
                });
        });
    },
);

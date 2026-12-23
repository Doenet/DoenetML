/**
 * `DocViewer/docViewerAttributes.cy.js` ported to the prototype viewer on
 * the cells core (#2934): each load is sent to the prototype
 * (`usePrototype`).
 *
 * The original reads the variant index and whether the core started from
 * `returnAllStateVariables1`. Here the variant is read from what is drawn
 * (the selected number), and an unstarted core from the document not being
 * drawn.
 *
 * Author-visible id: the number a `<selectFromSequence name="s">` selects
 * is `#s:1` in the prototype (the view's html id of its first
 * replacement), where `DoenetViewer` gives `#s`.
 */
import { knownFailure } from "./prototype";
import { deepCompare } from "@doenet/utils";

describe(
    "Prototype DocViewer Attribute Tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        knownFailure(
            "#2918",
            "the prototype takes no render prop, so it draws the document",
            "get variants, component counts without rendering or starting core",
            () => {
                let allPossibleVariants = null;
                let baseComponentCounts = null;

                function variantsListener(e) {
                    if (e.origin !== window.location.origin) {
                        return;
                    }

                    if (e.data.messageType === "documentStructure") {
                        allPossibleVariants = e.data.args.allPossibleVariants;
                        baseComponentCounts = e.data.args.baseComponentCounts;
                    }
                }

                cy.window().then(async (win) => {
                    win.addEventListener("message", variantsListener);
                });

                cy.get("#testRunner_toggleControls").click();
                cy.get("#testRunner_render").click();
                cy.wait(100);
                cy.get("#testRunner_toggleControls").click();

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
    <text name="t">Hello</text>
    <selectFromSequence from="1" to="7" />
  `,
                        },
                        "*",
                    );
                });

                cy.waitUntil(() => {
                    if (!allPossibleVariants) {
                        return false;
                    }
                    return deepCompare(
                        [...allPossibleVariants],
                        ["a", "b", "c", "d", "e", "f", "g"],
                    );
                });

                cy.window().then(async (win) => {
                    win.removeEventListener("message", variantsListener);
                    expect(baseComponentCounts).eqls({
                        text: 1,
                        selectFromSequence: 1,
                    });
                });

                cy.get("#t").should("not.exist");
            },
        );

        knownFailure(
            "#3996",
            "the prototype draws the same variant on each load without a requestedVariantIndex",
            "get different variants when do not specify variant index",
            () => {
                const numbersObtained = [];

                for (let i = 0; i < 5; i++) {
                    cy.window().then(async (win) => {
                        win.postMessage(
                            {
                                usePrototype: true,
                                doenetML: `
        <selectFromSequence from="1" to="1000" name="n" />
      `,
                            },
                            "*",
                        );
                    });

                    cy.get("#n\\:1")
                        .invoke("text")
                        .then((text) => {
                            const n = Number(text);
                            expect(n).to.be.gte(1);
                            expect(n).to.be.lte(1000);
                            numbersObtained.push(n);
                        });

                    cy.window().then(async (win) => {
                        win.postMessage(
                            {
                                usePrototype: true,
                                doenetML: `<text name="a">a</text>`,
                            },
                            "*",
                        );
                    });
                    cy.get("#a").should("have.text", "a");
                }

                cy.window().then(async () => {
                    // make async so we wait until all above are done
                    let uniqueNumbers = [...new Set(numbersObtained)];
                    expect(uniqueNumbers.length).to.be.gte(4);
                });
            },
        );

        it("get same variants when do specify variant index", () => {
            let numbersObtained;

            for (let i = 0; i < 3; i++) {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
        <selectFromSequence from="1" to="1000" name="n" />
      `,
                            requestedVariantIndex: 47,
                        },
                        "*",
                    );
                });

                cy.get("#n\\:1")
                    .invoke("text")
                    .then((text) => {
                        const n = Number(text);
                        expect(n).to.be.gte(1);
                        expect(n).to.be.lte(1000);
                        if (numbersObtained === undefined) {
                            numbersObtained = n;
                        } else {
                            expect(n).eq(numbersObtained);
                        }
                    });

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `<text name="a">a</text>`,
                        },
                        "*",
                    );
                });
                cy.get("#a").should("have.text", "a");
            }
        });
    },
);

/**
 * `tagSpecific/paragraphmarkup.cy.js`, ported to the prototype viewer on the cells core (#2934):
 * the same cases, each document loaded into the prototype, `.doenet-viewer`
 * read as the prototype's `.doenet-document`. A case that fails for a
 * recorded reason is a known failure naming its issue.
 */
import { knownFailure } from "./prototype";
describe(
    "Prototype layout paragraphmarkup Tests",
    { tags: ["@group4"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("em", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <em name="em1">This is italics</em>
  `,
                    },
                    "*",
                );
            });

            cy.log("find em");
            cy.get("em" + "#em1").should("have.text", "This is italics");
        });

        it("alert", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <alert name="alert1">This is bold</alert>
  `,
                    },
                    "*",
                );
            });

            cy.log("find alert");
            cy.get("strong" + "#alert1").should("have.text", "This is bold");
        });

        it("delete", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <p><delete name="delete1">This is struck through</delete></p>
  `,
                    },
                    "*",
                );
            });

            cy.log("find delete");
            cy.get("del" + "#delete1")
                .should("have.text", "This is struck through")
                .should("have.css", "text-decoration-line", "line-through");
        });

        it("insert", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <p><insert name="insert1">This is underlined</insert></p>
  `,
                    },
                    "*",
                );
            });

            cy.log("find insert");
            cy.get("ins" + "#insert1")
                .should("have.text", "This is underlined")
                .should("have.css", "text-decoration-line", "underline");
        });

        knownFailure(
            "#3960",
            "del and ins draw no line through math",
            "delete and insert draw their line through math too",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
  <p name="p1">The derivative is <delete name="delete1"><m>3x^3</m></delete> <insert name="insert1"><m>3x^2</m></insert>.</p>
  <p><delete name="delete2"><me>y</me></delete></p>
  `,
                        },
                        "*",
                    );
                });

                // A text decoration does not reach into MathJax's inline-blocks, so the
                // line is drawn as a background on the math instead.
                cy.get("#delete1 mjx-container")
                    .should("have.css", "background-image")
                    .and("match", /linear-gradient/);
                cy.get("#insert1 mjx-container")
                    .should("have.css", "background-image")
                    .and("match", /linear-gradient/);
                // Printing leaves out backgrounds by default, so the line is marked to be kept.
                cy.get("#delete1 mjx-container").should(
                    "have.css",
                    "print-color-adjust",
                    "exact",
                );

                // Display math spans the whole line, so it is left undecorated rather
                // than given a line across the page.
                cy.get("#delete2 mjx-container").should(
                    "have.css",
                    "background-image",
                    "none",
                );
            },
        );

        it("q", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <p name="p1"><q>Double quoted</q></p>
  `,
                    },
                    "*",
                );
            });

            cy.log("find quotes");
            cy.get("#p1").should("have.text", "“Double quoted”");
        });

        it("sq", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <p name="p1"><sq>Single quoted</sq></p>
  `,
                    },
                    "*",
                );
            });

            cy.log("find quotes");
            cy.get("#p1").should("have.text", "‘Single quoted’");
        });

        it("c", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <c name="c1">Code!</c>
  `,
                    },
                    "*",
                );
            });

            cy.log("find quotes");
            cy.get("code" + "#c1").should("have.text", "Code!");
        });

        it("term", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <term name="term1">Homogeneous</term>
  `,
                    },
                    "*",
                );
            });

            cy.log("find term");
            cy.get("strong" + "#term1").should("have.text", "Homogeneous");
        });
    },
);

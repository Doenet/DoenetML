/**
 * `tagSpecific/blockquote.cy.js`, ported to the prototype viewer on the cells core (#2934):
 * the same cases, each document loaded into the prototype, `.doenet-viewer`
 * read as the prototype's `.doenet-document`. A case that fails for a
 * recorded reason is a known failure naming its issue.
 */
import { knownFailure } from "./prototype";
describe(
    "Prototype layout blockquote Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("display blockquote", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <p>Hello</p>
  <blockQuote name="bq">
    For to be free is not merely to cast off one's chains, but to live in a way that respects and enhances the freedom of others.
  </blockquote>
  <p>There</p>
  `,
                    },
                    "*",
                );
            });

            cy.get("blockquote#bq").should(
                "have.text",
                "\n    For to be free is not merely to cast off one's chains, but to live in a way that respects and enhances the freedom of others.\n  ",
            );
        });
    },
);

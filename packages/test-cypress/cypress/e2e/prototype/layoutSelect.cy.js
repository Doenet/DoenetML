/**
 * `tagSpecific/select.cy.js`, ported to the prototype viewer on the cells core (#2934):
 * the same cases, each document loaded into the prototype, `.doenet-viewer`
 * read as the prototype's `.doenet-document`. A case that fails for a
 * recorded reason is a known failure naming its issue.
 */
import { knownFailure } from "./prototype";
describe("Prototype layout select Tests", { tags: ["@group5"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("not list if have ps", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <text name="a">a</text>
    <section name="sec">
      <select numToSelect="4" withReplacement>
        <option><p>hello</p></option>
        <option><p>bye</p></option>
      </select>
    </section>
    `,
                },
                "*",
            );
        });

        cy.get("#a").should("have.text", "a"); //wait for page to load
        cy.get("#sec").should("not.contain.text", ",");
    });
});

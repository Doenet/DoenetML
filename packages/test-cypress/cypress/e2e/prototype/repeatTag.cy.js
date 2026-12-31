/**
 * `tagSpecific/repeat.cy.js`, ported to the prototype viewer on the cells core (#2934).
 * The original read the document as `#_id_0`; here the document is named
 * (`<document name="doc">`), since the prototype gives an unnamed document no id.
 */
describe("Prototype Map Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("repeat will not display as list if has block components", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `<document name="doc">
      <setup><sequence name="s" to="3" /></setup>
      <repeat asList for="$s" valueName="v">
          <p>Hello $v</p>
      </repeat>
    </document>`,
                },
                "*",
            );
        });

        cy.get("#doc").should("contain.text", "Hello 1");
        cy.get("#doc").should("contain.text", "Hello 2");
        cy.get("#doc").should("contain.text", "Hello 3");
        cy.get("#doc").should("not.contain.text", ",");
    });

    it("repeatForSequence will not display as list if has block components", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `<document name="doc">
      <repeatForSequence asList to="3" valueName="v">
          <p>Hello $v</p>
      </repeatForSequence>
    </document>`,
                },
                "*",
            );
        });

        cy.get("#doc").should("contain.text", "Hello 1");
        cy.get("#doc").should("contain.text", "Hello 2");
        cy.get("#doc").should("contain.text", "Hello 3");
        cy.get("#doc").should("not.contain.text", ",");
    });
});

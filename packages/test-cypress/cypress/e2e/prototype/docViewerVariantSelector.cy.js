/**
 * `DocViewer/variantSelector.cy.js` ported to the prototype viewer on the
 * cells core (#2934).
 *
 * The original reads the variant index from `returnAllStateVariables1`
 * (the document's `sharedParameters`). Here the index is read from what
 * the picker draws: at the first variant its "previous" button is
 * disabled, and past it the button is enabled.
 *
 * Author-visible id: the number a `<selectFromSequence name="s">` selects
 * is `#s:1` in the prototype (the view's html id of its first
 * replacement), where `DoenetViewer` gives `#s`.
 */
import { loadPrototype } from "./prototype";

describe(
    "Prototype Variant Selector Tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        function toggle(...ids) {
            cy.get("#testRunner_toggleControls").click();
            for (const id of ids) {
                cy.get(`#testRunner_${id}`).click();
            }
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();
        }

        it("variant selector appears with multiple variants and works correctly", () => {
            toggle("includeVariantSelector");

            loadPrototype(`
    <selectFromSequence name="s" from="1" to="3" />
  `);

            cy.get(".variant-select").should("exist");

            let s;
            cy.get("#s\\:1")
                .invoke("text")
                .then((text) => {
                    s = text;
                });

            // The first variant is selected.
            cy.get("[data-test='Previous Variant']").should("be.disabled");
            cy.get("[data-test='Next Variant']").should("not.be.disabled");

            cy.get("[data-test='Next Variant']").click();

            cy.get("#s\\:1")
                .should(($s) => expect($s.text()).not.eq(s))
                .invoke("text")
                .then((text) => {
                    s = text;
                });
            // The second variant.
            cy.get("[data-test='Previous Variant']").should("not.be.disabled");

            cy.get("[data-test='Previous Variant']").click();

            cy.get("#s\\:1").should(($s) => expect($s.text()).not.eq(s));
            cy.get("[data-test='Previous Variant']").should("be.disabled");
        });

        it("no variant selector if includeVariantSelector is not set", () => {
            loadPrototype(`
    <selectFromSequence name="s" from="1" to="3" />
  `);

            cy.get("#s\\:1").should("be.visible");
            cy.get(".variant-select").should("not.exist");
        });

        it("no variant selector if only one variant", () => {
            toggle("includeVariantSelector");

            loadPrototype(`
    <selectFromSequence name="s" from="1" to="1" />
  `);

            cy.get("#s\\:1").should("be.visible");
            cy.get(".variant-select").should("not.exist");
        });

        it("no variant selector if allowLocalState is set", () => {
            toggle("allowLocalState", "includeVariantSelector");

            loadPrototype(`
    <selectFromSequence name="s" from="1" to="3" />
  `);
            cy.get("#s\\:1").should("be.visible");
            cy.get(".variant-select").should("not.exist");
        });

        it("no variant selector if allowLoadState is set", () => {
            toggle("allowLoadState", "includeVariantSelector");

            loadPrototype(`
    <selectFromSequence name="s" from="1" to="3" />
  `);
            cy.get("#s\\:1").should("be.visible");
            cy.get(".variant-select").should("not.exist");
        });
    },
);

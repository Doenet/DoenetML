/**
 * `tagSpecific/textinput.cy.js`, ported to the prototype viewer on the cells
 * core (#2934, family 2 of `doenetml-prototype/docs/cypress-specs.md`). Its
 * elements are found by author name (#3352): `#ti_input` is the text field
 * of `<textInput name="ti">`.
 *
 * Not ported here, each with its reason:
 * - The keystroke races (`controlCoreMessages`) hold `DoenetViewer`'s core
 *   messages. The prototype's own races are covered by its component test,
 *   `doenetml-prototype/test/text-input.test.tsx`.
 * - Sizing and check-work layout of an expanded input: family 6 (layout).
 * - Reload from saved state: family 7 (host).
 * - Not yet in the prototype or the cells core, so they are on #2934's work
 *   list: the typing of an expanded input (where Enter commits), the
 *   `focused` prop, a label's `${id}-input-label` id for `labelPosition`, a
 *   description, and `disabled` (#3305).
 * - "shadowed textInput's update is not ignored": on the cells core, `$B.label`
 *   of a point that extends `A` reads blank, as does `$A.label` with
 *   `labelIsName`. A point's drawn label doesn't follow an edit of its label
 *   through a text input, and `<point extend="$A" name="B">` gets no html id.
 *   On #2934's work list.
 */

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage(
            {
                doenetML,
                usePrototype: true,
                prototypeCoreType: "cells",
            },
            "*",
        );
    });
}

describe("Prototype textInput tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("an entry in one input reaches another bound to it", () => {
        loadPrototype(`<p><textInput name="ti" /></p>
<p><textInput name="ti2" bindValueTo="$ti" /></p>
<p><text name="v">$ti</text></p>`);

        cy.get("#ti_input").should("have.value", "");
        cy.get("#ti2_input").type("abc{enter}");
        cy.get("#v").should("have.text", "abc");
        cy.get("#ti_input").should("have.value", "abc");

        cy.get("#ti_input").type("{selectAll}xyz");
        // Typed, not yet entered: neither the text nor the other input moves.
        cy.get("#v").should("have.text", "abc");
        cy.get("#ti2_input").should("have.value", "abc");
        cy.get("#ti_input").blur();
        cy.get("#v").should("have.text", "xyz");
        cy.get("#ti2_input").should("have.value", "xyz");
    });
});

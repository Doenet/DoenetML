/**
 * `tagSpecific/clickTarget.cy.js`, ported to the prototype viewer on the
 * cells core (#2934, family 3 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352). The prototype makes the text
 * itself the button (`#t[role=button]`), where `DoenetViewer` wraps it in a
 * `.doenet-click-target` span; what a reader can do with it is the same.
 *
 * As in `DoenetViewer`, a text written `fixed`, or one that shows nothing,
 * is no click target (the API resolves it), and one inside a link, a
 * choice or a disclosure's heading is drawn plain (`NoClickTargetContext`).
 *
 * Not ported here, each with its reason:
 * - "a label holding a control" (half of "a label holding a control, and
 *   blank text, stay plain"; its blank-text half is ported): a `<label>`
 *   in a paragraph is not drawn on the cells core yet.
 * - "number, label, image, and a reference to a text": a label is not a
 *   click target in the prototype yet, nor does an image's button carry
 *   its description.
 * - "click targets pass accessibility checks": family 5 (accessibility).
 */

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

describe("Prototype click target Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("click a text in a paragraph with the mouse and the keyboard", () => {
        loadPrototype(`
    <p><updateValue name="before" target="$m" newValue="$m+1"><label>Before</label></updateValue> <number name="m">0</number></p>
    <p>Click <text name="t">here</text> or <text name="t2">there</text>.</p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" hide />
    `);

        cy.get("#t")
            .should("match", '[role="button"]')
            .and("have.attr", "tabindex", "0");
        cy.get("#t2").should("not.match", '[role="button"]');

        cy.get("#t").click();
        cy.get("#n").should("have.text", "1");

        cy.log("Tab from the button before it lands on the text");
        cy.get("#before_button").focus().tab();
        cy.focused().should("match", '#t[role="button"]');

        cy.focused().type("{enter}");
        cy.get("#n").should("have.text", "2");

        cy.log("Space activates the text and does not scroll the page");
        cy.window().then((win) => {
            win.addEventListener("keydown", (e) => {
                if (e.key === " ") {
                    win.spaceDefaultPrevented = e.defaultPrevented;
                }
            });
        });
        cy.focused().type(" ");
        cy.get("#n").should("have.text", "3");
        cy.window().its("spaceDefaultPrevented").should("eq", true);

        cy.log("Clicking the other text does nothing");
        cy.get("#t2").click();
        cy.get("#n").should("have.text", "3");
    });

    it("no button for a fixed target or a text without a listener", () => {
        loadPrototype(`
    <p><text name="fixedT" fixed>fixed</text> <text name="plain">plain</text> <text name="other">other</text></p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$fixedT" triggerWith="$plain" hide />
    `);

        cy.get("#n").should("have.text", "0");
        for (const name of ["fixedT", "plain", "other"]) {
            cy.get(`#${name}`).should("not.match", '[role="button"]');
        }
        cy.get(".doenet-document .click-target").should("not.exist");
    });

    it("a click target inside another control stays plain", () => {
        loadPrototype(`
    <p><updateValue name="uv" target="$m" newValue="$m+10"><label><text name="inButton">ten</text></label></updateValue></p>
    <p><ref name="r" to="https://www.doenet.org"><text name="inRef">link</text></ref></p>
    <choiceInput name="ci">
      <choice><text name="inChoice">cat</text></choice>
      <choice>dog</choice>
    </choiceInput>
    <p>Count: <number name="n">0</number>, <number name="m">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$inButton $inRef $inChoice" hide />
    `);

        // The prototype draws a button's label as its text.
        cy.get("#uv_button").should("contain.text", "ten");
        cy.get("#inRef").should("have.text", "link");
        cy.get("#inChoice").should("have.text", "cat");
        cy.get(".doenet-document .click-target").should("not.exist");

        cy.log("The button and the choice keep working");
        cy.get("#uv_button").click();
        cy.get("#m").should("have.text", "10");

        cy.get("#inChoice").click();
        cy.get("#ci_choice1_input").should("be.checked");
        cy.get("#n").should("have.text", "0");
    });

    it("blank text stays plain", () => {
        loadPrototype(`
    <p name="p">x<text name="empty"></text>y <text name="blank">  </text>z</p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$empty $blank" hide />
    `);

        cy.get("#p").should("contain.text", "xy");
        cy.get(".doenet-document .click-target").should("not.exist");
        cy.get('.doenet-document [role="button"]').should("not.exist");
        cy.get("#n").should("have.text", "0");
    });

    it("a long clickable phrase wraps with the text around it", () => {
        loadPrototype(`
    <p name="p">Start <text name="t">a long clickable phrase that has to wrap across more than one line</text> end.</p>
    <number name="n">0</number>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" hide />
    `);

        cy.get("#p").invoke("css", "width", "150px");
        cy.get("#t")
            .should("match", '[role="button"]')
            .then(($button) => {
                const rects = $button[0].getClientRects();
                expect(rects.length).greaterThan(1);
                // The phrase starts on the same line as "Start".
                const pRect = $button[0].parentElement.getBoundingClientRect();
                expect(rects[0].left).greaterThan(pRect.left + 10);
            });
    });
});

/**
 * `tagSpecific/clickTarget.cy.js`, ported to the prototype viewer on the
 * cells core (#2934, family 3 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352). The prototype makes the text
 * itself the button (`#t[role=button]`), where `DoenetViewer` wraps it in a
 * `.doenet-click-target` span; what a reader can do with it is the same.
 *
 * Not ported here, each with its reason:
 * - "no button for a fixed target or a text without a listener", "a label
 *   holding a control, and blank text, stay plain": the cells core sends
 *   `clickTarget` for a fixed text and for an empty or blank one, which
 *   `DoenetViewer` draws plain. Resolving that belongs in the API.
 * - "a click target inside another control stays plain": the prototype
 *   does not yet draw a click target plain inside a link or a choice, as
 *   `DoenetViewer`'s `NoClickTargetContext` does.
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

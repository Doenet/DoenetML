/**
 * How the prototype viewer lays out an answer's input in a sentence, on
 * the cells core, as `DoenetViewer` does: the check-work button level with
 * the input beside it (#3956), at normal and large font sizes, in a
 * paragraph and in a list item; and a math input apart from the text
 * before it (#3957). These are measured, so they need a browser.
 */

import { loadPrototype } from "./prototype";

/** The vertical center of `el`'s box. */
function center(el) {
    const box = el.getBoundingClientRect();
    return (box.top + box.bottom) / 2;
}

const SOURCE = `
<p name="p1">How many different numbers are there on the roulette wheel?<answer name="a1"><mathInput name="mi1"/><award><math>38</math></award></answer></p>
<p>Text input: <answer name="a2"><textInput name="ti2"/><award><text>hi</text></award></answer> after.</p>
<ul><li><answer name="a3"><label>P(W)=</label><mathInput name="mi3"/><award><math>1/2</math></award></answer></li></ul>
`;

/** Each answer's field and its check-work button share a vertical
 * center. */
function checkLevel() {
    for (const [answer, field] of [
        ["#a1", "#mi1 .mq-editable-field"],
        ["#a2", "#ti2 input"],
        ["#a3", "#mi3 .mq-editable-field"],
    ]) {
        cy.get(field).then(([f]) => {
            cy.get(`${answer} button.check-work`).should(([b]) => {
                expect(Math.abs(center(f) - center(b))).to.be.lessThan(1);
            });
        });
    }
}

describe(
    "Prototype inline input layout Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("a check-work button is level with its input", () => {
            loadPrototype(SOURCE);
            cy.get("#mi1 .mq-editable-field").should("be.visible");
            checkLevel();
        });

        it("a check-work button is level with its input at a large font size", () => {
            loadPrototype(SOURCE);
            cy.get("#mi1 .mq-editable-field").should("be.visible");
            cy.get(".doenet-document").invoke("css", "font-size", "26px");
            checkLevel();
        });

        it("a math input is apart from the text before it", () => {
            loadPrototype(SOURCE);
            cy.get("#mi1 .mq-editable-field").then(([field]) => {
                cy.get("#p1").then(([p]) => {
                    // The end of the text before the input.
                    const range = p.ownerDocument.createRange();
                    range.selectNodeContents(p.firstChild);
                    const rects = range.getClientRects();
                    const textEnd = rects[rects.length - 1].right;
                    const gap = field.getBoundingClientRect().left - textEnd;
                    expect(gap).to.be.within(3, 8);
                });
            });
        });
    },
);

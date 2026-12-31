/**
 * How the prototype viewer lays out an answer's input in a sentence, on
 * the cells core, as `DoenetViewer` does: the check-work button placed
 * beside the input as `DoenetViewer` places it (#3956), at normal and large
 * font sizes, in a paragraph and in a list item; and a math input apart
 * from the text before it (#3957). These are measured, so they need a
 * browser.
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

const FIELDS = [
    ["#a1", "#mi1 .mq-editable-field"],
    ["#a2", "#ti2 input"],
    ["#a3", "#mi3 .mq-editable-field"],
];

/**
 * Wait for the fonts of what is drawn. The browser fetches Open Sans, the
 * text's web font, only when it lays out text. Until it arrives, a line is
 * laid out in a fallback font, and a math field sits higher in it, by 2.3px
 * at 26px, while the check-work button beside it stays where it is.
 */
function waitForFonts() {
    cy.document().should((doc) => {
        // Reading a size lays out the page, which starts the fetch of any
        // font it now needs, so the status then counts it.
        doc.body.getBoundingClientRect();
        expect(doc.fonts.status, "the page's fonts").to.equal("loaded");
    });
}

/** Load `SOURCE` in a viewer, at `fontSize` if given, and yield how far
 * each answer's check-work button's vertical center is from its field's. */
function offsets(usePrototype, fontSize) {
    cy.visit("/");
    cy.window().then((win) => {
        win.postMessage({ doenetML: SOURCE, usePrototype }, "*");
    });
    cy.get("#mi1 .mq-editable-field").should("be.visible");
    cy.get("#a3 button.check-work").should("be.visible");
    if (fontSize) {
        cy.get(usePrototype ? ".doenet-document" : ".doenet-viewer").invoke(
            "css",
            "font-size",
            fontSize,
        );
    }
    waitForFonts();
    return cy.document().then((doc) =>
        FIELDS.map(([answer, field]) => {
            const f = doc.querySelector(field);
            const b = doc.querySelector(`${answer} button.check-work`);
            return center(f) - center(b);
        }),
    );
}

/** Each answer's check-work button sits where `DoenetViewer` puts it
 * beside its field. */
function checkPlacedAsDoenetViewer(fontSize) {
    offsets(false, fontSize).then((legacy) => {
        offsets(true, fontSize).then((prototype) => {
            prototype.forEach((offset, i) => {
                expect(offset, FIELDS[i][0]).to.be.closeTo(legacy[i], 0.5);
            });
        });
    });
}

describe(
    "Prototype inline input layout Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("a check-work button is placed beside its input as DoenetViewer places it", () => {
            checkPlacedAsDoenetViewer();
        });

        it("a check-work button is placed beside its input as DoenetViewer places it, at a large font size", () => {
            checkPlacedAsDoenetViewer("26px");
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

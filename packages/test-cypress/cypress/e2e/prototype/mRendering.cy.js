/**
 * Regression coverage for `<m>` in the prototype: the cells core carries
 * `<m>`'s content in a `latex` prop with no children, and the `M` renderer
 * typesets it. It once rendered only its (empty) children, so `<m>$ti</m>`
 * showed nothing.
 *
 * MathJax renders letters as math-italic codepoints with invisible-times
 * separators; `normalizeMath` folds those back to plain ASCII so the assertions
 * are stable.
 */

const inputSelector = ".doenet-document .text-input input";
const mSelector = ".doenet-document .para";

function normalizeMath(text) {
    return (
        text
            // Fold math-italic / styled letters back to ASCII.
            .normalize("NFKC")
            // Drop MathJax's invisible-times (U+2061) and zero-width chars.
            .replace(/[\u2061\u200b\u2062\u2063]/g, "")
            .trim()
    );
}

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

describe("Prototype <m> rendering Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
        cy.on("uncaught:exception", (err) => {
            if (err.message.includes("MathJax")) {
                return false;
            }
        });
    });

    it(`renders and updates \`<m>$ti</m>\` content`, () => {
        loadPrototype(
            `<textInput name="ti" prefill="abc" />
<p>m: <m>$ti</m></p>`,
        );

        // Initial render shows the prefill value (was empty before the fix).
        cy.get(inputSelector).should("have.value", "abc");
        cy.get(mSelector)
            .first()
            .invoke("text")
            .should((text) => {
                const normalized = normalizeMath(text);
                expect(normalized).to.contain("abc");
                // The pre-fix failure modes were an empty math or "[object Object]".
                expect(normalized.toLowerCase()).to.not.contain("object");
            });

        // `<m>$ti</m>` references the committed value, so it updates on blur.
        cy.get(inputSelector).type("{selectAll}xyz").blur();
        cy.get(mSelector)
            .first()
            .invoke("text")
            .should((text) => {
                expect(normalizeMath(text)).to.contain("xyz");
            });
    });
});

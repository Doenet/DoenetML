/**
 * A division's title is drawn as `DoenetViewer` draws it: in the same
 * heading (`h{level + 1}`, the level fixed for an aside or paragraphs, else
 * one deeper than its sectioning parent's) and at the same size, boxed or
 * not. Each viewer draws the same document; the prototype is held to what
 * `DoenetViewer` draws.
 */

const SOURCE = `
<section><title name="plain">Plain</title><p>a</p>
  <section><title name="nested">Nested</title><p>b</p></section>
  <problem><title name="inProblem">In a section</title><p>c</p></problem>
</section>
<problem boxed><title name="boxed">Boxed</title><p>d</p></problem>
<aside><title name="aside">An aside</title><p>e</p></aside>
<paragraphs><title name="paras">Paragraphs</title><p>f</p></paragraphs>
`;
const TITLES = ["plain", "nested", "inProblem", "boxed", "aside", "paras"];

/** Each title's heading tag, font size and line height. */
function headings(usePrototype) {
    cy.visit("/");
    cy.window().then((win) => {
        win.postMessage({ doenetML: SOURCE, usePrototype }, "*");
    });
    cy.get("#paras").should("be.visible");
    return cy.window().then((win) =>
        TITLES.map((id) => {
            const title = win.document.getElementById(id);
            const heading = title.closest("h1, h2, h3, h4, h5, h6");
            const style = win.getComputedStyle(title);
            return {
                id,
                heading: heading?.tagName,
                fontSize: style.fontSize,
                lineHeight: style.lineHeight,
            };
        }),
    );
}

describe("Prototype heading levels", { tags: ["@group1"] }, function () {
    it("draws each division's title in DoenetViewer's heading, at its size", () => {
        headings(false).then((legacy) => {
            headings(true).then((prototype) => {
                expect(prototype).to.deep.equal(legacy);
            });
        });
    });
});

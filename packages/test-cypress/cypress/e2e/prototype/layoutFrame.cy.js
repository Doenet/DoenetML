/**
 * The prototype draws its document in `DoenetViewer`'s frame and on its base
 * styles (#2929): `div.doenet-viewer` (850px wide at most, 20px padding)
 * around a document 12px from its edges, and inside it the browser's
 * defaults and DoenetML.css, not Tailwind's preflight, which only the
 * page outside the document keeps.
 */
describe("Prototype layout frame Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("the document sits in DoenetViewer's frame, on its base styles", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
  <p name="p">Hello <textInput name="ti"/></p>
  <section name="s"><title>A section</title><p>There</p></section>
  `,
                },
                "*",
            );
        });

        cy.get("#ti input").should("exist");
        cy.get(".doenet-viewer").should(($v) => {
            const style = getComputedStyle($v[0]);
            expect(style.maxWidth).eq("850px");
            expect(style.paddingInlineStart).eq("20px");
            expect(style.lineHeight).eq("normal");
            expect($v.children(".doenet-document")).to.have.length(1);
        });
        cy.get(".doenet-document").should(($d) => {
            expect(getComputedStyle($d[0]).marginTop).eq("12px");
        });
        // DoenetML.css's paragraph and heading margins, not the preflight's
        // zeros.
        cy.get("#p").should(($p) => {
            expect(getComputedStyle($p[0]).marginTop).eq("16px");
        });
        cy.get("#s h2").should(($h) => {
            const style = getComputedStyle($h[0]);
            expect(parseFloat(style.marginTop)).to.be.greaterThan(0);
            expect(style.fontWeight).eq("700");
        });
        // An input in the browser's own font size, not the preflight's
        // inherited 16px.
        cy.get("#ti input").should(($i) => {
            expect(getComputedStyle($i[0]).fontSize).not.eq("16px");
        });
    });
});

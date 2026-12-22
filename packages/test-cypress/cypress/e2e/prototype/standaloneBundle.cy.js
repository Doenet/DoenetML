/**
 * The prototype viewer's standalone bundle on the cells core (exit criterion
 * 3: the docs site draws its examples with it, through the iframe wrapper's
 * `standaloneUrl`). A host page loads the bundle and draws real docs
 * examples (`docs-nextra/content/reference/sum.mdx`) with
 * `renderDoenetViewerToContainer` and `renderDoenetEditorToContainer`, as
 * `@doenet/standalone` draws them; the host's own elements keep the
 * browser's styles.
 */

/** The DoenetML of each `doenet-*` example in an MDX page. */
function examplesOf(mdx) {
    return [...mdx.matchAll(/```doenet-[a-z-]*\n([\s\S]*?)```/g)].map((m) =>
        m[1].trim(),
    );
}

describe(
    "Prototype standalone bundle Tests",
    { tags: ["@group1"] },
    function () {
        let examples;
        before(() => {
            cy.readFile("../docs-nextra/content/reference/sum.mdx").then(
                (mdx) => {
                    examples = examplesOf(mdx);
                },
            );
        });

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/prototype-standalone-page.html");
        });

        it("draws the docs' examples in a host page without restyling it", () => {
            cy.window().then((win) => {
                expect(examples[0]).to.contain("<sum>0 2.5 1 4.1 3</sum>");
                expect(examples[1]).to.contain("$numList");
                win.renderDoenetViewerToContainer(
                    win.document.getElementById("viewer"),
                    examples[0],
                );
            });
            cy.get("#viewer .doenet-viewer").should("contain.text", "10.6");

            // The host page's own elements keep the browser's styles.
            cy.get("#host-heading").should(($h) => {
                expect(getComputedStyle($h[0]).fontSize).to.eq("32px");
            });
            cy.get("#host-paragraph").should(($p) => {
                expect(getComputedStyle($p[0]).marginTop).to.eq("16px");
            });

            // A repeat call draws in place.
            cy.window().then((win) => {
                win.renderDoenetViewerToContainer(
                    win.document.getElementById("viewer"),
                    examples[1],
                );
            });
            cy.get("#viewer .doenet-viewer").should(
                "contain.text",
                "Sum = 28.4",
            );
            cy.get("#viewer .doenet-viewer").should("have.length", 1);
        });

        it("draws a docs example in the editor, with its viewer beside it", () => {
            cy.window().then((win) => {
                win.renderDoenetEditorToContainer(
                    win.document.getElementById("editor"),
                    examples[1],
                );
            });
            cy.get("#editor .doenet-viewer").should(
                "contain.text",
                "Sum = 28.4",
            );
            cy.get("#editor .cm-content").should("contain.text", "numList");
        });
    },
);

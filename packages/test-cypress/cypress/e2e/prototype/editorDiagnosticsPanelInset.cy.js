/**
 * `packages/doenetml-legacy/test/cypress/component/DoenetEditor.diagnosticsPanelInset.cy.tsx`
 * ported to the prototype's `DoenetEditor` (#2934): the legacy editor with
 * the prototype's viewer, mounted by the test app (`usePrototype`). Computed
 * styles are read from the app's window, the element's own.
 */
import { mountPrototypeEditor } from "./editorChrome";

const SAMPLE_DOENETML = "<p>hello</p>";

/**
 * The scrolling element of the diagnostics/help panel
 * (`.diagnostics-response-tabs-panels`) must span the full width of its
 * container so that its scrollbar sits flush against the editor's trailing
 * edge. The inline inset of the panel text comes from `.diagnostic-panel`
 * inside the scrolling element instead of from the container around it.
 */
describe(
    "Prototype DoenetEditor diagnostics panel inset",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            mountPrototypeEditor({
                doenetML: SAMPLE_DOENETML,
                initialOpenTab: "help",
            });

            cy.get(".diagnostics-response-tabs-container").should(
                "have.class",
                "is-open",
            );
        });

        it("scrolling element spans its container edge to edge", () => {
            cy.get(".diagnostics-response-tabs-container").then(
                ($container) => {
                    const container = $container[0].getBoundingClientRect();

                    cy.get(".diagnostics-response-tabs-panels").then(
                        ($panels) => {
                            const panels = $panels[0].getBoundingClientRect();

                            expect(panels.left).to.be.closeTo(
                                container.left,
                                0.5,
                            );
                            expect(panels.right).to.be.closeTo(
                                container.right,
                                0.5,
                            );
                        },
                    );
                },
            );
        });

        it("insets the panel text without insetting the scrolling element", () => {
            // Inline padding on either the scrolling element or the container
            // around it would push the scrollbar in from the editor's edge.
            for (const selector of [
                ".diagnostics-response-tabs-container",
                ".diagnostics-response-tabs-panels",
            ]) {
                cy.get(selector).then(($el) => {
                    const style =
                        $el[0].ownerDocument.defaultView.getComputedStyle(
                            $el[0],
                        );

                    expect(parseFloat(style.paddingLeft), selector).to.equal(0);
                    expect(parseFloat(style.paddingRight), selector).to.equal(
                        0,
                    );
                });
            }

            cy.get(".diagnostic-panel:visible").then(($panel) => {
                const style =
                    $panel[0].ownerDocument.defaultView.getComputedStyle(
                        $panel[0],
                    );

                // The inset the container padding used to provide now lives here.
                expect(parseFloat(style.paddingLeft)).to.be.greaterThan(0);
                expect(parseFloat(style.paddingRight)).to.be.greaterThan(0);
            });
        });
    },
);

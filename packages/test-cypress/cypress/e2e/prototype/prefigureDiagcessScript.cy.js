/**
 * `prefigure/prefigureDiagcessScript.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 *
 * The prototype draws a graph with `renderer="prefigure"`, and a chart,
 * through PreFigure (`doenet/prefigure.tsx`, #2925), its diagram XML made
 * from the core's view by the shared converter (`@doenet/utils/prefigure`).
 */
import { installPrefigureBuildIntercept } from "../../support/prefigure";

describe(
    "Prototype PreFigure diagcess singleton loader",
    { tags: ["@group3"] },
    () => {
        const diagcessScriptSelector = 'script[src*="diagcess"]';

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("keeps one shared diagcess script across mount/unmount cycles", () => {
            installPrefigureBuildIntercept();

            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="ready">ready</text>
<graph name="g1" renderer="prefigure">
  <point>(0,0)</point>
</graph>
<graph name="g2" renderer="prefigure">
  <point>(1,1)</point>
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#ready").should("have.text", "ready");

            cy.get(diagcessScriptSelector).should("have.length", 1);

            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="ready">ready</text>
<graph name="g1" renderer="prefigure">
  <point>(0,0)</point>
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#ready").should("have.text", "ready");

            cy.get(diagcessScriptSelector).should("have.length", 1);

            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="ready">ready</text>
<graph name="g" >
  <point>(0,0)</point>
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#ready").should("have.text", "ready");
            cy.wait(300);

            // Script remains in place after all PreFigure instances unmount.
            cy.get(diagcessScriptSelector).should("have.length", 1);
        });
    },
);

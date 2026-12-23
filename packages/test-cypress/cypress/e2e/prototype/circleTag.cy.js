/**
 * `tagSpecific/circle.cy.js`, the cases that run as written, ported to the
 * prototype viewer on the cells core (#2934). Elements are found by author
 * name (#3352). A case that fails for a recorded reason is a known failure
 * naming its issue (`knownFailure` in `./prototype.js`).
 *
 * The circle is moved by a pointer drag (`dragInGraph`), as the prototype
 * has no `callAction1`, and the center and radius read from the page, not
 * from state variables.
 */
import { dragInGraph, loadPrototype, setRunnerFlag } from "./prototype";
describe("Prototype Circle Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("per-component fillOpacity reaches the rendered circle", () => {
        // Regression guard for #1231: a per-component `fillOpacity` override on
        // a filled circle must reach JSXGraph's `fillopacity` rather than stay
        // stuck at the styleNumber default (every preset ships fillOpacity 0.3).
        // This rendering-level check confirms the override survives to the DOM.
        // `labelIsName` so each JXG circle's `name` is the component name (it
        // otherwise defaults to the empty `labelForGraph`), letting us look up
        // the rendered circles by name below.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
<graph name="g">
  <circle name="faint" labelIsName center="(-1.5,0)" radius="1.5" styleNumber="3" filled fillOpacity="0.2" />
  <circle name="solid" labelIsName center="(1.5,0)" radius="1.5" styleNumber="3" filled fillOpacity="0.8" />
  <circle name="dflt" labelIsName center="(4.5,0)" radius="1.5" styleNumber="3" filled />
</graph>
`,
                },
                "*",
            );
        });

        cy.get("#g").should("exist");

        cy.get("#g").then(($g) => {
            cy.window().should((win) => {
                const boardRegistry =
                    win.JXG?.boards || win.JXG?.JSXGraph?.boards || {};
                const board = Object.values(boardRegistry).find(
                    (b) => b?.containerObj === $g[0],
                );
                expect(board, "JSXGraph board for graph g").to.exist;

                const circlesByName = Object.fromEntries(
                    Object.values(board.objects)
                        .filter((o) => o?.elType === "circle" && o?.name)
                        .map((c) => [c.name, c]),
                );

                expect(circlesByName.faint, "rendered circle 'faint'").to.exist;
                expect(circlesByName.solid, "rendered circle 'solid'").to.exist;
                expect(circlesByName.dflt, "rendered circle 'dflt'").to.exist;

                // Overrides reach the rendered fill...
                expect(circlesByName.faint.visProp.fillopacity).to.eq(0.2);
                expect(circlesByName.solid.visProp.fillopacity).to.eq(0.8);
                // ...and a sibling without the override keeps styleNumber 3's
                // default (0.3), proving the values aren't coincidentally equal.
                expect(circlesByName.dflt.visProp.fillopacity).to.eq(0.3);
            });
        });
    });

    describe("off-graph indicators follow the graph's limits", () => {
        // Check graph g once its circle is drawn and its bounding box has
        // reached `yMax` (if given). Waiting for both keeps a check that
        // expects no indicator from passing before the circle is drawn or
        // before the new limits are applied. `check` receives the circle's
        // visible off-graph indicators and the board.
        function checkIndicators({ yMax, check }) {
            cy.get("#g").then(($g) => {
                cy.window().should((win) => {
                    const board = Object.values(win.JXG.boards).find(
                        (b) => b?.containerObj === $g[0],
                    );
                    expect(board, "JSXGraph board for graph g").to.exist;

                    if (yMax !== undefined) {
                        expect(board.getBoundingBox()[1]).closeTo(yMax, 1e-12);
                    }

                    const objects = Object.values(board.objects);
                    const circles = objects.filter(
                        (o) => o?.elType === "circle",
                    );
                    expect(circles.length, "circles on graph g").eq(1);

                    // Skip the circle's center, a hidden point JSXGraph
                    // creates along with the circle.
                    const indicators = objects.filter(
                        (o) =>
                            o?.elType === "point" &&
                            o !== circles[0].center &&
                            o.visProp?.visible !== false,
                    );
                    check(indicators, board);
                });
            });
        }

        it("redraws a circle when only the graph's limits change", () => {
            // The circle's own state never changes here, so nothing but the
            // new bounding box can tell its renderer to redraw it.
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<mathInput name="yMax" prefill="10" />
<graph name="g" yMax="$yMax">
    <circle center="(0,20)" radius="2" />
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#g").find("svg").should("exist");

            checkIndicators({
                yMax: 10,
                check(indicators) {
                    expect(indicators.length).eq(1);
                    expect(indicators[0].visProp.face).eq("triangleup");
                    expect(indicators[0].X()).closeTo(0, 1e-12);
                    expect(indicators[0].Y()).lessThan(10);
                },
            });

            cy.get("#yMax textarea").type(
                "{end}{backspace}{backspace}30{enter}",
                { force: true },
            );

            checkIndicators({
                yMax: 30,
                check(indicators) {
                    expect(indicators.length).eq(0);
                },
            });

            // The center is off the graph, but the bottom of the circle is
            // on it, so there is still no indicator.
            cy.get("#yMax textarea").type(
                "{end}{backspace}{backspace}19{enter}",
                { force: true },
            );

            checkIndicators({
                yMax: 19,
                check(indicators) {
                    expect(indicators.length).eq(0);
                },
            });

            cy.get("#yMax textarea").type(
                "{end}{backspace}{backspace}10{enter}",
                { force: true },
            );

            checkIndicators({
                yMax: 10,
                check(indicators) {
                    expect(indicators.length).eq(1);
                    expect(indicators[0].visProp.face).eq("triangleup");
                    expect(indicators[0].Y()).lessThan(10);
                },
            });

            // The indicator moves to the new edge.
            cy.get("#yMax textarea").type(
                "{end}{backspace}{backspace}5{enter}",
                { force: true },
            );

            checkIndicators({
                yMax: 5,
                check(indicators) {
                    expect(indicators.length).eq(1);
                    expect(indicators[0].visProp.face).eq("triangleup");
                    expect(indicators[0].Y()).lessThan(5);
                    expect(indicators[0].Y()).greaterThan(4);
                },
            });
        });

        it("shows no indicator for a circle that reaches into a graph with a flipped x-axis", () => {
            // The circle's center is off the top of the graph, but its bottom
            // is on it.
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<graph name="g" xMin="10" xMax="-10">
    <circle center="(0,11)" radius="2" />
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#g").find("svg").should("exist");

            checkIndicators({
                check(indicators, board) {
                    const [xMin, , xMax] = board.getBoundingBox();
                    expect(xMin).greaterThan(xMax);
                    expect(indicators.length).eq(0);
                },
            });
        });
    });

    it("reload essential center from database", () => {
        const doenetML = `
    <text name="a">a</text>
    <graph name="g">
      <circle name="circ" />
    </graph>
    <mathInput bindValueTo="$circ.radius" name="r" />
    <p>radius: <math extend="$circ.radius" name="r2" /></p>
    <p>Center: <math extend="$circ.center" name="c" /></p>
  `;
        setRunnerFlag("allowLocalState");
        loadPrototype(doenetML);

        cy.get("#a").should("have.text", "a"); // loaded
        cy.get("#r2").should("contain.text", "1");
        cy.get("#c").should("contain.text", "(0,0)");

        cy.log("move circle");
        // The original moved it with `callAction1`; here its edge, at
        // (1,0), is dragged with the pointer.
        dragInGraph("#g", [1, 0], [-6, 2]);
        cy.get("#r2").should("contain.text", "1");
        cy.get("#c").should("contain.text", "(−7,2)");

        cy.log("change radius");
        cy.get("#r textarea").type("{end}{backspace}3{enter}", {
            force: true,
        });
        cy.get("#r .mq-editable-field").should("contain.text", "3");
        cy.get("#r2").should("contain.text", "3");

        cy.wait(2000); // the local state is saved after a debounce

        cy.reload();
        loadPrototype(doenetML);

        cy.get("#a").should("have.text", "a"); // loaded
        cy.get("#c").should("contain.text", "(−7,2)");
        cy.get("#r2").should("contain.text", "3");
    });
});

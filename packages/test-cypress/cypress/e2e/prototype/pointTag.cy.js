/**
 * `tagSpecific/point.cy.js`, the cases that run as written, ported to the
 * prototype viewer on the cells core (#2934). Elements are found by author
 * name (#3352). A case that fails for a recorded reason is a known failure
 * naming its issue (`knownFailure` in `./prototype.js`).
 *
 * The point is moved by a pointer drag (`dragInGraph`), as the prototype
 * has no `callAction1`.
 *
 * Not ported here: "skip actions when drag slow point", `it.skip` in the
 * original.
 */
import {
    dragInGraph,
    loadPrototype,
    releaseInGraph,
    setRunnerFlag,
} from "./prototype";

describe("Prototype Point Tag Tests", { tags: ["@group4"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("markerFilled='false' renders point as open (canvas fill, marker-color stroke)", () => {
        // Pins the renderer's `useOpenSymbol` derivation: the override path
        // (selectedStyle.markerFilled === false on a plain <point> where
        // SVs.open is undefined) must flip JSXGraph's fill/stroke the same
        // way `<endpoint open>` does. Without this guard, a regression to
        // `useOpenSymbol = SVs.open` (the pre-PR form) would still pass the
        // worker unit tests but render the point as a filled glyph.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
<graph name="g">
    <point name="filled" labelIsName>(1,1)</point>
    <point name="open" labelIsName markerFilled="false">(2,2)</point>
</graph>
`,
                },
                "*",
            );
        });

        cy.get("#g").should("exist");

        // Wait for both JXG points to materialize.
        cy.get("#g").find(".JXGtext").should("have.length.greaterThan", 1);

        cy.get("#g").then(($g) => {
            cy.window().should((win) => {
                const boardRegistry =
                    win.JXG?.boards || win.JXG?.JSXGraph?.boards || {};
                const board = Object.values(boardRegistry).find(
                    (b) => b?.containerObj === $g[0],
                );
                expect(board, "JSXGraph board for graph g").to.exist;

                // Each <point> creates a visible main point plus a transparent
                // shadow point for hit-testing (fillopacity=0). Filter shadows
                // out so we're only asserting on what the user sees.
                const visiblePointsByName = Object.fromEntries(
                    Object.values(board.objects)
                        .filter(
                            (o) =>
                                o?.elType === "point" &&
                                o?.name &&
                                o?.visProp?.fillopacity !== 0,
                        )
                        .map((p) => [p.name, p]),
                );

                expect(
                    visiblePointsByName.filled,
                    "visible main JXG point named 'filled'",
                ).to.exist;
                expect(
                    visiblePointsByName.open,
                    "visible main JXG point named 'open'",
                ).to.exist;

                // Default markerFilled=true: solid marker-color fill, no
                // outline stroke.
                expect(visiblePointsByName.filled.visProp.fillcolor).not.eq(
                    "var(--canvas)",
                );
                expect(visiblePointsByName.filled.visProp.strokecolor).eq(
                    "none",
                );

                // markerFilled=false: canvas-color fill (so the glyph reads as
                // hollow against the background) with marker-color stroke as
                // the outline.
                expect(visiblePointsByName.open.visProp.fillcolor).eq(
                    "var(--canvas)",
                );
                expect(visiblePointsByName.open.visProp.strokecolor).not.eq(
                    "none",
                );
                expect(visiblePointsByName.open.visProp.strokecolor).eq(
                    visiblePointsByName.filled.visProp.fillcolor,
                );
            });
        });
    });

    describe("off-graph indicators follow the graph's limits", () => {
        function visiblePoints(win, $g) {
            const board = Object.values(win.JXG.boards).find(
                (b) => b?.containerObj === $g[0],
            );
            expect(board, "JSXGraph board for graph g").to.exist;

            // Skip the transparent shadow point each <point> creates for
            // hit-testing.
            return Object.values(board.objects).filter(
                (o) =>
                    o?.elType === "point" &&
                    o.visProp?.visible !== false &&
                    o.visProp?.fillopacity !== 0,
            );
        }

        it("redraws a point when only the graph's limits change", () => {
            // The point's own state never changes here, so nothing but the
            // new bounding box can tell its renderer to redraw it.
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<mathInput name="yMax" prefill="10" />
<graph name="g" yMax="$yMax">
    <point name="P">(5,15)</point>
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#g").find("svg").should("exist");

            cy.get("#g").then(($g) => {
                cy.window().should((win) => {
                    const points = visiblePoints(win, $g);
                    expect(points.length).eq(1);
                    expect(points[0].visProp.face).eq("triangleup");
                    expect(points[0].Y()).lessThan(10);
                });
            });

            cy.get("#yMax textarea").type(
                "{end}{backspace}{backspace}20{enter}",
                { force: true },
            );

            cy.get("#g").then(($g) => {
                cy.window().should((win) => {
                    const points = visiblePoints(win, $g);
                    expect(points.length).eq(1);
                    expect(points[0].visProp.face).eq("circle");
                    expect(points[0].X()).closeTo(5, 1e-12);
                    expect(points[0].Y()).closeTo(15, 1e-12);
                });
            });

            cy.get("#yMax textarea").type(
                "{end}{backspace}{backspace}10{enter}",
                { force: true },
            );

            cy.get("#g").then(($g) => {
                cy.window().should((win) => {
                    const points = visiblePoints(win, $g);
                    expect(points.length).eq(1);
                    expect(points[0].visProp.face).eq("triangleup");
                    expect(points[0].Y()).lessThan(10);
                });
            });
        });

        it("redraws points when their coordinates and the graph's limits change together", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<mathInput name="raise" prefill="0.1" />
<setup>
    <function name="fRaise">(1+$raise)x</function>
    <functionIterates function="$fRaise" initialValue="1" numIterates="20" name="fIterates" />
    <numberList name="fResults">$fIterates.iterates</numberList>
    <number name="yMax">1.05*<max><number>9</number>$fResults</max></number>
</setup>
<graph name="g" fixAxes xMin="-1" xMax="21" yMin="-0.1*$yMax" yMax="$yMax">
    <repeat for="$fResults" valueName="v" indexName="i">
        <point>($i, $v)</point>
    </repeat>
</graph>
`,
                    },
                    "*",
                );
            });

            cy.get("#g").find("svg").should("exist");

            function checkPoints(raise) {
                cy.get("#g").then(($g) => {
                    cy.window().should((win) => {
                        const points = visiblePoints(win, $g);
                        expect(points.length).eq(20);
                        for (const point of points) {
                            expect(point.visProp.face).eq("circle");
                        }
                        const ys = points.map((p) => p.Y());
                        expect(Math.max(...ys)).closeTo(
                            (1 + raise) ** 20,
                            1e-8,
                        );
                    });
                });
            }

            checkPoints(0.1);

            cy.get("#raise textarea").type(
                "{end}{backspace}{backspace}{backspace}0.15{enter}",
                { force: true },
            );
            checkPoints(0.15);

            cy.get("#raise textarea").type(
                "{end}{backspace}{backspace}{backspace}{backspace}0.2{enter}",
                { force: true },
            );
            checkPoints(0.2);
        });
    });

    it("restore state with point coords depending on function", () => {
        // The essential state and string children are restored where the
        // coords attribute depends on a function.
        const doenetML = `
    <function name="five">5</function>
    <graph name="g">
        <point name="P" coords="(0,$$five(0))" />
    </graph>
    <p name="p">$P</p>
    `;
        setRunnerFlag("allowLocalState");
        loadPrototype(doenetML);

        cy.get("#p").should("contain.text", "(0,5)");

        // The original moved it with `callAction1`; here it is dragged.
        dragInGraph("#g", [0, 5], [3, 9]);
        cy.get("#p").should("contain.text", "(3,5)");

        cy.wait(1500); // the local state is saved after a debounce

        cy.reload();
        loadPrototype(doenetML);

        cy.get("#p").should("contain.text", "(3,5)");
    });

    it("a point's coordinates show while it is dragged unless showCoordsWhenDragging is false (#3346)", () => {
        loadPrototype(`
    <graph name="g">
        <point name="A" showCoordsWhenDragging="false">(-5,0)</point>
        <point name="B">(5,0)</point>
    </graph>
    <p name="p">$A $B</p>
    `);
        cy.get("#p").should("contain.text", "(5,0)");

        // JSXGraph's box of coordinates, shown while a point is dragged.
        const infobox = () =>
            cy.get("#g").then(($g) => {
                const box = $g[0].querySelector(".JXGinfobox");
                return box && Cypress.dom.isVisible(box) ? "shown" : "hidden";
            });

        dragInGraph("#g", [-5, 0], [-6, 2], undefined, { release: false });
        infobox().should("equal", "hidden");
        releaseInGraph("#g", [-6, 2]);
        cy.get("#p").should("contain.text", "(−6,2)");
        dragInGraph("#g", [5, 0], [6, 2], undefined, { release: false });
        infobox().should("equal", "shown");
        releaseInGraph("#g", [6, 2]);
        cy.get("#p").should("contain.text", "(6,2)");
    });

    it("one drag of a sorted point past its neighbor keeps moving the point it started on (#3346, #4314)", () => {
        loadPrototype(`
    <setup><point name="A">(1,1)</point><point name="B">(3,1)</point><sort name="s" sortByComponent="1">$A $B</sort></setup>
    <graph name="g"><point name="P" extend="$s[1]"/></graph>
    <p name="p">$A $B</p>
    `);
        cy.get("#p").should("contain.text", "(1,1) (3,1)");

        // One drag, press to release, whose middle passes B: its moves name
        // the drag, so the sort keeps P on A until it is let go.
        dragInGraph("#g", [1, 1], [6, 5]);
        cy.get("#p").should("contain.text", "(6,5) (3,1)");
    });
});

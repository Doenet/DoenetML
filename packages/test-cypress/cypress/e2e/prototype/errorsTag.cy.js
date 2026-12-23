/**
 * `errorsAndWarnings/errors.cy.js` ported to the prototype viewer on the
 * cells core (#2934): each load is sent to the prototype (`usePrototype`).
 *
 * The original reads a graph's `graphicalDescendants` and a point's `xs`
 * from `returnAllStateVariables1`. Here the same is read from what the
 * board draws: the points JSXGraph shows, and where.
 */
import { knownFailure } from "./prototype";

/** The points the board of `#name` draws (not their transparent shadows),
 * as `[x, y]`. */
function drawnPoints(name) {
    return cy.get(`#${name}`).then(($g) =>
        cy.window().then((win) => {
            const boards = win.JXG?.boards || win.JXG?.JSXGraph?.boards || {};
            const board = Object.values(boards).find((b) =>
                $g[0].contains(b?.containerObj),
            );
            expect(board, `the board of ${name}`).to.exist;
            return Object.values(board.objects)
                .filter(
                    (o) =>
                        o?.elType === "point" &&
                        o.visProp?.visible !== false &&
                        o.visProp?.fillopacity !== 0,
                )
                .map((o) => [o.X(), o.Y()]);
        }),
    );
}
import { getDiagnosticsByType } from "../../support/diagnostics";

describe("Prototype Error Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    knownFailure(
        "CORE-REQUESTS rows 60, 61",
        "the cells core drops a text holding an invalid tag, and a graph with a syntax error in it",
        "Errors bubble up to where can be displayed",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="text1">
  <text>
    hello!
    <a name="a1">
  </text>
</text>

<graph name="graph1">
  <point name="point1" coords="(4,5)"
</graph>

<point name="point2">(1,2)</point>
<text name="text2">afterwards</text>
    `,
                    },
                    "*",
                );
            });

            cy.get("#text1").should("contain.text", "hello!");

            cy.get("#a1").should(
                "contain.text",
                "Invalid component type: `<a>`",
            );
            cy.get("#a1").should("contain.text", "lines 5–6");

            cy.get("#a1").should(
                "contain.text",
                'The tag `<a name="a1">` has no closing tag.',
            );
            cy.get("#a1").should("contain.text", "line 5");

            // the point is drawn, and the error in it shown below the graph
            cy.get("#graph1-errors").should("contain.text", "was not closed");
            cy.get("#graph1-errors").should(
                "contain.text",
                "a `>` appears to be missing",
            );
            // at the tag that was not closed, no longer the whole point
            cy.get("#graph1-errors").should("contain.text", "line 10.");

            cy.get("#point2").should("have.text", "(1,2)");
            cy.get("#text2").should("have.text", "afterwards");

            cy.get(".doenet-viewer").should(
                "contain.text",
                "document contains errors",
            );

            cy.window().then(async (win) => {
                let diagnosticsByType = getDiagnosticsByType(
                    win.returnDiagnostics1(),
                );

                expect(diagnosticsByType.errors.length).eq(3);
                expect(diagnosticsByType.warnings.length).eq(0);

                // Each error once, in whatever order they were reported: the
                // errors of converting the document are reported when it loads,
                // and those of the `_error` components as they are made.
                const errorWith = (text) =>
                    diagnosticsByType.errors.find((error) =>
                        error.message.includes(text),
                    );

                const noClosingTag = errorWith(
                    'The tag `<a name="a1">` has no closing tag.',
                );
                expect(noClosingTag.position.start.line).eq(5);
                expect(noClosingTag.position.start.column).eq(5);
                expect(noClosingTag.position.end.line).eq(5);
                expect(noClosingTag.position.end.column).eq(18);

                const invalidType = errorWith("Invalid component type: `<a>`");
                expect(invalidType.position.start.line).eq(5);
                expect(invalidType.position.start.column).eq(5);
                expect(invalidType.position.end.line).eq(6);
                expect(invalidType.position.end.column).eq(3);

                const notClosed = errorWith("was not closed");
                expect(notClosed.position.start.line).eq(10);
                expect(notClosed.position.start.column).eq(3);
                expect(notClosed.position.end.line).eq(10);
                expect(notClosed.position.end.column).eq(9);
            });
        },
    );

    knownFailure(
        "CORE-REQUESTS row 59",
        "the cells core says 'unsupported tag', not 'Invalid component type'",
        "A graph draws the rest, with its children in error below the board",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<graph name="graph1">
  <foo/>
  <point name="P">(1,2)</point>
  <line name="l"><bar/></line>
</graph>
<text name="text1">afterwards</text>
    `,
                    },
                    "*",
                );
            });

            cy.get("#text1").should("have.text", "afterwards");

            // the board holds no error; both are shown after it
            cy.get("#graph1-container").should(
                "not.contain.text",
                "Invalid component type",
            );
            cy.get("#graph1-container")
                .nextAll()
                .should("contain.text", "Invalid component type: `<foo>`")
                .and("contain.text", "Invalid component type: `<bar>`");

            // the point is drawn; the line in error is not
            drawnPoints("graph1").should("deep.equal", [[1, 2]]);
        },
    );

    knownFailure(
        "CORE-REQUESTS row 59",
        "the cells core says 'unsupported tag'; the error is drawn inside the graph's container",
        "A graph shows below its board an error a composite in it produces",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<text name="text0">before</text>
<graph name="graph1">
  <group><foo/><point name="P">(1,2)</point></group>
</graph>
<text name="text1">afterwards</text>
    `,
                    },
                    "*",
                );
            });

            cy.get("#text1").should("have.text", "afterwards");

            // not before the graph, nor on its board, but after it
            cy.get("#graph1-container")
                .prevAll()
                .should("not.contain.text", "Invalid component type");
            cy.get("#graph1-container").should(
                "not.contain.text",
                "Invalid component type",
            );
            cy.get("#graph1-container")
                .nextAll()
                .should("contain.text", "Invalid component type: `<foo>`");

            drawnPoints("graph1").should((points) =>
                expect(points).to.deep.include([1, 2]),
            );
        },
    );

    knownFailure(
        "CORE-REQUESTS row 59",
        "the cells core says 'unsupported tag'; the error is drawn inside the graph's container",
        "A graph shows below its board an error a repeat in it adds later, and keeps its description",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
<mathInput name="n" prefill="0"/>
<sideBySide>
<graph name="graph1">
  <repeatForSequence length="$n" valueName="v">
    <point>($v, 1)</point><bar/>
  </repeatForSequence>
  <point name="P">(1,2)</point>
  <description><p>A described graph.</p></description>
</graph>
</sideBySide>
<text name="text1">afterwards</text>
    `,
                    },
                    "*",
                );
            });

            cy.get("#text1").should("have.text", "afterwards");
            cy.get("#graph1-container").should(
                "contain.text",
                "A described graph.",
            );
            // nothing in error is shown until the repeat adds it
            cy.get("#graph1-container")
                .parent()
                .should("not.contain.text", "Invalid component type");

            cy.get("#n textarea").type("{end}{backspace}2{enter}", {
                force: true,
            });

            cy.get("#graph1-container")
                .nextAll()
                .should("contain.text", "Invalid component type: `<bar>`");
            cy.get("#graph1-container").should(
                "not.contain.text",
                "Invalid component type",
            );
            cy.get("#graph1-container").should(
                "contain.text",
                "A described graph.",
            );

            drawnPoints("graph1").should("have.length", 3);
        },
    );
});

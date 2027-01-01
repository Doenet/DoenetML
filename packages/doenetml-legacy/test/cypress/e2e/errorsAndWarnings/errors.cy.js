import { getDiagnosticsByType } from "../../../../../test-cypress/cypress/support/diagnostics";

describe("Error Tests", { tags: ["@group2"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("Errors bubble up to where can be displayed", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.get("#a1").should("contain.text", "Invalid component type: `<a>`");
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
    });

    it("A graph draws the rest, with its children in error below the board", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const graph = stateVariables[await win.resolvePath1("graph1")];
            expect(graph.componentType).eq("graph");
            // the point is drawn; the line in error is not
            expect(
                graph.stateValues.graphicalDescendants.map(
                    (c) => c.componentType,
                ),
            ).eqls(["point"]);
            const P = stateVariables[await win.resolvePath1("P")];
            expect(P.stateValues.xs).eqls([1, 2]);
        });
    });

    it("A graph shows below its board an error a composite in it produces", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const P = stateVariables[await win.resolvePath1("P")];
            expect(P.stateValues.xs).eqls([1, 2]);
        });
    });

    it("A graph shows below its board an error a repeat in it adds later, and keeps its description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const graph = stateVariables[await win.resolvePath1("graph1")];
            expect(
                graph.stateValues.graphicalDescendants.map(
                    (c) => c.componentType,
                ),
            ).eqls(["point", "point", "point"]);
        });
    });
});

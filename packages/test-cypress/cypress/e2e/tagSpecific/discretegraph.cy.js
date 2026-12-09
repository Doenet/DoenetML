describe("DiscreteGraph Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("a graph is drawn from an adjacency matrix the student types", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <matrixInput name="m" numRows="3" numColumns="3" />
    <graph name="gr">
      <shortDescription>A graph drawn from the matrix</shortDescription>
      <discreteGraph name="g" vertexLabels="A B C">$m</discreteGraph>
    </graph>
    <p name="edges">$g.numEdges</p>
    <p name="degrees">$g.degrees</p>
    <p name="directed">$g.directed</p>
    `,
                },
                "*",
            );
        });

        cy.get("#gr svg").should("exist");
        cy.get("#edges").should("have.text", "0");
        cy.get("#directed").should("have.text", "false");

        // A–B and B–C, entered symmetrically, row by row
        const entries = ["", "1", "", "1", "", "1", "", "1", ""];
        entries.forEach((x, k) => {
            if (x) {
                cy.get("#m-container textarea")
                    .eq(k)
                    .type(`${x}{enter}`, { force: true });
            }
        });
        cy.get("#edges").should("have.text", "2");
        cy.get("#degrees").should("have.text", "1, 2, 1");
        cy.get("#directed").should("have.text", "false");
    });

    it("students join two vertices by clicking them, and reset", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="gr">
      <shortDescription>A graph to add an edge to</shortDescription>
      <discreteGraph name="g" editable verticesDraggable="false"
        vertices="(-5,0) (5,0) (0,5)" vertexLabels="A B C" edges="(A,B)" />
    </graph>
    <p name="edges">$g.numEdges</p>
    <p name="degrees">$g.degrees</p>
    <callAction name="reset" target="$g" actionName="reset"><label>Start over</label></callAction>
    `,
                },
                "*",
            );
        });

        cy.get("#edges").should("have.text", "1");

        // click B, then C: the edge B–C is added
        cy.get("#gr svg ellipse").should("have.length.at.least", 3);
        cy.get("#gr svg ellipse").eq(1).click({ force: true });
        cy.get("#gr svg ellipse").eq(2).click({ force: true });
        cy.get("#edges").should("have.text", "2");
        cy.get("#degrees").should("have.text", "1, 2, 1");

        cy.get("#reset").click();
        cy.get("#edges").should("have.text", "1");
        cy.get("#degrees").should("have.text", "1, 1, 0");
    });
});

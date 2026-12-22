describe("BinaryTree Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("a read-only tree is a named list of labelled nodes", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <binaryTree name="t">
      <shortDescription>A small search tree</shortDescription>
      20 10 30
    </binaryTree>
    <p name="order">$t.inOrder</p>
    `,
                },
                "*",
            );
        });

        cy.get("#t .binary-tree")
            .should("have.attr", "role", "list")
            .and("have.attr", "aria-label", "A small search tree");
        cy.get('#t [aria-label="Root: 20"]').should("have.text", "20");
        cy.get('#t [aria-label="Left child of 20: 10"]').should(
            "have.text",
            "10",
        );
        cy.get('#t [aria-label="Right child of 20: 30"]').should(
            "have.text",
            "30",
        );
        cy.get("#t input").should("not.exist");
        cy.get("#order").should("have.text", "10, 20, 30");
    });

    it("students fill an empty slot, delete a leaf and reset", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <binaryTree name="t" editable>
      <shortDescription>A tree to add to</shortDescription>
      20 10
    </binaryTree>
    <p name="items">$t.items</p>
    `,
                },
                "*",
            );
        });

        cy.get("#t .binary-tree").should("have.attr", "role", "group");
        cy.get("#items").should("have.text", "20, 10");

        // the empty right child of 20 takes a value
        cy.get('#t input[aria-label="Right child of 20"]').type("30{enter}");
        cy.get("#items").should("have.text", "20, 10, 30");

        // a leaf can be deleted with its × button
        cy.get('#t button[aria-label="Delete 10"]').click();
        cy.get("#items").should("have.text", "20, _, 30");

        // a node with children can't be deleted
        cy.get('#t input[aria-label="Root"]').type("{del}");
        cy.get("#t .binary-tree-message").should(
            "contain.text",
            "has children",
        );
        cy.get("#items").should("have.text", "20, _, 30");

        cy.get("#t .binary-tree-reset button").click();
        cy.get("#items").should("have.text", "20, 10");
    });
});

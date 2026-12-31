/**
 * The prototype viewer's angle in a graph, on the cells core.
 */
describe("Prototype Angle Tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("an angle is drawn on the side that is measured, either way round (#5427)", () => {
        cy.window().then((win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <text name="a">a</text>
    <graph>
        <angle name="n" through="(1,0) (0,0) (0,-1)"/>
        <angle name="r" through="(1,0) (0,0) (0,1)" chooseReflexAngle="always"/>
        <angle name="c" through="(1,0) (0,0) (0,1)"/>
    </graph>
    `,
                },
                "*",
            );
        });
        cy.get("#a").should("have.text", "a");

        // JSXGraph draws an angle counterclockwise from its start ray
        // (`point2`) to its end ray (`point3`), as the current core's
        // viewer draws these: the clockwise right angle from (0,-1) to
        // (1,0), the reflex one from (0,1) round to (1,0).
        cy.window().should((win) => {
            const angles = Object.values(win.JXG.boards)
                .flatMap((board) => board.objectsList)
                .filter((o) => o.elType === "angle");
            const rays = angles.map((o) =>
                [o.point2, o.point3].map((p) => [
                    Math.round(p.X()) + 0,
                    Math.round(p.Y()) + 0,
                ]),
            );
            expect(rays).to.deep.equal([
                [
                    [0, -1],
                    [1, 0],
                ],
                [
                    [0, 1],
                    [1, 0],
                ],
                [
                    [1, 0],
                    [0, 1],
                ],
            ]);
        });
    });
});

/**
 * Dragging with a finger on a phone: an item of a `<matching>` and a card of a
 * `<cardSort>` by their handles, a block of a `<parsons>` to a column out of
 * view, and the page from an empty place of a graph that isn't panned.
 *
 * Real touch input through the devtools protocol, as in
 * `keyboardVirtualTouchTargets.cy.js`: the browser decides what a finger
 * scrolls and what captures it, which no synthesised event shows.
 */

/** Dispatch a touch at `(x, y)` of the application's window. */
function touch(type, x, y) {
    return cy.then({ timeout: 10000 }, () => {
        const frame = window.top.document.querySelector("iframe.aut-iframe");
        const rect = frame.getBoundingClientRect();
        const scale = rect.width / frame.offsetWidth;
        return Cypress.automation("remote:debugger:protocol", {
            command: "Input.dispatchTouchEvent",
            params: {
                type,
                touchPoints:
                    type === "touchEnd"
                        ? []
                        : [
                              {
                                  x: Math.round(rect.left + x * scale),
                                  y: Math.round(rect.top + y * scale),
                              },
                          ],
            },
        });
    });
}

/** Drag a finger through `points`. */
function dragFinger(points) {
    touch("touchStart", ...points[0]);
    for (let i = 1; i < points.length; i++) {
        const [from, to] = [points[i - 1], points[i]];
        for (let step = 1; step <= 10; step++) {
            touch(
                "touchMove",
                from[0] + ((to[0] - from[0]) * step) / 10,
                from[1] + ((to[1] - from[1]) * step) / 10,
            );
            cy.wait(16, { log: false });
        }
    }
    touch("touchEnd");
}

const middle = (element) => {
    const r = element.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
};

/** `selector`'s element, scrolled to, once it stays where it is: its styles
 * and the fonts load after it is first drawn. */
function settled(selector) {
    cy.get(selector).then(([e]) => e.scrollIntoView());
    let last = "";
    let same = 0;
    return cy.get(selector).should(([e]) => {
        const r = e.getBoundingClientRect();
        const now = [r.top, r.left, r.width, r.height].join();
        same = now === last ? same + 1 : 0;
        last = now;
        expect(same, "times measured the same").to.be.greaterThan(5);
    });
}

function render(doenetML) {
    cy.window().then((win) => {
        win.postMessage(
            { doenetML: `${doenetML}<p name="ready">ready</p>` },
            "*",
        );
    });
    cy.get("#ready").should("have.text", "ready");
}

describe("Prototype dragging with a finger", { tags: ["@group4"] }, () => {
    beforeEach(() => {
        cy.viewport(390, 740);
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("drags an item of a matching to its match", () => {
        render(`
    <matching name="m">
      <match><premise>even</premise><response>two</response></match>
      <match><premise>odd</premise><response>three</response></match>
    </matching>`);
        cy.get("#m .matching-handle").should("have.length", 2);
        settled("#m").then(([m]) => {
            dragFinger([
                middle(m.querySelector(".matching-handle")),
                middle(m.querySelector("li[data-response-slot]")),
            ]);
        });
        cy.get('#m li[data-response-slot] [data-test="matching-chip"]').should(
            "have.length",
            1,
        );
    });

    it("drags a card of a card sort to a new pile", () => {
        render(`
    <cardSort name="c"><card>even</card><card>odd</card><card>seven</card></cardSort>`);
        cy.get("#c .matching-handle").should("have.length", 3);
        settled("#c").then(([c]) => {
            dragFinger([
                middle(c.querySelector(".matching-handle")),
                middle(c.querySelector('[data-test="cardsort-new-pile"]')),
            ]);
        });
        cy.get('#c [data-test="cardsort-pile"]').should("have.length", 1);
    });

    it("drags a block of a parsons to a solution out of view, which the page scrolls to", () => {
        render(`
    <parsons name="p">${Array.from({ length: 16 }, (_, i) => `<block>step ${i + 1}</block>`).join("")}</parsons>`);
        cy.get("#p .parsons-block").should("have.length", 16);
        settled("#p").then(([p]) => {
            const [x, y] = middle(p.querySelector(".parsons-block"));
            // To the bottom of the window, which scrolls, then up to what has
            // come into view.
            touch("touchStart", x, y);
            for (let i = 1; i <= 10; i++) {
                touch("touchMove", x, y + ((730 - y) * i) / 10);
            }
            cy.wait(3000);
            touch("touchMove", x, 400);
            touch("touchMove", x, 390);
            touch("touchEnd");
        });
        cy.get("#p ul").last().find(".parsons-block").should("have.length", 1);
    });

    it("scrolls the page from an empty place of a graph with fixed axes, whose points drag", () => {
        render(`
    <graph name="g" fixAxes><shortDescription>A point</shortDescription><point name="P">(0,0)</point></graph>
    <p name="at">$P.x</p>
    <lorem generateParagraphs="6" />`);
        cy.get("#g ellipse").should("exist");
        cy.get("#at").should("have.text", "0");
        cy.get("#g").then(([g]) => {
            const r = g.getBoundingClientRect();
            const [x, y] = middle(g);
            // From beside the point, as a finger is not exact.
            dragFinger([
                [x + 12, y],
                [x + 12 + r.width / 4, y - r.height / 4],
            ]);
        });
        cy.get("#at").should("not.have.text", "0");
        cy.window().its("scrollY").should("eq", 0);
        cy.get("#g").then(([g]) => {
            const r = g.getBoundingClientRect();
            const [x, y] = [r.left + r.width / 6, r.top + r.height * 0.9];
            dragFinger([
                [x, y],
                [x, y - 200],
            ]);
        });
        cy.window().its("scrollY").should("be.greaterThan", 50);
    });
});

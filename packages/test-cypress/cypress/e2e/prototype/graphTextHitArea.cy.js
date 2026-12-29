/**
 * A text in a graph holding math is caught by a pointer at its typeset
 * size, so a point beside it can be dragged as soon as the page is drawn.
 *
 * JSXGraph measured such a text before MathJax had typeset it, at the
 * width of its raw TeX (`\(t_{b}\)`, 39px for an 11px label), and never
 * again. A label centred just right of a point then covered the point
 * with its hit area, above it in the board's layers, and a drag started
 * on the point moved the label, or nothing: the point stayed where it was
 * (seen first on a fast load of a unit-circle labeling activity). Here
 * the graph is drawn before the page's MathJax has started, which is held
 * back until then.
 */

import { loadPrototype } from "./prototype";

const DOC = `
<graph name="g" width="425px" height="425px">
    <point name="P">(1,0)</point>
    <label anchor="(1.6,0)"><m>t_{b}</m></label>
</graph>
<p name="where">$P</p>
`;

/**
 * A real mouse event at (x, y) in the page under test, sent to Chrome
 * through the DevTools protocol, so the browser decides what is under the
 * pointer, as for a user: a text drawn in HTML over the board, or the
 * board. (Cypress's `trigger` dispatches on the element it is given.)
 */
function realMouse(type, x, y) {
    // Sent when the command runs, in order, not as it is queued.
    return cy.then({ timeout: 10000 }, () => {
        const frame = window.top.document.querySelector("iframe.aut-iframe");
        const rect = frame.getBoundingClientRect();
        const scale = rect.width / frame.offsetWidth;
        return Cypress.automation("remote:debugger:protocol", {
            command: "Input.dispatchMouseEvent",
            params: {
                type,
                x: rect.left + x * scale,
                y: rect.top + y * scale,
                button: "left",
                buttons: type === "mouseReleased" ? 0 : 1,
                clickCount: 1,
            },
        });
    });
}

/** Drag point `name` in graph `#g` by (dx, dy) pixels with a real mouse,
 * from where the board draws it. */
function dragPoint(name, dx, dy) {
    cy.window().then((win) => {
        const board = Object.values(win.JXG.boards).find(
            (b) => b.containerObj.id === "g" || b.containerObj.closest?.("#g"),
        );
        const point =
            board.objectsList.find(
                (o) =>
                    o.elType === "point" &&
                    o.visProp.visible &&
                    o.name === name,
            ) ??
            board.objectsList.find(
                (o) => o.elType === "point" && o.visProp.visible,
            );
        const box = board.containerObj.getBoundingClientRect();
        const x = box.left + point.coords.scrCoords[1];
        const y = box.top + point.coords.scrCoords[2];
        realMouse("mouseMoved", x, y);
        realMouse("mousePressed", x, y);
        for (const t of [0.25, 0.5, 0.75, 1]) {
            cy.wait(30, { log: false });
            realMouse("mouseMoved", x + t * dx, y + t * dy);
        }
        realMouse("mouseReleased", x + dx, y + dy);
    });
}

/** Drag what is at user coordinates `from` in graph `#g` by (dx, dy) user
 * units, with a real mouse. */
function dragAt(from, [dx, dy]) {
    cy.window().then((win) => {
        const board = Object.values(win.JXG.boards).find(
            (b) => b.containerObj.id === "g" || b.containerObj.closest?.("#g"),
        );
        const box = board.containerObj.getBoundingClientRect();
        const [, ox, oy] = board.origin.scrCoords;
        const x = box.left + ox + from[0] * board.unitX;
        const y = box.top + oy - from[1] * board.unitY;
        const to = (t) => [x + t * dx * board.unitX, y - t * dy * board.unitY];
        realMouse("mouseMoved", x, y);
        realMouse("mousePressed", x, y);
        for (const t of [0.25, 0.5, 0.75, 1]) {
            cy.wait(30, { log: false });
            realMouse("mouseMoved", ...to(t));
        }
        realMouse("mouseReleased", ...to(1));
    });
}

/** Turn the browser's HTTP cache off, or back on. */
function setCacheDisabled(cacheDisabled) {
    cy.then(() =>
        Cypress.automation("remote:debugger:protocol", {
            command: "Network.setCacheDisabled",
            params: { cacheDisabled },
        }),
    );
}

describe("Prototype graph text hit area", { tags: ["@group4"] }, function () {
    afterEach(() => {
        setCacheDisabled(false);
    });

    it("a point beside a math label is dragged right after the page loads", () => {
        // The fast path, made certain: the document is drawn as the page
        // loads, while the page's MathJax is held back, so the graph draws
        // its label before MathJax has started.
        // MathJax's script fetched, not taken from the browser's cache,
        // so it is held.
        setCacheDisabled(true);
        let release;
        const held = new Promise((resolve) => {
            release = resolve;
        });
        cy.intercept(/\/mathjax@[^/]*\//, (req) =>
            held.then(() => req.continue()),
        );
        cy.visit("/", {
            onLoad(win) {
                win.postMessage({ doenetML: DOC, usePrototype: true }, "*");
            },
        });
        // The label drawn as its TeX: MathJax had not started.
        cy.get("#g .JXGtext").should(($texts) => {
            const shown = [...$texts].map((e) => e.innerHTML);
            expect(shown.some((html) => html.includes("t_{b}"))).to.equal(true);
        });
        cy.then(() => release());
        // Typeset, then a moment for it to be measured.
        cy.get("#g .JXGtext mjx-container").should("exist");
        cy.get("#where").should("contain.text", "(1,0)");
        cy.wait(200);
        dragPoint("P", 42.5, -85);
        cy.get("#where").should("contain.text", "(3,4)");
    });

    it("a fixed or fixLocation label, text or math takes no press; a free label is dragged", () => {
        // Each held one is drawn on a point: a press there drags the point.
        const held = [
            ["A", "label", "fixed", [1, 7]],
            ["B", "label", "fixLocation", [4, 7]],
            ["C", "text", "fixed", [7, 7]],
            ["D", "text", "fixLocation", [1, 3]],
            ["E", "math", "fixed", [4, 3]],
            ["F", "math", "fixLocation", [7, 3]],
        ];
        const objects = held
            .map(
                ([p, tag, hold, [x, y]]) =>
                    `<point name="${p}">(${x},${y})</point>` +
                    `<${tag} ${hold} anchor="(${x},${y})">${tag === "math" ? "q" : "held"}</${tag}>`,
            )
            .join("\n");
        cy.visit("/");
        loadPrototype(`
<graph name="g" width="425px" height="425px">
${objects}
<label name="L" anchor="(5,1)">free</label>
</graph>
${held.map(([p]) => `<p name="w${p}">$${p}</p>`).join("\n")}
<p name="wL">$L.anchor</p>
`);
        cy.get("#wL").should("contain.text", "(5,1)");
        for (const [p, , , [x, y]] of held) {
            cy.get(`#w${p}`).should("contain.text", `(${x},${y})`);
            dragAt([x, y], [1, 1]);
            cy.get(`#w${p}`).should("contain.text", `(${x + 1},${y + 1})`);
        }
        // A label nobody holds is still dragged.
        dragAt([5, 1], [2, 1]);
        cy.get("#wL").should("contain.text", "(7,2)");
    });
});

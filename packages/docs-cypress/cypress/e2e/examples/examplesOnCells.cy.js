/**
 * The docs site's live examples on the cells core (#2862, exit criterion 3).
 *
 * Run it against the site built with the prototype viewer,
 * `npm run build:prototype` in `packages/docs-nextra`, served on :3000 (see
 * this package's README). Each example is `@doenet/doenetml-iframe`'s viewer
 * or editor, which then loads the prototype's standalone bundle
 * (`/bundle-prototype/doenet-standalone.js`) and runs the cells core in the
 * example's iframe. The site mounts an example once it is scrolled to
 * (`mountPolicy: "windowed"`).
 *
 * What it checks is what a reader sees: a computed value as the page's
 * `yaml expect` block states it, an answer checked, and a graph drawn.
 * Those blocks themselves run headless on the cells core in
 * `doenetml-worker-javascript`'s docsExamples test; this is the site's own
 * path to them.
 */

/** The iframe of the first example after the heading `h`, if it is
 * mounted. */
function frameAfter(h) {
    let el = h.nextElementSibling;
    while (el && !el.querySelector("iframe")) {
        el = el.nextElementSibling;
        // the next heading: the example is not mounted (yet)
        if (el && /^H[1-6]$/.test(el.tagName)) return null;
    }
    return el?.querySelector("iframe") ?? null;
}

/** The body of the iframe of the first example after the heading
 * `#anchor`, once it is mounted and its document drawn. */
function exampleBody(anchor) {
    cy.get(`#${anchor}`).scrollIntoView();
    return cy
        .get(`#${anchor}`)
        .should(($h) => {
            expect(frameAfter($h[0]), `an example after #${anchor}`).to.exist;
        })
        .then(($h) => Cypress.$(frameAfter($h[0])))
        .as("frame")
        .its("0.contentDocument.body")
        .should((body) => {
            expect(body.querySelectorAll(".doenet-document")).to.have.length(1);
        })
        .then(cy.wrap);
}

/** `$el`'s text, its spaces run together. */
const textOf = ($el) => $el.text().replace(/\s+/g, " ").trim();

describe("Live examples on the cells core", function () {
    it("an example loads the prototype's standalone bundle", () => {
        cy.visit("/reference/number");
        exampleBody("example-display-numerical-approximation");
        cy.get("@frame")
            .should("have.attr", "srcdoc")
            .and("contain", "/bundle-prototype/doenet-standalone.js");
    });

    it("shows the values the core computed, as the page says", () => {
        cy.visit("/reference/number");
        // `yaml expect`: shows "3.14 0.707"
        exampleBody("example-display-numerical-approximation")
            .find(".doenet-document")
            .should(($doc) => expect(textOf($doc)).to.eq("3.14 0.707"));
    });

    it("checks an answer typed into it", () => {
        cy.visit("/reference/answer");
        exampleBody("example-default-text--answerdn").as("body");
        cy.get("@body").find("input[id$='_input']").type("banana");
        cy.get("@body").find("button.check-work").click();
        cy.get("@body")
            .find("button.check-work")
            .should("have.class", "check-work-correct");
    });

    it("draws a graph and its point", () => {
        cy.visit("/reference/graph");
        exampleBody("example-default-graphdn").as("body");
        cy.get("@body").find(".jxgbox").should("have.length", 1);
        cy.get("@body").find(".jxgbox svg ellipse").should("exist");
    });
});

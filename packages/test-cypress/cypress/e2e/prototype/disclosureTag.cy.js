/**
 * `accessibility/disclosureToggleAccessibility.cy.js`, ported to the
 * prototype viewer on the cells core (#2934, family 3 of
 * `doenetml-prototype/docs/cypress-specs.md`). The open and close control
 * of a collapsible section, an aside and a solution is a native `<button>`
 * with `aria-expanded`, and `aria-controls` naming the content while it is
 * open, as in `DoenetViewer`. Elements are found by author name (#3352):
 * `#s_title > button`, `#s_content`, `#sol_button`.
 *
 * Space is pressed with `cy.press`, a real key, so the browser's own
 * button behavior opens and closes the panel; each press must flip the
 * state exactly once. Enter is not pressed: see the original's header.
 *
 * Not ported here, each with its reason:
 * - "hint", and the hint in the host-styles case: the hint's heading draws
 *   its title in #3594; it moves to a button once that lands.
 * - "untitled collapsible list item keeps a non-empty name": a `<part>` in
 *   a `<problem>` is not a collapsible list item in the prototype yet.
 * - "a title with math is one tab stop, named, and passes axe": the
 *   prototype does not yet keep MathJax out of the tab order inside a
 *   control (`DoenetViewer`'s `useMathJaxOutOfTabOrder`).
 */

function loadPrototype(doenetML, settleSelector) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
    cy.get(settleSelector).should("exist");
}

function pressSpace() {
    return cy.press(Cypress.Keyboard.Keys.SPACE);
}

/** The text a screen reader takes as the button's name: its text with
 * every `aria-hidden` part left out. */
function accessibleText($el) {
    const clone = $el[0].cloneNode(true);
    clone.querySelectorAll('[aria-hidden="true"]').forEach((n) => n.remove());
    return clone.textContent.replace(/\s+/g, " ").trim();
}

function expectNoAxeViolations(context) {
    cy.checkA11y(
        context,
        {
            runOnly: { type: "tag", values: ["wcag2a", "wcag2aa", "wcag22aa"] },
            includedImpacts: ["critical", "serious", "moderate"],
        },
        (violations) => {
            expect(
                violations,
                violations
                    .map(
                        (v) =>
                            `${v.id}: ${v.nodes.map((n) => n.html).join(", ")}`,
                    )
                    .join("\n"),
            ).to.have.length(0);
        },
    );
}

/**
 * One toggle's checks: `button` its selector, `title` what its name holds,
 * `contentText` what only the open content shows, `contentSelector` the
 * content region, `within` the disclosure.
 */
function exerciseToggle({
    button,
    title,
    contentText,
    contentSelector,
    within,
}) {
    cy.get(button).should(($b) => {
        expect($b, "one control").to.have.length(1);
        expect($b.prop("tagName")).to.eq("BUTTON");
        expect($b.attr("type")).to.eq("button");
        expect($b.attr("aria-expanded")).to.eq("false");
        expect($b.attr("aria-controls")).to.be.undefined;
        const name = accessibleText($b);
        expect(name).to.contain(title);
        expect(name).not.to.match(/click to/i);
    });
    cy.get(within).should("not.contain.text", contentText);

    // Space opens it.
    cy.get(button).focus();
    pressSpace();
    cy.get(button).should("have.attr", "aria-expanded", "true");
    cy.get(button)
        .should("have.attr", "aria-controls")
        .then((controls) => {
            cy.get(`#${CSS.escape(controls)}`)
                .should("be.visible")
                .and("contain.text", contentText);
            cy.get(contentSelector).should("have.attr", "id", controls);
        });
    cy.focused().then(($f) => {
        cy.get(button).then(($b) => expect($f[0]).to.eq($b[0]));
    });

    // Space closes it.
    pressSpace();
    cy.get(button)
        .should("have.attr", "aria-expanded", "false")
        .and("not.have.attr", "aria-controls");
    cy.get(within).should("not.contain.text", contentText);

    // Space opens it again; a pointer click closes it.
    pressSpace();
    cy.get(button).should("have.attr", "aria-expanded", "true");
    cy.get(within).should("contain.text", contentText);
    cy.get(button).click();
    cy.get(button).should("have.attr", "aria-expanded", "false");
    cy.get(within).should("not.contain.text", contentText);

    // A pointer click still toggles once.
    cy.get(button).click();
    cy.get(button).should("have.attr", "aria-expanded", "true");
    cy.get(within).should("contain.text", contentText);
}

describe("Prototype disclosure toggles", { tags: ["@group1"] }, () => {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
        cy.injectAxe();
    });

    it("collapsible section that starts closed", () => {
        loadPrototype(
            `<section name="s" collapsible startOpen="false">
  <title>Later part</title>
  <p name="inside">Text inside the section.</p>
</section>`,
            "#s",
        );

        // The heading keeps its level and holds the button.
        cy.get("#s_title").should("have.prop", "tagName", "H2");
        cy.get("#s_title > button").should("have.length", 1);
        // The heading box is no tab stop of its own.
        cy.get(`#s .${CSS.escape("section-heading-s")}`).should(
            "not.have.attr",
            "tabindex",
        );

        expectNoAxeViolations("#s");

        exerciseToggle({
            button: "#s_title > button",
            title: "Later part",
            contentText: "Text inside the section.",
            contentSelector: "#s_content",
            within: "#s",
        });

        cy.get("#s_title").should("have.prop", "tagName", "H2");
        expectNoAxeViolations("#s");
    });

    it("clicking the heading box outside the button still toggles", () => {
        loadPrototype(
            `<section name="s" collapsible startOpen="false">
  <title>Later part</title>
  <p>Text inside the section.</p>
</section>`,
            "#s",
        );
        cy.get("#s_title > button").should("exist");
        // Near the box's left edge, left of the button.
        cy.get(`.${CSS.escape("section-heading-s")}`).click(3, 10);
        cy.get("#s_title > button").should(
            "have.attr",
            "aria-expanded",
            "true",
        );
        cy.get("#s").should("contain.text", "Text inside the section.");
    });

    it("aside (collapsible and closed by default)", () => {
        loadPrototype(
            `<aside name="a">
  <title>Transcript</title>
  <p>Words of the transcript.</p>
</aside>`,
            "#a",
        );
        cy.get("#a").should("have.prop", "tagName", "ASIDE");
        cy.get("#a_title")
            .invoke("prop", "tagName")
            .should("match", /^H[1-6]$/)
            .as("asideLevel");

        expectNoAxeViolations("#a");

        exerciseToggle({
            button: "#a_title > button",
            title: "Transcript",
            contentText: "Words of the transcript.",
            contentSelector: "#a_content",
            within: "#a",
        });

        cy.get("@asideLevel").then((level) => {
            cy.get("#a_title").should("have.prop", "tagName", level);
        });
        cy.get("#a_title > button").should("have.length", 1);
        expectNoAxeViolations("#a");
    });

    it("solution", () => {
        loadPrototype(
            `<solution name="sol">
  <p>Words of the solution.</p>
</solution>`,
            "#sol",
        );
        expectNoAxeViolations("#sol");
        exerciseToggle({
            button: "#sol_button",
            title: "Solution",
            contentText: "Words of the solution.",
            contentSelector: "#sol_content",
            within: "#sol",
        });
        expectNoAxeViolations("#sol");
    });

    it("a host page's button styles do not restyle the toggles", () => {
        // An embedded viewer shares the host page's stylesheet; a host's
        // rules for `button` must not restyle the toggles.
        loadPrototype(
            `<section name="s" collapsible startOpen="false"><title>Later part</title><p>Text.</p></section>
<solution name="sol"><p>Words of the solution.</p></solution>`,
            "#sol",
        );
        const toggles = ["#s_title > button", "#sol_button"];
        const props = [
            "text-transform",
            "box-shadow",
            "font-family",
            "font-size",
            "min-height",
        ];
        const measure = (win) =>
            toggles.map((sel) => {
                const el = win.document.querySelector(sel);
                const cs = win.getComputedStyle(el);
                return {
                    sel,
                    height: el.getBoundingClientRect().height,
                    ...Object.fromEntries(
                        props.map((p) => [p, cs.getPropertyValue(p)]),
                    ),
                };
            });
        cy.window().then((win) => {
            const before = measure(win);
            const style = win.document.createElement("style");
            style.textContent = `button { text-transform: uppercase; box-shadow: 0 1px 2px black;
                min-height: 44px; font-family: serif; font-size: 10px; padding: 8px 16px;
                background: blue; border: 1px solid navy; border-radius: 6px; }`;
            win.document.head.appendChild(style);
            expect(measure(win)).to.deep.equal(before);
        });
    });
});

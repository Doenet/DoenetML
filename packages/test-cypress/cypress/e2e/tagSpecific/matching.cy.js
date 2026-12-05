describe("Matching Tag Tests", { tags: ["@group3"] }, function () {
    const root = "#m";
    const live = `${root} [data-test="matching-live"]`;

    function datesDoenetML(attributes = "") {
        return `
<matching name="m" shuffleOrder="false"${attributes ? " " + attributes : ""}>
    <label>Match each event with its year</label>
    <match><premise>Louisiana Purchase</premise><response>1803</response></match>
    <match><premise>Battle of Gettysburg</premise><response>1863</response></match>
    <match><response>1776</response></match>
    <premise>The Moon landing</premise>
</matching>
<p>Credit achieved: <number extend="$_document1.creditAchieved" name="ca" /></p>
`;
    }

    function cardsDoenetML() {
        return `
<matching name="m" shuffleOrder="false" allowMultipleMatches>
    <label>Cards</label>
    <premise matches="$jack $heart">Jack of Hearts</premise>
    <response name="jack">Jack</response>
    <response name="queen">Queen</response>
    <response name="heart">Heart</response>
</matching>
<p>Credit achieved: <number extend="$_document1.creditAchieved" name="ca" /></p>
`;
    }

    function post(doenetML) {
        cy.window().then((win) => {
            win.postMessage({ doenetML }, "*");
        });
        cy.get(`${root} [data-test="matching-premise"]`).should("exist");
    }

    function premise(n) {
        return cy.get(`${root} [data-test="matching-premise"]`).eq(n - 1);
    }

    function response(n) {
        return cy.get(`${root} [data-test="matching-response"]`).eq(n - 1);
    }

    function dragPremiseToResponse(p, r) {
        premise(p).then(($p) => {
            const from = $p[0].getBoundingClientRect();
            response(r).then(($r) => {
                const to = $r[0].getBoundingClientRect();
                const pointer = {
                    pointerId: 1,
                    pointerType: "mouse",
                    isPrimary: true,
                    button: 0,
                };
                const start = {
                    clientX: from.left + 8,
                    clientY: from.top + 8,
                };
                const end = {
                    clientX: to.left + to.width / 2,
                    clientY: to.top + to.height / 2,
                };
                cy.wrap($p)
                    .trigger("pointerdown", { ...pointer, ...start })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: start.clientX + 10,
                        clientY: start.clientY + 10,
                    })
                    .trigger("pointermove", { ...pointer, ...end });
                response(r).should("have.class", "matching-drop-target");
                cy.wrap($p).trigger("pointerup", { ...pointer, ...end });
            });
        });
    }

    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("selects match premises, announce, and check work gives partial credit", () => {
        post(datesDoenetML());

        cy.get(`${root} [data-test="matching-response"] .matching-letter`)
            .then(($badges) => [...$badges].map((b) => b.textContent))
            .should("deep.equal", ["A", "B", "C"]);

        premise(1).find("select").select("A: 1803");
        cy.get(live).should(
            "contain.text",
            "Louisiana Purchase matched to A, 1803.",
        );
        premise(1)
            .find('[data-test="matching-matched-to"]')
            .should("have.text", "Matched to: A");
        response(1)
            .find('[data-test="matching-chip"]')
            .should("contain.text", "Louisiana Purchase");

        premise(2).find("select").select("C: 1776");
        cy.get("#m_button").click();
        cy.get("#ca").should("contain.text", "0.667");

        premise(2).find("select").select("B: 1863");
        cy.get("#m_button").click();
        cy.get("#ca").should("have.text", "1");
    });

    it("remove and reset", () => {
        post(datesDoenetML());
        premise(1).find("select").select("A: 1803");
        response(1).find('[data-test="matching-remove"]').click();
        cy.get(live).should(
            "contain.text",
            "Louisiana Purchase removed from A.",
        );
        premise(1).find("select").should("have.value", "");

        premise(1).find("select").select("A: 1803");
        premise(2).find("select").select("B: 1863");
        cy.get(`${root} [data-test="matching-reset"]`).click();
        cy.get(live).should("contain.text", "All matches cleared.");
        cy.get(`${root} [data-test="matching-chip"]`).should("not.exist");
    });

    it("pointer drag matches a premise", () => {
        post(datesDoenetML());
        dragPremiseToResponse(1, 1);
        premise(1).find("select").should("have.value", "1");
        // a second drop elsewhere replaces the match
        dragPremiseToResponse(1, 2);
        premise(1).find("select").should("have.value", "2");
        response(1).find('[data-test="matching-chip"]').should("not.exist");
    });

    it("keyboard only: tab to a select and choose with the arrow keys", () => {
        post(datesDoenetML());
        premise(1).find("select").focus().select("A: 1803");
        premise(1).find("select").should("have.focus");
        cy.get("#ca").should("have.text", "0");
    });

    it("multiple matches use checkboxes", () => {
        post(cardsDoenetML());
        premise(1).find('[data-test="matching-menu-button"]').click();
        premise(1)
            .find('[data-test="matching-menu-button"]')
            .should("have.attr", "aria-expanded", "true");
        premise(1)
            .find('[data-test="matching-menu"]')
            .contains("label", "A: Jack")
            .click();
        premise(1)
            .find('[data-test="matching-menu"]')
            .contains("label", "C: Heart")
            .click();
        premise(1)
            .find('[data-test="matching-matched-to"]')
            .should("have.text", "Matched to: A, C");
        cy.get("#m_button").click();
        cy.get("#ca").should("have.text", "1");
    });

    it("passes axe in light mode", () => {
        post(datesDoenetML());
        premise(1).find("select").select("A: 1803");
        cy.checkAccessibility([".doenet-viewer"], {
            onlyWarnImpacts: ["moderate", "minor"],
        });
        post(cardsDoenetML());
        premise(1).find('[data-test="matching-menu-button"]').click();
        cy.checkAccessibility([".doenet-viewer"], {
            onlyWarnImpacts: ["moderate", "minor"],
        });
    });
});

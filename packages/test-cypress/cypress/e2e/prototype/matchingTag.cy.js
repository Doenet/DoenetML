/**
 * `tagSpecific/matching.cy.js`, ported to the prototype viewer on the cells core (#2934).
 * Found by author name and role, as in the original.
 */
import { knownFailure } from "./prototype";

describe("Prototype Matching Tag Tests", { tags: ["@group3"] }, function () {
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
            win.postMessage({ usePrototype: true, doenetML }, "*");
        });
        cy.get(`${root} [data-test="matching-premise"]`).should("exist");
    }

    function premise(n) {
        return cy.get(`${root} [data-test="matching-premise"]`).eq(n - 1);
    }

    function leftPremise(index) {
        return cy.get(
            `${root} [data-test="matching-premises"] [data-premise-slot="${index}"]`,
        );
    }

    function leftPremiseOrder() {
        return cy
            .get(`${root} [data-test="matching-premises"]`)
            .then(($col) =>
                [...$col.find('[data-test="matching-premise"]')].map(
                    (li) => li.dataset.premiseSlot,
                ),
            );
    }

    /** Chooses in a premise's select, then presses its Match button. */
    function match(index, label) {
        leftPremise(index).find('[data-test="matching-select"]').select(label);
        leftPremise(index).find('[data-test="matching-apply"]').click();
    }

    /** Chooses in a chip's select, then presses its Move button. */
    function move(index, label) {
        chip(index).find('[data-test="matching-chip-select"]').select(label);
        chip(index).find('[data-test="matching-chip-apply"]').click();
    }

    function chip(index) {
        return cy.get(`${root} [data-chip-premise-slot="${index}"]`);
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

    // A native ArrowUp/ArrowDown (cy.press) on a closed <select> steps its
    // value and fires change on Windows, ChromeOS and Linux. Chrome on macOS
    // opens the select's popup menu instead and changes nothing until an
    // option is chosen there, and headless Chrome cannot operate that popup.
    // So on macOS step to the neighboring option with cy.select, which fires
    // the same input and change events a choice in the popup fires.
    function pressArrowInSelect(key) {
        if (Cypress.platform !== "darwin") {
            cy.press(key);
            return;
        }
        cy.focused().then(($select) => {
            const step = key === Cypress.Keyboard.Keys.UP ? -1 : 1;
            const index = $select[0].selectedIndex + step;
            if (index >= 0 && index < $select[0].options.length) {
                cy.wrap($select).select(index);
            }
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

        match(1, "A: 1803");
        cy.get(live).should(
            "contain.text",
            "Louisiana Purchase matched to A, 1803.",
        );
        response(1)
            .find('[data-test="matching-chip"]')
            .should("contain.text", "Louisiana Purchase");

        match(2, "C: 1776");
        cy.get("#m_button").click();
        cy.get("#ca").should("contain.text", "0.667");

        // a placed item is moved with the select on its chip
        move(2, "B: 1863");
        response(2)
            .find('[data-test="matching-chip"]')
            .should("contain.text", "Battle of Gettysburg");
        response(3).find('[data-test="matching-chip"]').should("not.exist");
        cy.get("#m_button").click();
        cy.get("#ca").should("have.text", "1");
    });

    it("single mode: a matched item leaves the list and comes back when removed", () => {
        post(datesDoenetML());
        leftPremiseOrder().should("deep.equal", ["1", "2", "3"]);
        cy.get(`${root} [data-test="matching-matched-to"]`).should("not.exist");

        match(1, "A: 1803");
        leftPremise(1).should("not.exist");
        leftPremiseOrder().should("deep.equal", ["2", "3"]);
        // focus moves to the next unmatched item's select
        leftPremise(2)
            .find('[data-test="matching-select"]')
            .should("have.focus");
        chip(1)
            .closest('[data-test="matching-response"]')
            .should("have.attr", "data-response-slot", "1");

        chip(1).find('[data-test="matching-remove"]').click();
        cy.get(live).should(
            "contain.text",
            "Louisiana Purchase removed from A and returned to Items.",
        );
        // back in its original place, with focus on its select
        leftPremiseOrder().should("deep.equal", ["1", "2", "3"]);
        leftPremise(1)
            .find('[data-test="matching-select"]')
            .should("have.focus")
            .and("have.value", "");
        cy.get(`${root} [data-test="matching-chip"]`).should("not.exist");
    });

    it("single mode: focus after the last item is placed, and the all-matched message", () => {
        post(datesDoenetML());
        cy.get(`${root} [data-test="matching-all-placed"]`).should("not.exist");
        match(2, "B: 1863");
        // focus goes to the next unmatched item
        leftPremise(3).find("select").should("have.focus");
        match(3, "C: 1776");
        // no later item: focus goes to the previous unmatched one
        leftPremise(1).find("select").should("have.focus");
        match(1, "A: 1803");

        cy.get(`${root} [data-test="matching-all-placed"]`).should(
            "have.text",
            "All items are matched. Use the controls under each match to move or remove an item.",
        );
        cy.get(`${root} [data-test="matching-premise"]`).should("not.exist");
        // focus goes to the select on the new chip
        chip(1)
            .find('[data-test="matching-chip-select"]')
            .should("have.focus")
            .and("have.value", "1");

        // moving a chip keeps focus on it in its new place
        move(1, "C: 1776");
        response(3)
            .find(
                '[data-chip-premise-slot="1"] [data-test="matching-chip-select"]',
            )
            .should("have.focus");

        // "Not matched" on a chip returns the item too
        move(1, "Not matched");
        cy.get(`${root} [data-test="matching-all-placed"]`).should("not.exist");
        leftPremise(1)
            .find('[data-test="matching-select"]')
            .should("have.focus");
    });

    it("remove and reset", () => {
        post(datesDoenetML());
        match(1, "A: 1803");
        response(1).find('[data-test="matching-remove"]').click();
        cy.get(live).should(
            "contain.text",
            "Louisiana Purchase removed from A and returned to Items.",
        );
        leftPremise(1).find("select").should("have.value", "");

        match(1, "A: 1803");
        match(2, "B: 1863");
        cy.get(`${root} [data-test="matching-reset"]`).click();
        cy.get(live).should("contain.text", "All matches cleared.");
        cy.get(`${root} [data-test="matching-chip"]`).should("not.exist");
        leftPremiseOrder().should("deep.equal", ["1", "2", "3"]);
    });

    it("pointer drag matches a premise", () => {
        post(datesDoenetML());
        dragPremiseToResponse(1, 1);
        response(1)
            .find('[data-test="matching-chip"]')
            .should("contain.text", "Louisiana Purchase");
        leftPremise(1).should("not.exist");
        // the first card on the left is now Gettysburg
        dragPremiseToResponse(1, 2);
        response(2)
            .find('[data-test="matching-chip"]')
            .should("contain.text", "Battle of Gettysburg");
        leftPremiseOrder().should("deep.equal", ["3"]);
    });

    it("Escape cancels a drag", () => {
        post(datesDoenetML());
        premise(1).then(($p) => {
            const from = $p[0].getBoundingClientRect();
            response(1).then(($r) => {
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
                response(1).should("have.class", "matching-drop-target");
                cy.get("body").trigger("keydown", { key: "Escape" });
                response(1).should("not.have.class", "matching-drop-target");
                cy.wrap($p).trigger("pointerup", { ...pointer, ...end });
            });
        });
        response(1).find('[data-test="matching-chip"]').should("not.exist");
        leftPremiseOrder().should("deep.equal", ["1", "2", "3"]);
    });

    it("placed items are indented and reflow at 320 px", () => {
        post(datesDoenetML());
        match(1, "A: 1803");
        response(1)
            .find(".matching-placed")
            .should(($ul) => {
                const indent = parseFloat(
                    getComputedStyle($ul[0]).marginInlineStart,
                );
                expect(indent).to.be.greaterThan(8);
            });
        cy.viewport(320, 640);
        response(1).find('[data-test="matching-chip"]').should("be.visible");
        cy.document().should((doc) => {
            expect(doc.documentElement.scrollWidth).to.be.at.most(
                doc.documentElement.clientWidth,
            );
        });
        chip(1).should(($chip) => {
            const chipBox = $chip[0].getBoundingClientRect();
            const responseBox = $chip[0]
                .closest('[data-test="matching-response"]')
                .getBoundingClientRect();
            expect(chipBox.right).to.be.at.most(responseBox.right + 0.5);
        });
    });

    it("keyboard only: arrow keys in a select change nothing until Match is pressed", () => {
        post(datesDoenetML());
        leftPremise(1)
            .find('[data-test="matching-apply"]')
            .should("have.attr", "aria-disabled", "true");
        // pressing Match before choosing does nothing
        leftPremise(1).find('[data-test="matching-apply"]').click();
        cy.get(`${root} [data-test="matching-chip"]`).should("not.exist");

        leftPremise(1).find('[data-test="matching-select"]').focus();
        // A native ArrowDown (cy.press, not a synthetic event) on a closed
        // select fires change on Windows, ChromeOS and Linux; the item must
        // stay where it is.
        pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
        leftPremise(1)
            .find('[data-test="matching-select"]')
            .should("have.value", "1")
            .and("have.focus");
        pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
        leftPremise(1)
            .find('[data-test="matching-select"]')
            .should("have.value", "2");
        leftPremiseOrder().should("deep.equal", ["1", "2", "3"]);
        cy.get(`${root} [data-test="matching-chip"]`).should("not.exist");
        leftPremise(1)
            .find('[data-test="matching-apply"]')
            .should("have.attr", "aria-disabled", "false");

        // Tab to Match and activate it
        cy.press(Cypress.Keyboard.Keys.TAB);
        leftPremise(1)
            .find('[data-test="matching-apply"]')
            .should("have.focus");
        // cy.press(ENTER) sends no key text, so Chrome does not activate a
        // focused button with it; activate the focused button instead.
        cy.focused().click();
        cy.get(live).should(
            "contain.text",
            "Louisiana Purchase matched to B, 1863.",
        );
        leftPremise(1).should("not.exist");
        chip(1)
            .closest('[data-test="matching-response"]')
            .should("have.attr", "data-response-slot", "2");
        leftPremise(2).find("select").should("have.focus");
        cy.get("#ca").should("have.text", "0");

        // the chip's select is also only a pending choice
        chip(1).find('[data-test="matching-chip-select"]').select("A: 1803");
        chip(1)
            .closest('[data-test="matching-response"]')
            .should("have.attr", "data-response-slot", "2");
        chip(1).find('[data-test="matching-chip-apply"]').click();
        chip(1)
            .closest('[data-test="matching-response"]')
            .should("have.attr", "data-response-slot", "1");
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

        // multiple mode is unchanged: the item stays on the left
        leftPremiseOrder().should("deep.equal", ["1"]);
        response(1)
            .find('[data-test="matching-chip-select"]')
            .should("not.exist");
        response(1).find('[data-test="matching-remove"]').click();
        cy.get(live).should("contain.text", "Jack of Hearts removed from A.");
        premise(1)
            .find('[data-test="matching-matched-to"]')
            .should("have.text", "Matched to: C");
        premise(1)
            .find('[data-test="matching-menu-button"]')
            .should("have.focus");
    });

    knownFailure(
        "#3349",
        "showItemFeedback draws no marks after Check Work (CORE-REQUESTS row 103)",
        "item feedback marks the matched items to check, and a move clears the marks",
        () => {
            post(datesDoenetML("showItemFeedback"));
            match(1, "A: 1803");
            match(2, "C: 1776");
            // the distractor premise is matched too
            match(3, "B: 1863");
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "not.exist",
            );
            cy.get("#m_button").click();
            cy.get("#ca").should("contain.text", "0.333");
            cy.get(live).should(
                "have.text",
                "Items marked Check this item: 2.",
            );
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "have.length",
                2,
            );
            chip(1).find('[data-test="matching-feedback"]').should("not.exist");
            for (const index of [2, 3]) {
                chip(index)
                    .find('[data-test="matching-feedback"]')
                    .should("contain.text", "Check this item");
            }
            // the mark is part of the item's name on its controls
            chip(2)
                .find('[data-test="matching-chip-apply"]')
                .should(
                    "have.attr",
                    "aria-label",
                    "Move Battle of Gettysburg (Check this item)",
                );

            // any move clears every mark
            move(2, "B: 1863");
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "not.exist",
            );
            chip(2)
                .find('[data-test="matching-chip-apply"]')
                .should("have.attr", "aria-label", "Move Battle of Gettysburg");
        },
    );

    knownFailure(
        "#3349",
        "ids inside the items count up in the order written (m:2:1), so the markup gives away which items were written together (CORE-REQUESTS row 104)",
        "the markup does not give away which items were written together",
        () => {
            // Shuffled, unnamed items with markup inside, so every element has
            // an id.
            const doenetML = `
<matching name="m">
    <label>Match</label>
    <match><premise><p>one <m>x</m></p></premise><response><p>uno</p></response></match>
    <match><premise><p>two</p></premise><response><p>dos</p></response></match>
    <match><premise><p>three</p></premise><response><p>tres</p></response></match>
    <match><premise><p>four</p></premise><response><p>cuatro</p></response></match>
</matching>
`;
            for (const requestedVariantIndex of [1, 2, 3]) {
                cy.window().then((win) => {
                    win.postMessage(
                        { usePrototype: true, doenetML, requestedVariantIndex },
                        "*",
                    );
                });
                cy.get(`${root} [data-test="matching-premise"]`).should(
                    "have.length",
                    4,
                );
                cy.get(root).should(($m) => {
                    const el = $m[0];
                    // items are numbered by where they are shown
                    const slots = (selector, attribute) =>
                        [...el.querySelectorAll(selector)].map((li) =>
                            li.getAttribute(attribute),
                        );
                    expect(
                        slots(
                            '[data-test="matching-premise"]',
                            "data-premise-slot",
                        ),
                    ).eqls(["1", "2", "3", "4"]);
                    expect(
                        slots(
                            '[data-test="matching-response"]',
                            "data-response-slot",
                        ),
                    ).eqls(["1", "2", "3", "4"]);
                    expect(
                        el.querySelectorAll(
                            "[data-premise-index], [data-response-index], [data-chip-premise]",
                        ).length,
                    ).eq(0);
                    // every select lists the responses as shown, A to D
                    for (const select of el.querySelectorAll("select")) {
                        expect([...select.options].map((o) => o.value)).eqls([
                            "",
                            "1",
                            "2",
                            "3",
                            "4",
                        ]);
                    }
                    // ids inside the items are random, not counting up in
                    // document order
                    const ids = [
                        ...el.querySelectorAll(".matching-card-content [id]"),
                    ].map((e) => e.id);
                    expect(ids.length).to.be.greaterThan(8);
                    for (const id of ids) {
                        expect(id).not.to.match(/_id_\d+$/);
                        expect(id).to.match(/_oid_[0-9a-f]{12}$/);
                    }
                });
                cy.reload();
            }
        },
    );

    knownFailure(
        "#3349",
        "a response's text keeps its runs of spaces in the select's option (B: a   dog), a renderer item with Y2",
        "a match with no text is named by its letter; the placed list names its match",
        () => {
            post(`
<matching name="m" shuffleOrder="false">
    <label>Match each word with its picture</label>
    <match><premise>cat</premise><response><image source="cat.png" description="a cat" /></response></match>
    <match><premise>dog</premise><response>  a   dog  </response></match>
</matching>`);
            leftPremise(1)
                .find('[data-test="matching-select"] option')
                .then(($options) => [...$options].map((o) => o.textContent))
                .should("deep.equal", ["Not matched", "A", "B: a dog"]);
            match(1, "A");
            cy.get(live).should("have.text", "cat matched to A.");
            response(1)
                .find(".matching-placed")
                .should("have.attr", "aria-label", "Items matched to A");
            match(2, "B: a dog");
            cy.get(live).should("have.text", "dog matched to B, a dog.");
        },
    );

    it("a choice not applied yet is shown, and Check Work waits for it", () => {
        post(datesDoenetML());
        // the cue appears with a pending choice and goes when it is cleared
        leftPremise(1).find('[data-test="matching-select"]').select("B: 1863");
        leftPremise(1)
            .find('[data-test="matching-pending-note"]')
            .should("have.text", "Not matched yet: press Match")
            .invoke("attr", "id")
            .then((noteId) => {
                leftPremise(1)
                    .find('[data-test="matching-select"]')
                    .should("have.attr", "aria-describedby", noteId);
                leftPremise(1)
                    .find('[data-test="matching-apply"]')
                    .should("have.class", "matching-button-pending")
                    .and("have.attr", "aria-describedby", noteId);
            });
        leftPremise(1)
            .find('[data-test="matching-select"]')
            .select("Not matched");
        leftPremise(1)
            .find('[data-test="matching-pending-note"]')
            .should("not.exist");
        leftPremise(1)
            .find('[data-test="matching-select"]')
            .should("not.have.attr", "aria-describedby");

        // Check Work with two pending choices submits nothing
        leftPremise(1).find('[data-test="matching-select"]').select("A: 1803");
        leftPremise(2).find('[data-test="matching-select"]').select("B: 1863");
        cy.get("#m_button").click();
        const blocked =
            "Items with a choice that isn't applied yet: 2. Press Match or clear the choice.";
        cy.get(`${root} [data-test="matching-check-blocked"]`).should(
            "have.text",
            blocked,
        );
        cy.get(live).should("have.text", blocked);
        cy.focused()
            .should("have.attr", "data-test", "matching-select")
            .closest("[data-premise-slot]")
            .should("have.attr", "data-premise-slot", "1");
        cy.get("#ca").should("have.text", "0");
        cy.get(`${root} [data-test="matching-chip"]`).should("not.exist");

        // one applied: the count follows; both applied: Check Work submits
        leftPremise(1).find('[data-test="matching-apply"]').click();
        cy.get(`${root} [data-test="matching-check-blocked"]`).should(
            "contain.text",
            "Items with a choice that isn't applied yet: 1.",
        );
        leftPremise(2).find('[data-test="matching-apply"]').click();
        cy.get(`${root} [data-test="matching-check-blocked"]`).should(
            "not.exist",
        );
        cy.get("#m_button").click();
        cy.get("#ca").should("contain.text", "1");

        // a placed item's Move list has its own cue
        chip(1).find('[data-test="matching-chip-select"]').select("C: 1776");
        chip(1)
            .find('[data-test="matching-pending-note"]')
            .should("have.text", "Not moved yet: press Move");
    });

    knownFailure(
        "#3349",
        "a matching's submission sends no submitted event (the core's result lists no answer for it) (CORE-REQUESTS row 102)",
        "the response count button is keyed by the submitted event's name",
        () => {
            // An unnamed matching's DOM id is its index; its `submitted` event
            // names it by its state id. The count must be read by the latter.
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_allowSaveEvents").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            const counts = {};
            const doenetML = `
<matching shuffleOrder="false">
    <label>Unnamed</label>
    <match><premise>one</premise><response>uno</response></match>
</matching>
<matching name="m2" shuffleOrder="false">
    <label>Named</label>
    <match><premise>two</premise><response>dos</response></match>
</matching>
`;
            cy.window().then((win) => {
                win.addEventListener("message", (e) => {
                    if (
                        e.data.subject === "SPLICE.sendEvent" &&
                        e.data.data.verb === "submitted"
                    ) {
                        const name = JSON.parse(e.data.data.object).rootName;
                        counts[name] = (counts[name] ?? 0) + 1;
                    }
                });
                win.postMessage({ usePrototype: true, doenetML }, "*");
            });

            const roots = () =>
                cy.get('.doenet-viewer [data-test="matching-root"]');
            function submit(n, matchFirst) {
                if (matchFirst) {
                    roots()
                        .eq(n)
                        .find('[data-test="matching-select"]')
                        .select("A: " + (n === 0 ? "uno" : "dos"));
                    roots().eq(n).find('[data-test="matching-apply"]').click();
                }
                roots().eq(n).find('[id$="_button"]').click();
            }

            // one submission of the unnamed matching, two of m2
            submit(0, true);
            submit(1, true);
            roots().eq(1).find('[data-test="matching-reset"]').click();
            submit(1, false);
            cy.wrap(counts).should((c) => {
                expect(Object.values(c).sort()).deep.equal([1, 2]);
                expect(c.m2).eq(2);
            });

            cy.reload();
            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                        answerResponseCounts: counts,
                    },
                    "*",
                );
            });
            roots()
                .eq(0)
                .find(".answer-response-button")
                .should("have.text", "1");
            cy.get("#m2 .answer-response-button").should("have.text", "2");
        },
    );

    it("the drag handle is at least 24 by 24 CSS px", () => {
        post(datesDoenetML());
        premise(1)
            .find(".matching-handle")
            .then(($handle) => {
                const box = $handle[0].getBoundingClientRect();
                expect(box.width).to.be.at.least(24);
                expect(box.height).to.be.at.least(24);
            });
    });

    it("passes axe in light mode", () => {
        post(datesDoenetML());
        match(1, "A: 1803");
        cy.checkAccessibility([".doenet-viewer"], {
            onlyWarnImpacts: ["moderate", "minor"],
        });
        match(2, "B: 1863");
        match(3, "C: 1776");
        cy.get(`${root} [data-test="matching-all-placed"]`).should("exist");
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

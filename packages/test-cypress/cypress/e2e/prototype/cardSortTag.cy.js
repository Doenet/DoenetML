/**
 * `tagSpecific/cardSort.cy.js`, ported to the prototype viewer on the cells core (#2934).
 * Found by author name and role, as in the original.
 */
import { knownFailure } from "./prototype";

describe("Prototype CardSort Tag Tests", { tags: ["@group3"] }, function () {
    const root = "#s";
    const live = `${root} [data-test="matching-live"]`;
    const poolColumn = `${root} [data-test="matching-premises"]`;
    const pilesColumn = `${root} [data-test="matching-responses"]`;

    /**
     * Two piles and a loose card, unshuffled, so card slot `k` is the
     * `k`-th card written: 1 apple, 2 banana (a pile), 3 carrot, 4 potato
     * (a pile), 5 granite (alone).
     */
    function sortDoenetML(attributes = "") {
        return `
<cardSort name="s" shuffleOrder="false"${attributes ? " " + attributes : ""}>
    <label>Sort the cards by kind</label>
    <pile><card>apple</card><card>banana</card></pile>
    <pile><card>carrot</card><card>potato</card></pile>
    <card>granite</card>
</cardSort>
<p>Credit achieved: <number extend="$_document1.creditAchieved" name="ca" /></p>
`;
    }

    function post(doenetML) {
        cy.window().then((win) => {
            win.postMessage({ usePrototype: true, doenetML }, "*");
        });
        cy.get(`${root} [data-test="matching-premise"]`).should("exist");
    }

    function enableLocalState() {
        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowLocalState").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();
    }

    function poolCard(slot) {
        return cy.get(`${poolColumn} [data-premise-slot="${slot}"]`);
    }

    function chip(slot) {
        return cy.get(`${pilesColumn} [data-chip-premise-slot="${slot}"]`);
    }

    function pile(number) {
        return cy.get(
            `${root} [data-test="cardsort-pile"][data-pile="${number}"]`,
        );
    }

    function poolOrder() {
        return cy
            .get(poolColumn)
            .then(($col) =>
                [...$col.find('[data-test="matching-premise"]')].map(
                    (li) => li.dataset.premiseSlot,
                ),
            );
    }

    function pileNumbers() {
        return cy
            .get(pilesColumn)
            .then(($col) =>
                [...$col.find('[data-test="cardsort-pile"]')].map(
                    (li) => li.dataset.pile,
                ),
            );
    }

    /** The cards of each pile, by slot: { "1": ["1", "2"], ... }. */
    function pileContents() {
        return cy.get(pilesColumn).then(($col) => {
            const result = {};
            for (const li of $col.find('[data-test="cardsort-pile"]')) {
                result[li.dataset.pile] = [
                    ...li.querySelectorAll("[data-chip-premise-slot]"),
                ].map((c) => c.dataset.chipPremiseSlot);
            }
            return result;
        });
    }

    /** Chooses in a pool card's select, then presses its Move button. */
    function movePoolCard(slot, label) {
        poolCard(slot).find('[data-test="matching-select"]').select(label);
        poolCard(slot).find('[data-test="matching-apply"]').click();
    }

    /** Chooses in a placed card's select, then presses its Move button. */
    function moveChip(slot, label) {
        chip(slot).find('[data-test="matching-chip-select"]').select(label);
        chip(slot).find('[data-test="matching-chip-apply"]').click();
    }

    /**
     * Drags the element `source()` by pointer to the middle of `over()`,
     * checks that `target()` is shown as the drop target, with its text cue,
     * and drops.
     */
    function drag(source, over, target = over) {
        // A drag starts from the grip: a press on a card's select or button
        // is left to the control.
        source()
            .find(".matching-handle")
            .then(($grip) => {
                const from = $grip[0].getBoundingClientRect();
                over().then(($o) => {
                    const to = $o[0].getBoundingClientRect();
                    // No scrolling between measuring and dispatching, or the
                    // coordinates would be stale.
                    const pointer = {
                        pointerId: 1,
                        pointerType: "mouse",
                        isPrimary: true,
                        button: 0,
                        scrollBehavior: false,
                    };
                    const start = {
                        clientX: from.left + from.width / 2,
                        clientY: from.top + from.height / 2,
                    };
                    const end = {
                        clientX: to.left + to.width / 2,
                        clientY: to.top + to.height / 2,
                    };
                    cy.wrap($grip)
                        .trigger("pointerdown", { ...pointer, ...start })
                        .trigger("pointermove", {
                            ...pointer,
                            clientX: start.clientX + 10,
                            clientY: start.clientY + 10,
                        })
                        .trigger("pointermove", { ...pointer, ...end });
                    target()
                        .should("have.class", "matching-drop-target")
                        .find('[data-test="cardsort-drop-hint"]')
                        .should("have.text", "Drop here");
                    cy.wrap($grip).trigger("pointerup", { ...pointer, ...end });
                });
            });
        cy.get(`${root} .matching-drop-target`).should("not.exist");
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

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "keyboard only: arrow keys choose a pile, nothing moves until Move, and the sort is solved",
        () => {
            post(sortDoenetML());
            cy.get(`${root} [data-test="cardsort-pile"]`).should("not.exist");
            cy.get(`${root} [data-test="cardsort-new-pile"]`).should(
                "have.text",
                "New pile",
            );
            cy.get(`${root} [data-test="cardsort-num-piles-hint"]`).should(
                "not.exist",
            );
            poolCard(1)
                .find("select option")
                .then(($o) => [...$o].map((o) => o.textContent))
                .should("deep.equal", ["Cards (no pile)", "New pile"]);
            poolCard(1)
                .find('[data-test="matching-apply"]')
                .should("have.attr", "aria-disabled", "true");

            poolCard(1).find('[data-test="matching-select"]').focus();
            // A native ArrowDown (cy.press) on a closed select fires change on
            // Windows, ChromeOS and Linux; the card must stay where it is.
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            poolCard(1)
                .find('[data-test="matching-select"]')
                .should("have.value", "new")
                .and("have.focus");
            cy.get(`${root} [data-test="cardsort-pile"]`).should("not.exist");
            poolOrder().should("deep.equal", ["1", "2", "3", "4", "5"]);
            poolCard(1)
                .find('[data-test="matching-apply"]')
                .should("have.attr", "aria-disabled", "false");
            cy.press(Cypress.Keyboard.Keys.TAB);
            poolCard(1)
                .find('[data-test="matching-apply"]')
                .should("have.focus");
            // cy.press(ENTER) sends no key text, so Chrome does not activate a
            // focused button with it; activate the focused button instead.
            cy.focused().click();
            cy.get(live).should(
                "have.text",
                "apple put in a new pile, Pile 1.",
            );
            pile(1)
                .find('[data-test="cardsort-pile-name"]')
                .should("have.text", "Pile 1: apple");
            // focus moves on to the next card in the pool
            poolCard(2)
                .find('[data-test="matching-select"]')
                .should("have.focus");

            // banana: the first choice after the pool is Pile 1
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            poolCard(2)
                .find('[data-test="matching-select"]')
                .should("have.value", "new");
            pressArrowInSelect(Cypress.Keyboard.Keys.UP);
            poolCard(2)
                .find('[data-test="matching-select"]')
                .should("have.value", "1");
            pileContents().should("deep.equal", { 1: ["1"] });
            cy.press(Cypress.Keyboard.Keys.TAB);
            cy.focused().click();
            cy.get(live).should(
                "have.text",
                "banana put in Pile 1: apple and 1 more.",
            );
            pile(1)
                .find('[data-test="cardsort-pile-name"]')
                .should("have.text", "Pile 1: apple and 1 more");

            // carrot: a new pile (pool, Pile 1, New pile)
            poolCard(3)
                .find('[data-test="matching-select"]')
                .should("have.focus");
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            cy.press(Cypress.Keyboard.Keys.TAB);
            cy.focused().click();
            cy.get(live).should(
                "have.text",
                "carrot put in a new pile, Pile 2.",
            );

            // potato: Pile 2 (pool, Pile 1, Pile 2, New pile)
            poolCard(4)
                .find('[data-test="matching-select"]')
                .should("have.focus");
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            cy.press(Cypress.Keyboard.Keys.TAB);
            cy.focused().click();
            cy.get(live).should(
                "have.text",
                "potato put in Pile 2: carrot and 1 more.",
            );

            // granite: a pile of its own
            poolCard(5)
                .find('[data-test="matching-select"]')
                .should("have.focus");
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            pressArrowInSelect(Cypress.Keyboard.Keys.DOWN);
            cy.press(Cypress.Keyboard.Keys.TAB);
            cy.focused().click();
            cy.get(live).should(
                "have.text",
                "granite put in a new pile, Pile 3.",
            );

            cy.get(`${root} [data-test="matching-all-placed"]`).should(
                "have.text",
                "All cards are in piles.",
            );
            // the last card's focus follows it into its pile
            chip(5)
                .find('[data-test="matching-chip-select"]')
                .should("have.focus")
                .and("have.value", "3");
            // a card alone in its pile is not offered a new pile
            chip(5)
                .find("select option")
                .then(($o) => [...$o].map((o) => o.textContent))
                .should("deep.equal", [
                    "Cards (no pile)",
                    "Pile 1: apple and 1 more",
                    "Pile 2: carrot and 1 more",
                    "Pile 3: granite",
                ]);
            pileContents().should("deep.equal", {
                1: ["1", "2"],
                2: ["3", "4"],
                3: ["5"],
            });

            cy.get("#s_button").click();
            cy.get("#ca").should("have.text", "1");
            cy.get(`${root} [data-test="cardsort-not-placed"]`).should(
                "not.exist",
            );
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "pile numbers stay put; an emptied pile is removed and its number reused",
        () => {
            post(sortDoenetML());
            movePoolCard(1, "New pile");
            movePoolCard(2, "New pile");
            movePoolCard(3, "New pile");
            pileNumbers().should("deep.equal", ["1", "2", "3"]);

            // banana goes back to the pool: Pile 2 is gone, the others keep
            // their numbers
            chip(2).find('[data-test="matching-remove"]').click();
            cy.get(live).should(
                "have.text",
                "banana returned to Cards. Pile 2 is empty and was removed.",
            );
            pileNumbers().should("deep.equal", ["1", "3"]);
            // focus follows the card back to the pool
            poolCard(2)
                .find('[data-test="matching-select"]')
                .should("have.focus")
                .and("have.value", "");

            // a new pile takes the smallest free number
            movePoolCard(4, "New pile");
            cy.get(live).should(
                "have.text",
                "potato put in a new pile, Pile 2.",
            );
            pileNumbers().should("deep.equal", ["1", "2", "3"]);
            pileContents().should("deep.equal", {
                1: ["1"],
                2: ["4"],
                3: ["3"],
            });

            // moving apple out of Pile 1 into Pile 3 removes Pile 1; focus
            // follows the card
            moveChip(1, "Pile 3: carrot");
            cy.get(live).should(
                "have.text",
                "apple put in Pile 3: apple and 1 more. Pile 1 is empty and was removed.",
            );
            pileNumbers().should("deep.equal", ["2", "3"]);
            chip(1)
                .closest('[data-test="cardsort-pile"]')
                .should("have.attr", "data-pile", "3");
            chip(1)
                .find('[data-test="matching-chip-select"]')
                .should("have.focus");
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "drags onto a card, a pile, New pile and the pool",
        () => {
            post(sortDoenetML());

            // a card onto a card in the pool: a new pile of the two
            drag(
                () => poolCard(1),
                () => poolCard(2),
            );
            cy.get(live).should(
                "have.text",
                "apple and banana put in a new pile, Pile 1.",
            );
            pileContents().should("deep.equal", { 1: ["1", "2"] });

            // onto New pile
            drag(
                () => poolCard(3),
                () => cy.get(`${root} [data-test="cardsort-new-pile"]`),
            );
            cy.get(live).should(
                "have.text",
                "carrot put in a new pile, Pile 2.",
            );

            // onto a pile (its heading)
            drag(
                () => poolCard(4),
                () => pile(2).find('[data-test="cardsort-pile-name"]'),
                () => pile(2),
            );
            cy.get(live).should(
                "have.text",
                "potato put in Pile 2: carrot and 1 more.",
            );

            // onto a card in a pile: joins that card's pile
            drag(
                () => poolCard(5),
                () => chip(1),
            );
            cy.get(live).should(
                "have.text",
                "granite put in Pile 1: apple and 2 more.",
            );
            pileContents().should("deep.equal", {
                1: ["1", "2", "5"],
                2: ["3", "4"],
            });
            cy.get(`${root} [data-test="matching-all-placed"]`).should("exist");

            // all or nothing by default
            cy.get("#s_button").click();
            cy.get("#ca").should("have.text", "0");

            // a placed card dragged back to the pool
            drag(
                () => chip(5),
                () => cy.get(`${poolColumn} .matching-column-label`),
                () => cy.get(poolColumn),
            );
            cy.get(live).should("have.text", "granite returned to Cards.");
            poolOrder().should("deep.equal", ["5"]);

            // and from the pool to a pile of its own
            drag(
                () => poolCard(5),
                () => cy.get(`${root} [data-test="cardsort-new-pile"]`),
            );
            cy.get(live).should(
                "have.text",
                "granite put in a new pile, Pile 3.",
            );
            cy.get("#s_button").click();
            cy.get("#ca").should("have.text", "1");
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "a drop that would change nothing shows no target, and Escape cancels a drag",
        () => {
            post(sortDoenetML());
            movePoolCard(1, "New pile");
            movePoolCard(2, "Pile 1: apple");
            chip(1)
                .find(".matching-handle")
                .then(($grip) => {
                    const from = $grip[0].getBoundingClientRect();
                    const pointer = {
                        pointerId: 1,
                        pointerType: "mouse",
                        isPrimary: true,
                        button: 0,
                        scrollBehavior: false,
                    };
                    pile(1)
                        .find('[data-test="cardsort-pile-name"]')
                        .then(($name) => {
                            const to = $name[0].getBoundingClientRect();
                            cy.wrap($grip)
                                .trigger("pointerdown", {
                                    ...pointer,
                                    clientX: from.left + 4,
                                    clientY: from.top + 4,
                                })
                                .trigger("pointermove", {
                                    ...pointer,
                                    clientX: from.left + 14,
                                    clientY: from.top + 14,
                                })
                                .trigger("pointermove", {
                                    ...pointer,
                                    clientX: to.left + to.width / 2,
                                    clientY: to.top + to.height / 2,
                                });
                            // its own pile is no target
                            cy.get(`${root} .matching-card-dragging`).should(
                                "exist",
                            );
                            cy.get(`${root} .matching-drop-target`).should(
                                "not.exist",
                            );
                            cy.get("body").type("{esc}");
                            cy.get(`${root} .matching-card-dragging`).should(
                                "not.exist",
                            );
                        });
                });
            pileContents().should("deep.equal", { 1: ["1", "2"] });
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "check work: partial credit, cards not in a pile, and marks that clear on a move",
        () => {
            post(sortDoenetML("matchPartial showItemFeedback showNumPiles"));
            cy.get(`${root} [data-test="cardsort-num-piles-hint"]`).should(
                "have.text",
                "Number of piles to make: 3.",
            );
            cy.get(root)
                .invoke("attr", "aria-describedby")
                .should("contain", "num-piles-hint");

            movePoolCard(1, "New pile");
            movePoolCard(2, "Pile 1: apple");
            movePoolCard(3, "New pile");
            movePoolCard(4, "Pile 2: carrot");
            // granite is left in the pool
            cy.get("#s_button").click();
            cy.get("#ca").should("have.text", "0.8");
            cy.get(`${root} [data-test="cardsort-not-placed"]`).should(
                "have.text",
                "Cards not in a pile: 1.",
            );
            cy.get(live).should("have.text", "Cards not in a pile: 1.");
            // a card in the pool is never marked
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "not.exist",
            );

            // granite into the fruit pile: the notice goes; checking marks it
            movePoolCard(5, "Pile 1: apple and 1 more");
            cy.get(`${root} [data-test="cardsort-not-placed"]`).should(
                "not.exist",
            );
            cy.get("#s_button").click();
            cy.get("#ca").should("have.text", "0.8");
            cy.get(live).should(
                "have.text",
                "Cards marked Check this card: 1.",
            );
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "have.length",
                1,
            );
            chip(5)
                .find('[data-test="matching-feedback"]')
                .should("contain.text", "Check this card");
            // the mark is part of the card's name on its controls
            chip(5)
                .find('[data-test="matching-chip-apply"]')
                .should(
                    "have.attr",
                    "aria-label",
                    "Move granite (Check this card)",
                );

            // any move clears every mark
            moveChip(5, "New pile");
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "not.exist",
            );
            cy.get("#s_button").click();
            cy.get("#ca").should("have.text", "1");
            cy.get(`${root} [data-test="matching-feedback"]`).should(
                "not.exist",
            );
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "reset returns every card, and a reload restores the piles",
        () => {
            enableLocalState();
            post(sortDoenetML());
            movePoolCard(1, "New pile");
            movePoolCard(3, "New pile");
            movePoolCard(4, "Pile 2: carrot");
            cy.get(`${root} [data-test="matching-reset"]`).click();
            cy.get(live).should("have.text", "All cards returned to Cards.");
            cy.get(`${root} [data-test="cardsort-pile"]`).should("not.exist");
            poolOrder().should("deep.equal", ["1", "2", "3", "4", "5"]);

            movePoolCard(2, "New pile");
            movePoolCard(4, "New pile");
            movePoolCard(3, "Pile 2: potato");
            pileContents().should("deep.equal", { 1: ["2"], 2: ["3", "4"] });
            cy.wait(2000); // the save is debounced
            cy.reload();
            cy.window().then((win) => {
                win.postMessage(
                    { usePrototype: true, doenetML: sortDoenetML() },
                    "*",
                );
            });
            cy.get(`${root} [data-test="cardsort-pile"]`).should(
                "have.length",
                2,
            );
            pileContents().should("deep.equal", { 1: ["2"], 2: ["3", "4"] });
            poolOrder().should("deep.equal", ["1", "5"]);
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "reflows at 320 px",
        () => {
            post(sortDoenetML());
            movePoolCard(1, "New pile");
            movePoolCard(2, "Pile 1: apple");
            cy.viewport(320, 640);
            chip(2).should("be.visible");
            cy.document().should((doc) => {
                expect(doc.documentElement.scrollWidth).to.be.at.most(
                    doc.documentElement.clientWidth,
                );
            });
            for (const slot of [1, 2]) {
                chip(slot).should(($grip) => {
                    const chipBox = $grip[0].getBoundingClientRect();
                    const pileBox = $grip[0]
                        .closest('[data-test="cardsort-pile"]')
                        .getBoundingClientRect();
                    expect(chipBox.right).to.be.at.most(pileBox.right + 0.5);
                });
            }
            cy.get(`${root} [data-test="cardsort-new-pile"]`).should(
                "be.visible",
            );
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "a card with no text is named by its number",
        () => {
            post(`
<cardSort name="s" shuffleOrder="false">
    <label>Sort</label>
    <pile><card><graph><shortDescription>A circle</shortDescription><circle /></graph></card><card>round</card></pile>
    <card>square</card>
</cardSort>
`);
            movePoolCard(1, "New pile");
            cy.get(live).should(
                "have.text",
                "card 1 put in a new pile, Pile 1.",
            );
            pile(1)
                .find('[data-test="cardsort-pile-name"]')
                .should("have.text", "Pile 1: card 1");
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "the markup does not give away which cards were written together",
        () => {
            // Shuffled, unnamed cards with markup inside, so every element has
            // an id.
            const doenetML = `
<cardSort name="s">
    <label>Sort</label>
    <pile><card><p>one <m>x</m></p></card><card><p>uno</p></card></pile>
    <pile><card><p>two</p></card><card><p>dos</p></card></pile>
    <card><p>three</p></card>
</cardSort>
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
                    5,
                );
                cy.get(root).should(($s) => {
                    const el = $s[0];
                    expect(
                        [
                            ...el.querySelectorAll(
                                '[data-test="matching-premise"]',
                            ),
                        ].map((li) => li.getAttribute("data-premise-slot")),
                    ).eqls(["1", "2", "3", "4", "5"]);
                    expect(
                        el.querySelectorAll(
                            "[data-premise-index], [data-match-group], [data-pile-index]",
                        ).length,
                    ).eq(0);
                    expect(el.outerHTML).not.to.match(/matchgroup/i);
                    for (const select of el.querySelectorAll("select")) {
                        expect([...select.options].map((o) => o.value)).eqls([
                            "",
                            "new",
                        ]);
                    }
                    const ids = [
                        ...el.querySelectorAll(".matching-card-content [id]"),
                    ].map((e) => e.id);
                    expect(ids.length).to.be.greaterThan(4);
                    for (const id of ids) {
                        expect(id).not.to.match(/_id_\d+$/);
                        expect(id).to.match(/_oid_[0-9a-f]{12}$/);
                    }
                });
                // after a move the options name piles by number only
                movePoolCard(1, "New pile");
                cy.get(`${root} [data-test="cardsort-pile"]`).should(
                    "have.length",
                    1,
                );
                cy.get(`${poolColumn} select`)
                    .first()
                    .then(($select) =>
                        [...$select[0].options].map((o) => o.value),
                    )
                    .should("deep.equal", ["", "1", "new"]);
                cy.reload();
            }
        },
    );

    knownFailure(
        "#3349",
        "the cells core doesn't support <cardSort> yet (CORE-REQUESTS row 101)",
        "passes axe with piles and marks showing",
        () => {
            post(sortDoenetML("matchPartial showItemFeedback"));
            movePoolCard(1, "New pile");
            movePoolCard(2, "Pile 1: apple");
            movePoolCard(5, "Pile 1: apple and 1 more");
            cy.get("#s_button").click();
            cy.get(`${root} [data-test="matching-feedback"]`).should("exist");
            cy.checkAccessibility([".doenet-viewer"], {
                onlyWarnImpacts: ["moderate", "minor"],
            });
        },
    );
});

describe("Parsons Tag Tests", { tags: ["@group3"] }, function () {
    const parsonsSelector = "#p";
    const buttonSelector = "#p_button";
    const creditSelector = "#ca";
    const solutionSelector = `${parsonsSelector} [data-test="parsons-solution"]`;
    const unusedSelector = `${parsonsSelector} [data-test="parsons-unused"]`;
    const liveSelector = `${parsonsSelector} [data-test="parsons-live"]`;

    /**
     * Three correct steps in document order and one distractor.
     */
    function createParsonsDoenetML(attributes = "") {
        return `
<parsons name="p"${attributes ? " " + attributes : ""}>
    <label>Order the steps</label>
    <statement><p>Start here</p></statement>
    <block><p>first</p></block>
    <block><p>second</p></block>
    <block><p>third</p></block>
    <block isDistractor><p>wrong</p></block>
</parsons>

<p>Credit achieved: <number extend="$_document1.creditAchieved" name="ca" /></p>
     `;
    }

    /**
     * Enable local state persistence in the test runner controls.
     */
    function enableLocalState() {
        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowLocalState").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();
    }

    /**
     * Load DoenetML into the iframe runner, with optional requested variant.
     */
    function postDoenetML(doenetML, requestedVariantIndex) {
        cy.window().then(async (win) => {
            const message = { doenetML };
            if (requestedVariantIndex !== undefined) {
                message.requestedVariantIndex = requestedVariantIndex;
            }
            win.postMessage(message, "*");
        });
    }

    /**
     * Return the state variable object for `p`.
     */
    function getParsonsState() {
        return cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            return stateVariables[await win.resolvePath1("p")];
        });
    }

    /**
     * The variant's pile order (`blockOrder`): the page knows blocks only by
     * pile slot, so the tests translate the authored indices they speak in.
     */
    let blockOrder = null;

    /** The pile slot of the block written `blockIndex`-th. */
    function slotOf(blockIndex) {
        return blockOrder.indexOf(blockIndex) + 1;
    }

    /** The authored index of the block an element shows. */
    function authoredIndexOf(li) {
        return blockOrder[Number(li.dataset.slot) - 1];
    }

    /**
     * Wait until the parsons component exists and state variables are
     * available, and note the variant's pile order.
     */
    function waitForParsonsLoaded() {
        cy.get(parsonsSelector).should("exist");
        cy.waitUntil(() => getParsonsState());
        getParsonsState().then((parsons) => {
            blockOrder = parsons.stateValues.blockOrder;
        });
    }

    /**
     * The authored indices of the blocks shown in an area, top to bottom.
     */
    function blockOrderIn(areaSelector) {
        return cy
            .get(areaSelector)
            .then(($area) =>
                [...$area[0].querySelectorAll("li[data-slot]")].map(
                    authoredIndexOf,
                ),
            );
    }

    /**
     * Assert the block order in an area, by authored index, retrying until
     * the worker's reply has rendered (a reorder changes no length, only the
     * order).
     */
    function assertAreaOrder(areaSelector, expected) {
        cy.get(areaSelector).should(($area) => {
            const order = [...$area[0].querySelectorAll("li[data-slot]")].map(
                authoredIndexOf,
            );
            expect(order).eqls(expected);
        });
    }

    /** The list item of the block written `blockIndex`-th, within `scope`. */
    function blockItem(scope, blockIndex) {
        return cy.then(() =>
            cy.get(`${scope} li[data-slot="${slotOf(blockIndex)}"]`),
        );
    }

    /** Assert that focus is on the block written `blockIndex`-th. */
    function assertFocusedBlock(blockIndex) {
        cy.focused().should(($el) => {
            expect($el[0].dataset.slot).to.exist;
            expect(authoredIndexOf($el[0])).eq(blockIndex);
        });
    }

    function assertSolutionOrder(expected) {
        assertAreaOrder(solutionSelector, expected);
    }

    function assertUnusedOrder(expected) {
        assertAreaOrder(unusedSelector, expected);
    }

    function blockButton(areaSelector, blockIndex, testId) {
        return cy.then(() =>
            cy.get(
                `${areaSelector} [data-slot="${slotOf(blockIndex)}"] [data-test="${testId}"]`,
            ),
        );
    }

    function submitAndAssert({ credit, buttonText }) {
        cy.get(buttonSelector).click();
        cy.get(creditSelector).should("have.text", `${credit}`);
        cy.get(buttonSelector).should("contain.text", buttonText);
    }

    /**
     * Drag a block by pointer from its center to a point inside the target
     * area, near its bottom so it lands last.
     */
    function dragBlockToArea(blockIndex, targetSelector) {
        blockItem(parsonsSelector, blockIndex).then(($li) => {
            const from = $li[0].getBoundingClientRect();
            cy.get(targetSelector).then(($area) => {
                const to = $area[0].getBoundingClientRect();
                const startX = from.left + from.width / 2;
                const startY = from.top + from.height / 2;
                const endX = to.left + to.width / 2;
                const endY = to.bottom - 8;
                const pointer = {
                    pointerId: 1,
                    pointerType: "mouse",
                    isPrimary: true,
                    button: 0,
                };
                cy.wrap($li)
                    .trigger("pointerdown", {
                        ...pointer,
                        clientX: startX,
                        clientY: startY,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: startX + 6,
                        clientY: startY + 6,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: endX,
                        clientY: endY,
                    })
                    .trigger("pointerup", {
                        ...pointer,
                        clientX: endX,
                        clientY: endY,
                    });
            });
        });
    }

    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("renders the statement in the solution and the shuffled blocks unused", () => {
        postDoenetML(createParsonsDoenetML(), 1);
        waitForParsonsLoaded();

        cy.get(`${solutionSelector} [data-test="parsons-statement"]`).should(
            "contain.text",
            "Start here",
        );
        cy.get(`${solutionSelector} li[data-slot]`).should("have.length", 0);
        cy.get(`${unusedSelector} li[data-slot]`).should("have.length", 4);

        getParsonsState().then((parsons) => {
            const blockOrder = parsons.stateValues.blockOrder;
            expect([...blockOrder].sort()).eqls([1, 2, 3, 4]);
            assertUnusedOrder(blockOrder);
        });

        // the group is named by its label
        cy.get(parsonsSelector).should("have.attr", "role", "group");
        cy.get(parsonsSelector).should(
            "have.attr",
            "aria-labelledby",
            "p-label",
        );
    });

    it("buttons build, order, and check the solution", () => {
        postDoenetML(createParsonsDoenetML(), 1);
        waitForParsonsLoaded();

        // move the correct blocks in, deliberately out of order
        for (const blockIndex of [2, 1, 3]) {
            blockButton(
                unusedSelector,
                blockIndex,
                "parsons-move-to-solution",
            ).click();
            blockItem(solutionSelector, blockIndex).should("exist");
        }
        assertSolutionOrder([2, 1, 3]);
        cy.get(liveSelector).should(
            "contain.text",
            "Moved to the solution, position 3 of 3.",
        );

        // focus lands on the block just moved
        assertFocusedBlock(3);

        // out of order earns nothing
        submitAndAssert({ credit: 0, buttonText: "Incorrect" });

        // fix the order
        blockButton(solutionSelector, 1, "parsons-move-up").click();
        assertSolutionOrder([1, 2, 3]);
        cy.get(liveSelector).should(
            "contain.text",
            "Moved to position 1 of 3.",
        );

        // the top block cannot move up, the bottom one cannot move down
        blockButton(solutionSelector, 1, "parsons-move-up").should(
            "be.disabled",
        );
        blockButton(solutionSelector, 3, "parsons-move-down").should(
            "be.disabled",
        );

        submitAndAssert({ credit: 1, buttonText: "Correct" });

        getParsonsState().then((parsons) => {
            expect(parsons.stateValues.currentResponses).eqls([1, 2, 3]);
            expect(parsons.stateValues.submittedResponses).eqls([1, 2, 3]);
        });

        // removing a block clears the verdict
        blockButton(solutionSelector, 2, "parsons-move-to-unused").click();
        assertSolutionOrder([1, 3]);
        cy.get(liveSelector).should(
            "contain.text",
            "Moved to the unused blocks.",
        );
        cy.get(buttonSelector).should("contain.text", "Check Work");
    });

    it("keyboard shortcuts on a focused block", () => {
        postDoenetML(createParsonsDoenetML(`shuffleOrder="false"`), 1);
        waitForParsonsLoaded();

        // Each block is described with these keys
        blockItem(unusedSelector, 3).should(
            "have.attr",
            "aria-describedby",
            "p-instructions",
        );

        // Space and Enter move a block between the areas
        blockItem(unusedSelector, 3).focus().type(" ");
        assertSolutionOrder([3]);
        blockItem(unusedSelector, 1).focus().type("{enter}");
        assertSolutionOrder([3, 1]);

        // Alt with an arrow reorders within the solution
        blockItem(solutionSelector, 1).focus().type("{alt}{upArrow}");
        assertSolutionOrder([1, 3]);
        blockItem(solutionSelector, 1).focus().type("{alt}{downArrow}");
        assertSolutionOrder([3, 1]);

        // Enter on a solution block sends it back
        blockItem(solutionSelector, 3).focus().type("{enter}");
        assertSolutionOrder([1]);
        assertUnusedOrder([2, 3, 4]);
    });

    it("arrow keys move focus and Escape abandons a drag", () => {
        postDoenetML(createParsonsDoenetML(`shuffleOrder="false"`), 1);
        waitForParsonsLoaded();

        // the arrows alone walk the list and stop at its ends
        blockItem(unusedSelector, 2).focus().type("{downArrow}");
        assertFocusedBlock(3);
        cy.focused().type("{upArrow}{upArrow}");
        assertFocusedBlock(1);
        cy.focused().type("{upArrow}");
        assertFocusedBlock(1);

        // a drag in progress shows the drop indicator; Escape abandons it
        blockItem(unusedSelector, 1).then(($li) => {
            const from = $li[0].getBoundingClientRect();
            cy.get(solutionSelector).then(($area) => {
                const to = $area[0].getBoundingClientRect();
                const pointer = {
                    pointerId: 1,
                    pointerType: "mouse",
                    isPrimary: true,
                    button: 0,
                };
                cy.wrap($li)
                    .trigger("pointerdown", {
                        ...pointer,
                        clientX: from.left + from.width / 2,
                        clientY: from.top + from.height / 2,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: to.left + to.width / 2,
                        clientY: to.bottom - 8,
                    });
            });
        });
        cy.get(
            `${parsonsSelector} [data-test="parsons-drop-indicator"]`,
        ).should("exist");
        cy.get("body").type("{esc}");
        cy.get(
            `${parsonsSelector} [data-test="parsons-drop-indicator"]`,
        ).should("not.exist");
        blockItem(unusedSelector, 1).trigger("pointerup", {
            pointerId: 1,
            pointerType: "mouse",
            isPrimary: true,
            button: 0,
        });
        assertSolutionOrder([]);
        assertUnusedOrder([1, 2, 3, 4]);
    });

    it("pointer drag moves blocks between the areas", () => {
        postDoenetML(createParsonsDoenetML(`shuffleOrder="false"`), 1);
        waitForParsonsLoaded();

        dragBlockToArea(2, solutionSelector);
        assertSolutionOrder([2]);
        dragBlockToArea(1, solutionSelector);
        assertSolutionOrder([2, 1]);

        getParsonsState().then((parsons) => {
            expect(parsons.stateValues.currentResponses).eqls([2, 1]);
        });

        // reorder within the solution: drag the bottom block above the top one
        blockItem(solutionSelector, 1).then(($li) => {
            const from = $li[0].getBoundingClientRect();
            blockItem(solutionSelector, 2).then(($top) => {
                const to = $top[0].getBoundingClientRect();
                const pointer = {
                    pointerId: 1,
                    pointerType: "mouse",
                    isPrimary: true,
                    button: 0,
                };
                cy.wrap($li)
                    .trigger("pointerdown", {
                        ...pointer,
                        clientX: from.left + from.width / 2,
                        clientY: from.top + from.height / 2,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: from.left + from.width / 2,
                        clientY: from.top + from.height / 2 - 6,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: to.left + to.width / 2,
                        clientY: to.top + 2,
                    });
                cy.get(
                    `${parsonsSelector} [data-test="parsons-drop-indicator"]`,
                ).should("exist");
                cy.wrap($li).trigger("pointerup", {
                    ...pointer,
                    clientX: to.left + to.width / 2,
                    clientY: to.top + 2,
                });
            });
        });
        assertSolutionOrder([1, 2]);

        dragBlockToArea(2, unusedSelector);
        assertSolutionOrder([1]);
        assertUnusedOrder([2, 3, 4]);
    });

    it("different variants shuffle differently", () => {
        const doenetML = createParsonsDoenetML();
        const ordersSeen = [];

        for (const requestedVariantIndex of [1, 2, 3]) {
            postDoenetML(doenetML, requestedVariantIndex);
            waitForParsonsLoaded();
            blockOrderIn(unusedSelector).then((order) => {
                ordersSeen.push(order.join(","));
            });
            cy.reload();
        }

        cy.then(() => {
            expect(new Set(ordersSeen).size).to.be.greaterThan(1);
        });
    });

    it("the markup does not give away the order the blocks were written in", () => {
        // Unnamed blocks with markup inside, so every element has an id.
        const doenetML = `
<parsons name="p">
    <label>Order the steps</label>
    <block><p>first</p></block>
    <block><p>second <m>x</m></p></block>
    <block>third</block>
    <block isDistractor><p>wrong</p></block>
</parsons>
`;
        for (const requestedVariantIndex of [1, 2, 3]) {
            postDoenetML(doenetML, requestedVariantIndex);
            waitForParsonsLoaded();

            cy.get(unusedSelector).should(($area) => {
                const items = [...$area[0].querySelectorAll("li")];
                expect(items.length).eq(4);
                // the pile is numbered in the order it is shown
                expect(items.map((li) => li.dataset.slot)).eqls([
                    "1",
                    "2",
                    "3",
                    "4",
                ]);
            });
            cy.get(parsonsSelector).should(($p) => {
                const root = $p[0];
                expect(root.querySelectorAll("[data-block-index]").length).eq(
                    0,
                );
                // ids inside the blocks are random, not counting up in
                // document order
                const ids = [
                    ...root.querySelectorAll(".parsons-block-content [id]"),
                ].map((el) => el.id);
                expect(ids.length).to.be.greaterThan(4);
                for (const id of ids) {
                    expect(id).not.to.match(/_id_\d+$/);
                    expect(id).to.match(/_oid_[0-9a-f]{12}$/);
                }
            });

            // moving the first block shown puts that block in the solution
            cy.get(
                `${unusedSelector} li[data-slot="1"] [data-test="parsons-move-to-solution"]`,
            ).click();
            cy.get(`${solutionSelector} li[data-slot="1"]`).should("exist");
            getParsonsState().then((parsons) => {
                expect(parsons.stateValues.solutionIndices).eqls([
                    parsons.stateValues.blockOrder[0],
                ]);
            });
            cy.reload();
        }
    });

    it("the markup of an input inside math does not give away the order either", () => {
        postDoenetML(`
<parsons name="p">
    <label>Fill in and order the steps</label>
    <block><m>x = <mathInput/></m></block>
    <block><m>y = <mathInput/> + <mathInput/></m></block>
    <block><m>z = <mathInput/></m></block>
</parsons>
`);
        waitForParsonsLoaded();
        cy.get(parsonsSelector).should(($p) => {
            const ids = [
                ...$p[0].querySelectorAll(
                    "[id*='_mathSlot_'], [id*='_mathBaseline_']",
                ),
            ].map((el) => el.id);
            // at least a slot for each of the four inputs
            expect(ids.filter((id) => id.includes("_mathSlot_")).length).gte(4);
            // numbered within their own math, not counting up through the
            // document in the order it was written
            for (const id of ids) {
                expect(id).to.match(
                    /_oid_[0-9a-f]{12}_math(Slot|Baseline)_[12]$/,
                );
            }
        });
    });

    it("maintains the arrangement while reloading with local state", () => {
        const doenetML = createParsonsDoenetML();
        let originalOrder;

        enableLocalState();
        postDoenetML(doenetML, 1);
        waitForParsonsLoaded();

        blockOrderIn(unusedSelector).then((order) => {
            originalOrder = order;
        });

        for (const blockIndex of [1, 2]) {
            blockButton(
                unusedSelector,
                blockIndex,
                "parsons-move-to-solution",
            ).click();
        }
        assertSolutionOrder([1, 2]);
        submitAndAssert({ credit: 0, buttonText: "Incorrect" });

        cy.wait(2000); // wait for debounce before reloading
        cy.reload();
        postDoenetML(doenetML);
        waitForParsonsLoaded();

        assertSolutionOrder([1, 2]);
        cy.then(() => {
            assertUnusedOrder(originalOrder.filter((i) => i !== 1 && i !== 2));
        });
        cy.get(buttonSelector).should("contain.text", "Incorrect");

        blockButton(unusedSelector, 3, "parsons-move-to-solution").click();
        submitAndAssert({ credit: 1, buttonText: "Correct" });
    });

    it("the response count button is keyed by the submitted event's name", () => {
        // An unnamed parsons's DOM id is its index; its `submitted` event
        // names it by its state id. The count must be read by the latter.
        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowSaveEvents").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();

        const counts = {};
        const doenetML = `
<parsons shuffleOrder="false">
    <label>Unnamed</label>
    <block><p>one</p></block>
</parsons>
<parsons name="p2" shuffleOrder="false">
    <label>Named</label>
    <block><p>two</p></block>
    <block><p>three</p></block>
</parsons>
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
            win.postMessage({ doenetML }, "*");
        });

        const roots = () => cy.get('.doenet-viewer [data-test="parsons-root"]');
        // Move one more block into the solution, then check work.
        function moveAndSubmit(n, numInSolution) {
            roots()
                .eq(n)
                .find(
                    '[data-test="parsons-unused"] [data-test="parsons-move-to-solution"]',
                )
                .first()
                .click();
            roots()
                .eq(n)
                .find('[data-test="parsons-solution"] li[data-slot]')
                .should("have.length", numInSolution);
            roots().eq(n).find('[id$="_button"]').click();
        }

        // one submission of the unnamed parsons, two of p2
        moveAndSubmit(0, 1);
        moveAndSubmit(1, 1);
        moveAndSubmit(1, 2);
        cy.wrap(counts).should((c) => {
            expect(Object.values(c).sort()).deep.equal([1, 2]);
            expect(c.p2).eq(2);
        });

        cy.reload();
        cy.window().then((win) => {
            win.postMessage({ doenetML, answerResponseCounts: counts }, "*");
        });
        roots().eq(0).find(".answer-response-button").should("have.text", "1");
        cy.get("#p2 .answer-response-button").should("have.text", "2");
    });

    it("disableAfterCorrect freezes the blocks", () => {
        postDoenetML(createParsonsDoenetML(`disableAfterCorrect`), 1);
        waitForParsonsLoaded();

        for (const blockIndex of [1, 2, 3]) {
            blockButton(
                unusedSelector,
                blockIndex,
                "parsons-move-to-solution",
            ).click();
        }
        submitAndAssert({ credit: 1, buttonText: "Correct" });

        cy.get(`${parsonsSelector} [data-test="parsons-move-to-unused"]`).each(
            ($button) => {
                cy.wrap($button).should("be.disabled");
            },
        );
        blockButton(unusedSelector, 4, "parsons-move-to-solution").should(
            "be.disabled",
        );

        dragBlockToArea(4, solutionSelector);
        assertSolutionOrder([1, 2, 3]);
        cy.get(buttonSelector).should("contain.text", "Correct");
    });

    it("areas sit side by side when wide and stack when narrow", () => {
        postDoenetML(createParsonsDoenetML(), 1);
        waitForParsonsLoaded();

        cy.viewport(900, 800);
        cy.get(solutionSelector).then(($solution) => {
            cy.get(unusedSelector).then(($unused) => {
                const a = $solution[0].getBoundingClientRect();
                const b = $unused[0].getBoundingClientRect();
                expect(a.top).eq(b.top);
                expect(a.left).not.eq(b.left);
            });
        });

        cy.viewport(375, 800);
        cy.get(solutionSelector).then(($solution) => {
            cy.get(unusedSelector).then(($unused) => {
                const a = $solution[0].getBoundingClientRect();
                const b = $unused[0].getBoundingClientRect();
                expect(b.top).greaterThan(a.bottom - 1);
            });
        });
    });

    /**
     * A problem that grades indentation, written in order, with a
     * distractor: `maxIndent` defaults to 3.
     */
    const indentDoenetML = `
<parsons name="p" indentation shuffleOrder="false">
    <label>Return 1 for a true x</label>
    <block>def f(x):</block>
    <block indent="1">if x:</block>
    <block indent="2">return 1</block>
    <block indent="1">return 0</block>
    <block isDistractor>return x</block>
</parsons>

<p>Credit achieved: <number extend="$_document1.creditAchieved" name="ca" /></p>
`;

    const indentLevels = { 1: 0, 2: 1, 3: 2, 4: 1 };

    /** Assert the level the block written `blockIndex`-th is shown at. */
    function assertLevel(blockIndex, level) {
        blockItem(solutionSelector, blockIndex).should(
            "have.attr",
            "data-level",
            `${level}`,
        );
    }

    /**
     * Record, on the window, whether the last Alt with the left or right
     * arrow had its default prevented by the time it reached the window.
     */
    function watchAltArrows() {
        cy.window().then((win) => {
            win.__altArrowPrevented = [];
            win.addEventListener("keydown", (e) => {
                if (
                    e.altKey &&
                    (e.key === "ArrowLeft" || e.key === "ArrowRight")
                ) {
                    win.__altArrowPrevented.push(e.defaultPrevented);
                }
            });
        });
    }

    function assertAltArrowsPrevented(count) {
        cy.window().should((win) => {
            expect(win.__altArrowPrevented).eqls(Array(count).fill(true));
        });
    }

    it("indentation: a keyboard-only solve", () => {
        postDoenetML(indentDoenetML, 1);
        waitForParsonsLoaded();
        cy.get(`${solutionSelector} [data-test="parsons-indent"]`).should(
            "not.exist",
        );

        // Enter moves each block into the solution, where it arrives at
        // level 0, whatever level it belongs at.
        for (const blockIndex of [1, 2, 3, 4]) {
            blockItem(unusedSelector, blockIndex).focus().type("{enter}");
            assertFocusedBlock(blockIndex);
            assertLevel(blockIndex, 0);
        }
        assertSolutionOrder([1, 2, 3, 4]);
        cy.get(creditSelector).should("have.text", "0");

        // Alt with the right arrow indents the focused block, one level a
        // press, and focus stays on it.
        for (const blockIndex of [2, 3, 4]) {
            for (let i = 0; i < indentLevels[blockIndex]; i++) {
                blockItem(solutionSelector, blockIndex)
                    .focus()
                    .type("{alt}{rightArrow}");
                assertLevel(blockIndex, i + 1);
                cy.get(liveSelector).should(
                    "have.text",
                    `Indented to level ${i + 1}.`,
                );
                assertFocusedBlock(blockIndex);
            }
        }

        // A level is part of the block's description.
        blockItem(solutionSelector, 3).then(($li) => {
            const ids = $li[0].getAttribute("aria-describedby").split(" ");
            const description = ids
                .map((idRef) => $li[0].ownerDocument.getElementById(idRef))
                .map((el) => el.textContent)
                .join(" ");
            expect(description).contains("Step 3 of 4, indent level 2.");
            expect(description).contains("left or right arrow");
        });

        // Alt with the left arrow outdents, and stops at level 0.
        blockItem(solutionSelector, 1).focus().type("{alt}{leftArrow}");
        assertLevel(1, 0);
        blockItem(solutionSelector, 4).focus().type("{alt}{rightArrow}");
        assertLevel(4, 2);
        blockItem(solutionSelector, 4).focus().type("{alt}{leftArrow}");
        assertLevel(4, 1);

        // Cypress does not turn a typed Enter on a button into a click, so
        // the check-work button, an ordinary button, is clicked.
        submitAndAssert({ credit: 1, buttonText: "Correct" });
    });

    it("indentation: Alt with the left or right arrow never leaves the page", () => {
        postDoenetML(indentDoenetML, 1);
        waitForParsonsLoaded();
        watchAltArrows();
        cy.url().then((url) => {
            blockButton(unusedSelector, 1, "parsons-move-to-solution").click();
            assertSolutionOrder([1]);

            // on a pile block, on a button, on a solution block at level 0,
            // and on one at the deepest level
            blockItem(unusedSelector, 2).focus().type("{alt}{leftArrow}");
            blockButton(unusedSelector, 2, "parsons-move-to-solution")
                .focus()
                .type("{alt}{leftArrow}");
            blockButton(solutionSelector, 1, "parsons-indent")
                .focus()
                .type("{alt}{rightArrow}");
            blockItem(solutionSelector, 1).focus().type("{alt}{leftArrow}");
            assertLevel(1, 0);
            for (const level of [1, 2, 3, 3]) {
                blockItem(solutionSelector, 1)
                    .focus()
                    .type("{alt}{rightArrow}");
                assertLevel(1, level);
            }
            assertAltArrowsPrevented(8);
            cy.url().should("eq", url);
        });
    });

    it("indentation: Alt arrows are kept from the browser when disabled", () => {
        postDoenetML(
            indentDoenetML.replace(
                "indentation shuffleOrder",
                "indentation disabled shuffleOrder",
            ),
            1,
        );
        waitForParsonsLoaded();
        watchAltArrows();
        cy.url().then((url) => {
            blockItem(unusedSelector, 1).focus().type("{alt}{leftArrow}");
            blockItem(unusedSelector, 1).focus().type("{alt}{rightArrow}");
            assertAltArrowsPrevented(2);
            cy.url().should("eq", url);
        });
    });

    it("indentation: the Indent and Outdent buttons", () => {
        postDoenetML(indentDoenetML, 1);
        waitForParsonsLoaded();
        blockButton(unusedSelector, 2, "parsons-move-to-solution").click();
        assertLevel(2, 0);

        blockButton(solutionSelector, 2, "parsons-outdent").should(
            "be.disabled",
        );
        for (const level of [1, 2, 3]) {
            blockButton(solutionSelector, 2, "parsons-indent").click();
            assertLevel(2, level);
            cy.get(liveSelector).should(
                "have.text",
                `Indented to level ${level}.`,
            );
        }
        // At the deepest level the button is disabled, and focus, which it
        // held, goes to its block.
        blockButton(solutionSelector, 2, "parsons-indent").should(
            "be.disabled",
        );
        assertFocusedBlock(2);
        blockButton(solutionSelector, 2, "parsons-outdent").click();
        assertLevel(2, 2);

        // Each button is at least 24 by 24 px.
        for (const testId of ["parsons-indent", "parsons-outdent"]) {
            blockButton(solutionSelector, 2, testId).should(($b) => {
                const r = $b[0].getBoundingClientRect();
                expect(r.width).gte(24);
                expect(r.height).gte(24);
            });
        }

        // Back in the pile, the block loses its level.
        blockButton(solutionSelector, 2, "parsons-move-to-unused").click();
        blockButton(unusedSelector, 2, "parsons-move-to-solution").click();
        assertLevel(2, 0);
    });

    it("indentation: a level change the problem refused does not move focus later", () => {
        postDoenetML(
            `
<boolean name="off">false</boolean>
<parsons name="p" indentation shuffleOrder="false" disabled="$off">
    <label>Return 1 for a true x</label>
    <block>def f(x):</block>
    <block indent="1">if x:</block>
    <block indent="2">return 1</block>
</parsons>
<p>
    <updateValue name="disable" target="$off" newValue="true" type="boolean"><label>Disable</label></updateValue>
    <updateValue name="enable" target="$off" newValue="false" type="boolean"><label>Enable</label></updateValue>
    <updateValue name="lower" target="$p.maxIndent" newValue="1"><label>Lower the deepest level</label></updateValue>
</p>
`,
            1,
        );
        waitForParsonsLoaded();
        blockButton(unusedSelector, 2, "parsons-move-to-solution").click();
        blockButton(solutionSelector, 2, "parsons-indent").click();
        blockButton(solutionSelector, 2, "parsons-indent").click();
        assertLevel(2, 2);

        // Outdent pressed in the same moment the problem is disabled: the
        // page still showed the button enabled, the problem refuses the
        // change. (Native clicks, so neither press moves focus.)
        cy.get("#disable_button").then(($disable) => {
            blockButton(solutionSelector, 2, "parsons-outdent").then(
                ($outdent) => {
                    $disable[0].click();
                    $outdent[0].click();
                },
            );
        });
        blockButton(solutionSelector, 2, "parsons-outdent").should(
            "be.disabled",
        );
        assertLevel(2, 2);
        cy.get("#enable_button").then(($b) => $b[0].click());
        blockButton(solutionSelector, 2, "parsons-outdent").should(
            "not.be.disabled",
        );

        // With focus on nothing, a later level change made elsewhere (here
        // the deepest level lowered to 1) leaves focus where it is.
        cy.document().then((doc) => {
            doc.activeElement?.blur();
        });
        cy.document().should((doc) => {
            expect(doc.activeElement).eq(doc.body);
        });
        cy.get("#lower_button").then(($b) => $b[0].click());
        assertLevel(2, 1);
        cy.wait(200);
        cy.document().should((doc) => {
            expect(doc.activeElement).eq(doc.body);
        });
    });

    it("indentation: levels are kept while reloading with local state", () => {
        enableLocalState();
        postDoenetML(indentDoenetML, 1);
        waitForParsonsLoaded();

        for (const blockIndex of [1, 2, 3]) {
            blockButton(
                unusedSelector,
                blockIndex,
                "parsons-move-to-solution",
            ).click();
        }
        blockButton(solutionSelector, 2, "parsons-indent").click();
        assertLevel(2, 1);
        blockButton(solutionSelector, 3, "parsons-indent").click();
        assertLevel(3, 1);
        blockButton(solutionSelector, 3, "parsons-indent").click();
        assertLevel(3, 2);

        cy.wait(2000); // wait for debounce before reloading
        cy.reload();
        postDoenetML(indentDoenetML);
        waitForParsonsLoaded();

        assertSolutionOrder([1, 2, 3]);
        assertLevel(1, 0);
        assertLevel(2, 1);
        assertLevel(3, 2);

        blockButton(unusedSelector, 4, "parsons-move-to-solution").click();
        blockButton(solutionSelector, 4, "parsons-indent").click();
        submitAndAssert({ credit: 1, buttonText: "Correct" });
    });

    it("indentation: reflows at 320 px, with the level on a badge", () => {
        cy.viewport(320, 640);
        postDoenetML(indentDoenetML, 1);
        waitForParsonsLoaded();
        for (const blockIndex of [1, 2, 3]) {
            blockButton(
                unusedSelector,
                blockIndex,
                "parsons-move-to-solution",
            ).click();
        }
        for (const level of [1, 2, 3]) {
            blockButton(solutionSelector, 3, "parsons-indent").click();
            assertLevel(3, level);
        }

        blockItem(solutionSelector, 3)
            .find('[data-test="parsons-level-badge"]')
            .should("be.visible")
            .and("have.text", "L3");
        blockItem(solutionSelector, 1)
            .find('[data-test="parsons-level-badge"]')
            .should("not.exist");

        // Nothing scrolls sideways, and the deepest block keeps its buttons
        // inside the solution area.
        cy.document().should((doc) => {
            expect(doc.documentElement.scrollWidth).lte(
                doc.documentElement.clientWidth,
            );
        });
        cy.get(solutionSelector).then(($area) => {
            const area = $area[0].getBoundingClientRect();
            blockButton(solutionSelector, 3, "parsons-move-to-unused").should(
                ($b) => {
                    const r = $b[0].getBoundingClientRect();
                    expect(r.right).lte(area.right);
                    expect(r.width).gte(24);
                },
            );
        });
    });

    it("indentation: a drag sets the level by its horizontal position", () => {
        postDoenetML(indentDoenetML, 1);
        waitForParsonsLoaded();
        blockButton(unusedSelector, 1, "parsons-move-to-solution").click();
        blockButton(unusedSelector, 2, "parsons-move-to-solution").click();
        assertSolutionOrder([1, 2]);

        // Drag block 2 a little down and two steps to the right.
        blockItem(solutionSelector, 2).then(($li) => {
            const from = $li[0].getBoundingClientRect();
            const step = $li[0].ownerDocument
                .querySelector(".parsons-level-step")
                .getBoundingClientRect().width;
            const startX = from.left + from.width / 2;
            const startY = from.top + from.height / 2;
            const pointer = {
                pointerId: 1,
                pointerType: "mouse",
                isPrimary: true,
                button: 0,
            };
            cy.wrap($li)
                .trigger("pointerdown", {
                    ...pointer,
                    clientX: startX,
                    clientY: startY,
                })
                .trigger("pointermove", {
                    ...pointer,
                    clientX: startX + 6,
                    clientY: startY + 2,
                })
                .trigger("pointermove", {
                    ...pointer,
                    clientX: startX + 2 * step,
                    clientY: startY + 2,
                })
                .trigger("pointerup", {
                    ...pointer,
                    clientX: startX + 2 * step,
                    clientY: startY + 2,
                });
        });
        assertSolutionOrder([1, 2]);
        assertLevel(2, 2);
        cy.get(liveSelector).should("have.text", "Indented to level 2.");
    });

    it("indentation: in a right-to-left document, a straight reorder drag keeps the level and a drag toward the start indents", () => {
        postDoenetML(`<document lang="ar">${indentDoenetML}</document>`, 1);
        waitForParsonsLoaded();
        cy.get(solutionSelector).should(($el) => {
            const view = $el[0].ownerDocument.defaultView;
            expect(view.getComputedStyle($el[0]).direction).eq("rtl");
        });
        blockButton(unusedSelector, 1, "parsons-move-to-solution").click();
        blockButton(unusedSelector, 2, "parsons-move-to-solution").click();
        blockButton(solutionSelector, 2, "parsons-indent").click();
        assertLevel(2, 1);

        /** Drag block `blockIndex` of the solution by (dx, dy). */
        function dragBy(blockIndex, dx, dy) {
            blockItem(solutionSelector, blockIndex).then(($li) => {
                const from = $li[0].getBoundingClientRect();
                const startX = from.left + from.width / 2;
                const startY = from.top + from.height / 2;
                const pointer = {
                    pointerId: 1,
                    pointerType: "mouse",
                    isPrimary: true,
                    button: 0,
                };
                cy.wrap($li)
                    .trigger("pointerdown", {
                        ...pointer,
                        clientX: startX,
                        clientY: startY,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: startX + dx / 2,
                        clientY: startY + dy / 2 + 6,
                    })
                    .trigger("pointermove", {
                        ...pointer,
                        clientX: startX + dx,
                        clientY: startY + dy,
                    })
                    .trigger("pointerup", {
                        ...pointer,
                        clientX: startX + dx,
                        clientY: startY + dy,
                    });
            });
        }

        // Straight up, above block 1: the order changes, the level does not.
        blockItem(solutionSelector, 2).then(($li) => {
            dragBy(2, 0, -1.5 * $li[0].getBoundingClientRect().height);
        });
        assertSolutionOrder([2, 1]);
        assertLevel(2, 1);
        assertLevel(1, 0);

        // Indented blocks sit further from the start (the right) here, so a
        // drag of one step to the left indents.
        cy.get(".parsons-level-step").then(($step) => {
            dragBy(1, -$step[0].getBoundingClientRect().width, 2);
        });
        assertSolutionOrder([2, 1]);
        assertLevel(1, 1);
        assertLevel(2, 1);

        // The keys follow the same way: Alt with the left arrow indents.
        blockItem(solutionSelector, 1).focus().type("{alt}{leftArrow}");
        assertLevel(1, 2);
        blockItem(solutionSelector, 1).focus().type("{alt}{rightArrow}");
        assertLevel(1, 1);
    });

    /**
     * Visit the test page with the browser reporting `platform`, as
     * `navigator.userAgentData.platform` (or not at all, when `null`),
     * `navigator.platform` and, when given, `navigator.userAgent`.
     */
    function visitAs({ uaDataPlatform, platform, userAgent }) {
        cy.visit("/", {
            onBeforeLoad(win) {
                Object.defineProperty(win.navigator, "userAgentData", {
                    get: () =>
                        uaDataPlatform === null
                            ? undefined
                            : { platform: uaDataPlatform },
                });
                Object.defineProperty(win.navigator, "platform", {
                    get: () => platform,
                });
                if (userAgent !== undefined) {
                    Object.defineProperty(win.navigator, "userAgent", {
                        get: () => userAgent,
                    });
                }
            },
        });
    }

    /**
     * Press a key as the browser itself would (Chrome's DevTools protocol),
     * so a native button acts on it: `cy.type` does not turn Enter or Space
     * on a button into a click.
     */
    function pressKey(key) {
        const keys = {
            Enter: { code: "Enter", windowsVirtualKeyCode: 13, text: "\r" },
            Space: { code: "Space", windowsVirtualKeyCode: 32, text: " " },
        };
        const { code, windowsVirtualKeyCode, text } = keys[key];
        const keyName = key === "Space" ? " " : key;
        for (const type of ["keyDown", "keyUp"]) {
            cy.wrap(null).then(() =>
                Cypress.automation("remote:debugger:protocol", {
                    command: "Input.dispatchKeyEvent",
                    params: {
                        type,
                        key: keyName,
                        code,
                        windowsVirtualKeyCode,
                        ...(type === "keyDown" ? { text } : {}),
                    },
                }),
            );
        }
    }

    const toggleSelector = `${parsonsSelector} [data-test="parsons-shortcuts-toggle"]`;
    const shortcutsSelector = `${parsonsSelector} [data-test="parsons-shortcuts"]`;

    it("shortcuts name Option on Apple platforms and Alt elsewhere", () => {
        const cases = [
            { uaDataPlatform: "macOS", platform: "MacIntel", key: "Option" },
            // an iPad that reports itself as a Mac
            { uaDataPlatform: null, platform: "MacIntel", key: "Option" },
            { uaDataPlatform: null, platform: "iPhone", key: "Option" },
            // neither platform given: the user agent decides
            {
                uaDataPlatform: null,
                platform: "",
                userAgent:
                    "Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X) AppleWebKit/605.1.15",
                key: "Option",
            },
            { uaDataPlatform: "Windows", platform: "Win32", key: "Alt" },
            { uaDataPlatform: "Linux", platform: "Linux x86_64", key: "Alt" },
            { uaDataPlatform: "Android", platform: "Linux armv8l", key: "Alt" },
        ];
        for (const { key, ...platform } of cases) {
            visitAs(platform);
            postDoenetML(createParsonsDoenetML(), 1);
            waitForParsonsLoaded();
            cy.get("#p-instructions").should(
                "contain.text",
                `Hold ${key} and press the up or down arrow`,
            );
            cy.get(toggleSelector).click();
            cy.get(shortcutsSelector)
                .should("be.visible")
                .and("contain.text", `${key}+Up or ${key}+Down`);
        }
    });

    it("the keyboard shortcuts open and close, by click and by keyboard", () => {
        postDoenetML(createParsonsDoenetML(), 1);
        waitForParsonsLoaded();

        // Closed at first.
        cy.get(toggleSelector)
            .should("have.attr", "aria-expanded", "false")
            .and("have.attr", "aria-controls", "p-shortcuts")
            .and("contain.text", "Keyboard shortcuts");
        cy.get(shortcutsSelector).should("not.be.visible");

        // A click opens it, and another closes it.
        cy.get(toggleSelector).click();
        cy.get(toggleSelector).should("have.attr", "aria-expanded", "true");
        cy.get(shortcutsSelector)
            .should("be.visible")
            .find("li")
            .should("have.length", 2);
        cy.get(shortcutsSelector).should(
            "contain.text",
            "Enter or Space: move a block between the solution and the unused blocks",
        );
        cy.get(shortcutsSelector).should("not.contain.text", "indentation");
        cy.get(toggleSelector).click();
        cy.get(toggleSelector).should("have.attr", "aria-expanded", "false");
        cy.get(shortcutsSelector).should("not.be.visible");

        // From the keyboard: Enter and Space on the focused button.
        cy.get(toggleSelector).focus();
        pressKey("Enter");
        cy.get(toggleSelector).should("have.attr", "aria-expanded", "true");
        cy.get(shortcutsSelector).should("be.visible");
        cy.focused().should(
            "have.attr",
            "data-test",
            "parsons-shortcuts-toggle",
        );
        pressKey("Space");
        cy.get(toggleSelector).should("have.attr", "aria-expanded", "false");
        cy.get(shortcutsSelector).should("not.be.visible");

        // At least 24 px tall and wide.
        cy.get(toggleSelector).should(($b) => {
            const r = $b[0].getBoundingClientRect();
            expect(r.width).gte(24);
            expect(r.height).gte(24);
        });
    });

    it("the open keyboard shortcuts reflow at 320 px", () => {
        cy.viewport(320, 640);
        postDoenetML(createParsonsDoenetML(), 1);
        waitForParsonsLoaded();
        cy.get(toggleSelector).click();
        cy.get(shortcutsSelector).should(($ul) => {
            expect($ul[0].scrollWidth).lte($ul[0].clientWidth);
            const root = $ul[0]
                .closest(".parsons-root")
                .getBoundingClientRect();
            expect($ul[0].getBoundingClientRect().right).lte(root.right);
        });
        cy.document().should((doc) => {
            expect(doc.documentElement.scrollWidth).lte(
                doc.documentElement.clientWidth,
            );
        });
    });

    it("the keyboard shortcuts are not offered when the blocks cannot move", () => {
        postDoenetML(createParsonsDoenetML(`disabled`), 1);
        waitForParsonsLoaded();
        cy.get(toggleSelector).should("not.exist");
        // Nor are they read with each block.
        cy.get("#p-instructions").should("not.exist");
        cy.get(`${parsonsSelector} [data-test="parsons-block"]`)
            .should("have.length", 4)
            .each(($block) => {
                cy.wrap($block).should("not.have.attr", "aria-describedby");
            });
    });
    it("indentation: the shortcut list and the block instructions name the indent keys", () => {
        for (const [platform, key] of [
            [{ uaDataPlatform: "macOS", platform: "MacIntel" }, "Option"],
            [{ uaDataPlatform: "Windows", platform: "Win32" }, "Alt"],
        ]) {
            visitAs(platform);
            postDoenetML(indentDoenetML, 1);
            waitForParsonsLoaded();
            cy.get("#p-instructions").should(
                "contain.text",
                `Hold ${key} and press the up or down arrow to move it within the solution, or the left or right arrow to change its indentation.`,
            );
            cy.get(toggleSelector).click();
            cy.get(shortcutsSelector)
                .should("be.visible")
                .find("li")
                .should("have.length", 3);
            cy.get(shortcutsSelector).should(
                "contain.text",
                `${key}+Left or ${key}+Right: change a block's indentation in the solution`,
            );
        }
    });

    it("pressing a reorder button again from the keyboard repeats the move", () => {
        postDoenetML(createParsonsDoenetML(`shuffleOrder="false"`), 1);
        waitForParsonsLoaded();
        for (const blockIndex of [1, 2, 3]) {
            blockButton(
                unusedSelector,
                blockIndex,
                "parsons-move-to-solution",
            ).click();
        }
        assertSolutionOrder([1, 2, 3]);

        const assertFocusedButton = (blockIndex, testId) =>
            cy.focused().should(($el) => {
                expect($el[0].dataset.test).eq(testId);
                expect(authoredIndexOf($el[0].closest("li[data-slot]"))).eq(
                    blockIndex,
                );
            });

        // Enter on Move up, twice: two places up, focus kept on the button.
        blockButton(solutionSelector, 3, "parsons-move-up").focus();
        pressKey("Enter");
        assertSolutionOrder([1, 3, 2]);
        assertFocusedButton(3, "parsons-move-up");
        pressKey("Enter");
        assertSolutionOrder([3, 1, 2]);
        cy.get(liveSelector).should("contain.text", "position 1 of 3");

        // At the top Move up is disabled, so focus goes to Move down, and
        // one press too many moves the block back, never out of the solution.
        assertFocusedButton(3, "parsons-move-down");
        pressKey("Space");
        assertSolutionOrder([1, 3, 2]);
        assertFocusedButton(3, "parsons-move-down");
        pressKey("Space");
        assertSolutionOrder([1, 2, 3]);
        assertFocusedButton(3, "parsons-move-up");
        assertUnusedOrder([4]);

        // Remove from solution is gone once used, so focus goes to the block.
        blockButton(solutionSelector, 2, "parsons-move-to-unused").focus();
        pressKey("Enter");
        assertSolutionOrder([1, 3]);
        assertFocusedBlock(2);
    });

    /**
     * Code lines too long to sit beside the buttons, and one too long for
     * the block at all at 320 px.
     */
    const codeParsons = `
<parsons name="p" shuffleOrder="false">
    <label>Order the code</label>
    <block><pre>def f(sequence):</pre></block>
    <block><pre>    for index, value in enumerate(sequence):</pre></block>
    <block><pre>            total = total + number</pre></block>
    <block><p>a short line beside its buttons</p></block>
</parsons>
`;

    /**
     * In every block, the visible content and the buttons do not overlap,
     * the content fits inside the block, and content wider than its box
     * can be scrolled to from the keyboard.
     */
    function assertContentClearOfButtons() {
        cy.get(`${parsonsSelector} li[data-slot]`).should(($items) => {
            expect($items.length).eq(4);
            for (const li of $items) {
                const content = li.querySelector(".parsons-block-content");
                const controls = li.querySelector(".parsons-block-controls");
                const c = content.getBoundingClientRect();
                const b = controls.getBoundingClientRect();
                const overlapX =
                    Math.min(c.right, b.right) - Math.max(c.left, b.left);
                const overlapY =
                    Math.min(c.bottom, b.bottom) - Math.max(c.top, b.top);
                expect(
                    overlapX <= 0 || overlapY <= 0,
                    `content clear of buttons: ${li.textContent}`,
                ).to.be.true;
                const box = li.getBoundingClientRect();
                expect(c.right).lte(box.right + 0.5);
                // The text stays inside the content box: either nothing
                // overflows it, or the box clips what does (and scrolls).
                if (
                    content.ownerDocument.defaultView.getComputedStyle(content)
                        .overflowX === "visible"
                ) {
                    expect(
                        content.scrollWidth,
                        `text inside its box: ${li.textContent}`,
                    ).lte(content.clientWidth + 1);
                }
                if (content.scrollWidth > content.clientWidth + 1) {
                    expect(content.getAttribute("tabindex")).eq("0");
                    // a stop a screen reader can name
                    expect(content.getAttribute("role")).eq("group");
                    expect(content.getAttribute("aria-label")).eq(
                        "Block content, scrolls sideways",
                    );
                } else {
                    expect(content.hasAttribute("tabindex")).to.be.false;
                    expect(content.hasAttribute("role")).to.be.false;
                    expect(content.hasAttribute("aria-label")).to.be.false;
                }
            }
        });
        cy.document().should((doc) => {
            expect(doc.documentElement.scrollWidth).lte(
                doc.documentElement.clientWidth,
            );
        });
    }

    for (const width of [1280, 700, 320]) {
        it(`code that cannot wrap is never under the buttons, at ${width} px`, () => {
            cy.viewport(width, 900);
            postDoenetML(codeParsons, 1);
            waitForParsonsLoaded();
            assertContentClearOfButtons();
            for (const blockIndex of [1, 2, 3, 4]) {
                blockButton(
                    unusedSelector,
                    blockIndex,
                    "parsons-move-to-solution",
                ).click();
            }
            assertSolutionOrder([1, 2, 3, 4]);
            assertContentClearOfButtons();
            // A line with room beside them keeps its buttons on its line.
            blockItem(solutionSelector, 4).then(($li) => {
                const content = $li[0]
                    .querySelector(".parsons-block-content")
                    .getBoundingClientRect();
                const controls = $li[0]
                    .querySelector(".parsons-block-controls")
                    .getBoundingClientRect();
                expect(controls.top).lt(content.bottom);
            });
        });
    }
});

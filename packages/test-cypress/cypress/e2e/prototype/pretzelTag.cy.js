/**
 * `tagSpecific/pretzel.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352); an input an answer
 * makes for itself is found inside its answer (`#answer1 textarea`,
 * `#answer1 button.check-work`), where the original built `#_id_<idx>` from
 * state variables. A button's verdict is read from its class. The problem order the
 * original read from state variables is checked through the statements the page
 * draws, and `$_document1` is read as `$doc` on a named `<document>`.
 */
import { setRunnerFlag } from "./prototype";

describe("Prototype Pretzel Tag Tests", { tags: ["@group3"] }, function () {
    const pretzelSelector = "#pretzel1";
    const pretzelButtonSelector = "#pretzel1_button";
    const creditSelector = "#ca";
    const pretzelRowsSelector = `${pretzelSelector} [data-test="pretzel-problem-row"]`;
    const pretzelRowInputSelector = '[data-test="pretzel-row-input"] input';

    /**
     * Build a small pretzel activity, optionally in a specific mode.
     */
    function createPretzelDoenetML(mode) {
        const modeAttribute = mode ? ` mode="${mode}"` : "";
        return `<document name="doc">
<pretzel name="pretzel1"${modeAttribute}>

    <problem>
        <statement>1</statement>
        <answer>1</answer>
    </problem>

    <problem>
        <statement>2</statement>
        <answer>2</answer>
    </problem>

    <problem>
        <statement>3</statement>
        <answer>3</answer>
    </problem>

    <problem>
        <statement>4</statement>
        <answer>4</answer>
    </problem>

</pretzel>

<p>Credit achieved: <number extend="$doc.creditAchieved" name="ca" /></p>
</document>`;
    }

    /**
     * Enable local state persistence in the test runner controls.
     */
    function enableLocalState() {
        setRunnerFlag("allowLocalState");
    }

    /**
     * Load DoenetML into the iframe runner, with optional requested variant.
     */
    function postDoenetML(doenetML, requestedVariantIndex) {
        cy.window().then(async (win) => {
            const message = { usePrototype: true, doenetML };
            if (requestedVariantIndex !== undefined) {
                message.requestedVariantIndex = requestedVariantIndex;
            }
            win.postMessage(message, "*");
        });
    }

    /**
     * Wait until the pretzel draws its rows.
     */
    function waitForPretzelLoaded() {
        cy.get(pretzelSelector).should("exist");
        cy.get(pretzelRowsSelector).should("have.length", 4);
    }

    /**
     * Get rendered statement text from a single pretzel row element.
     */
    function statementTextFromRow(row) {
        return Cypress.$(row)
            .find('[data-test="pretzel-row-statement"]')
            .text()
            .trim();
    }

    function captureStatementOrder() {
        return cy
            .get(pretzelRowsSelector)
            .then(($rows) =>
                [...$rows].map((row) => statementTextFromRow(row)),
            );
    }

    function fillInputsFromStatements({ skipFirstRow = false } = {}) {
        cy.get(pretzelRowsSelector).each(($row, index) => {
            if (skipFirstRow && index === 0) {
                return;
            }

            const valueToEnter = statementTextFromRow($row);
            cy.wrap($row)
                .find(pretzelRowInputSelector)
                .clear()
                .type(valueToEnter);
        });
    }

    function assertInputsMatchStatements() {
        cy.get(pretzelRowsSelector).each(($row) => {
            const expectedValue = statementTextFromRow($row);
            cy.wrap($row)
                .find(pretzelRowInputSelector)
                .should("have.value", expectedValue);
        });
    }

    function submitAndAssert({ credit, buttonText }) {
        cy.get(pretzelButtonSelector).click();
        cy.get(creditSelector).should("have.text", `${credit}`);
        cy.get(pretzelButtonSelector).should("contain.text", buttonText);
    }

    function reloadAndRestore(doenetML) {
        cy.wait(2000); // wait for debounce before reloading
        cy.reload();
        postDoenetML(doenetML);
        waitForPretzelLoaded();
    }

    function assertFirstInputFixedToOne() {
        cy.get(pretzelRowsSelector)
            .first()
            .find(pretzelRowInputSelector)
            .should("be.disabled")
            .and("have.value", "1");
    }

    function assertEditableRowIncorrectThenCorrect({
        rowIndex,
        fallbackValue,
    }) {
        cy.get(pretzelRowsSelector)
            .eq(rowIndex)
            .then(($row) => {
                const currentValue = statementTextFromRow($row);
                const incorrectValue =
                    currentValue === fallbackValue ? "99" : fallbackValue;

                cy.wrap($row)
                    .find(pretzelRowInputSelector)
                    .clear()
                    .type(incorrectValue);
                submitAndAssert({ credit: 0, buttonText: "Incorrect" });

                cy.wrap($row)
                    .find(pretzelRowInputSelector)
                    .clear()
                    .type(currentValue);
                submitAndAssert({ credit: 1, buttonText: "Correct" });
            });
    }

    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("maintain state while reloading pretzel", () => {
        const doenetML = createPretzelDoenetML();

        let originalStatementOrder;

        enableLocalState();
        postDoenetML(doenetML, 1);
        waitForPretzelLoaded();

        captureStatementOrder().then((statementOrder) => {
            originalStatementOrder = statementOrder;
        });

        fillInputsFromStatements();
        submitAndAssert({ credit: 1, buttonText: "Correct" });

        reloadAndRestore(doenetML);

        captureStatementOrder().then((reloadedStatementOrder) => {
            expect(reloadedStatementOrder).eqls(originalStatementOrder);
        });

        assertInputsMatchStatements();
        submitAndAssert({ credit: 1, buttonText: "Correct" });
        assertEditableRowIncorrectThenCorrect({
            rowIndex: 0,
            fallbackValue: "1",
        });
    });

    it("maintain state while reloading pretzel in circuit mode", () => {
        const doenetML = createPretzelDoenetML("circuit");

        let originalStatementOrder;

        enableLocalState();
        postDoenetML(doenetML, 1);
        waitForPretzelLoaded();

        captureStatementOrder().then((statementOrder) => {
            originalStatementOrder = statementOrder;
            expect(statementOrder[0]).eq("1");
        });

        assertFirstInputFixedToOne();
        fillInputsFromStatements({ skipFirstRow: true });
        submitAndAssert({ credit: 1, buttonText: "Correct" });

        reloadAndRestore(doenetML);

        captureStatementOrder().then((reloadedStatementOrder) => {
            expect(reloadedStatementOrder).eqls(originalStatementOrder);
            expect(reloadedStatementOrder[0]).eq("1");
        });

        assertFirstInputFixedToOne();
        assertInputsMatchStatements();
        submitAndAssert({ credit: 1, buttonText: "Correct" });
        assertEditableRowIncorrectThenCorrect({
            rowIndex: 1,
            fallbackValue: "2",
        });
    });
});

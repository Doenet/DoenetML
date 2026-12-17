/**
 * `tagSpecific/mathinput.cy.js` and `tagSpecific/fractioninput.cy.js`,
 * ported to the prototype viewer on the cells core (#2934, family 1 of
 * `doenetml-prototype/docs/cypress-specs.md`). Elements are found by
 * author name (#3352): `#a textarea` is the MathQuill field of
 * `<mathInput name="a">`, `#a2` a `<math name="a2">`. What the core holds
 * is read from what the page shows, not from state variables.
 *
 * Not ported here, each with its reason:
 * - The preview (`showPreview`, its lifecycle, parse errors, Escape,
 *   `aria-details`), `minWidth`, a description, `labelPosition`, the
 *   `focused` prop, and `additionalFunctionNames`/`removedFunctionNames`/
 *   `resetFunctionNames`: the prototype's math input has none of these yet
 *   (#2928).
 * - The virtual keyboard cases: the prototype has no virtual keyboard
 *   (#2928).
 * - The given-bar cases (`|` closed by a bracket, `\vert`, a deleted bar):
 *   they assert on the LaTeX the input holds (`rawRendererValue`), which
 *   the prototype does not send until the core parses an input's LaTeX
 *   (#3359).
 * - A math input in a graph: family 4 (graph controls).
 * - The keystroke races (`controlCoreMessages`) hold `DoenetViewer`'s core
 *   messages; the prototype's own are covered by its component test,
 *   `doenetml-prototype/test/math-input.test.tsx`.
 * - Reload from saved state (`immediateValue` on reload): family 7 (host).
 * - The fraction input's correctness styling and its parts' labels: family
 *   2 (answers and check work).
 */
import {
    mathTextContainsExpected,
    mathTextMatchesExpected,
} from "../../../src/util/mathDisplay";

function loadPrototype(doenetML) {
    cy.window().then((win) => {
        win.postMessage({ doenetML, usePrototype: true }, "*");
    });
}

function shouldHaveMathText(selector, expected) {
    cy.get(selector).should(($el) => {
        const actual = $el.text();
        expect(
            mathTextMatchesExpected(actual, expected),
            `Expected ${selector} to match math '${expected}', got '${actual}'`,
        ).to.equal(true);
    });
}

function shouldContainMathText(selector, expected) {
    cy.get(selector).should(($el) => {
        const actual = $el.text();
        expect(
            mathTextContainsExpected(actual, expected),
            `Expected ${selector} to contain math '${expected}', got '${actual}'`,
        ).to.equal(true);
    });
}

describe("Prototype mathInput tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
        cy.on("uncaught:exception", (err) => {
            if (err.message.includes("MathJax")) {
                return false;
            }
        });
    });

    it("natural input to sqrt", () => {
        loadPrototype(`
    <p>a: <mathInput name="a" /></p>
    <p>a2: <math extend="$a" name="a2" /></p>
    <p>a3: <math extend="$a" simplify name="a3" /></p>
    `);

        cy.get("#a textarea").type("sqrt4{enter}", { force: true });

        cy.get("#a .mq-editable-field").should("contain.text", "4");
        // The root sign is drawn, so only its argument shows as text.
        shouldContainMathText("#a2", "4");
        shouldHaveMathText("#a3", "2");
    });

    it("prefillLatex renders angle brackets written without \\left and \\right", () => {
        // MathQuill once required `\left\langle ... \right\rangle`; given
        // the bare `\langle ... \rangle` authors write, the field rendered
        // empty (#1336).
        loadPrototype(`
    <p>vector: <mathInput name="v" prefillLatex="\\langle 2, 3 \\rangle" /></p>
    <p>empty: <mathInput name="e" prefillLatex="\\langle  \\rangle" /></p>
    `);

        cy.get("#v .mq-root-block").should("have.text", "2,3");
        // Both delimiters are drawn, and neither is the greyed ghost half of
        // a one-sided bracket.
        for (const name of ["v", "e"]) {
            cy.get(`#${name} .mq-bracket-l`)
                .should("exist")
                .and("not.have.class", "mq-ghost");
            cy.get(`#${name} .mq-bracket-r`)
                .should("exist")
                .and("not.have.class", "mq-ghost");
        }
    });

    it("a blur commits, and the field follows the value back (ignoreUpdate bug 1)", () => {
        // The value goes from 10 to 20 and back to 10 with nothing between,
        // so a field that kept a stale value would show it.
        loadPrototype(`
  <p>n: <mathInput name="n" prefill="10" /></p>
  <p>Value of n: <math extend="$n" name="n2"/></p>
  `);

        shouldHaveMathText("#n2", "10");
        cy.get("#n textarea")
            .type("{home}{shift+rightArrow}2", { force: true })
            .blur();
        shouldHaveMathText("#n2", "20");

        cy.get("#n textarea")
            .type("{home}{shift+rightArrow}1", { force: true })
            .blur();
        shouldHaveMathText("#n2", "10");
        cy.get("#n .mq-editable-field").should("contain.text", "10");
    });

    it("focusing another input after Enter keeps the entered value (ignoreUpdate bug 2)", () => {
        loadPrototype(`
    <p>c: <mathInput name="c" prefill="x" /></p>
    <p>c2: <math extend="$c" name="c2" /></p>
    <p>d: <mathInput name="d" /></p>
    `);

        shouldHaveMathText("#c2", "x");

        cy.get("#c textarea").type("{end}y{enter}", { force: true });
        cy.get("#d textarea").focus();

        shouldHaveMathText("#c2", "xy");
        cy.get("#c .mq-editable-field").should("contain.text", "xy");

        // Back to x, for the stale value to show if it were kept.
        cy.get("#c textarea").type("{end}{backspace}{enter}", {
            force: true,
        });
        shouldHaveMathText("#c2", "x");
        cy.get("#c .mq-editable-field").should("not.contain.text", "xy");
    });
});

describe(
    "Prototype fractionInput tag Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.on("uncaught:exception", (err) => {
                if (err.message.includes("MathJax")) {
                    return false;
                }
            });
        });

        it("type into numerator and denominator", () => {
            loadPrototype(`
        <fractionInput name="frac">
            <label>Enter a fraction</label>
        </fractionInput>

        <p>numerator: <math extend="$frac.numerator" name="num" /></p>
        <p>denominator: <math extend="$frac.denominator" name="den" /></p>
        `);

            cy.get("#frac textarea").eq(0).type("2{enter}", { force: true });
            cy.get("#frac textarea").eq(1).type("3{enter}", { force: true });

            shouldHaveMathText("#num", "2");
            shouldHaveMathText("#den", "3");
        });

        it("prefill numerator and denominator", () => {
            loadPrototype(`
        <fractionInput name="frac" prefillNumerator="5" prefillDenominator="7">
            <label>Edit the fraction</label>
        </fractionInput>

        <p>numerator: <math extend="$frac.numerator" name="num" /></p>
        <p>denominator: <math extend="$frac.denominator" name="den" /></p>
        `);

            shouldHaveMathText("#num", "5");
            shouldHaveMathText("#den", "7");
            cy.get("#frac .mq-editable-field")
                .eq(0)
                .should("contain.text", "5");
            cy.get("#frac .mq-editable-field")
                .eq(1)
                .should("contain.text", "7");
        });

        it("bindValueTo a math input, two-way", () => {
            loadPrototype(`
        <mathInput name="mi" prefill="2/3"><label>src</label></mathInput>
        <fractionInput name="frac" bindValueTo="$mi">
            <label>bound fraction</label>
        </fractionInput>

        <p>numerator: <math extend="$frac.numerator" name="num" /></p>
        <p>denominator: <math extend="$frac.denominator" name="den" /></p>
        `);

            // The bound value seeds the two boxes.
            shouldHaveMathText("#num", "2");
            shouldHaveMathText("#den", "3");

            // An edit of the denominator box flows back to the math input.
            cy.get("#frac textarea").eq(1).type("{end}{backspace}5{enter}", {
                force: true,
            });
            shouldHaveMathText("#den", "5");
            cy.get("#mi .mq-editable-field").should("contain.text", "5");
        });
    },
);

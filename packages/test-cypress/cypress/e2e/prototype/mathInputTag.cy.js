/**
 * `tagSpecific/mathinput.cy.js` and `tagSpecific/fractioninput.cy.js`,
 * ported to the prototype viewer on the cells core (#2934, family 1 of
 * `doenetml-prototype/docs/cypress-specs.md`). Elements are found by
 * author name (#3352): `#a textarea` is the MathQuill field of
 * `<mathInput name="a">`, `#a2` a `<math name="a2">`. What the core holds
 * is read from what the page shows, not from state variables.
 *
 * A simplified copy of an input is written `<math simplify>$a</math>`: an
 * extend of an input is its value, and only content is read again with
 * the reader's own `simplify` (REFERENCES-2.4).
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
 * - `prefillLatex`, as the angle-bracket case (#1336) uses it: the cells
 *   core has no `prefillLatex` for a math input yet (#2996).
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
    <p>a3: <math simplify name="a3">$a</math></p>
    `);

        cy.get("#a textarea").type("sqrt4{enter}", { force: true });

        cy.get("#a .mq-editable-field").should("contain.text", "4");
        // The root sign is drawn, so only its argument shows as text.
        shouldContainMathText("#a2", "4");
        shouldHaveMathText("#a3", "2");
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

    it("the field keeps what was typed, and gathers no blanks, entered again and again", () => {
        // Bound to a list's entry, the core writes 2x after x as x·2x. A
        // field rewritten with the core's LaTeX lost what was typed, and
        // the blank it then held for a deleted operand came back as a
        // character, one more each round.
        loadPrototype(`
    <mathList name="cm">x y</mathList>
    <p><mathInput name="mi" bindValueTo="$cm[1]" /></p>
    <p name="out">$cm</p>
    `);

        cy.get("#mi .mq-editable-field").should("contain.text", "x");
        for (let round = 0; round < 3; round++) {
            cy.get("#mi textarea").type("{end}2x{enter}", { force: true });
            cy.get("#mi .mq-root-block").should(($el) =>
                expect($el.text().replace(/\u200b/g, "")).to.equal("x2x"),
            );
            cy.get("#mi textarea").type("{end}{backspace}{backspace}{enter}", {
                force: true,
            });
            cy.get("#mi .mq-root-block").should(($el) =>
                expect($el.text().replace(/\u200b/g, "")).to.equal("x"),
            );
            shouldHaveMathText("#out", "x, y");
        }
        cy.get("#mi .mq-editable-field").should("not.contain.text", "\uff3f");
    });

    it("a math label kept out of sight is not a tab stop", () => {
        // MathJax gives every expression it typesets a tab stop; the hidden
        // label's is taken away, so a keyboard user does not land on nothing.
        loadPrototype(`
    <p><m name="m">y = <textInput name="ti">
      <label>the <m>x^2</m> coefficient</label>
    </textInput> x^2</m></p>
    <p><m name="m2">z = <mathInput name="mi">
      <label>the <m>z</m> value</label>
    </mathInput></m></p>
    `);

        cy.get("#m .doenet-math-slot label mjx-container").should(
            "have.attr",
            "tabindex",
            "-1",
        );
        cy.get("#m .doenet-math-slot input").should(
            "have.attr",
            "aria-labelledby",
        );
        cy.get("#m2 .doenet-math-slot label mjx-container").should(
            "have.attr",
            "tabindex",
            "-1",
        );
    });

    it("an expression slow to typeset stays typeset while an input in it is typed in", () => {
        // An expression whose typeset takes longer than a frame is typeset
        // asynchronously while its input is edited. Handed to the
        // library's asynchronous typeset in the same commit as its
        // synchronous one, it stayed raw LaTeX for good, with no MathJax
        // output in it.
        loadPrototype(String.raw`
    <p><m name="md">\int_0^1 \frac{x^2+\sqrt{x}}{1+x^3} dx + \sum_{k=1}^{n} \binom{n}{k} \frac{a_k}{b_k} + \prod_{j=1}^{m} \left(1+\frac{1}{j^2}\right) + \lim_{h \to 0}\frac{f(x+h)-f(x)}{h} = <mathInput name="mi" /></m></p>
    <p><textInput name="ti" /></p>
    `);

        cy.get("#md mjx-container").should("exist");
        cy.get("#mi textarea").type("a", { force: true });
        cy.get("#mi .mq-root-block").should("contain.text", "a");
        cy.wait(500);
        cy.get("#md mjx-container").should("exist");
        cy.get("#mi textarea").type("b", { force: true });
        cy.get("#ti_input").focus();
        cy.get("#md mjx-container").should("exist");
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

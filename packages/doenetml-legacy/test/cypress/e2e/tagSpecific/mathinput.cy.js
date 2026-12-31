import {
    mathTextContainsExpected,
    mathTextDoesNotContainExpected,
    mathTextDoesNotMatchExpected,
    mathTextMatchesExpected,
    toMathJaxString,
} from "../../../../../test-cypress/src/util/mathDisplay";
import { controlCoreMessages } from "../../../../../test-cypress/cypress/support/coreMessages";

function postDoenetML(doenetML) {
    cy.window().then(async (win) => {
        win.postMessage(
            {
                doenetML,
            },
            "*",
        );
    });
}

function shouldHaveMathText(selector, expectedMathSource) {
    cy.get(selector).should(($el) => {
        const actualText = $el.text();
        expect(
            mathTextMatchesExpected(actualText, expectedMathSource),
            `Expected ${selector} to match math '${expectedMathSource}', got '${actualText}'`,
        ).to.equal(true);
    });
}

function shouldContainMathText(selector, expectedMathSource) {
    cy.get(selector).should(($el) => {
        const actualText = $el.text();
        expect(
            mathTextContainsExpected(actualText, expectedMathSource),
            `Expected ${selector} to contain math '${expectedMathSource}', got '${actualText}'`,
        ).to.equal(true);
    });
}

function shouldNotHaveMathText(selector, expectedMathSource) {
    cy.get(selector).should(($el) => {
        const actualText = $el.text();
        expect(
            mathTextDoesNotMatchExpected(actualText, expectedMathSource),
            `Expected ${selector} not to match math '${expectedMathSource}', got '${actualText}'`,
        ).to.equal(true);
    });
}

function shouldNotContainMathText(selector, expectedMathSource) {
    cy.get(selector).should(($el) => {
        const actualText = $el.text();
        expect(
            mathTextDoesNotContainExpected(actualText, expectedMathSource),
            `Expected ${selector} not to contain math '${expectedMathSource}', got '${actualText}'`,
        ).to.equal(true);
    });
}

/**
 * Posts DoenetML with a trailing lightweight math expression and waits for its
 * MathJax-rendered text. This primes MathJax before tests type into mathInput,
 * which helps avoid first-render timing flakes.
 */
function postDoenetMLWithMathJaxPrimed(doenetML) {
    postDoenetML(`${doenetML}\n<p><m name="to-prime-mathjax">z</m></p>`);
    cy.get("#to-prime-mathjax").should("have.text", toMathJaxString("z"));
}

describe("MathInput Tag Tests", { tags: ["@group2"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("natural input to sqrt", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p>a: <mathInput name="a" /></p>
    <p>a2: <math extend="$a" name="a2" /></p>
    <p>a3: <math extend="$a" simplify name="a3" /></p>
    `,
                },
                "*",
            );
        });

        cy.get("#a2").should("contain.text", "＿");

        cy.get("#a" + " textarea").type("sqrt4{enter}", {
            force: true,
        });

        // cy.get(("#a") + " .mq-editable-field").should("contain.text", "√4");
        cy.get("#a" + " .mq-editable-field").should("contain.text", "4");
        cy.get("#a2").should("contain.text", "4");
        cy.get("#a3").should("contain.text", "2");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();

            expect(
                stateVariables[await win.resolvePath1("a")].stateValues.value,
            ).eqls(["apply", "sqrt", 4]);
        });

        // cy.get(("#a") + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal(
        //             "√4",
        //         );
        //     });
    });

    it("prefillLatex renders angle brackets written without \\left and \\right", () => {
        // MathQuill used to require `\left\langle ... \right\rangle`; given the
        // bare `\langle ... \rangle` that authors write, its parser failed and
        // the field rendered empty (#1336).
        postDoenetML(`
    <p>vector: <mathInput name="v" prefillLatex="\\langle 2, 3 \\rangle" /></p>
    <p>empty: <mathInput name="e" prefillLatex="\\langle  \\rangle" /></p>
    `);

        // The delimiters themselves are drawn as SVG, so the field's mathspeak
        // (what a screen reader announces) is where they show up as text.
        cy.get("#v .mq-mathspeak").should(
            "contain.text",
            "left angle-bracket, 2 , 3 , right angle-bracket",
        );
        cy.get("#v .mq-root-block").should("have.text", "2,3");
        cy.get("#e .mq-mathspeak").should(
            "contain.text",
            "left angle-bracket, , right angle-bracket",
        );

        // Both delimiters are drawn, and neither is the greyed ghost half of a
        // one-sided bracket. Assert they are present as well as ungreyed: the
        // empty field the bug produced draws no delimiter to be a ghost either,
        // so "no ghost" on its own would have held for it too.
        for (const name of ["v", "e"]) {
            cy.get(`#${name} .mq-bracket-l`)
                .should("exist")
                .and("not.have.class", "mq-ghost");
            cy.get(`#${name} .mq-bracket-r`)
                .should("exist")
                .and("not.have.class", "mq-ghost");
        }

        // The value was never the broken part -- only the rendered field was
        // blank -- so this checks that the field and the value now agree.
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eqls(["altvector", 2, 3]);
        });
    });

    it("check ignoreUpdate bug 1", () => {
        // if set core to delay 1 second on updates
        // then the refresh on blur (from the focus field recoil atoms changing)
        // would cause rendererValue.current to be changed to the old SV value
        // as the update wouldn't be ignored

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <p>n: <mathInput name="n" prefill="10" /></p>
  <p>Value of n: <math extend="$n" name="n2"/></p>
  `,
                },
                "*",
            );
        });

        // by highlighting and typing a number, we make sure the rendererValue changes directly
        // from 10 to 20 and back to 10 (without other changes that would hide the bug)
        cy.get("#n" + " textarea")
            .type("{home}{shift+rightArrow}2", { force: true })
            .blur();
        cy.get("#n2").should("contain.text", "20");

        cy.get("#n" + " textarea")
            .type("{home}{shift+rightArrow}1", { force: true })
            .blur();
        cy.get("#n2").should("contain.text", "10");
    });

    it("check ignoreUpdate bug 2", () => {
        // if set core to delay 1 second on updates
        // the extra update from focusing another mathInput wasn't being ignored
        // leading rendererValue to get out of sync

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p>c: <mathInput name="c" prefill="x" /></p>
    <p>c2: <math extend="$c" name="c2" /></p>
    <p>d: <mathInput name="d" /></p>

    `,
                },
                "*",
            );
        });

        shouldHaveMathText("#c2", "x");

        cy.get("#c" + " textarea").type("{end}y{enter}", {
            force: true,
        });
        cy.get("#d" + " textarea").focus();

        shouldHaveMathText("#c2", "xy");
        cy.get("#c" + " .mq-editable-field").should("contain.text", "xy");

        // need next update to go back to x for the bug to be revealed
        cy.get("#c" + " textarea").type("{end}{backspace}{enter}", {
            force: true,
        });
        shouldNotHaveMathText("#c2", "xy");
        cy.get("#c" + " .mq-editable-field").should("contain.text", "x");
    });

    it("set value from immediateValue on reload", () => {
        let doenetML = `
    <p><mathInput name="n" /></p>

    <p name="pv">value: $n</p>
    <p name="piv">immediate value: $n.immediateValue</p>
    `;

        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowLocalState").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#pv").should("contain.text", "value: \uff3f");

        cy.get("#n" + " textarea").type("1", { force: true });

        cy.get("#piv").should("have.text", "immediate value: 1");
        cy.get("#pv").should("contain.text", "value: \uff3f");

        cy.wait(1500); // wait for debounce

        cy.reload();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#pv").should("have.text", "value: 1");
        cy.get("#piv").should("have.text", "immediate value: 1");
    });

    it("minWidth attribute", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
      <p>Specify min width: <mathInput name="mw" prefill="0" /></p>

      <p>Result: <mathInput minWidth="$mw" name="result" /></p>
  `,
                },
                "*",
            );
        });

        cy.get("#mw" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "50px",
        );

        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "0px",
        );

        cy.get("#mw" + " textarea").type("{end}{backspace}100{enter}", {
            force: true,
        });
        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "100px",
        );

        cy.get("#mw" + " textarea").type(
            "{end}{backspace}{backspace}{backspace}{enter}",
            { force: true },
        );
        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "50px",
        );

        cy.get("#mw" + " textarea").type("{end}{backspace}40{enter}", {
            force: true,
        });
        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "40px",
        );

        cy.get("#mw" + " textarea").type("{end}x{enter}", {
            force: true,
        });
        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "50px",
        );

        cy.get("#mw" + " textarea").type(
            "{end}{backspace}{backspace}7{enter}",
            { force: true },
        );
        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "47px",
        );

        cy.get("#mw" + " textarea").type(
            "{end}{backspace}{backspace}-20{enter}",
            { force: true },
        );
        cy.get("#result" + " .mq-editable-field").should(
            "have.css",
            "min-width",
            "0px",
        );
    });

    it("with description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <mathInput name="mi">
        <shortDescription>Enter something</shortDescription>
        <description>
            <p>Type what you like.</p>
            <p>Including math: <m name="m">x^2+1</m></p>
        </description>
    </mathInput>

    `,
                },
                "*",
            );
        });

        cy.get("#mi [data-test='Description Button']").should("be.visible");
        cy.get("#mi [data-test='Description']").should("not.be.visible");
        cy.get("#m").should("not.be.visible");

        cy.get("#mi textarea").should(
            "have.attr",
            "aria-details",
            `mi-description-content`,
        );
        cy.get(`#mi-description-content`).should(
            "contain.text",
            "Type what you like.",
        );

        cy.get("#mi [data-test='Description Button']").click();

        cy.get("#mi [data-test='Description']").should(
            "contain.text",
            "Type what you like.",
        );

        shouldHaveMathText("#m", "x2+1");

        cy.get("#mi textarea").focus();
        cy.get("#mi [data-test='Description']").should("not.be.visible");
        cy.get("#m").should("not.be.visible");
    });

    it("preview lifecycle with showPreview", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><textInput name="ti" /></p>
    `);

        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.get("#mi textarea").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.get("#mi textarea").type("x+1", { force: true });

        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x+1");

        cy.get("#mi textarea").type("^2", { force: true });
        shouldContainMathText("#mi-preview", "x+12");

        cy.get("#ti_input").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.get("#mi textarea").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x+12");
    });

    it("preview shows parse error message for invalid raw latex", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    `);

        cy.get("#mi textarea").focus();

        cy.window()
            .then(async (win) => {
                await win.callAction1({
                    actionName: "updateRawValue",
                    componentIdx: await win.resolvePath1("mi"),
                    args: {
                        rawRendererValue: "\\frac{1",
                    },
                });

                let stateVariables = await win.returnAllStateVariables1();
                let miStateValues =
                    stateVariables[await win.resolvePath1("mi")].stateValues;

                expect(miStateValues.immediateValueLatex).eq("\uff3f");
                expect(miStateValues.errorMessageRawRenderer).not.eq(null);

                return miStateValues.errorMessageRawRenderer;
            })
            .then((errorMessage) => {
                cy.get("#mi [data-test='MathInput Preview']").should(
                    "be.visible",
                );
                cy.get("#mi-preview .MathJax").should("not.exist");
                cy.get("#mi-preview").should("contain.text", errorMessage);
            });
    });

    it("preview shows parse error message: start with invalid symbol", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    `);

        cy.get("#mi textarea").focus();

        cy.window()
            .then(async (win) => {
                await win.callAction1({
                    actionName: "updateRawValue",
                    componentIdx: await win.resolvePath1("mi"),
                    args: {
                        rawRendererValue: "@",
                    },
                });

                let stateVariables = await win.returnAllStateVariables1();
                let miStateValues =
                    stateVariables[await win.resolvePath1("mi")].stateValues;

                expect(miStateValues.immediateValueLatex).eq("\uff3f");
                expect(miStateValues.errorMessageRawRenderer).contains(
                    "Invalid symbol '@'",
                );

                return miStateValues.errorMessageRawRenderer;
            })
            .then((errorMessage) => {
                cy.get("#mi [data-test='MathInput Preview']").should(
                    "be.visible",
                );
                cy.get("#mi-preview .MathJax").should("not.exist");
                cy.get("#mi-preview").should("contain.text", errorMessage);
            });
    });

    it("preview shows parse error message: change to including invalid symbol", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    `);

        cy.get("#mi textarea").focus();

        cy.window()
            .then(async (win) => {
                await win.callAction1({
                    actionName: "updateRawValue",
                    componentIdx: await win.resolvePath1("mi"),
                    args: {
                        rawRendererValue: "x",
                    },
                });
                await win.callAction1({
                    actionName: "updateRawValue",
                    componentIdx: await win.resolvePath1("mi"),
                    args: {
                        rawRendererValue: "x@",
                    },
                });

                let stateVariables = await win.returnAllStateVariables1();
                let miStateValues =
                    stateVariables[await win.resolvePath1("mi")].stateValues;

                expect(miStateValues.immediateValueLatex).eq("\uff3f");
                expect(miStateValues.errorMessageRawRenderer).contains(
                    "Invalid symbol '@'",
                );

                return miStateValues.errorMessageRawRenderer;
            })
            .then((errorMessage) => {
                cy.get("#mi [data-test='MathInput Preview']").should(
                    "be.visible",
                );
                cy.get("#mi-preview .MathJax").should("not.exist");
                cy.get("#mi-preview").should("contain.text", errorMessage);
            });
    });

    it("preview shows parse error message from prefillLatex", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview prefillLatex="s@g" /></p>huh
    `);

        cy.get("#mi textarea").focus();

        cy.window()
            .then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                let miStateValues =
                    stateVariables[await win.resolvePath1("mi")].stateValues;

                expect(miStateValues.immediateValueLatex).eq("\uff3f");
                expect(miStateValues.errorMessageRawRenderer).not.eq(null);

                return miStateValues.errorMessageRawRenderer;
            })
            .then((errorMessage) => {
                cy.get("#mi [data-test='MathInput Preview']").should(
                    "be.visible",
                );
                cy.get("#mi-preview .MathJax").should("not.exist");
                cy.get("#mi-preview").should("contain.text", errorMessage);
            });
    });

    it("debounces preview opening and updates while focused", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><math name="iv" extend="$mi.immediateValue" /></p>
    `);

        cy.get("#mi textarea").focus().type("x", { force: true });
        shouldHaveMathText("#iv", "x");
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x");

        cy.get("#mi textarea").type("+1", { force: true });
        shouldHaveMathText("#iv", "x+1");
        shouldNotContainMathText("#mi-preview", "x+1");

        cy.wait(600);
        shouldContainMathText("#mi-preview", "x+1");
    });

    it("syncs preview immediately on blur when focus moves to preview", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><textInput name="ti" /></p>
    `);

        cy.get("#mi textarea").type("x", { force: true });
        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x");

        cy.get("#mi textarea").type("+1", { force: true });
        cy.get("#mi-preview").focus();
        cy.get("#mi-preview").should("be.focused");
        shouldContainMathText("#mi-preview", "x+1");
    });

    it("Escape closes preview and returns focus to math input", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    `);

        cy.get("#mi textarea").type("x", { force: true });
        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");

        cy.get("#mi-preview").focus();
        cy.get("#mi-preview").should("be.focused");
        cy.get("#mi-preview").type("{esc}", { force: true });

        cy.get("#mi textarea").should("be.focused");
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");
    });

    it("Escape in math input closes preview until next interaction", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><math name="iv" extend="$mi.immediateValue" /></p>
    `);

        cy.get("#mi textarea").focus().type("x", { force: true });
        shouldHaveMathText("#iv", "x");
        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x");

        cy.get("#mi textarea").type("{esc}", { force: true });
        cy.get("#mi textarea").should("be.focused");
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");

        cy.get("#mi textarea").type("+1", { force: true });
        shouldHaveMathText("#iv", "x+1");
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");
        cy.wait(600);
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x+1");
    });

    it("aria-details adds preview id only while preview is open", () => {
        postDoenetMLWithMathJaxPrimed(`
    <mathInput name="mi" showPreview>
      <shortDescription>Enter something</shortDescription>
      <description>
        <p>Preview description text</p>
      </description>
    </mathInput>
    <p><textInput name="ti" /></p>
        `);

        cy.get("#mi textarea").should(
            "have.attr",
            "aria-details",
            "mi-description-content",
        );

        cy.get("#mi textarea").type("x", { force: true });
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        cy.get("#mi textarea")
            .invoke("attr", "aria-details")
            .should("eq", "mi-description-content mi-preview");

        cy.get("#ti_input").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");
        cy.get("#mi textarea").should(
            "have.attr",
            "aria-details",
            "mi-description-content",
        );
    });

    it("keeps preview open when focus moves into preview content", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><textInput name="ti" /></p>
    `);

        cy.get("#mi textarea").type("x", { force: true });
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");

        cy.get("#mi-preview").focus();
        cy.get("#mi-preview").should("be.focused");
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");

        cy.get("#ti_input").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");
    });

    it("keeps preview open briefly during wheel interaction", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><textInput name="ti" /></p>
    `);

        cy.get("#mi textarea").type("x+1", { force: true });
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");

        cy.get("#mi [data-test='MathInput Preview']").trigger("wheel", {
            force: true,
        });

        cy.get("#ti_input").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");

        cy.wait(300);
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");
    });

    it("inherits preview from answer showPreview", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p>
      <answer showPreview>
        <mathInput name="mi" />
      </answer>
    </p>
    <p><textInput name="ti" /></p>
        `);

        cy.get("#mi textarea").type("x", { force: true });
        cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
        shouldContainMathText("#mi-preview", "x");

        cy.get("#ti_input").focus();
        cy.get("#mi [data-test='MathInput Preview']").should("not.be.visible");
    });

    it("does not show preview when showPreview is not set", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" /></p>
    <p><math name="iv" extend="$mi.immediateValue" /></p>
    `);

        cy.get("#mi textarea").type("x+1", { force: true });
        shouldHaveMathText("#iv", "x+1");
        cy.get("#mi [data-test='MathInput Preview']").should("not.exist");
    });

    it("without description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <mathInput name="mi">
        <shortDescription>Enter something</shortDescription>
    </mathInput>

    `,
                },
                "*",
            );
        });

        cy.get("#mi").should("be.visible");
        cy.get("#mi [data-test='Description Button']").should("not.exist");
        cy.get("#mi [data-test='Description']").should("not.exist");
        cy.get("#mi textarea").should("not.have.attr", "aria-details");
    });

    it("labelPosition start and end", () => {
        postDoenetMLWithMathJaxPrimed(`
    <p>Start label:
    <mathInput name="ml" labelPosition="start">
      <label>start</label>
    </mathInput>
    </p>
    
    <p>End label:
    <mathInput name="mr" labelPosition="end">
      <label>end</label>
    </mathInput>
    </p>
        `);

        cy.log("Test start: label before input");
        cy.get("#ml")
            .children()
            .eq(0)
            .should("have.attr", "id", "ml-input-label");

        cy.log("Test end: label after input");
        cy.get("#mr")
            .children()
            .last()
            .should("have.attr", "id", "mr-input-label");
    });

    it("input follows the last line of a wrapped label, not the first (#1245)", () => {
        // Regression test for #1245: when a label is long enough to wrap, the
        // input box must flow after the label's last word rather than
        // baseline-aligning to the label's first line (which left the input
        // embedded in the middle of the label text).
        cy.viewport(350, 700);
        postDoenetML(`
    <p><mathInput name="mi"><label>Enter a prime number that is strictly between zero and ten for this problem.</label></mathInput></p>
        `);

        cy.get("#mi .mathInputWrapper").should("exist");

        cy.get("#mi-input-label").then(($label) => {
            const labelRect = $label[0].getBoundingClientRect();
            cy.get("#mi .mathInputWrapper").then(($input) => {
                const inputRect = $input[0].getBoundingClientRect();
                // The label must actually wrap for this assertion to mean
                // anything (one line is roughly 20px tall).
                expect(
                    labelRect.height,
                    "label should wrap to multiple lines at this viewport width",
                ).to.be.greaterThan(34);
                // Fixed layout: the input drops onto the label's last line, so
                // its top is well below the label's top. Broken (first-line)
                // layout would put the input's top at ~the label's top.
                expect(
                    inputRect.top - labelRect.top,
                    "input should follow the label's last line, not its first",
                ).to.be.greaterThan(0.4 * labelRect.height);
            });
        });
    });

    it("additionalFunctionNames and removedFunctionNames flow through to MathQuill auto-formatting", () => {
        // Locks in the worker -> renderer -> MathQuill pipeline for the
        // additional/removed deltas. The LSP-side breakdown logic is
        // tested in `computeContextHelp.test.ts`, but only Cypress
        // exercises the full chain (worker `forRenderer: true`,
        // renderer `useMemo` deps, merge helper, MathQuill mount).
        //
        // Three separate mathInputs keep each assertion's input field
        // single-purpose — typing `min` and then `erf` into one field
        // would produce `minerf` and depend on MathQuill's internal
        // tokenization to surface the right spans.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><mathInput name="defaults" /></p>
    <p><mathInput name="removed" removedFunctionNames="min" /></p>
    <p><mathInput name="added" additionalFunctionNames="erf" /></p>
    `,
                },
                "*",
            );
        });

        cy.get("#defaults .mq-editable-field").should("exist");
        cy.get("#removed .mq-editable-field").should("exist");
        cy.get("#added .mq-editable-field").should("exist");

        // Sanity baseline: in a default mathInput `min` auto-formats.
        cy.get("#defaults textarea").type("min", { force: true });
        cy.get("#defaults .mq-editable-field .mq-operator-name").should(
            "exist",
        );

        // `removedFunctionNames="min"` drops `min` so typing it leaves
        // three plain variables (no operator-name span).
        cy.get("#removed textarea").type("min", { force: true });
        cy.get("#removed .mq-editable-field").should("contain.text", "min");
        cy.get("#removed .mq-editable-field .mq-operator-name").should(
            "not.exist",
        );

        // `additionalFunctionNames="erf"` adds `erf` to the auto-format
        // list, so typing it formats as a function.
        cy.get("#added textarea").type("erf", { force: true });
        cy.get("#added .mq-editable-field .mq-operator-name").should("exist");
    });

    it("resetFunctionNames='' mounts without crashing and disables auto-formatting", () => {
        // Regression: handing MathQuill an empty `autoOperatorNames`
        // string crashes the `EditableMathField` mount (#1205). The
        // renderer now substitutes a sentinel when the effective list
        // is empty, so the mount succeeds and no real identifier
        // auto-formats. Confirm both halves: the field renders, and
        // typing a default-list identifier (`min`) does NOT add the
        // `mq-operator-name` class that signals function formatting.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><mathInput name="empty" resetFunctionNames="" /></p>
    <p><mathInput name="defaults" /></p>
    `,
                },
                "*",
            );
        });

        // The mount succeeded if the editable fields are present.
        cy.get("#empty .mq-editable-field").should("exist");
        cy.get("#defaults .mq-editable-field").should("exist");

        // Default mathInput: typing `min` is auto-formatted as a
        // function (MathQuill emits `mq-operator-name` spans).
        cy.get("#defaults textarea").type("min", { force: true });
        cy.get("#defaults .mq-editable-field .mq-operator-name").should(
            "exist",
        );

        // Reset-to-empty mathInput: same input, no auto-formatting,
        // so no `mq-operator-name` spans appear.
        cy.get("#empty textarea").type("min", { force: true });
        cy.get("#empty .mq-editable-field").should("contain.text", "min");
        cy.get("#empty .mq-editable-field .mq-operator-name").should(
            "not.exist",
        );
    });

    it("focused state variable updates on focus and blur", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><mathInput name="mi">
      <label>hello</label>
    </mathInput></p>
    <p name="fv">focused: <boolean extend="$mi.focused" /></p>
    `,
                },
                "*",
            );
        });

        cy.get("#fv").should("have.text", "focused: false");

        cy.log("Focus the math input: focused becomes true");
        cy.get("#mi textarea").focus();
        cy.get("#fv").should("have.text", "focused: true");

        cy.log("Blur the math input: focused becomes false");
        cy.get("#mi textarea").blur();
        cy.get("#fv").should("have.text", "focused: false");
    });

    it("virtual keyboard types into the focused math input without taking focus from it", () => {
        // The tray used to blur the input on every press and the input used to
        // refocus itself afterwards; it now declines focus instead (#1692).
        // Two things had been riding on that blur-and-refocus: which input the
        // keys go to, and — because the bookkeeping events the tray sent
        // alongside every press are gone with it — the fresh array identity by
        // which a math input notices a new batch of keys. Pressing the same
        // key twice is what catches a regression in the second.
        postDoenetML(`
    <p>a: <mathInput name="a" /></p>
    <p>a2: <math extend="$a" name="a2" /></p>
    `);

        cy.get("#a textarea").focus();

        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray.open").should("exist");
        cy.log("Reaching for the tray leaves the input focused");
        cy.focused().should("match", "#a textarea");

        cy.get("#virtual-keyboard-tray .key-1").click({ force: true });
        cy.get("#virtual-keyboard-tray .key-1").click({ force: true });
        cy.get("#a .mq-editable-field").should("contain.text", "11");
        cy.focused().should("match", "#a textarea");

        // Enter on the virtual keyboard commits, as it does on a physical one.
        cy.get("#virtual-keyboard-tray .key-enter").click({ force: true });
        cy.get("#a2").should("contain.text", "11");

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("a")].stateValues.value,
            ).eq(11);
        });
    });

    it("typed | closed by an enclosing bracket becomes a given bar, not an absolute value", () => {
        // A typed `|` opens an absolute value. If the student instead closes
        // the bracket around it, as in P(A|B) or {x|x>0}, it was a "given" /
        // "such that" bar and becomes `\mid`. Before, MathQuill produced
        // P(A|(B)|) here.
        postDoenetML(`
    <answer name="ans">
        <mathInput name="mi" />
        <award><when>$mi = P(A|B)</when></award>
    </answer>
    <p>abs: <mathInput name="abs" /></p>
    <p>set: <mathInput name="set" /></p>
    <p>bracket: <mathInput name="brack" /></p>
    <p>repair: <mathInput name="repair" /></p>
    `);

        cy.get("#mi textarea").type("P(A|B){enter}", { force: true });
        cy.get("#abs textarea").type("f(|x-1|)+|x|{enter}", { force: true });
        cy.get("#set textarea").type("{{}x|x>0}{enter}", { force: true });
        cy.get("#brack textarea").type("[a|b]{enter}", { force: true });
        // A forgotten closing bar: f(|x) gives f(\mid x). Typing the missing
        // | after x turns the given bar back into an absolute value.
        cy.get("#repair textarea").type("f(|x)", { force: true });
        cy.get("#repair .mq-editable-field").should("contain.text", "∣");
        cy.get("#repair textarea").type("{leftArrow}|{enter}", { force: true });

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const latexOf = async (name) =>
                stateVariables[await win.resolvePath1(name)].stateValues
                    .rawRendererValue;
            expect(await latexOf("mi")).eq("P\\left(A\\mid B\\right)");
            expect(await latexOf("abs")).eq(
                "f\\left(\\left|x-1\\right|\\right)+\\left|x\\right|",
            );
            expect(await latexOf("set")).eq("\\left\\{x\\mid x>0\\right\\}");
            expect(await latexOf("brack")).eq("\\left[a\\mid b\\right]");
            expect(await latexOf("repair")).eq(
                "f\\left(\\left|x\\right|\\right)",
            );
            expect(
                stateVariables[await win.resolvePath1("ans")].stateValues
                    .creditAchieved,
            ).eq(1);
        });
    });

    it("virtual keyboard | key behaves like a typed bar", () => {
        // The key types `|`, so closing the bracket around it gives a given
        // bar, and it pairs with a single bar, as for a typed `|`. It once
        // wrote `\vert`, which MathQuill displayed as the words "vertical
        // bar", and then `\mid`, which never paired.
        postDoenetML(`
    <answer name="ans">
        <mathInput name="mi" />
        <award><when>$mi = P(A|B)</when></award>
    </answer>
    <p>pair: <mathInput name="pair" /></p>
    `);

        cy.get("#mi textarea").type("P(A", { force: true });
        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray .virtual-keyboard-tab-list button")
            .contains("$%∞")
            .click({ force: true });
        cy.get("#virtual-keyboard-tray .key-vert").click({ force: true });
        cy.get("#mi textarea").type("B){enter}", { force: true });

        // f(|x) makes a given bar; the key's bar after x pairs with it.
        cy.get("#pair textarea").type("f(|x){leftArrow}", { force: true });
        cy.get("#pair .mq-editable-field").should("contain.text", "∣");
        cy.get("#virtual-keyboard-tray .key-vert").click({ force: true });
        cy.get("#pair textarea").type("{enter}", { force: true });

        cy.get("#mi .mq-editable-field").should("not.contain.text", "vertical");
        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues
                    .rawRendererValue,
            ).eq("P\\left(A\\mid B\\right)");
            expect(
                stateVariables[await win.resolvePath1("pair")].stateValues
                    .rawRendererValue,
            ).eq("f\\left(\\left|x\\right|\\right)");
            expect(
                stateVariables[await win.resolvePath1("ans")].stateValues
                    .creditAchieved,
            ).eq(1);
        });
    });

    it("virtual keyboard ∪ and ∩ keys type what \\cup and \\cap type", () => {
        postDoenetML(`
    <answer name="unionKeyAns">
        <mathInput name="unionKey" />
        <award><when>$unionKey = <math format="latex">(-\\infty,2)\\cup[5,\\infty)</math></when></award>
    </answer>
    <answer name="unionTypedAns">
        <mathInput name="unionTyped" />
        <award><when>$unionTyped = <math format="latex">(-\\infty,2)\\cup[5,\\infty)</math></when></award>
    </answer>
    <answer name="intersectionKeyAns">
        <mathInput name="intersectionKey" />
        <award><when>$intersectionKey = <math format="latex">(-\\infty,5]\\cap(2,\\infty)</math></when></award>
    </answer>
    <answer name="intersectionTypedAns">
        <mathInput name="intersectionTyped" />
        <award><when>$intersectionTyped = <math format="latex">(-\\infty,5]\\cap(2,\\infty)</math></when></award>
    </answer>
    `);

        cy.get("#unionTyped textarea").type(
            "(-\\infty ,2)\\cup [5,\\infty ){enter}",
            { force: true },
        );
        cy.get("#intersectionTyped textarea").type(
            "(-\\infty ,5]\\cap (2,\\infty ){enter}",
            { force: true },
        );

        cy.get("#unionKey textarea").type("(-\\infty ,2)", { force: true });
        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray .virtual-keyboard-tab-list button")
            .contains("$%∞")
            .click({ force: true });
        cy.get("#virtual-keyboard-tray .key-union")
            .should("have.attr", "title", "Type union")
            .click({ force: true });
        cy.get("#unionKey textarea").type("[5,\\infty ){enter}", {
            force: true,
        });

        cy.get("#intersectionKey textarea").type("(-\\infty ,5]", {
            force: true,
        });
        cy.get("#virtual-keyboard-tray .key-intersection")
            .should("have.attr", "title", "Type intersection")
            .click({ force: true });
        cy.get("#intersectionKey textarea").type("(2,\\infty ){enter}", {
            force: true,
        });
        cy.get("#intersectionKey .mq-editable-field").should(
            "contain.text",
            "∩",
        );

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const stateValuesOf = async (name) =>
                stateVariables[await win.resolvePath1(name)].stateValues;

            for (const [operator, command] of [
                ["union", "\\cup"],
                ["intersection", "\\cap"],
            ]) {
                const typed = (await stateValuesOf(`${operator}Typed`))
                    .rawRendererValue;
                expect(typed).to.contain(command);
                expect(
                    (await stateValuesOf(`${operator}Key`)).rawRendererValue,
                ).eq(typed);
                for (const entry of ["Typed", "Key"]) {
                    expect(
                        (await stateValuesOf(`${operator}${entry}Ans`))
                            .creditAchieved,
                        `credit of ${operator}${entry}`,
                    ).eq(1);
                }
            }
        });
    });

    it("virtual keyboard abs key after a given bar does not pair with it", () => {
        // A typed | pairs with a single bar into an absolute value. The abs
        // key asks for a new absolute value explicitly, so it must not do
        // that.
        postDoenetML(`<mathInput name="mi" />`);

        cy.get("#mi textarea").type("f(|x)", { force: true });
        cy.get("#mi .mq-editable-field").should("contain.text", "∣");
        cy.get("#mi textarea").type("{leftArrow}", { force: true });
        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray .key-abs").click({ force: true });
        cy.get("#mi textarea").type("y{enter}", { force: true });

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues
                    .rawRendererValue,
            ).eq("f\\left(\\mid x\\left|y\\right|\\right)");
        });
    });

    it("typed \\vert is a parseable bar; a forgotten | pairs with only the nearest given bar", () => {
        // `\vert` must keep producing the LaTeX `|`: the math parser rejects
        // `\vert`, which would leave the input with no value.
        postDoenetML(`
    <mathInput name="vert" />
    <mathInput name="two" />
    `);

        cy.get("#vert textarea").type("a\\vert b{enter}", { force: true });
        cy.get("#vert .mq-editable-field").should("contain.text", "a|b");

        // Two given bars in one block: unwrap the parentheses of
        // (a|b)+(c|d), leaving a∣b+c∣d. A | typed at the end pairs with only
        // the nearest bar, giving a∣b+c|d|.
        cy.get("#two textarea").type(
            "(a|b)+(c|d){home}{rightArrow}{backspace}" +
                "{rightArrow}{rightArrow}{rightArrow}{rightArrow}{rightArrow}{backspace}",
            { force: true },
        );
        cy.get("#two .mq-root-block")
            .should("contain.text", "c∣d")
            .and("not.contain.text", "(");
        cy.get("#two textarea").type("{end}|{enter}", { force: true });

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const svs = async (name) =>
                stateVariables[await win.resolvePath1(name)].stateValues;
            expect((await svs("vert")).rawRendererValue).eq("a|b");
            expect((await svs("vert")).value).eqls(["|", "a", "b"]);
            expect((await svs("two")).rawRendererValue).eq(
                "a\\mid b+c\\left|d\\right|",
            );
        });
    });

    it("deleting one bar of an absolute value leaves a single bar; typing | pairs it again", () => {
        // Students see bars, not which bars MathQuill has paired. Leaving
        // P(A|B unfinished makes MathQuill close it as P(A|B|). Deleting
        // either bar must leave the other as a single bar, and typing a bar
        // must pair with any single bar, wherever it came from.
        postDoenetML(`
    <answer name="ans">
        <mathInput name="mi" />
        <award><when>$mi = P(A|B)</when></award>
    </answer>
    <p>reopen: <mathInput name="reopen" /></p>
    <p>left: <mathInput name="left" /></p>
    <p>saved: <mathInput name="saved" prefillLatex="a\\mid b" /></p>
    <p>right: <mathInput name="right" prefillLatex="a\\mid b" /></p>
    <p>adjacent: <mathInput name="adjacent" /></p>
    <p>ghost: <mathInput name="ghost" /></p>
    <p>solid: <mathInput name="solid" /></p>
    `);

        cy.get("#mi textarea").type("P(A|B", { force: true });
        cy.get("#mi textarea").blur();
        cy.get("#mi .mq-ghost").should("not.exist");
        // Focus rather than let .type() click, which would move the cursor.
        cy.get("#mi textarea").focus();
        // Move to just after the closing bar MathQuill added when the input
        // lost focus (extra right arrows stop at the end), and delete it.
        cy.get("#mi textarea").type(
            "{rightArrow}{rightArrow}{rightArrow}{leftArrow}{backspace}{enter}",
            {
                force: true,
            },
        );
        cy.get("#mi .mq-editable-field").should("contain.text", "∣");

        cy.get("#reopen textarea").type("P(A|B", { force: true });
        cy.get("#reopen textarea").blur();
        cy.get("#reopen .mq-ghost").should("not.exist");
        cy.get("#reopen textarea").focus();
        cy.get("#reopen textarea").type(
            "{rightArrow}{rightArrow}{rightArrow}{leftArrow}{backspace}",
            {
                force: true,
            },
        );
        cy.get("#reopen .mq-editable-field").should("contain.text", "∣");
        cy.get("#reopen textarea").type("|{enter}", { force: true });

        // Deleting the opening bar leaves the closing one.
        cy.get("#left textarea").type(
            "|x|{leftArrow}{leftArrow}{leftArrow}{del}{enter}",
            {
                force: true,
            },
        );

        // A single bar loaded from LaTeX pairs with a typed bar too.
        cy.get("#saved .mq-editable-field").should("contain.text", "∣");
        cy.get("#saved textarea").focus();
        cy.get("#saved textarea").type(
            "{rightArrow}{rightArrow}{rightArrow}|{enter}",
            { force: true },
        );

        cy.get("#saved .mq-editable-field").should("not.contain.text", "∣");

        // A bar typed before the content pairs with a single bar to its
        // right.
        cy.get("#right .mq-editable-field").should("contain.text", "∣");
        cy.get("#right textarea").focus();
        cy.get("#right textarea").type("{home}|{enter}", { force: true });

        // A bar typed right next to a single bar does not pair with it, so
        // {x∣|x|<1} can be typed.
        cy.get("#adjacent textarea").type("{{}x|}{leftArrow}|x|<1{enter}", {
            force: true,
        });

        // Deleting the faint closing bar of an unfinished |B leaves a single
        // bar; deleting the only solid bar of |x removes the pair.
        cy.get("#ghost textarea").type("P(A|B{del}){enter}", { force: true });
        cy.get("#solid textarea").type("|x{leftArrow}{leftArrow}{del}{enter}", {
            force: true,
        });
        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            const latexOf = async (name) =>
                stateVariables[await win.resolvePath1(name)].stateValues
                    .rawRendererValue;
            expect(await latexOf("mi")).eq("P\\left(A\\mid B\\right)");
            expect(await latexOf("reopen")).eq(
                "P\\left(A\\left|B\\right|\\right)",
            );
            expect(await latexOf("left")).eq("x\\mid");
            expect(await latexOf("saved")).eq("a\\left|b\\right|");
            expect(await latexOf("right")).eq("\\left|a\\right|b");
            expect(await latexOf("adjacent")).eq(
                "\\left\\{x\\mid\\left|x\\right|<1\\right\\}",
            );
            expect(await latexOf("ghost")).eq("P\\left(A\\mid B\\right)");
            expect(await latexOf("solid")).eq("x");
            expect(
                stateVariables[await win.resolvePath1("ans")].stateValues
                    .creditAchieved,
            ).eq(1);
        });
    });

    it("commits the value when focus goes on from the tray to somewhere else", () => {
        // Focus moving into the tray is not the reader leaving the input, so
        // the input holds on to it. But the tray is not part of the input's
        // DOM, so focus leaving the tray again raises no further event on the
        // input: something has to watch the tray, or the value the reader
        // typed would never be committed.
        //
        // Only deliberate keyboard navigation puts focus in the tray — a key
        // press is declined — so that is what this drives.
        postDoenetML(`
    <p>a: <mathInput name="a" /></p>
    <p>a2: <math extend="$a" name="a2" /></p>
    <p>b: <mathInput name="b" /></p>
    `);

        cy.get("#a2").should("contain.text", "＿");
        cy.get("#a textarea").type("1", { force: true });
        cy.get("#a .mq-editable-field").should("contain.text", "1");
        cy.log("Not committed while the input is being edited");
        cy.get("#a2").should("contain.text", "＿");

        cy.get(".open-keyboard-button").click();
        cy.get("#virtual-keyboard-tray.open").should("exist");

        cy.log("Move focus into the tray, as a keyboard-only reader does");
        cy.get("#virtual-keyboard-tray .key-1").focus();
        cy.focused().should("match", "#virtual-keyboard-tray .key-1");
        cy.log("Still uncommitted: the reader is operating the keyboard");
        cy.get("#a2").should("contain.text", "＿");

        // `a` is still the input the keys go to, even though it no longer holds
        // `document.activeElement` — which is the whole point of recording the
        // focused input explicitly.
        cy.get("#virtual-keyboard-tray .key-2").click({ force: true });
        cy.get("#a .mq-editable-field").should("contain.text", "12");
        cy.focused().should("match", "#virtual-keyboard-tray .key-1");
        cy.get("#a2").should("contain.text", "＿");

        // Focus leaves the tray for a different input and never returns to `a`,
        // so nothing else will ever commit what was typed into it.
        cy.get("#b textarea").focus();
        cy.get("#a2").should("contain.text", "12");

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("a")].stateValues.value,
            ).eq(12);
        });
    });

    it("mathInput in a graph renders at its anchor, is editable, and binds its value", () => {
        postDoenetMLWithMathJaxPrimed(`
    <graph name="g">
        <mathInput name="mi" anchor="(3,4)" positionFromAnchor="upperright" prefill="x" />
    </graph>
    <p>value: <math extend="$mi.value" name="miv" /></p>
    <coords extend="$mi.anchor" name="mia" />
    `);

        // The MathQuill field is portaled into the graph (not rendered inline).
        cy.get("#g").find(".mq-editable-field").should("exist");
        cy.get("#g").find(".mq-editable-field").should("contain.text", "x");

        // Anchored at (3,4).
        cy.get("#mia").should("have.text", "(3,4)");
        shouldHaveMathText("#miv", "x");

        // Typing into the in-graph field updates the bound <math>.
        cy.get("#g")
            .find("textarea")
            .first()
            .focus()
            .type("{end}+1{enter}", { force: true });

        cy.get("#g").find(".mq-editable-field").should("contain.text", "x+1");
        shouldHaveMathText("#miv", "x+1");
    });

    it("mathInput in a graph moves via moveInput and respects draggable=false", () => {
        postDoenetMLWithMathJaxPrimed(`
    <graph name="g">
        <mathInput name="mi" anchor="(3,4)" />
        <mathInput name="miFixed" anchor="(1,2)" draggable="false" />
    </graph>
    <coords extend="$mi.anchor" name="mia" />
    <coords extend="$miFixed.anchor" name="miFixedA" />
    `);

        cy.get("#mia").should("have.text", "(3,4)");
        cy.get("#miFixedA").should("have.text", "(1,2)");

        // A draggable (unlabeled) input shows a drag grip; a non-draggable one
        // shows none. Only `mi` qualifies, so exactly one grip is in the graph.
        cy.get("#g").find(".mathInputGraphGrip").should("have.length", 1);

        // A draggable input's anchor round-trips through the moveInput action.
        cy.window().then(async (win) => {
            win.callAction1({
                actionName: "moveInput",
                componentIdx: await win.resolvePath1("mi"),
                args: { x: -5, y: 2 },
            });
        });
        cy.get("#mia").should("have.text", "(−5,2)");

        // A draggable="false" input ignores the move; a second move on the
        // draggable input serves as a barrier so we know both actions ran.
        cy.window().then(async (win) => {
            win.callAction1({
                actionName: "moveInput",
                componentIdx: await win.resolvePath1("miFixed"),
                args: { x: 7, y: 8 },
            });
            win.callAction1({
                actionName: "moveInput",
                componentIdx: await win.resolvePath1("mi"),
                args: { x: 6, y: -3 },
            });
        });
        cy.get("#mia").should("have.text", "(6,−3)");
        cy.get("#miFixedA").should("have.text", "(1,2)");
    });

    it("mathInput in a graph focuses on click and edits, without starting a drag", () => {
        postDoenetMLWithMathJaxPrimed(`
    <graph name="g">
        <mathInput name="mi" anchor="(3,4)" />
    </graph>
    <p>value: <math extend="$mi.value" name="miv" /></p>
    <coords extend="$mi.anchor" name="mia" />
    `);

        cy.get("#mia").should("have.text", "(3,4)");

        // A real click on the field must reach MathQuill and focus its textarea
        // (id `<name>_input`). This is the regression guard for the bug where a
        // capture-phase stopPropagation swallowed the click before it reached the
        // field, so clicking appeared to focus but typing did nothing.
        cy.get("#g").find(".mq-editable-field").first().click();
        cy.focused().should("have.attr", "id", "mi_input");

        // Typing then flows through to the bound value, and the click did not
        // drag the field (its anchor is unchanged).
        cy.focused().type("2x{enter}", { force: true });
        shouldHaveMathText("#miv", "2x");
        cy.get("#mia").should("have.text", "(3,4)");
    });

    it("mathInput in a graph shows its label beside the field (no grip)", () => {
        postDoenetMLWithMathJaxPrimed(`
    <graph name="g">
        <mathInput name="mi" anchor="(3,4)"><label>height</label></mathInput>
    </graph>
    `);

        // The label renders inside the graph as the handle beside the field, and
        // no separate grip is shown when a label is present.
        cy.get("#g").find(".mq-editable-field").should("exist");
        cy.get("#g").find("label").should("contain.text", "height");
        cy.get("#g").find(".mathInputGraphGrip").should("not.exist");
    });

    it("mathInput in a graph renders visible (theme-aware) text in dark mode", () => {
        cy.window().then((win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="g">
        <mathInput name="mi" anchor="(3,4)" prefill="x" />
    </graph>
    `,
                    darkMode: "dark",
                },
                "*",
            );
        });
        cy.get('[data-theme="dark"]').should("exist");

        // The field text must be a light color in dark mode, not the dark
        // default color JSXGraph gives its text-element rendNode (which the
        // portaled MathQuill would otherwise inherit).
        cy.get("#g")
            .find(".mq-root-block")
            .first()
            .then(($el) => {
                const color = getComputedStyle($el[0]).color;
                const sum = (color.match(/\d+(\.\d+)?/g) || [])
                    .slice(0, 3)
                    .reduce((acc, ch) => acc + parseFloat(ch), 0);
                expect(sum, `field text color ${color}`).to.be.greaterThan(450);
            });
    });

    for (const [theme, canvas] of [
        ["light", [255, 255, 255]],
        ["dark", [18, 18, 18]],
    ]) {
        it(`empty prefill slots are visible against the canvas in ${theme} mode`, () => {
            cy.window().then((win) => {
                win.postMessage(
                    {
                        doenetML: `
    <mathInput name="mi" prefillLatex="\\frac{}{} \\cdot a^{}" />
    `,
                        darkMode: theme,
                    },
                    "*",
                );
            });
            cy.get(`[data-theme="${theme}"]`).should("exist");

            // The numerator, denominator and exponent are each an empty slot,
            // shaded at least as visibly as the light-mode slots have always
            // been.
            cy.get("#mi .mq-empty:not(.mq-root-block)")
                .should("have.length", 3)
                .each(($el) => {
                    const background = getComputedStyle($el[0]).backgroundColor;
                    const slot = compositeOver(parseColor(background), canvas);
                    const ratio = contrastRatio(slot, canvas);
                    expect(
                        ratio,
                        `contrast of slot ${background} with canvas`,
                    ).to.be.at.least(1.5);
                });
        });
    }

    /**
     * Type "90" while every renderer update is held back, so that core's
     * replies to both keys reach the viewer before either key's update (as
     * they can when keys come in a burst). Then hand over the updates up to the
     * first key's: the box must still read "90". Taking that late update would
     * put "9" back in the box, and a key typed next would follow the "9".
     *
     * The document needs `<text name="iv">$mi.immediateValue</text>`, which
     * shows when the first key's update has been drawn. A key typed after
     * that point is not a reliable check: Cypress fills MathQuill's textarea
     * from its own record of the field, not from what a stale update put in it.
     */
    function typeWhileRepliesComeFirst(coreMessages) {
        // MathQuill puts a zero-width space in the field for the cursor.
        function boxShows(text) {
            cy.get("#mi .mq-root-block").should(($el) => {
                expect($el.text().replace(/\u200b/g, "")).eq(text);
            });
        }

        let control;
        cy.get("#mi textarea").should("exist");
        cy.window().then(() => {
            control = coreMessages.control;
            control.hold = true;
        });
        cy.get("#mi textarea").type("90", { force: true });

        cy.window().should(() => {
            expect(control.allActionsAnswered()).eq(true);
            expect(
                control.held.filter((u) => u.actionName === "updateRawValue"),
            ).to.have.length(2);
        });

        cy.window().then(() => {
            const firstKey = control.held.findIndex(
                (u) => u.actionName === "updateRawValue",
            );
            control.release(firstKey + 1);
        });
        cy.get("#iv").should("have.text", "9");
        boxShows("90");

        cy.get("#mi textarea").type("8", { force: true });
        cy.window().then(() => {
            control.hold = false;
            control.release();
        });

        boxShows("908");
        cy.get("#iv").should("have.text", "908");
    }

    it("keeps every key when core replies before the renderer update", () => {
        const coreMessages = {};
        cy.window().then((win) => {
            coreMessages.control = controlCoreMessages(win);
        });
        postDoenetML(`<p><mathInput name="mi" /></p>
<p><text name="iv">$mi.immediateValue</text></p>`);

        typeWhileRepliesComeFirst(coreMessages);

        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues
                    .rawRendererValue,
            ).eq("908");
        });
    });

    it("keeps every key in an answer when core replies before the renderer update", () => {
        const coreMessages = {};
        cy.window().then((win) => {
            coreMessages.control = controlCoreMessages(win);
        });
        postDoenetML(`<p><answer name="ans">
  <mathInput name="mi" />
  <award><when>$mi = 908</when></award>
</answer></p>
<p><text name="iv">$mi.immediateValue</text></p>`);

        typeWhileRepliesComeFirst(coreMessages);

        cy.get("#mi textarea").type("{enter}", { force: true });
        cy.get("#mi_button").should("contain.text", "Correct");
        cy.window().then(async (win) => {
            const stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("ans")].stateValues
                    .creditAchieved,
            ).eq(1);
        });
    });
});

// Parse a computed color, which is `rgb()`/`rgba()` with 0-255 channels or,
// for a `color-mix()`, `color(srgb ...)` with 0-1 channels.
function parseColor(color) {
    const numbers = (color.match(/\d*\.?\d+/g) || []).map(Number);
    if (color.startsWith("color(")) {
        const [r, g, b, a = 1] = numbers;
        return [r * 255, g * 255, b * 255, a];
    }
    const [r, g, b, a = 1] = numbers;
    return [r, g, b, a];
}

function compositeOver([r, g, b, a], background) {
    return [r, g, b].map((c, i) => c * a + background[i] * (1 - a));
}

function contrastRatio(color1, color2) {
    const luminance = (rgb) => {
        const [r, g, b] = rgb.map((c) => {
            const s = c / 255;
            return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    const l1 = luminance(color1);
    const l2 = luminance(color2);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

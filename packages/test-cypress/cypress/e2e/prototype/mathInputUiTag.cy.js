/**
 * `tagSpecific/mathinput.cy.js`, the cases that run as written, ported to the
 * prototype viewer on the cells core (#2934). Elements are found by author
 * name (#3352). A case that fails for a recorded reason is a known failure
 * naming its issue (`knownFailure` in `./prototype.js`).
 *
 * Not ported here, by the reason the original can't run on the prototype
 * as written (state variables and internal ids, host flags, reload):
 * - "natural input to sqrt": state vars
 * - "prefillLatex renders angle brackets written without \\left and \\right": state vars
 * - "set value from immediateValue on reload": host flags
 * - "preview shows parse error message for invalid raw latex": state vars
 * - "preview shows parse error message: start with invalid symbol": state vars
 * - "preview shows parse error message: change to including invalid symbol": state vars
 * - "preview shows parse error message from prefillLatex": state vars
 * - "virtual keyboard types into the focused math input without taking focus from it": state vars
 * - "typed | closed by an enclosing bracket becomes a given bar, not an absolute value": state vars
 * - "virtual keyboard | key behaves like a typed bar": state vars
 * - "virtual keyboard abs key after a given bar does not pair with it": state vars
 * - "typed \\vert is a parseable bar; a forgotten | pairs with only the nearest given bar": state vars
 * - "deleting one bar of an absolute value leaves a single bar; typing | pairs it again": state vars
 * - "commits the value when focus goes on from the tray to somewhere else": state vars
 * - "mathInput in a graph moves via moveInput and respects draggable=false": state vars
 * - "mathInput in a graph renders visible (theme-aware) text in dark mode": unusual load
 * - "keeps every key when core replies before the renderer update": state vars
 * - "keeps every key in an answer when core replies before the renderer update": state vars
 */
import {
    mathTextContainsExpected,
    mathTextDoesNotContainExpected,
    mathTextDoesNotMatchExpected,
    mathTextMatchesExpected,
    toMathJaxString,
} from "../../../src/util/mathDisplay";
import { controlCoreMessages } from "../../support/coreMessages";

function postDoenetML(doenetML) {
    loadPrototype(doenetML);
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
import { knownFailure, loadPrototype, openInlineChoiceMenu } from "./prototype";

const getOpenInlineChoiceMenu = openInlineChoiceMenu;

describe("Prototype mathInput UI Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("check ignoreUpdate bug 1", () => {
        // if set core to delay 1 second on updates
        // then the refresh on blur (from the focus field recoil atoms changing)
        // would cause rendererValue.current to be changed to the old SV value
        // as the update wouldn't be ignored

        loadPrototype(`
  <p>n: <mathInput name="n" prefill="10" /></p>
  <p>Value of n: <math extend="$n" name="n2"/></p>
  `);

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

        loadPrototype(`
    <p>c: <mathInput name="c" prefill="x" /></p>
    <p>c2: <math extend="$c" name="c2" /></p>
    <p>d: <mathInput name="d" /></p>

    `);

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

    knownFailure(
        "#3960",
        "a math input ignores minWidth",
        "minWidth attribute",
        () => {
            loadPrototype(`
      <p>Specify min width: <mathInput name="mw" prefill="0" /></p>

      <p>Result: <mathInput minWidth="$mw" name="result" /></p>
  `);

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
        },
    );

    knownFailure(
        "#2927",
        "the prototype draws no description",
        "with description",
        () => {
            loadPrototype(`
    <mathInput name="mi">
        <shortDescription>Enter something</shortDescription>
        <description>
            <p>Type what you like.</p>
            <p>Including math: <m name="m">x^2+1</m></p>
        </description>
    </mathInput>

    `);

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
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "preview lifecycle with showPreview",
        () => {
            postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><textInput name="ti" /></p>
    `);

            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.get("#mi textarea").focus();
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.get("#mi textarea").type("x+1", { force: true });

            cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
            shouldContainMathText("#mi-preview", "x+1");

            cy.get("#mi textarea").type("^2", { force: true });
            shouldContainMathText("#mi-preview", "x+12");

            cy.get("#ti_input").focus();
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.get("#mi textarea").focus();
            cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
            shouldContainMathText("#mi-preview", "x+12");
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "debounces preview opening and updates while focused",
        () => {
            postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" showPreview /></p>
    <p><math name="iv" extend="$mi.immediateValue" /></p>
    `);

            cy.get("#mi textarea").focus().type("x", { force: true });
            shouldHaveMathText("#iv", "x");
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.wait(600);
            cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
            shouldContainMathText("#mi-preview", "x");

            cy.get("#mi textarea").type("+1", { force: true });
            shouldHaveMathText("#iv", "x+1");
            shouldNotContainMathText("#mi-preview", "x+1");

            cy.wait(600);
            shouldContainMathText("#mi-preview", "x+1");
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "syncs preview immediately on blur when focus moves to preview",
        () => {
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
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "Escape closes preview and returns focus to math input",
        () => {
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
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.wait(600);
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "Escape in math input closes preview until next interaction",
        () => {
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
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.wait(600);
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );

            cy.get("#mi textarea").type("+1", { force: true });
            shouldHaveMathText("#iv", "x+1");
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );
            cy.wait(600);
            cy.get("#mi [data-test='MathInput Preview']").should("be.visible");
            shouldContainMathText("#mi-preview", "x+1");
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "aria-details adds preview id only while preview is open",
        () => {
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
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );
            cy.get("#mi textarea").should(
                "have.attr",
                "aria-details",
                "mi-description-content",
            );
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "keeps preview open when focus moves into preview content",
        () => {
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
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "keeps preview open briefly during wheel interaction",
        () => {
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
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "inherits preview from answer showPreview",
        () => {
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
            cy.get("#mi [data-test='MathInput Preview']").should(
                "not.be.visible",
            );
        },
    );

    knownFailure(
        "#2928",
        "the prototype math input has no preview",
        "does not show preview when showPreview is not set",
        () => {
            postDoenetMLWithMathJaxPrimed(`
    <p><mathInput name="mi" /></p>
    <p><math name="iv" extend="$mi.immediateValue" /></p>
    `);

            cy.get("#mi textarea").type("x+1", { force: true });
            shouldHaveMathText("#iv", "x+1");
            cy.get("#mi [data-test='MathInput Preview']").should("not.exist");
        },
    );

    it("without description", () => {
        loadPrototype(`
    <mathInput name="mi">
        <shortDescription>Enter something</shortDescription>
    </mathInput>

    `);

        cy.get("#mi").should("be.visible");
        cy.get("#mi [data-test='Description Button']").should("not.exist");
        cy.get("#mi [data-test='Description']").should("not.exist");
        cy.get("#mi textarea").should("not.have.attr", "aria-details");
    });

    knownFailure(
        "#3348",
        "the prototype has no labelPosition",
        "labelPosition start and end",
        () => {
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
        },
    );

    knownFailure(
        "#3960",
        "a wrapped label doesn't line up with its input",
        "input follows the last line of a wrapped label, not the first (#1245)",
        () => {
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
        },
    );

    knownFailure(
        "#2928",
        "function names don't reach the prototype MathQuill field",
        "additionalFunctionNames and removedFunctionNames flow through to MathQuill auto-formatting",
        () => {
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
            loadPrototype(`
    <p><mathInput name="defaults" /></p>
    <p><mathInput name="removed" removedFunctionNames="min" /></p>
    <p><mathInput name="added" additionalFunctionNames="erf" /></p>
    `);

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
            cy.get("#added .mq-editable-field .mq-operator-name").should(
                "exist",
            );
        },
    );

    knownFailure(
        "#2928",
        "function names don't reach the prototype MathQuill field",
        "resetFunctionNames='' mounts without crashing and disables auto-formatting",
        () => {
            // Regression: handing MathQuill an empty `autoOperatorNames`
            // string crashes the `EditableMathField` mount (#1205). The
            // renderer now substitutes a sentinel when the effective list
            // is empty, so the mount succeeds and no real identifier
            // auto-formats. Confirm both halves: the field renders, and
            // typing a default-list identifier (`min`) does NOT add the
            // `mq-operator-name` class that signals function formatting.
            loadPrototype(`
    <p><mathInput name="empty" resetFunctionNames="" /></p>
    <p><mathInput name="defaults" /></p>
    `);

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
        },
    );

    knownFailure(
        "#3677",
        "an input has no focused prop on the cells core",
        "focused state variable updates on focus and blur",
        () => {
            loadPrototype(`
    <p><mathInput name="mi">
      <label>hello</label>
    </mathInput></p>
    <p name="fv">focused: <boolean extend="$mi.focused" /></p>
    `);

            cy.get("#fv").should("have.text", "focused: false");

            cy.log("Focus the math input: focused becomes true");
            cy.get("#mi textarea").focus();
            cy.get("#fv").should("have.text", "focused: true");

            cy.log("Blur the math input: focused becomes false");
            cy.get("#mi textarea").blur();
            cy.get("#fv").should("have.text", "focused: false");
        },
    );

    knownFailure(
        "#3347",
        "a math input placed in a graph",
        "mathInput in a graph renders at its anchor, is editable, and binds its value",
        () => {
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

            cy.get("#g")
                .find(".mq-editable-field")
                .should("contain.text", "x+1");
            shouldHaveMathText("#miv", "x+1");
        },
    );

    knownFailure(
        "#3347",
        "a math input placed in a graph",
        "mathInput in a graph focuses on click and edits, without starting a drag",
        () => {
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
        },
    );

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

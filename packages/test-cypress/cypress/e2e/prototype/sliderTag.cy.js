/**
 * `tagSpecific/slider.cy.js`, ported to the prototype viewer on the cells
 * core (#2934, family 4 of `doenetml-prototype/docs/cypress-specs.md`).
 * Elements are found by author name (#3352). The prototype's slider is a
 * native range input, `#s_input`, whose value is the slider's value;
 * `DoenetViewer`'s, `#s`, holds the index of its value. A drag is the range
 * input's `input` event, as in the original.
 *
 * The prototype's slider has no items other than numbers from `from` to
 * `to` by `step` (#3348): those cases are recorded known failures.
 *
 * The original's "enter x, ignored" step is its own case here, "a math
 * input bound to a slider goes back to the slider's value after an entry it
 * refuses", so the rest of its case runs apart from it.
 *
 * Every case of the original is ported.
 */
import { knownFailure, loadPrototype } from "./prototype";

/** Drag the range input `selector` to `value`: set it as a reader's drag
 * does, through the native setter, so React sees the change, then send the
 * `input` event. */
function drag(selector, value) {
    cy.get(selector).then(($el) => {
        const el = $el[0];
        const win = el.ownerDocument.defaultView;
        Object.getOwnPropertyDescriptor(
            win.HTMLInputElement.prototype,
            "value",
        ).set.call(el, String(value));
        el.dispatchEvent(new win.Event("input", { bubbles: true }));
    });
}

describe("Prototype slider tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("move two number slider", () => {
        loadPrototype(`
  <slider name="s">
    <number>1</number>
    <number>2</number>
  </slider>
  <p>Value: <number name="sv">$s</number></p>
  `);

        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").should("have.value", "1");

        cy.log("less than half way, stays at 1");
        drag("#s_input", "1.4");
        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").should("have.value", "1");

        cy.log("past halfway, goes to 2");
        drag("#s_input", "1.6");
        cy.get("#sv").should("have.text", "2");
        cy.get("#s_input").should("have.value", "2");
    });

    it("a slider of numbers moves between them with the keys (CORE-REQUESTS row 26)", () => {
        // Its range input runs over the numbers themselves, where the
        // browser's own arrow keys don't step; DoenetViewer's moves to the
        // next or previous number.
        loadPrototype(`
  <slider name="s">
    <number>1</number>
    <number>2</number>
    <number>5</number>
  </slider>
  <p>Value: <number name="sv">$s</number></p>
  `);

        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").trigger("keydown", { key: "ArrowRight" });
        cy.get("#sv").should("have.text", "2");
        cy.get("#s_input").should("have.value", "2");
        cy.get("#s_input").trigger("keydown", { key: "ArrowUp" });
        cy.get("#sv").should("have.text", "5");
        cy.get("#s_input").trigger("keydown", { key: "ArrowRight" });
        cy.get("#sv").should("have.text", "5");
        cy.get("#s_input").trigger("keydown", { key: "Home" });
        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").trigger("keydown", { key: "End" });
        cy.get("#sv").should("have.text", "5");
        cy.get("#s_input").trigger("keydown", { key: "ArrowLeft" });
        cy.get("#sv").should("have.text", "2");
        cy.get("#s_input").should("have.value", "2");
    });

    it("no arguments, default to number slider from 0 to 10", () => {
        loadPrototype(`
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
  <p>Change value: <mathInput name="mi" bindValueTo="$s" /></p>
  <p>
    <booleanInput name="bi"/>
    <boolean name="b" extend="$bi" />
  </p>
    `);

        cy.get("#sv").should("have.text", "0");
        cy.get("#s_input").should("have.value", "0");
        cy.get("#mi .mq-editable-field").should("contain.text", "0");

        cy.log("drag handle to 1");
        drag("#s_input", 1);
        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").should("have.value", "1");
        cy.get("#mi .mq-editable-field").should("contain.text", "1");

        cy.log("drag handle to 9");
        drag("#s_input", 9);
        cy.get("#sv").should("have.text", "9");
        cy.get("#s_input").should("have.value", "9");
        cy.get("#mi .mq-editable-field").should("contain.text", "9");

        cy.log("enter 2.5: the slider rounds it to its step");
        cy.get("#mi textarea").type("{end}{backspace}2.5{enter}", {
            force: true,
        });
        cy.get("#sv").should("have.text", "3");
        cy.get("#s_input").should("have.value", "3");
        cy.get("#mi .mq-editable-field").should("contain.text", "3");

        cy.log("past the end sets it to the maximum, 10");
        cy.get("#mi textarea").type(
            "{ctrl+home}{shift+end}{backspace}29{enter}",
            { force: true },
        );
        cy.get("#sv").should("have.text", "10");
        cy.get("#s_input").should("have.value", "10");
        cy.get("#mi .mq-editable-field").should("contain.text", "10");
    });

    it("a math input bound to a slider goes back to the slider's value after an entry it refuses", () => {
        loadPrototype(`
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
  <p>Change value: <mathInput name="mi" bindValueTo="$s" /></p>
  <p>
<booleanInput name="bi"/>
<boolean name="b" extend="$bi" />
  </p>
`);

        cy.get("#mi textarea").type("{end}{backspace}3{enter}", {
            force: true,
        });
        cy.get("#sv").should("have.text", "3");

        cy.log("enter x, ignored");
        cy.get("#mi textarea").type(
            "{ctrl+home}{shift+end}{backspace}x{enter}",
            { force: true },
        );
        // The booleanInput is a wait, since the above has no effect.
        cy.get("#bi_input").click({ force: true });
        cy.get("#b").should("have.text", "true");
        cy.get("#sv").should("have.text", "3");
        cy.get("#s_input").should("have.value", "3");
        cy.get("#mi .mq-editable-field").should("contain.text", "3");
        cy.get("#mi .mq-editable-field").should("not.contain.text", "x");
    });

    it("label with math", () => {
        loadPrototype(`
  <slider name="s"><label>Hello <m>x^2</m></label></slider>
  <p>Value: <number name="sv">$s</number></p>
    `);

        cy.get("#sv").should("have.text", "0");
        cy.get("#s_input").should("have.value", "0");
        cy.get("#s").should("contain.text", "Hello");
        cy.get("#s mjx-container").should("exist");

        cy.log("drag handle to 1");
        drag("#s_input", 1);
        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").should("have.value", "1");
        cy.get("#s").should("contain.text", "1");
    });

    it("change by clicking tick label", () => {
        loadPrototype(`
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
`);

        cy.get("#sv").should("have.text", "0");
        cy.get("#s-datalist option:nth-child(3)").click();
        cy.get("#sv").should("have.text", "2");
        cy.get("#s_input").should("have.value", "2");
    });

    it("show controls", () => {
        loadPrototype(`
  <slider name="s" showControls />
  <p>Value: <number name="sv">$s</number></p>
`);

        cy.get("#sv").should("have.text", "0");
        cy.get("#s-prevbutton").should("be.disabled");
        cy.get("#s-nextbutton").should("not.be.disabled");

        cy.get("#s-nextbutton").click();
        cy.get("#sv").should("have.text", "1");
        cy.get("#s_input").should("have.value", "1");
        cy.get("#s-prevbutton").should("not.be.disabled");

        cy.get("#s-prevbutton").click();
        cy.get("#sv").should("have.text", "0");
        cy.get("#s-prevbutton").should("be.disabled");
    });

    it("slider handle snaps to core-constrained on mouseup", () => {
        loadPrototype(`
  <slider name="s1" step="2"><label><m>s_1</m></label></slider>
  <slider name="s2" step="1" bindValueTo="$s1"><label><m>s_2</m></label></slider>
  <p>s1 value: <number name="sv1">$s1</number></p>
  <p>s2 value: <number name="sv2">$s2</number></p>
    `);

        cy.get("#sv1").should("have.text", "0");
        cy.get("#sv2").should("have.text", "0");
        cy.get("#s1_input").should("have.value", "0");
        cy.get("#s2_input").should("have.value", "0");

        cy.log("drag s2 to 5: the core rounds both sliders to 6");
        cy.get("#s2_input").trigger("mousedown");
        drag("#s2_input", 5);

        // While the drag is held, the dragged handle stays where the pointer
        // put it; the other slider already shows the core's value.
        cy.get("#sv1").should("have.text", "6");
        cy.get("#sv2").should("have.text", "6");
        cy.get("#s1_input").should("have.value", "6");
        cy.get("#s2_input").should("have.value", "5");

        cy.get("#s2_input").trigger("mouseup");

        cy.get("#sv1").should("have.text", "6");
        cy.get("#sv2").should("have.text", "6");
        cy.get("#s1_input").should("have.value", "6");
        cy.get("#s2_input").should("have.value", "6");
    });

    it("slider handle does not flash back to its old value after a click", () => {
        // The click below is dispatched within a single task: React renders
        // between the events, in microtasks, but the core's answer arrives
        // as a worker message, a later task. So the core cannot answer
        // before mouseup, and every value React writes to the handle in
        // between is recorded.
        loadPrototype(`
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
    `);

        cy.get("#sv").should("have.text", "0");
        cy.get("#s_input").should("have.value", "0");

        const handleValues = [];

        cy.get("#s_input").then(async ($el) => {
            const el = $el[0];
            const win = el.ownerDocument.defaultView;

            // Wrap whatever setter is on the element (React's value tracker
            // installs its own), so React's bookkeeping keeps working.
            const descriptor =
                Object.getOwnPropertyDescriptor(el, "value") ??
                Object.getOwnPropertyDescriptor(
                    win.HTMLInputElement.prototype,
                    "value",
                );
            Object.defineProperty(el, "value", {
                configurable: true,
                get() {
                    return descriptor.get.call(this);
                },
                set(v) {
                    handleValues.push(String(v));
                    descriptor.set.call(this, v);
                },
            });

            async function flushMicrotasks() {
                for (let i = 0; i < 10; i++) {
                    await Promise.resolve();
                }
            }

            el.dispatchEvent(
                new win.MouseEvent("mousedown", { bubbles: true }),
            );
            await flushMicrotasks();
            // Set it as a reader's drag does, past React's tracker.
            Object.getOwnPropertyDescriptor(
                win.HTMLInputElement.prototype,
                "value",
            ).set.call(el, "7");
            el.dispatchEvent(new win.Event("input", { bubbles: true }));
            await flushMicrotasks();
            el.dispatchEvent(new win.MouseEvent("mouseup", { bubbles: true }));
            await flushMicrotasks();
        });

        cy.get("#sv").should("have.text", "7");
        cy.get("#s_input")
            .should("have.value", "7")
            .then(() => {
                // React never put the handle back at 0 while the core
                // caught up.
                expect(handleValues).not.to.include("0");
            });
    });

    it("slider computes values from its current from and step", () => {
        loadPrototype(`
  <p>f = <number name="f">0</number>, st = <number name="st">1</number></p>
  <p>
    <updateValue name="uvf" target="$f" newValue="100"><label>change f</label></updateValue>
    <updateValue name="uvst" target="$st" newValue="5"><label>change st</label></updateValue>
  </p>
  <slider name="sFrom" from="$f" to="$f+10" />
  <slider name="sStep" from="0" to="20" step="$st" />
  <p>Values: <number name="vFrom">$sFrom</number>, <number name="vStep">$sStep</number></p>
    `);

        cy.get("#vFrom").should("have.text", "0");
        cy.get("#vStep").should("have.text", "0");

        cy.get("#uvf_button").click();
        cy.get("#uvst_button").click();
        cy.get("#f").should("have.text", "100");
        cy.get("#st").should("have.text", "5");
        cy.get("#vFrom").should("have.text", "100");
        cy.get("#sFrom_input").should("have.value", "100");

        cy.log("dragging uses the current settings");
        drag("#sFrom_input", 104);
        cy.get("#vFrom").should("have.text", "104");
        cy.get("#sFrom_input").should("have.value", "104");

        drag("#sStep_input", 5);
        cy.get("#vStep").should("have.text", "5");
        cy.get("#sStep_input").should("have.value", "5");
    });

    knownFailure(
        "#3348",
        "the prototype has no text slider",
        "a text slider takes its current items",
        () => {
            loadPrototype(`
  <p>x = <text name="x">b</text></p>
  <updateValue name="uvx" target="$x" newValue="q" type="text"><label>change x</label></updateValue>
  <slider name="sText" type="text"><text>a</text><text>$x</text><text>c</text></slider>
  <p>Value: <text name="vText">$sText</text></p>
    `);

            cy.get("#vText").should("have.text", "a");
            cy.get("#uvx_button").click();
            cy.get("#x").should("have.text", "q");
            drag("#sText_input", 1);
            cy.get("#vText").should("have.text", "q");
        },
    );

    it("sizes an authored percentage width against the column", () => {
        // A slider's authored percentage width is a share of the column
        // it is in, not of its own content.
        loadPrototype(`
  <slider name="sPx" from="0" to="10" />
  <slider name="sPct" from="0" to="10" width="50%" />
  <p name="ready">ready</p>
    `);

        cy.get("#ready").should("have.text", "ready");

        // A few px of slack: the range input's thumb overhangs its track.
        cy.get("#sPx_input").should(($el) => {
            expect($el[0].getBoundingClientRect().width).to.be.closeTo(300, 4);
        });

        cy.get(".doenet-document").then(($doc) => {
            const style = getComputedStyle($doc[0]);
            const columnWidth =
                $doc[0].getBoundingClientRect().width -
                parseFloat(style.paddingInlineStart) -
                parseFloat(style.paddingInlineEnd);
            cy.get("#sPct_input").should(($el) => {
                expect($el[0].getBoundingClientRect().width).to.be.closeTo(
                    columnWidth / 2,
                    4,
                );
            });
        });
    });
});

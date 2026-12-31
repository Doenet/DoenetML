import { toMathJaxString } from "../../../../../test-cypress/src/util/mathDisplay";

describe("Slider Tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("move two number slider", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="s">
    <number>1</number>
    <number>2</number>
  </slider>
  <p>Value: <number name="sv">$s</number></p>
  `,
                },
                "*",
            );
        });

        cy.get("#sv").should("have.text", "1");
        cy.get("#s").should("have.value", "0");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            let slider1value =
                stateVariables[await win.resolvePath1("s")].stateValues.value;
            expect(slider1value).eq(1);
        });

        cy.log("less than half way, stays at 1");
        cy.get("#s").invoke("val", "0.4").trigger("input");

        cy.get("#sv").should("have.text", "1");
        cy.get("#s").should("have.value", "0");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            let slider1value =
                stateVariables[await win.resolvePath1("s")].stateValues.value;
            expect(slider1value).eq(1);
        });

        cy.log("past halfway, goes to 2");
        cy.get("#s").invoke("val", "0.6").trigger("input");

        cy.get("#sv").should("have.text", "2");
        cy.get("#s").should("have.value", "1");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            let slider1value =
                stateVariables[await win.resolvePath1("s")].stateValues.value;
            expect(slider1value).eq(2);
        });
    });

    it("no arguments, default to number slider from 0 to 10", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <document name="doc">
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
  <p>Change value: <mathInput name="mi" bindValueTo="$s" /></p>
  <p>
    <booleanInput name="bi"/>
    <boolean name="b" extend="$bi" />
  </p>
  </document>
    `,
                },
                "*",
            );
        });

        cy.get("#sv").should("have.text", "0");
        cy.get("#s").should("have.value", "0");

        cy.get("#mi" + " .mq-editable-field").should("contain.text", "0");
        // cy.get("#mi" + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal("0");
        //     });

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(0);
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(0);
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues.value,
            ).eq(0);
        });

        cy.log("drag handle to 1");
        cy.get("#s").invoke("val", 1).trigger("input");

        cy.get("#sv").should("have.text", "1");
        cy.get("#s").should("have.value", "1");
        cy.get("#mi" + " .mq-editable-field").should("contain.text", "1");
        // cy.get("#mi" + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal("1");
        //     });

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(1);
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(1);
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues.value,
            ).eq(1);
        });

        cy.log("drag handle to 9");
        cy.get("#s").invoke("val", "9").trigger("input");

        cy.get("#sv").should("have.text", "9");
        cy.get("#s").should("have.value", "9");
        cy.get("#mi" + " .mq-editable-field").should("contain.text", "9");
        // cy.get("#mi" + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal("9");
        //     });

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(9);
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(9);
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues.value,
            ).eq(9);
        });

        cy.log("enter 2.5");

        cy.get("#mi" + " textarea").type("{end}{backspace}2.5{enter}", {
            force: true,
        });

        cy.get("#sv").should("have.text", "3");
        cy.get("#s").should("have.value", "3");
        cy.get("#mi" + " .mq-editable-field").should("contain.text", "3");
        // cy.get("#mi" + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal("3");
        //     });

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(3);
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(3);
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues.value,
            ).eq(3);
        });

        cy.log("enter x, ignored");

        cy.get("#mi" + " textarea").type(
            "{ctrl+home}{shift+end}{backspace}x{enter}",
            { force: true },
        );
        // use booleanInput to wait, since above has no effect
        cy.get("#bi").click();
        cy.get("#b").should("have.text", "true");

        cy.get("#sv").should("have.text", "3");
        cy.get("#s").should("have.value", "3");
        cy.get("#mi" + " .mq-editable-field").should("contain.text", "3");
        // cy.get("#mi" + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal("3");
        //     });

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(3);
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(3);
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues.value,
            ).eq(3);
        });

        cy.log(
            "drag handle past below document and past end sets to maximum 10",
        );
        cy.get("#s").invoke("val", 29).trigger("input");

        cy.get("#sv").should("have.text", "10");
        cy.get("#s").should("have.value", "10");
        cy.get("#mi" + " .mq-editable-field").should("contain.text", "10");
        // cy.get("#mi" + " .mq-editable-field")
        //     .invoke("text")
        //     .then((text) => {
        //         expect(text.replace(/[\s\u200B-\u200D\uFEFF]/g, "")).equal(
        //             "10",
        //         );
        //     });

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(10);
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(10);
            expect(
                stateVariables[await win.resolvePath1("mi")].stateValues.value,
            ).eq(10);
        });
    });

    it("label with math", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="s"><label>Hello <m>x^2</m></label></slider>
  <p>Value: <number name="sv">$s</number></p>
    `,
                },
                "*",
            );
        });

        cy.get("#sv").should("have.text", "0");
        cy.get("#s").should("have.value", "0");

        cy.get("#s-label").should(
            "contain.text",
            `Hello ${toMathJaxString(`x2 = 0`)}`,
        );

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(0);
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.label,
            ).eq("Hello \\(x^2\\)");
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(0);
        });

        cy.log("drag handle to 1");
        cy.get("#s").invoke("val", 1).trigger("input");

        cy.get("#sv").should("have.text", "1");
        cy.get("#s").should("have.value", "1");

        cy.get("#s-label").should(
            "contain.text",
            `Hello ${toMathJaxString(`x2 = 1`)}`,
        );

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.value,
            ).eq(1);
            expect(
                stateVariables[await win.resolvePath1("s")].stateValues.label,
            ).eq("Hello \\(x^2\\)");
            expect(
                stateVariables[await win.resolvePath1("sv")].stateValues.value,
            ).eq(1);
        });
    });

    it("change by clicking tick label", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
    `,
                },
                "*",
            );
        });

        cy.get("#sv").should("have.text", "0");
        cy.get("#s").should("have.value", "0");

        cy.get("#s-datalist option:nth-child(3)").click();

        cy.get("#sv").should("have.text", "2");
        cy.get("#s").should("have.value", "2");
    });

    it("show controls", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="s" showControls />
  <p>Value: <number name="sv">$s</number></p>
    `,
                },
                "*",
            );
        });

        cy.get("#sv").should("have.text", "0");
        cy.get("#s").should("have.value", "0");
        cy.get("#s-prevbutton").should("be.disabled");
        cy.get("#s-nextbutton").should("not.be.disabled");

        cy.get("#s-nextbutton").click();
        cy.get("#sv").should("have.text", "1");
        cy.get("#s").should("have.value", "1");
        cy.get("#s-prevbutton").should("not.be.disabled");
        cy.get("#s-nextbutton").should("not.be.disabled");

        cy.get("#s-prevbutton").click();
        cy.get("#sv").should("have.text", "0");
        cy.get("#s").should("have.value", "0");
        cy.get("#s-prevbutton").should("be.disabled");
        cy.get("#s-nextbutton").should("not.be.disabled");

        cy.get("#s-datalist option:nth-child(11)").click();
        cy.get("#sv").should("have.text", "10");
        cy.get("#s").should("have.value", "10");
        cy.get("#s-prevbutton").should("not.be.disabled");
        cy.get("#s-nextbutton").should("be.disabled");
        cy.get("#s-prevbutton").click();

        cy.get("#sv").should("have.text", "9");
        cy.get("#s").should("have.value", "9");
        cy.get("#s-prevbutton").should("not.be.disabled");
        cy.get("#s-nextbutton").should("not.be.disabled");
    });

    it("slider handle snaps to core-constrained on mouseup", () => {
        // Regression: s2 is bound to s1 (step=2), so Core forces both sliders
        // onto even numbers. When the user drags s2's handle to an odd index,
        // Core rounds to the nearest even value. During drag we keep optimistic
        // handle position and snap to Core-constrained value on mouseup.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="s1" step="2"><label><m>s_1</m></label></slider>
  <slider name="s2" step="1" bindValueTo="$s1"><label><m>s_2</m></label></slider>
  <p>s1 value: <number name="sv1">$s1</number></p>
  <p>s2 value: <number name="sv2">$s2</number></p>
    `,
                },
                "*",
            );
        });

        // Initial state: both sliders at value 0
        cy.get("#sv1").should("have.text", "0");
        cy.get("#sv2").should("have.text", "0");
        // s1: step=2, from=0 to 10 → values 0,2,4,6,8,10 (6 items); index 0 = value 0
        cy.get("#s1").should("have.value", "0");
        // s2: step=1, from=0 to 10 → 11 items; index 0 = value 0
        cy.get("#s2").should("have.value", "0");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s1")].stateValues.value,
            ).eq(0);
            expect(
                stateVariables[await win.resolvePath1("s2")].stateValues.value,
            ).eq(0);
        });

        cy.log(
            "drag s2 handle to index 5 (value 5); core rounds both sliders up to 6",
        );
        // s2 index 5 = value 5. Core finds nearest even for s1: round((5-0)/2)=3
        // → s1 value = 6. s2 is bound to s1, so s2 value also becomes 6.
        // The handle should remain optimistic (index 5) while dragging.
        cy.get("#s2").trigger("mousedown");
        cy.get("#s2").invoke("val", 5).trigger("input");

        cy.get("#sv1").should("have.text", "6");
        cy.get("#sv2").should("have.text", "6");

        // s1: index 3 corresponds to value 6 in the 0,2,4,6,8,10 sequence
        cy.get("#s1").should("have.value", "3");
        // While transient drag is active, the displayed handle index remains optimistic.
        cy.get("#s2").should("have.value", "5");

        cy.get("#s2").trigger("mouseup");

        // s2: index 6 corresponds to value 6 in the 0..10 step-1 sequence
        // and should only snap at mouseup.
        cy.get("#s2").should("have.value", "6");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("s1")].stateValues.value,
            ).eq(6);
            expect(
                stateVariables[await win.resolvePath1("s2")].stateValues.value,
            ).eq(6);
        });
    });

    it("slider handle does not flash back to its old value after a click", () => {
        // Regression: the renderer used to resync its handle to core's index
        // as soon as the mouse went up. If core had not answered the click by
        // then, the handle jumped back to its old value until core caught up.
        // The click below is dispatched within a single task: React renders
        // between the events, in microtasks, but core's answer arrives as a
        // worker message, a later task. So core cannot answer before mouseup,
        // and every value React writes to the handle in between is recorded.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="s" />
  <p>Value: <number name="sv">$s</number></p>
    `,
                },
                "*",
            );
        });

        cy.get("#sv").should("have.text", "0");
        cy.get("#s").should("have.value", "0");

        const handleValues = [];

        cy.get("#s").then(async ($el) => {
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

            // Let React render each event before the next one, as it would
            // for a real click, without yielding to the worker.
            async function flushMicrotasks() {
                for (let i = 0; i < 10; i++) {
                    await Promise.resolve();
                }
            }

            el.dispatchEvent(
                new win.MouseEvent("mousedown", { bubbles: true }),
            );
            await flushMicrotasks();
            descriptor.set.call(el, "7");
            el.dispatchEvent(new win.Event("input", { bubbles: true }));
            await flushMicrotasks();
            el.dispatchEvent(new win.MouseEvent("mouseup", { bubbles: true }));
            await flushMicrotasks();
        });

        cy.get("#sv").should("have.text", "7");
        cy.get("#s")
            .should("have.value", "7")
            .then(() => {
                expect(handleValues).not.include("0");
            });
    });

    it("slider computes values from its current from, step, and items", () => {
        // Regression: the renderer turned the handle's index into a value with
        // the from, step, and items it first rendered with, so after they
        // changed it sent values from the old range.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <p>f = <number name="f">0</number>, st = <number name="st">1</number>, x = <text name="x">b</text></p>
  <p>
    <updateValue name="uvf" target="$f" newValue="100"><label>change f</label></updateValue>
    <updateValue name="uvst" target="$st" newValue="5"><label>change st</label></updateValue>
    <updateValue name="uvx" target="$x" newValue="q" type="text"><label>change x</label></updateValue>
  </p>
  <slider name="sFrom" from="$f" to="$f+10" showControls />
  <slider name="sStep" from="0" to="20" step="$st" showControls />
  <slider name="sText" type="text" showControls><text>a</text><text>$x</text><text>c</text></slider>
  <p>Values: <number name="vFrom">$sFrom</number>, <number name="vStep">$sStep</number>, <text name="vText">$sText</text></p>
    `,
                },
                "*",
            );
        });

        cy.get("#vFrom").should("have.text", "0");
        cy.get("#vStep").should("have.text", "0");
        cy.get("#vText").should("have.text", "a");

        cy.get("#uvf").click();
        cy.get("#uvst").click();
        cy.get("#uvx").click();
        cy.get("#f").should("have.text", "100");
        cy.get("#st").should("have.text", "5");
        cy.get("#x").should("have.text", "q");
        cy.get("#vFrom").should("have.text", "100");
        cy.get("#sFrom").should("have.value", "0");

        cy.get("#sFrom-nextbutton").click();
        cy.get("#vFrom").should("have.text", "101");
        cy.get("#sFrom").should("have.value", "1");

        cy.get("#sStep-nextbutton").click();
        cy.get("#vStep").should("have.text", "5");
        cy.get("#sStep").should("have.value", "1");

        cy.get("#sText-nextbutton").click();
        cy.get("#vText").should("have.text", "q");
        cy.get("#sText").should("have.value", "1");

        cy.log("dragging also uses the current settings");
        cy.get("#sFrom").trigger("mousedown");
        cy.get("#sFrom").invoke("val", 4).trigger("input");
        cy.get("#sFrom").trigger("mouseup");
        cy.get("#vFrom").should("have.text", "104");
        cy.get("#sFrom").should("have.value", "4");
    });

    it("sizes an authored percentage width against the column", () => {
        // The track is pinned to `dir="ltr"` so a right-to-left document does
        // not mirror it, and a pinned block needs a width of its own or it
        // fills the column and strands its contents against the far edge.
        // Taking that width shrink-to-fit would resolve an authored percentage
        // against the widget's own content instead of the column — which is a
        // regression in both directions, so it is guarded here rather than
        // among the direction tests.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
  <slider name="sPx" from="0" to="10" />
  <slider name="sPct" from="0" to="10" width="50%" />
  <p name="ready">ready</p>
    `,
                },
                "*",
            );
        });

        cy.get("#ready").should("have.text", "ready");

        // A few px of slack throughout: the range input's thumb overhangs the
        // track it is measured with.
        cy.get("#sPx").should(($el) => {
            expect($el[0].getBoundingClientRect().width).to.be.closeTo(300, 4);
        });

        cy.get(".doenet-viewer").then(($viewer) => {
            const style = getComputedStyle($viewer[0]);
            const columnWidth =
                $viewer[0].getBoundingClientRect().width -
                parseFloat(style.paddingInlineStart) -
                parseFloat(style.paddingInlineEnd);
            cy.get("#sPct").should(($el) => {
                expect($el[0].getBoundingClientRect().width).to.be.closeTo(
                    columnWidth / 2,
                    4,
                );
            });
        });
    });
});

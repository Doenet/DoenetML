import { toMathJaxString } from "../../../../../test-cypress/src/util/mathDisplay";

describe("BooleanInput Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("boolean input as toggle button", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="atb" >
      <label>As Toggle</label>
    </booleanInput></p>
    <p><booleanInput name="bi" asToggleButton="$atb">
      <label>hello</label>
    </booleanInput></p>

    <boolean extend="$bi.value" name="v1" />
    <boolean extend="$v1" name="v2" />
    `,
                },
                "*",
            );
        });

        cy.log("Test values displayed in browser");

        cy.get("#atb_input").should("not.be.checked");
        cy.get("#bi_input").should("not.be.checked");
        cy.get("#v1").should("have.text", "false");
        cy.get("#v2").should("have.text", "false");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v1")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v2")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.label,
            ).eq("As Toggle");
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.label,
            ).eq("hello");
        });

        cy.log("check the box");
        cy.get("#bi").click();

        cy.log("Test values displayed in browser");
        cy.get("#atb_input").should("not.be.checked");
        cy.get("#bi_input").should("be.checked");
        cy.get("#v1").should("have.text", "true");
        cy.get("#v2").should("have.text", "true");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("v1")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("v2")].stateValues.value,
            ).eq(true);
        });

        cy.log("set as toggle button");
        cy.get("#atb").click();

        cy.log("Test values displayed in browser");
        cy.get("#atb_input").should("be.checked");
        // TODO: how to check the renderer if ToggleButton is selected
        //cy.get(('#bi_input')).should('be.checked');
        cy.get("#v1").should("have.text", "true");
        cy.get("#v2").should("have.text", "true");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("v1")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("v2")].stateValues.value,
            ).eq(true);
        });

        cy.log("turn off via toggle button");
        cy.get("#bi_input").click({ force: true });

        cy.log("Test values displayed in browser");
        cy.get("#atb_input").should("be.checked");
        // TODO: how to check the renderer if ToggleButton is selected
        //cy.get(('#bi_input')).should('not.be.checked');
        cy.get("#v1").should("have.text", "false");
        cy.get("#v2").should("have.text", "false");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v1")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v2")].stateValues.value,
            ).eq(false);
        });

        cy.log("turn on via toggle button");
        cy.get("#bi_input").click({ force: true });

        cy.log("Test values displayed in browser");
        cy.get("#atb_input").should("be.checked");
        // TODO: how to check the renderer if ToggleButton is selected
        //cy.get(('#bi_input')).should('be.checked');
        cy.get("#v1").should("have.text", "true");
        cy.get("#v2").should("have.text", "true");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("v1")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("v2")].stateValues.value,
            ).eq(true);
        });
    });

    it("boolean input with math in label", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="atb" ><label name="label1">It is <m>\\int_a^b f(x)\\,dx</m></label></booleanInput></p>
    <p><booleanInput name="bi" asToggleButton="$atb"><label name="label2">Hello <math>a/b</math></label></booleanInput></p>

    <boolean extend="$atb.value" name="v" />

    <p><updateValue target="$label1.hide" newValue="!$label1.hide" type="boolean" name="toggleLabels"><label>Toggle labels</label></updateValue>
    <updateValue triggerWith="$toggleLabels" target="$label2.hide" newValue="!$label2.hide" type="boolean" /></p>
    `,
                },
                "*",
            );
        });

        cy.log("Test values displayed in browser");

        cy.get("#atb_input").should("not.be.checked");
        cy.get("#bi_input").should("not.be.checked");
        cy.get("#v").should("have.text", "false");
        cy.get("#atb").should(
            "contain.text",
            `It is ${toMathJaxString(`∫baf⁡(x) dx`, { noInvisibleTimes: true })}`,
        );
        cy.get("#bi").should(
            "contain.text",
            `Hello ${toMathJaxString(`ab`, { noInvisibleTimes: true })}`,
        );

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.label,
            ).eq("It is \\(\\int_a^b f(x)\\,dx\\)");
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.label,
            ).eq("Hello \\(\\frac{a}{b}\\)");
        });

        cy.log("set as toggle button");
        cy.get("#atb" + " .checkmark").click();

        cy.log("Test values displayed in browser");
        cy.get("#v").should("have.text", "true");
        cy.get("#atb_input").should("be.checked");
        // TODO: how to check the renderer if ToggleButton is selected
        //cy.get(('#bi_input')).should('be.checked');
        cy.get("#atb").should(
            "contain.text",
            `It is ${toMathJaxString(`∫baf⁡(x) dx`, { noInvisibleTimes: true })}`,
        );
        cy.get("#bi").should(
            "contain.text",
            `Hello ${toMathJaxString(`ab`, { noInvisibleTimes: true })}`,
        );

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.label,
            ).eq("It is \\(\\int_a^b f(x)\\,dx\\)");
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.label,
            ).eq("Hello \\(\\frac{a}{b}\\)");
        });

        cy.log("hide labels");
        cy.get("#toggleLabels").click();

        cy.get("#atb").should(
            "not.contain.text",
            `It is ${toMathJaxString(`∫baf⁡(x) dx`, { noInvisibleTimes: true })}`,
        );
        cy.get("#bi").should(
            "not.contain.text",
            `Hello ${toMathJaxString(`ab`, { noInvisibleTimes: true })}`,
        );

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.label,
            ).eq("");
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.label,
            ).eq("");
        });

        cy.log("show labels again");
        cy.get("#toggleLabels").click();

        cy.get("#atb").should(
            "contain.text",
            `It is ${toMathJaxString(`∫baf⁡(x) dx`, { noInvisibleTimes: true })}`,
        );
        cy.get("#bi").should(
            "contain.text",
            `Hello ${toMathJaxString(`ab`, { noInvisibleTimes: true })}`,
        );

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("atb")].stateValues.label,
            ).eq("It is \\(\\int_a^b f(x)\\,dx\\)");
            expect(
                stateVariables[await win.resolvePath1("bi")].stateValues.label,
            ).eq("Hello \\(\\frac{a}{b}\\)");
        });
    });

    it("boolean input with labelIsName", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="asToggleButton" labelIsName /></p>
    <p><booleanInput name="AnotherInput" asToggleButton="$asToggleButton" labelIsName /></p>

    <boolean extend="$asToggleButton" name="v" />
    `,
                },
                "*",
            );
        });

        cy.log("Test values displayed in browser");

        cy.get("#asToggleButton_input").should("not.be.checked");
        cy.get("#AnotherInput_input").should("not.be.checked");
        cy.get("#v").should("have.text", "false");
        cy.get("#asToggleButton").should("contain.text", "as toggle button");
        cy.get("#AnotherInput").should("contain.text", "Another Input");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("asToggleButton")]
                    .stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("AnotherInput")]
                    .stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("asToggleButton")]
                    .stateValues.label,
            ).eq("as toggle button");
            expect(
                stateVariables[await win.resolvePath1("AnotherInput")]
                    .stateValues.label,
            ).eq("Another Input");
        });

        cy.log("set as toggle button");
        cy.get("#asToggleButton").click();

        cy.log("Test values displayed in browser");
        cy.get("#v").should("have.text", "true");
        cy.get("#asToggleButton_input").should("be.checked");
        // TODO: how to check the renderer if ToggleButton is selected
        //cy.get(('#AnotherInput_input')).should('be.checked');
        cy.get("#asToggleButton").should("contain.text", "as toggle button");
        cy.get("#AnotherInput").should("contain.text", "Another Input");

        cy.log("Test internal values are set to the correct values");
        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("asToggleButton")]
                    .stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("AnotherInput")]
                    .stateValues.value,
            ).eq(false);
            expect(
                stateVariables[await win.resolvePath1("v")].stateValues.value,
            ).eq(true);
            expect(
                stateVariables[await win.resolvePath1("asToggleButton")]
                    .stateValues.label,
            ).eq("as toggle button");
            expect(
                stateVariables[await win.resolvePath1("AnotherInput")]
                    .stateValues.label,
            ).eq("Another Input");
        });
    });

    it("with description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <booleanInput name="bi">
        <shortDescription>Click</shortDescription>
        <description>
            <p>Click when you like.</p>
        </description>
    </booleanInput>

    `,
                },
                "*",
            );
        });

        cy.get("#bi [data-test='Description Button']").should("be.visible");
        cy.get("#bi [data-test='Description']").should("not.be.visible");

        cy.get("#bi_input").should(
            "have.attr",
            "aria-details",
            `bi-description-content`,
        );
        cy.get(`#bi-description-content`).should(
            "contain.text",
            "Click when you like.",
        );

        cy.get("#bi [data-test='Description Button']").click();

        cy.get("#bi [data-test='Description']").should(
            "contain.text",
            "Click when you like.",
        );

        cy.get("#bi input").focus();
        cy.get("#bi [data-test='Description']").should("not.be.visible");
    });

    it("without description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <booleanInput name="bi">
        <shortDescription>Click</shortDescription>
    </booleanInput>

    `,
                },
                "*",
            );
        });

        cy.get("#bi").should("be.visible");
        cy.get("#bi [data-test='Description Button']").should("not.exist");
        cy.get("#bi [data-test='Description']").should("not.exist");
        cy.get("#bi_input").should("not.have.attr", "aria-details");
    });

    it("labelPosition start and end", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p>Start label:
    <booleanInput name="bl" labelPosition="start">
      <label>start</label>
    </booleanInput>
    </p>
    
    <p>End label:
    <booleanInput name="br" labelPosition="end">
      <label>end</label>
    </booleanInput>
    </p>
                    `,
                },
                "*",
            );
        });

        cy.log("Test start: label before checkbox");
        cy.get("#bl").children().eq(0).should("have.attr", "id", "bl-label");

        cy.log(
            "Test end: label after checkbox (and checkWork/description if present)",
        );
        cy.get("#br").children().last().should("have.attr", "id", "br-label");
    });

    it("label reaches the checkbox, so the space between them toggles it", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="bl" labelPosition="start">
      <label>start</label>
    </booleanInput></p>
    <p><booleanInput name="br">
      <label>end</label>
    </booleanInput></p>
    <p name="values">$bl $br</p>
                    `,
                },
                "*",
            );
        });

        cy.get("#values").should("have.text", "false false");

        cy.log("Start label: its box ends where the checkbox begins");
        cy.get("#bl-label").then((label) => {
            cy.get("#bl-container").then((container) => {
                const labelRect = label[0].getBoundingClientRect();
                const containerRect = container[0].getBoundingClientRect();
                expect(labelRect.right).to.be.closeTo(containerRect.left, 0.5);
            });
        });

        cy.log("End label: its box begins where the checkbox ends");
        cy.get("#br-label").then((label) => {
            cy.get("#br-container").then((container) => {
                const labelRect = label[0].getBoundingClientRect();
                const containerRect = container[0].getBoundingClientRect();
                expect(labelRect.left).to.be.closeTo(containerRect.right, 0.5);
            });
        });

        cy.log("Clicking the label's edge next to the checkbox toggles it");
        cy.get("#bl-label").click("right");
        cy.get("#br-label").click("left");
        cy.get("#values").should("have.text", "true true");
    });

    it("label lines up with plain text in a neighboring table cell", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <tabular>
      <row>
        <cell><text name="plain">plain</text></cell>
        <cell><booleanInput name="be"><label>end</label></booleanInput></cell>
        <cell><booleanInput name="bs" labelPosition="start"><label>start</label></booleanInput></cell>
      </row>
    </tabular>
    <p name="values">$be $bs</p>
                    `,
                },
                "*",
            );
        });

        cy.get("#values").should("have.text", "false false");

        cy.get("#plain").then((plain) => {
            const plainTop = plain[0].getBoundingClientRect().top;
            for (const labelId of ["#be-label", "#bs-label"]) {
                cy.get(labelId).then((label) => {
                    expect(label[0].getBoundingClientRect().top).to.be.closeTo(
                        plainTop,
                        0.5,
                    );
                });
            }
        });
    });

    it("focused state variable updates on focus and blur", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="bi">
      <label>hello</label>
    </booleanInput></p>
    <p name="fv">focused: <boolean extend="$bi.focused" /></p>
    `,
                },
                "*",
            );
        });

        cy.get("#fv").should("have.text", "focused: false");

        cy.log("Focus the checkbox: focused becomes true");
        cy.get("#bi_input").focus();
        cy.get("#fv").should("have.text", "focused: true");

        cy.log("Blur the checkbox: focused becomes false");
        cy.get("#bi_input").blur();
        cy.get("#fv").should("have.text", "focused: false");
    });

    it("clicking container span focuses checkbox input", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="bi">
      <label>hello</label>
    </booleanInput></p>
    <p name="fv">focused: <boolean extend="$bi.focused" /></p>
    `,
                },
                "*",
            );
        });

        cy.get("#fv").should("have.text", "focused: false");

        cy.log(
            "Click the checkmark span (not the native input): input gets focus",
        );
        cy.get("#bi-container .checkmark").click();
        cy.get("#bi_input").should("be.focused");
        cy.get("#fv").should("have.text", "focused: true");
    });

    /**
     * Record every value React writes to the checkbox's `checked` property.
     * The box is a controlled input, so each write is a frame the reader could
     * see; a value the renderer put up eagerly and then took back down shows up
     * here as a `false` between two `true`s even when it is too brief to catch
     * in a screenshot.
     */
    function recordCheckedWrites(win) {
        const input = win.document.getElementById("bi_input");
        const descriptor = Object.getOwnPropertyDescriptor(
            win.HTMLInputElement.prototype,
            "checked",
        );
        const writes = [];
        win.__checkedWrites = writes;
        Object.defineProperty(input, "checked", {
            configurable: true,
            get() {
                return descriptor.get.call(this);
            },
            set(value) {
                writes.push(value);
                descriptor.set.call(this, value);
            },
        });
    }

    it("checking the box does not flash back off while core catches up", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <p><booleanInput name="bi">
      <label>hello</label>
    </booleanInput></p>
    <p name="shown" hide="not $bi">shown</p>
    `,
                },
                "*",
            );
        });

        cy.get("#bi_input").should("not.be.checked");

        cy.window().then((win) => recordCheckedWrites(win));

        cy.get("#bi").click();

        // Clicking sends core two actions: `focusChanged` first, then the
        // change itself. Core answers the first one while the second is still
        // in flight, and that answer still carries the value from before the
        // click.
        cy.get("#shown").should("have.text", "shown");
        cy.get("#bi_input").should("be.checked");

        cy.window().then((win) => {
            expect(win.__checkedWrites).not.to.include(false);
        });
    });

    it("checking a box the document keeps false puts it back", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <boolean name="stuck">can't <text>update</text> <text>me</text></boolean>
    <p><booleanInput name="bi" bindValueTo="$stuck">
      <label>hello</label>
    </booleanInput></p>
    `,
                },
                "*",
            );
        });

        cy.get("#bi_input").should("not.be.checked");

        cy.get("#bi").click();

        cy.get("#bi_input").should("not.be.checked");
    });
});

import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { cleanLatex } from "../utils/math";
import {
    moveLabel,
    movePoint,
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
    updateValue,
} from "../utils/actions";
import { test_in_graph } from "../utils/in-graph";
import { latexToText } from "../../utils/math";
import me from "math-expressions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("Label tag tests @group2", async () => {
    it("label value, text, and latex", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<label name="l1">Hello</label>
<label name="l2"><text name="text">Hello</text></label>
<label name="l3"><m name="m">\\left(x_2 y_{2.1},\\frac{y^2}{z^{2.1}}\\right)</m></label>
<label name="l4"><math name="math">(a_2 b_2.1,b^2/c^2.1)</math></label>
<label name="l5"><number name="number1">1</number></label>
<label name="l6"><number name="number2" renderAsMath>2</number></label>
<label name="l7">$text and $m and $math and $number1 and $number2</label>
<label name="l8">$l1 and $l2 and $l3 and $l4 and $l5 and $l6 and $l7</label>

            `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        let l1 = "Hello";
        let l2 = "Hello";
        let l3Latex = "\\left(x_2 y_{2.1},\\frac{y^2}{z^{2.1}}\\right)";
        let l3Value = `\\(${l3Latex}\\)`;
        let l3Text = "(x₂ y_2.1, y²/z^2.1)";
        let l4Latex = "\\left( a_{2} b_{2.1}, \\frac{b^{2}}{c^{2.1}} \\right)";
        let l4Value = `\\(${l4Latex}\\)`;
        let l4Text = "(a₂ b_2.1, b²/c^2.1)";
        let l5 = "1";
        let l6Latex = "2";
        let l6Value = `\\(${l6Latex}\\)`;
        let l6Text = "2";
        let l7Value = `${l2} and ${l3Value} and ${l4Value} and ${l5} and ${l6Value}`;
        let l7Text = `${l2} and ${l3Text} and ${l4Text} and ${l5} and ${l6Text}`;
        let l7Latex = `${l2} and ${l3Latex} and ${l4Latex} and ${l5} and ${l6Latex}`;
        let l8Value = `${l1} and ${l2} and ${l3Value} and ${l4Value} and ${l5} and ${l6Value} and ${l7Value}`;
        let l8Text = `${l1} and ${l2} and ${l3Text} and ${l4Text} and ${l5} and ${l6Text} and ${l7Text}`;
        let l8Latex = `${l1} and ${l2} and ${l3Latex} and ${l4Latex} and ${l5} and ${l6Latex} and ${l7Latex}`;

        expect(
            stateVariables[await resolvePathToNodeIdx("l1")].stateValues.value,
        ).eq(l1);
        expect(
            stateVariables[await resolvePathToNodeIdx("l1")].stateValues.text,
        ).eq(l1);
        expect(
            stateVariables[await resolvePathToNodeIdx("l1")].stateValues.latex,
        ).eq(l1);
        expect(
            stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                .hasLatex,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("l2")].stateValues.value,
        ).eq(l2);
        expect(
            stateVariables[await resolvePathToNodeIdx("l2")].stateValues.text,
        ).eq(l2);
        expect(
            stateVariables[await resolvePathToNodeIdx("l2")].stateValues.latex,
        ).eq(l2);
        expect(
            stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                .hasLatex,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("l3")].stateValues.value,
        ).eq(l3Value);
        expect(
            stateVariables[await resolvePathToNodeIdx("l3")].stateValues.text,
        ).eq(l3Text);
        expect(
            stateVariables[await resolvePathToNodeIdx("l3")].stateValues.latex,
        ).eq(l3Latex);
        expect(
            stateVariables[await resolvePathToNodeIdx("l3")].stateValues
                .hasLatex,
        ).eq(true);

        expect(
            stateVariables[await resolvePathToNodeIdx("l4")].stateValues.value,
        ).eq(l4Value);
        expect(
            stateVariables[await resolvePathToNodeIdx("l4")].stateValues.text,
        ).eq(l4Text);
        expect(
            stateVariables[await resolvePathToNodeIdx("l4")].stateValues.latex,
        ).eq(l4Latex);
        expect(
            stateVariables[await resolvePathToNodeIdx("l4")].stateValues
                .hasLatex,
        ).eq(true);

        expect(
            stateVariables[await resolvePathToNodeIdx("l5")].stateValues.value,
        ).eq(l5);
        expect(
            stateVariables[await resolvePathToNodeIdx("l5")].stateValues.text,
        ).eq(l5);
        expect(
            stateVariables[await resolvePathToNodeIdx("l5")].stateValues.latex,
        ).eq(l5);
        expect(
            stateVariables[await resolvePathToNodeIdx("l5")].stateValues
                .hasLatex,
        ).eq(false);

        expect(
            stateVariables[await resolvePathToNodeIdx("l6")].stateValues.value,
        ).eq(l6Value);
        expect(
            stateVariables[await resolvePathToNodeIdx("l6")].stateValues.text,
        ).eq(l6Text);
        expect(
            stateVariables[await resolvePathToNodeIdx("l6")].stateValues.latex,
        ).eq(l6Latex);
        expect(
            stateVariables[await resolvePathToNodeIdx("l6")].stateValues
                .hasLatex,
        ).eq(true);

        expect(
            stateVariables[await resolvePathToNodeIdx("l7")].stateValues.value,
        ).eq(l7Value);
        expect(
            stateVariables[await resolvePathToNodeIdx("l7")].stateValues.text,
        ).eq(l7Text);
        expect(
            stateVariables[await resolvePathToNodeIdx("l7")].stateValues.latex,
        ).eq(l7Latex);
        expect(
            stateVariables[await resolvePathToNodeIdx("l7")].stateValues
                .hasLatex,
        ).eq(true);

        expect(
            stateVariables[await resolvePathToNodeIdx("l8")].stateValues.value,
        ).eq(l8Value);
        expect(
            stateVariables[await resolvePathToNodeIdx("l8")].stateValues.text,
        ).eq(l8Text);
        expect(
            stateVariables[await resolvePathToNodeIdx("l8")].stateValues.latex,
        ).eq(l8Latex);
        expect(
            stateVariables[await resolvePathToNodeIdx("l8")].stateValues
                .hasLatex,
        ).eq(true);
    });

    it(
        "change text label from its value, text, or latex",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<label name="l1">Hello</label>
<label name="l2" extend="$l1" />

<textInput name="value1">$l1.value</textInput>
<textInput name="text1">$l1.text</textInput>
<textInput name="latex1">$l1.latex</textInput>

<textInput name="value2">$l2.value</textInput>
<textInput name="text2">$l2.text</textInput>
<textInput name="latex2">$l2.latex</textInput>
            `,
            });

            async function check_items(text: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .latex,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .latex,
                ).eq(text);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex1")]
                        .stateValues.value,
                ).eq(text);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex2")]
                        .stateValues.value,
                ).eq(text);
            }

            await check_items("Hello");

            // cannot change value to expression involving latex
            // (textInput end up converting value to text beforehand )
            await updateTextInputValue({
                text: "\\(\\frac{1}{2}\\)",
                componentIdx: await resolvePathToNodeIdx("value1"),
                core,
            });
            await check_items("\\(\\frac{1}{2}\\)");

            await updateTextInputValue({
                text: "Bye",
                componentIdx: await resolvePathToNodeIdx("text1"),
                core,
            });
            await check_items("Bye");

            await updateTextInputValue({
                text: "The",
                componentIdx: await resolvePathToNodeIdx("latex1"),
                core,
            });
            await check_items("The");

            await updateTextInputValue({
                text: "quick",
                componentIdx: await resolvePathToNodeIdx("value2"),
                core,
            });
            await check_items("quick");

            await updateTextInputValue({
                text: "brown",
                componentIdx: await resolvePathToNodeIdx("text2"),
                core,
            });
            await check_items("brown");

            await updateTextInputValue({
                text: "fox",
                componentIdx: await resolvePathToNodeIdx("latex2"),
                core,
            });
            await check_items("fox");
        },
    );

    it(
        "change math label from its value, text, or latex",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<label name="l1"><math>x^2/2</math></label>
<label name="l2" extend="$l1" />

<textInput name="value1">$l1.value</textInput>
<textInput name="text1">$l1.text</textInput>
<textInput name="latex1">$l1.latex</textInput>

<textInput name="value2">$l2.value</textInput>
<textInput name="text2">$l2.text</textInput>
<textInput name="latex2">$l2.latex</textInput>
            `,
            });

            async function check_items(
                value: string,
                text: string,
                latex: string,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .value,
                ).eq(value);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .latex,
                ).eq(latex);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .value,
                ).eq(value);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .latex,
                ).eq(latex);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex1")]
                        .stateValues.value,
                ).eq(latex);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex2")]
                        .stateValues.value,
                ).eq(latex);
            }

            await check_items(
                "\\(\\frac{x^{2}}{2}\\)",
                "x²/2",
                "\\frac{x^{2}}{2}",
            );

            // update value
            // (textInput ends up converting value to text beforehand )
            await updateTextInputValue({
                text: "a/b",
                componentIdx: await resolvePathToNodeIdx("value1"),
                core,
            });
            await check_items("\\(\\frac{a}{b}\\)", "a/b", "\\frac{a}{b}");

            await updateTextInputValue({
                text: "(x,y)",
                componentIdx: await resolvePathToNodeIdx("text1"),
                core,
            });
            await check_items(
                "\\(\\left( x, y \\right)\\)",
                "(x, y)",
                "\\left( x, y \\right)",
            );

            await updateTextInputValue({
                text: "z^2",
                componentIdx: await resolvePathToNodeIdx("latex1"),
                core,
            });
            await check_items("\\(z^{2}\\)", "z²", "z^{2}");

            // update value 2
            // (textInput ends up converting value to text beforehand )
            await updateTextInputValue({
                text: "x_4!",
                componentIdx: await resolvePathToNodeIdx("value2"),
                core,
            });
            await check_items("\\(x_{4}!\\)", "x₄!", "x_{4}!");

            await updateTextInputValue({
                text: "A or B",
                componentIdx: await resolvePathToNodeIdx("text2"),
                core,
            });
            await check_items("\\(A \\lor B\\)", "A or B", "A \\lor B");

            await updateTextInputValue({
                text: "\\int_a^b f(x) dx",
                componentIdx: await resolvePathToNodeIdx("latex2"),
                core,
            });
            // The space before `dx` is the engine's; legacy dropped it. Both render
            // the same integral, and a thin space before the differential is the
            // conventional typography, so the expectation follows the engine.
            await check_items(
                "\\(\\int_{a}^{b} f\\left(x\\right) dx\\)",
                "∫_a^b f(x) dx",
                "\\int_{a}^{b} f\\left(x\\right) dx",
            );
        },
    );

    it(
        "change m label from its value, text, or latex",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<label name="l1"><m>x^2/2</m></label>
<label name="l2" extend="$l1" />

<textInput name="value1">$l1.value</textInput>
<textInput name="text1">$l1.text</textInput>
<textInput name="latex1">$l1.latex</textInput>

<textInput name="value2">$l2.value</textInput>
<textInput name="text2">$l2.text</textInput>
<textInput name="latex2">$l2.latex</textInput>
            `,
            });

            async function check_items(
                value: string,
                text: string,
                latex: string,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .value,
                ).eq(value);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .latex,
                ).eq(latex);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .value,
                ).eq(value);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .latex,
                ).eq(latex);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex1")]
                        .stateValues.value,
                ).eq(latex);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex2")]
                        .stateValues.value,
                ).eq(latex);
            }

            // Note: doesn't normalize latex
            await check_items("\\(x^2/2\\)", "x²/2", "x^2/2");

            // update value
            // (textInput ends up converting value to text beforehand )
            await updateTextInputValue({
                text: "a/b",
                componentIdx: await resolvePathToNodeIdx("value1"),
                core,
            });
            await check_items("\\(\\frac{a}{b}\\)", "a/b", "\\frac{a}{b}");

            await updateTextInputValue({
                text: "(x,y)",
                componentIdx: await resolvePathToNodeIdx("text1"),
                core,
            });
            await check_items(
                "\\(\\left( x, y \\right)\\)",
                "(x, y)",
                "\\left( x, y \\right)",
            );

            // Note: doesn't normalize latex when set from latex variable
            await updateTextInputValue({
                text: "z^2",
                componentIdx: await resolvePathToNodeIdx("latex1"),
                core,
            });
            await check_items("\\(z^2\\)", "z²", "z^2");

            // update value 2
            // (textInput ends up converting value to text beforehand )
            await updateTextInputValue({
                text: "x_4!",
                componentIdx: await resolvePathToNodeIdx("value2"),
                core,
            });
            await check_items("\\(x_{4}!\\)", "x₄!", "x_{4}!");

            await updateTextInputValue({
                text: "A or B",
                componentIdx: await resolvePathToNodeIdx("text2"),
                core,
            });
            await check_items("\\(A \\lor B\\)", "A or B", "A \\lor B");

            // Note: doesn't normalize latex when set from latex variable
            await updateTextInputValue({
                text: "\\int_a^b f(x) dx",
                componentIdx: await resolvePathToNodeIdx("latex2"),
                core,
            });
            await check_items(
                "\\(\\int_a^b f(x) dx\\)",
                "∫_a^b f(x) dx",
                "\\int_a^b f(x) dx",
            );
        },
    );

    it(
        "cannot change multi-child label from its value, text, or latex",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<label name="l1">Hello <m>x^2/2</m></label>
<label name="l2" extend="$l1" />

<textInput name="value1">$l1.value</textInput>
<textInput name="text1">$l1.text</textInput>
<textInput name="latex1">$l1.latex</textInput>

<textInput name="value2">$l2.value</textInput>
<textInput name="text2">$l2.text</textInput>
<textInput name="latex2">$l2.latex</textInput>
            `,
            });

            async function check_items(
                value: string,
                text: string,
                latex: string,
            ) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .value,
                ).eq(value);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l1")].stateValues
                        .latex,
                ).eq(latex);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .value,
                ).eq(value);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .text,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("l2")].stateValues
                        .latex,
                ).eq(latex);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text1")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex1")]
                        .stateValues.value,
                ).eq(latex);

                expect(
                    stateVariables[await resolvePathToNodeIdx("value2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("text2")]
                        .stateValues.value,
                ).eq(text);
                expect(
                    stateVariables[await resolvePathToNodeIdx("latex2")]
                        .stateValues.value,
                ).eq(latex);
            }

            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");

            // cannot update value
            await updateTextInputValue({
                text: "a/b",
                componentIdx: await resolvePathToNodeIdx("value1"),
                core,
            });
            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");

            // cannot update text
            await updateTextInputValue({
                text: "(x,y)",
                componentIdx: await resolvePathToNodeIdx("text1"),
                core,
            });
            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");

            // cannot update latex
            await updateTextInputValue({
                text: "z^2",
                componentIdx: await resolvePathToNodeIdx("latex1"),
                core,
            });
            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");

            // cannot update value 2
            await updateTextInputValue({
                text: "x_4!",
                componentIdx: await resolvePathToNodeIdx("value2"),
                core,
            });
            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");

            // cannot update text 2
            await updateTextInputValue({
                text: "A or B",
                componentIdx: await resolvePathToNodeIdx("text2"),
                core,
            });
            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");

            // cannot update latex 2
            await updateTextInputValue({
                text: "\\int_a^b f(x) dx",
                componentIdx: await resolvePathToNodeIdx("latex2"),
                core,
            });
            await check_items("Hello \\(x^2/2\\)", "Hello x²/2", "Hello x^2/2");
        },
    );

    it("label in graph", async () => {
        const doenetMLsnippet = `
    <graph >
      <label anchor="$anchorCoords1" name="item1" positionFromAnchor="$positionFromAnchor1" draggable="$draggable1" fixed="$fixed1" fixLocation="$fixLocation1">Hello <m>\\frac{\\partial f}{\\partial x}</m></label>
      <label name="item2">Bye</label>
    </graph>
        `;

        await test_in_graph(doenetMLsnippet, moveLabel);
    });

    it("label in graph, handle bad anchor coordinates", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
        <graph >
            <label anchor="$anchorCoords1" name="label1">Hello</label>
          </graph>
          
      
          <p name="pAnchor1">Anchor 1 coordinates:  <point extend="$label1.anchor" name="label1anchor" /></p>
          <p name="pChangeAnchor1">Change anchor 1 coordinates: <mathInput name="anchorCoords1" prefill="x" /></p>
          
        
            `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("label1anchor")]
                    .stateValues.latex,
            ),
        ).eq("x");

        // give good anchor coords
        await updateMathInputValue({
            latex: "(6,7)",
            componentIdx: await resolvePathToNodeIdx("anchorCoords1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("label1anchor")]
                    .stateValues.latex,
            ),
        ).eq("(6,7)");

        // give bad anchor coords again
        await updateMathInputValue({
            latex: "q",
            componentIdx: await resolvePathToNodeIdx("anchorCoords1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            cleanLatex(
                stateVariables[await resolvePathToNodeIdx("label1anchor")]
                    .stateValues.latex,
            ),
        ).eq("q");
    });

    it("color label via style", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
            <setup>
                <styleDefinition styleNumber="2" textColor="green" />
                <styleDefinition styleNumber="3" textColor="red" backgroundColor="blue" />
            </setup>
        
            <p>Style number: <mathInput prefill="1" name="sn" /></p>
        
            <p><label name="no_style">one: <m>x^2</m></label> is <text name="tsd_no_style">$no_style.textStyleDescription</text>, i.e., the text color is <text name="tc_no_style">$no_style.textColor</text> and the background color is <text name="bc_no_style">$no_style.backgroundColor</text>.</p>
            <p><label name="fixed_style" styleNumber="2">two: <m>x^3</m></label> is <text name="tsd_fixed_style">$fixed_style.textStyleDescription</text>, i.e., the text color is <text name="tc_fixed_style">$fixed_style.textColor</text> and the background color is <text name="bc_fixed_style">$fixed_style.backgroundColor</text>.</p>
            <p><label name="variable_style" styleNumber="$sn">three: <m>x^4</m></label> is <text name="tsd_variable_style">$variable_style.textStyleDescription</text>, i.e., the text color is <text name="tc_variable_style">$variable_style.textColor</text> and the background color is <text name="bc_variable_style">$variable_style.backgroundColor</text>.</p>
        
            <graph>
              $no_style
              $fixed_style
              $variable_style
            </graph>
        
            `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_no_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_fixed_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_variable_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_variable_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_variable_style")]
                .stateValues.text,
        ).eq("none");

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("sn"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_variable_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_variable_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_variable_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_no_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_fixed_style")]
                .stateValues.text,
        ).eq("none");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("sn"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_variable_style")]
                .stateValues.text,
        ).eq("red with a blue background");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_variable_style")]
                .stateValues.text,
        ).eq("red");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_variable_style")]
                .stateValues.text,
        ).eq("blue");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_no_style")]
                .stateValues.text,
        ).eq("black");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_no_style")]
                .stateValues.text,
        ).eq("none");

        expect(
            stateVariables[await resolvePathToNodeIdx("tsd_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("tc_fixed_style")]
                .stateValues.text,
        ).eq("green");
        expect(
            stateVariables[await resolvePathToNodeIdx("bc_fixed_style")]
                .stateValues.text,
        ).eq("none");
    });

    // `$m1` is the label itself, so it has its style and anchor. `$m1.value`
    // is a new label made from its text (decided in #2537, INHERITANCE-1.9, PROPERTIES-1.1: a
    // property is a new value), so it has its own: see "the value of a label
    // is its text, with math kept".
    it(
        "label copied by plain macro, but not value, reflects style and anchor position",
        { tags: principle("INHERITANCE-1.9", "PROPERTIES-1.1") },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
            <setup>
                <styleDefinition styleNumber="2" textColor="green" />
                <styleDefinition styleNumber="3" textColor="red" />
            </setup>
        
            <graph name="g1">
                <label styleNumber="2" name="m1">one: <m>x^2</m></label>
                <label styleNumber="3" anchor="(3,4)" name="m2" >two: <m>x^3</m></label>
            </graph>
        
            <coords extend="$m1.anchor" name="m1coords" />
            <coords extend="$m2.anchor" name="m2coords" />
        
            <graph name="g2">
              <label extend="$m1" name="m1a" />
              <label extend="$m2" name="m2a" />
            </graph>
        
            <collect componentType="label" from="$g2" name="col1" />
            <coords extend="$col1[1].anchor" name="m1acoords" />
            <coords extend="$col1[2].anchor" name="m2acoords" />

        
            <graph name="g3">
              <label extend="$m1.value" name="m1b" />
              <label extend="$m2.value" name="m2b" />
            </graph>
        
            <collect componentType="label" from="$g3" name="col2" />
            <coords extend="$col2[1].anchor" name="m1bcoords" />
            <coords extend="$col2[2].anchor" name="m2bcoords" />
        
            <p name="p1"><label extend="$m1" name="m1c"/> <label extend="$m2" name="m2c" /></p>
        
            <p name="p2"><label extend="$m1.value" name="m1d"/> <label extend="$m2.value" name="m2d" /></p>
        
            `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .value,
            ).eq("one: \\(x^2\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m1a")].stateValues
                    .value,
            ).eq("one: \\(x^2\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m1b")].stateValues
                    .value,
            ).eq("one: \\(x^2\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m1c")].stateValues
                    .value,
            ).eq("one: \\(x^2\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m1d")].stateValues
                    .value,
            ).eq("one: \\(x^2\\)");

            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .value,
            ).eq("two: \\(x^3\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2a")].stateValues
                    .value,
            ).eq("two: \\(x^3\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2b")].stateValues
                    .value,
            ).eq("two: \\(x^3\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2c")].stateValues
                    .value,
            ).eq("two: \\(x^3\\)");
            expect(
                stateVariables[await resolvePathToNodeIdx("m2d")].stateValues
                    .value,
            ).eq("two: \\(x^3\\)");

            expect(
                stateVariables[await resolvePathToNodeIdx("m1")].stateValues
                    .styleNumber,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1a")].stateValues
                    .styleNumber,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1b")].stateValues
                    .styleNumber,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1c")].stateValues
                    .styleNumber,
            ).eq(2);
            expect(
                stateVariables[await resolvePathToNodeIdx("m1d")].stateValues
                    .styleNumber,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2")].stateValues
                    .styleNumber,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2a")].stateValues
                    .styleNumber,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2b")].stateValues
                    .styleNumber,
            ).eq(1);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2c")].stateValues
                    .styleNumber,
            ).eq(3);
            expect(
                stateVariables[await resolvePathToNodeIdx("m2d")].stateValues
                    .styleNumber,
            ).eq(1);

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1coords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2coords")]
                        .stateValues.latex,
                ),
            ).eq("(3,4)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1acoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2acoords")]
                        .stateValues.latex,
                ),
            ).eq("(3,4)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");

            // move first labels
            await moveLabel({
                componentIdx: await resolvePathToNodeIdx("m1"),
                x: -2,
                y: 3,
                core,
            });
            await moveLabel({
                componentIdx: await resolvePathToNodeIdx("m2"),
                x: 4,
                y: -5,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1coords")]
                        .stateValues.latex,
                ),
            ).eq("(-2,3)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2coords")]
                        .stateValues.latex,
                ),
            ).eq("(4,-5)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1acoords")]
                        .stateValues.latex,
                ),
            ).eq("(-2,3)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2acoords")]
                        .stateValues.latex,
                ),
            ).eq("(4,-5)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");

            // move second labels
            await moveLabel({
                componentIdx: await resolvePathToNodeIdx("m1a"),
                x: 7,
                y: 1,
                core,
            });
            await moveLabel({
                componentIdx: await resolvePathToNodeIdx("m2a"),
                x: -8,
                y: 2,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1coords")]
                        .stateValues.latex,
                ),
            ).eq("(7,1)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2coords")]
                        .stateValues.latex,
                ),
            ).eq("(-8,2)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1acoords")]
                        .stateValues.latex,
                ),
            ).eq("(7,1)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2acoords")]
                        .stateValues.latex,
                ),
            ).eq("(-8,2)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(0,0)");

            // move third labels
            await moveLabel({
                componentIdx: await resolvePathToNodeIdx("m1b"),
                x: -6,
                y: 3,
                core,
            });
            await moveLabel({
                componentIdx: await resolvePathToNodeIdx("m2b"),
                x: -5,
                y: -4,
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);

            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1coords")]
                        .stateValues.latex,
                ),
            ).eq("(7,1)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2coords")]
                        .stateValues.latex,
                ),
            ).eq("(-8,2)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1acoords")]
                        .stateValues.latex,
                ),
            ).eq("(7,1)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2acoords")]
                        .stateValues.latex,
                ),
            ).eq("(-8,2)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m1bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(-6,3)");
            expect(
                cleanLatex(
                    stateVariables[await resolvePathToNodeIdx("m2bcoords")]
                        .stateValues.latex,
                ),
            ).eq("(-5,-4)");
        },
    );

    it(
        "label point with child, part math",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="P" displayDecimals="1" padZeros>
        (1,2)
        <label>We have <m>x^{$P.x} + y^{$P.y}</m></label>
      </point>
      <point name="Q" displayDigits="3" padZeros>
        <label>No latex: x^<text>$Q.x</text> + y^<text>$Q.y</text></label>
        (3,4)
      </point>
      <point name="R" displayDecimals="2">
        <label>$P.label and $R.coords</label>
        (5,6)
      </point>
      <point name="S" displayDigits="2">
        <label>$Q.label and $S.coords</label>
        (7,8)
      </point>
    </graph>

    <p name="labelPPar">Label for P: $P.label</p>
    <p name="labelQPar">Label for Q: $Q.label</p>
    <p name="labelRPar">Label for R: $R.label</p>
    <p name="labelSPar">Label for S: $S.label</p>
    `,
            });

            async function check_items({
                Px,
                Py,
                Qx,
                Qy,
                Rx,
                Ry,
                Sx,
                Sy,
            }: {
                Px: number;
                Py: number;
                Qx: number;
                Qy: number;
                Rx: number;
                Ry: number;
                Sx: number;
                Sy: number;
            }) {
                let PxLatex = me
                    .round_numbers_to_precision_plus_decimals(Px, -Infinity, 1)
                    .toLatex({ padToDecimals: 1 });
                let PyLatex = me
                    .round_numbers_to_precision_plus_decimals(Py, -Infinity, 1)
                    .toLatex({ padToDecimals: 1 });

                let QxLatex = me
                    .round_numbers_to_precision_plus_decimals(Qx, 3, 0)
                    .toLatex({ padToDigits: 3 });
                let QyLatex = me
                    .round_numbers_to_precision_plus_decimals(Qy, 3, 0)
                    .toLatex({ padToDigits: 3 });

                let RxLatex = me
                    .round_numbers_to_precision_plus_decimals(Rx, -Infinity, 2)
                    .toLatex();
                let RyLatex = me
                    .round_numbers_to_precision_plus_decimals(Ry, -Infinity, 2)
                    .toLatex();
                let SxLatex = me
                    .round_numbers_to_precision_plus_decimals(Sx, 2, 0)
                    .toLatex();
                let SyLatex = me
                    .round_numbers_to_precision_plus_decimals(Sy, 2, 0)
                    .toLatex();

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                let PLabel = `We have \\(x^{ ${PxLatex} } + y^{ ${PyLatex} }\\)`;
                let PLabelText = `We have ${latexToText(`x^{ ${PxLatex} } + y^{ ${PyLatex} }`)}`;
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .label,
                ).eq(PLabel);
                expect(
                    stateVariables[await resolvePathToNodeIdx("P")].stateValues
                        .labelHasLatex,
                ).eq(true);
                expect(
                    stateVariables[await resolvePathToNodeIdx("labelPPar")]
                        .stateValues.text,
                ).eq(`Label for P: ${PLabelText}`);

                let QLabel = `No latex: x^${QxLatex} + y^${QyLatex}`;
                expect(
                    stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                        .label,
                ).eq(QLabel);
                expect(
                    stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                        .labelHasLatex,
                ).eq(false);
                expect(
                    stateVariables[await resolvePathToNodeIdx("labelQPar")]
                        .stateValues.text,
                ).eq(`Label for Q: ${QLabel}`);

                let RLabel = `${PLabel} and \\(\\left( ${RxLatex}, ${RyLatex} \\right)\\)`;
                let RLabelText = `${PLabelText} and ${latexToText(`( ${RxLatex}, ${RyLatex} )`)}`;
                expect(
                    stateVariables[await resolvePathToNodeIdx("R")].stateValues
                        .label,
                ).eq(RLabel);
                expect(
                    stateVariables[await resolvePathToNodeIdx("R")].stateValues
                        .labelHasLatex,
                ).eq(true);
                expect(
                    stateVariables[await resolvePathToNodeIdx("labelRPar")]
                        .stateValues.text,
                ).eq(`Label for R: ${RLabelText}`);

                let SLabel = `${QLabel} and \\(\\left( ${SxLatex}, ${SyLatex} \\right)\\)`;
                let SLabelText = `${QLabel} and ${latexToText(`( ${SxLatex}, ${SyLatex} )`)}`;
                expect(
                    stateVariables[await resolvePathToNodeIdx("S")].stateValues
                        .label,
                ).eq(SLabel);
                expect(
                    stateVariables[await resolvePathToNodeIdx("S")].stateValues
                        .labelHasLatex,
                ).eq(true);
                expect(
                    stateVariables[await resolvePathToNodeIdx("labelSPar")]
                        .stateValues.text,
                ).eq(`Label for S: ${SLabelText}`);
            }

            let Px = 1;
            let Py = 2;
            let Qx = 3;
            let Qy = 4;
            let Rx = 5;
            let Ry = 6;
            let Sx = 7;
            let Sy = 8;
            await check_items({ Px, Py, Qx, Qy, Rx, Ry, Sx, Sy });

            // move points
            Px = Math.PI;
            Py = Math.E;
            Qx = Math.sqrt(2);
            Qy = 1 / 3;
            Rx = 1 / 6;
            Ry = 2 / 3;
            Sx = 1 / 8;
            Sy = 9 / 8;
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: Px,
                y: Py,
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("Q"),
                x: Qx,
                y: Qy,
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("R"),
                x: Rx,
                y: Ry,
                core,
            });
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("S"),
                x: Sx,
                y: Sy,
                core,
            });
            await check_items({ Px, Py, Qx, Qy, Rx, Ry, Sx, Sy });
        },
    );

    it("copy point and override label", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P" displayDecimals="1" padZeros>
        (1,2)
        <label>We have <m>x^{$P.x} + y^{$P.y}</m></label>
      </point>
    </graph>
    <graph>
      <point name="Q" displayDigits="3" padZeros extend="$P">
        <label>No latex: x^<text>$Q.x</text> + y^<text>$Q.y</text></label>
      </point>
    </graph>

    <p name="labelPPar">Label for P: $P.label</p>
    <p name="labelQPar">Label for Q: $Q.label</p>
    `,
        });

        async function check_items(x: number, y: number) {
            let PxLatex = me
                .round_numbers_to_precision_plus_decimals(x, -Infinity, 1)
                .toLatex({ padToDecimals: 1 });
            let PyLatex = me
                .round_numbers_to_precision_plus_decimals(y, -Infinity, 1)
                .toLatex({ padToDecimals: 1 });

            let QxLatex = me
                .round_numbers_to_precision_plus_decimals(x, 3, 0)
                .toLatex({ padToDigits: 3 });
            let QyLatex = me
                .round_numbers_to_precision_plus_decimals(y, 3, 0)
                .toLatex({ padToDigits: 3 });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            let PLabel = `We have \\(x^{ ${PxLatex} } + y^{ ${PyLatex} }\\)`;
            let PLabelText = `We have ${latexToText(`x^{ ${PxLatex} } + y^{ ${PyLatex} }`)}`;
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .label,
            ).eq(PLabel);
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .labelHasLatex,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("labelPPar")]
                    .stateValues.text,
            ).eq(`Label for P: ${PLabelText}`);

            let QLabel = `No latex: x^${QxLatex} + y^${QyLatex}`;
            expect(
                stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                    .label,
            ).eq(QLabel);
            expect(
                stateVariables[await resolvePathToNodeIdx("Q")].stateValues
                    .labelHasLatex,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("labelQPar")]
                    .stateValues.text,
            ).eq(`Label for Q: ${QLabel}`);
        }

        let x = 1,
            y = 2;
        await check_items(x, y);

        // move point

        x = Math.PI;
        y = Math.E;
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("P"),
            x,
            y,
            core,
        });
        await check_items(x, y);
    });

    it("update labels", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="P1">
        (1,2)
        <label>P1</label>
      </point>
      <point name="P2">
        (3,4)
        <label><text>P2</text></label>
      </point>
      <point name="P3">
        (5,6)
        <label><math>P/3</math></label>
      </point>
      <point name="P4">
        (7,8)
        <label><m>\\frac{P}{4}</m></label>
      </point>
    </graph>

    <p>Change label 1: <textInput bindValueTo="$P1.label" name="ti1" /></p>
    <p><updateValue target="$P1.label" newValue="P1" type="text" name="revert1" >
      <label>Revert value 1</label>
    </updateValue></p>
    <p>The label 1: <label extend="$P1.label" name="theLabel1" /></p>

    <p>Change label 2: <textInput bindValueTo="$P2.label" name="ti2" /></p>
    <p><updateValue target="$P2.label" newValue="P2" type="text" name="revert2" >
      <label>Revert value 2</label>
    </updateValue></p>
    <p>The label 2: <label extend="$P2.label" name="theLabel2" /></p>

    <p>Change label 3: <textInput bindValueTo="$(P3.label)" name="ti3" /></p>
    <p><updateValue target="$P3.label" newValue="\\frac{P}{3}" type="text" name="revert3" >
      <label>Revert value 3</label>
    </updateValue></p>
    <p>The label 3: <label extend="$P3.label" name="theLabel3" /></p>
    

    <p>Change label 4: <textInput bindValueTo="$(P4.label)" name="ti4" /></p>
    <p><updateValue target="$P4.label" newValue="\\frac{P}{4}" type="text" name="revert4" >
      <label>Revert value 4</label>
    </updateValue></p>
    <p>The label 4: <label extend="$P4.label" name="theLabel4" /></p>
    
    `,
        });

        async function check_items(
            P1: string,
            P2: string,
            P3: string,
            P4: string,
        ) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .label,
            ).eq(P1);
            expect(
                stateVariables[await resolvePathToNodeIdx("P1")].stateValues
                    .labelHasLatex,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel1")]
                    .stateValues.value,
            ).eq(P1);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel1")]
                    .stateValues.text,
            ).eq(P1);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel1")]
                    .stateValues.latex,
            ).eq(P1);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel1")]
                    .stateValues.hasLatex,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("ti1")].stateValues
                    .value,
            ).eq(P1);

            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .label,
            ).eq(P2);
            expect(
                stateVariables[await resolvePathToNodeIdx("P2")].stateValues
                    .labelHasLatex,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel2")]
                    .stateValues.value,
            ).eq(P2);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel2")]
                    .stateValues.text,
            ).eq(P2);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel2")]
                    .stateValues.latex,
            ).eq(P2);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel2")]
                    .stateValues.hasLatex,
            ).eq(false);
            expect(
                stateVariables[await resolvePathToNodeIdx("ti2")].stateValues
                    .value,
            ).eq(P2);

            const P3Text = latexToText(P3);
            expect(
                stateVariables[await resolvePathToNodeIdx("P3")].stateValues
                    .label,
            ).eq(`\\(${P3}\\)`);
            expect(
                stateVariables[await resolvePathToNodeIdx("P3")].stateValues
                    .labelHasLatex,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel3")]
                    .stateValues.value,
            ).eq(`\\(${P3}\\)`);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel3")]
                    .stateValues.text,
            ).eq(P3Text);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel3")]
                    .stateValues.latex,
            ).eq(P3);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel3")]
                    .stateValues.hasLatex,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("ti3")].stateValues
                    .value,
            ).eq(P3Text);

            const P4Text = latexToText(P4);
            expect(
                stateVariables[await resolvePathToNodeIdx("P4")].stateValues
                    .label,
            ).eq(`\\(${P4}\\)`);
            expect(
                stateVariables[await resolvePathToNodeIdx("P4")].stateValues
                    .labelHasLatex,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel4")]
                    .stateValues.value,
            ).eq(`\\(${P4}\\)`);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel4")]
                    .stateValues.text,
            ).eq(P4Text);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel4")]
                    .stateValues.latex,
            ).eq(P4);
            expect(
                stateVariables[await resolvePathToNodeIdx("theLabel4")]
                    .stateValues.hasLatex,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("ti4")].stateValues
                    .value,
            ).eq(P4Text);
        }

        await check_items("P1", "P2", "\\frac{P}{3}", "\\frac{P}{4}");

        // Change label via text inputs
        await updateTextInputValue({
            text: "Q1",
            componentIdx: await resolvePathToNodeIdx("ti1"),
            core,
        });
        await updateTextInputValue({
            text: "Q2",
            componentIdx: await resolvePathToNodeIdx("ti2"),
            core,
        });
        await updateTextInputValue({
            text: "\\frac{Q}{3}",
            componentIdx: await resolvePathToNodeIdx("ti3"),
            core,
        });
        await updateTextInputValue({
            text: "\\frac{Q}{4}",
            componentIdx: await resolvePathToNodeIdx("ti4"),
            core,
        });
        await check_items("Q1", "Q2", "\\frac{Q}{3}", "\\frac{Q}{4}");

        // Revert label
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("revert1"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("revert2"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("revert3"),
            core,
        });
        await updateValue({
            componentIdx: await resolvePathToNodeIdx("revert4"),
            core,
        });
        await check_items("P1", "P2", "\\frac{P}{3}", "\\frac{P}{4}");

        // Cannot switch to latex, unneeded delimiters ignored
        await updateTextInputValue({
            text: "\\(\\frac{Q}{1}\\)",
            componentIdx: await resolvePathToNodeIdx("ti1"),
            core,
        });
        await updateTextInputValue({
            text: "\\(\\frac{Q}{2}\\)",
            componentIdx: await resolvePathToNodeIdx("ti2"),
            core,
        });
        await updateTextInputValue({
            text: "\\(\\frac{Q}{3}\\)",
            componentIdx: await resolvePathToNodeIdx("ti3"),
            core,
        });
        await updateTextInputValue({
            text: "\\(\\frac{Q}{4}\\)",
            componentIdx: await resolvePathToNodeIdx("ti4"),
            core,
        });

        await check_items(
            "\\(\\frac{Q}{1}\\)",
            "\\(\\frac{Q}{2}\\)",
            "\\frac{Q}{3}",
            "\\frac{Q}{4}",
        );
    });

    it(
        "label for resolves to input and answer input",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p><label name="labelForInput" for="$ti">Name:</label></p>
<p><textInput name="ti" /></p>

<p><label name="labelForAnswer" for="$ans">1+1=</label></p>
<p><answer name="ans">2</answer></p>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const tiIdx = await resolvePathToNodeIdx("ti");
            const ansIdx = await resolvePathToNodeIdx("ans");
            const labelForInputIdx =
                await resolvePathToNodeIdx("labelForInput");
            const labelForAnswerIdx =
                await resolvePathToNodeIdx("labelForAnswer");

            expect(
                stateVariables[labelForInputIdx].stateValues
                    .forTargetInputComponentIdx,
            ).eq(tiIdx);

            expect(
                stateVariables[labelForInputIdx].stateValues
                    .forTargetRendererId,
            ).eq("ti");

            const answerInputComponentIdx =
                stateVariables[ansIdx].stateValues.inputChildWithValues
                    .componentIdx;

            expect(
                stateVariables[labelForAnswerIdx].stateValues
                    .forTargetInputComponentIdx,
            ).eq(answerInputComponentIdx);

            expect(
                stateVariables[labelForAnswerIdx].stateValues
                    .forTargetRendererId,
            ).toBeTruthy();
        },
    );

    it(
        "label for answer propagates to grouped input external labels",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p><label name="labelForGroupedAnswer" for="$ansGrouped">Pick one:</label></p>
<p>
  <answer name="ansGrouped">
    <choice>A</choice>
    <choice>B</choice>
  </answer>
</p>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const ansGroupedIdx = await resolvePathToNodeIdx("ansGrouped");

            const groupedInputIdx =
                stateVariables[ansGroupedIdx].stateValues.inputChildWithValues
                    .componentIdx;

            expect(
                stateVariables[groupedInputIdx].stateValues
                    .externalLabelRendererIds,
            ).include("labelForGroupedAnswer");
        },
    );

    it(
        "label for answer does not target explicitly authored inputs",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<label name="labelForAnswerWithTwoInputs" for="$ansWithTwoInputs">Prompt</label>
<answer name="ansWithTwoInputs" handGraded>
  <textInput name="firstInput" />
  <textInput name="secondInput" />
</answer>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const firstInputIdx = await resolvePathToNodeIdx("firstInput");
            const secondInputIdx = await resolvePathToNodeIdx("secondInput");
            const labelIdx = await resolvePathToNodeIdx(
                "labelForAnswerWithTwoInputs",
            );
            const diagnosticsByType = getDiagnosticsByType(core);

            expect(
                stateVariables[labelIdx].stateValues.forTargetInputComponentIdx,
            ).eq(null);
            expect(
                stateVariables[firstInputIdx].stateValues
                    .externalLabelRendererIds,
            ).not.include("labelForAnswerWithTwoInputs");
            expect(
                stateVariables[secondInputIdx].stateValues
                    .externalLabelRendererIds,
            ).not.include("labelForAnswerWithTwoInputs");
            expect(
                diagnosticsByType.warnings.some((d) =>
                    d.message.includes(
                        "The `for` attribute on `<label>` references an `<answer>` with explicitly authored inputs; reference the input directly.",
                    ),
                ),
            ).eq(true);
        },
    );

    it(
        "label for warnings for unresolved and unsupported labels",
        { tags: ["internal"] },
        async () => {
            // `$tis[$five]` names nothing now and may later, so it is the
            // warning; `$missing`, which names nothing whatever the document does,
            // is an error at load (D75)
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<number name="five">5</number>
<group name="tis" hide><textInput/></group>
<label name="unresolved" for="$tis[$five]">Missing target</label>
<p name="targetP">Hello</p>
<label name="unsupported" for="$targetP">Unsupported target</label>

<textInput name="ti" />
<textInput name="ti2" />
<label name="multiple" for="$ti $ti2">Multiple targets</label>
<graph>
  <point>
    (1,2)
    <label name="graphical" for="$ti">A</label>
  </point>
</graph>
`,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const diagnosticsByType = getDiagnosticsByType(core);

            const unresolvedIdx = await resolvePathToNodeIdx("unresolved");
            const unsupportedIdx = await resolvePathToNodeIdx("unsupported");
            const multipleIdx = await resolvePathToNodeIdx("multiple");
            const graphicalIdx = await resolvePathToNodeIdx("graphical");

            expect(
                stateVariables[unresolvedIdx].stateValues.forTargetRendererId,
            ).eq(null);
            expect(
                stateVariables[unsupportedIdx].stateValues.forTargetRendererId,
            ).eq(null);
            expect(
                stateVariables[graphicalIdx].stateValues.forTargetRendererId,
            ).eq(null);
            expect(
                stateVariables[multipleIdx].stateValues.forTargetRendererId,
            ).eq(null);

            expect(
                diagnosticsByType.warnings.some((d) =>
                    d.message.includes(
                        "The `for` attribute on `<label>` could not be resolved to a component.",
                    ),
                ),
            ).eq(true);
            expect(
                diagnosticsByType.warnings.some((d) =>
                    d.message.includes(
                        "The `for` attribute on graphical `<label>` is ignored.",
                    ),
                ),
            ).eq(true);
            expect(
                diagnosticsByType.warnings.some((d) =>
                    d.message.includes(
                        "The `for` attribute on `<label>` must reference an input or an answer.",
                    ),
                ),
            ).eq(true);
            expect(
                diagnosticsByType.warnings.some((d) =>
                    d.message.includes(
                        "The `for` attribute on `<label>` must resolve to exactly one component.",
                    ),
                ),
            ).eq(true);
        },
    );

    it(
        "components render the label child that their label comes from",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="bi"><label>x <delete>A</delete></label></booleanInput>
<textInput name="ti">hello<label><insert>B</insert></label></textInput>
<choiceInput name="ci"><choice>a</choice><label><em>C</em></label></choiceInput>
<slider name="s"><label><delete>D</delete></label></slider>
<callAction name="ca" actionName="nothing"><label><delete>E</delete></label></callAction>
<updateValue name="uv"><label><delete>F</delete></label></updateValue>
<triggerSet name="ts"><label><delete>G</delete></label></triggerSet>
<booleanInput name="noLabel" />
<answer name="ans"><label><delete>H</delete></label>x</answer>
            `,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const sv = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;

            // The label string drops the markup
            expect((await sv("bi")).label).eq("x A");

            expect((await sv("bi")).labelChildInd).eq(0);
            expect((await sv("bi")).childIndicesToRender).eqls([0]);
            expect((await sv("ti")).labelChildInd).eq(1);
            expect((await sv("ti")).childIndicesToRender).eqls([1]);
            expect((await sv("ci")).labelChildInd).eq(1);
            expect((await sv("ci")).childIndicesToRender).eqls([0, 1]);
            for (const name of ["s", "ca", "uv", "ts"]) {
                expect((await sv(name)).labelChildInd).eq(0);
                expect((await sv(name)).childIndicesToRender).eqls([0]);
            }
            expect((await sv("noLabel")).labelChildInd).eq(-1);
            expect((await sv("noLabel")).childIndicesToRender).eqls([]);

            for (const name of ["bi", "ti", "ci", "s", "ca", "uv", "ts"]) {
                expect((await sv(name)).labelFromParent).eq(false);
            }

            // The answer renders its label, and the input it created from sugar
            // takes its label from the answer
            const ans = await sv("ans");
            const ansChildren =
                stateVariables[await resolvePathToNodeIdx("ans")]
                    .activeChildren;
            expect(ansChildren[ans.labelChildInd].componentType).eq("label");
            expect(ans.childIndicesToRender).toContain(ans.labelChildInd);
            const inputIdx = ansChildren[ans.inputChildIndices[0]].componentIdx;
            const input = stateVariables[inputIdx].stateValues;
            expect(input.label).eq("H");
            expect(input.labelFromParent).eq(true);
            expect(input.labelChildInd).eq(-1);
        },
    );

    it(
        "an answer's input takes the label of its own answer, not of the answer's source",
        { tags: ["internal"] },
        async () => {
            // The input of a copy (or extend) of an answer is a copy of the
            // source answer's input, but it is labeled by the answer it is in,
            // whose label can differ from the source's.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<boolean name="h">true</boolean>
<p><answer name="src"><label>Source</label><award>1</award></answer></p>
<p><answer name="ext" extend="$src"><label>Extend's label</label></answer></p>
<p><answer name="cp" copy="$src"><label>Copy's label</label></answer></p>
<p><answer name="src2"><label hide="$h">Hidden label</label><award>1</award></answer></p>
<p><answer name="cp2" copy="$src2"><label>Shown label</label></answer></p>
<p><answer name="e"><label>E</label><mathInput /><award>1</award></answer></p>
<p><answer name="cp3" copy="$e"><label>E2</label></answer></p>
<setup>
  <module name="mm">
    <setup><number name="x">0</number></setup>
    <updateValue name="show" target="$x" newValue="1" />
    <div name="d" hide="$x < 1">
      <p><answer name="ans"><label>Estimate <em>p</em></label><award>1</award></answer></p>
    </div>
  </module>
</setup>
<module name="m" copy="$mm" />
            `,
            });

            async function inputLabel(answerName: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const answer =
                    stateVariables[await resolvePathToNodeIdx(answerName)];
                const input =
                    stateVariables[
                        answer.activeChildren[
                            answer.stateValues.inputChildIndices[0]
                        ].componentIdx
                    ].stateValues;
                return {
                    label: input.label,
                    labelFromParent: input.labelFromParent,
                };
            }

            expect(await inputLabel("src")).eqls({
                label: "Source",
                labelFromParent: true,
            });
            expect(await inputLabel("ext")).eqls({
                label: "Extend's label",
                labelFromParent: true,
            });
            expect(await inputLabel("cp")).eqls({
                label: "Copy's label",
                labelFromParent: true,
            });
            // the source's input is unlabeled, the copy's is not
            expect((await inputLabel("src2")).label).eq("");
            expect(await inputLabel("cp2")).eqls({
                label: "Shown label",
                labelFromParent: true,
            });
            // the same for an answer's one written input, which its label labels
            expect(await inputLabel("e")).eqls({
                label: "E",
                labelFromParent: true,
            });
            expect(await inputLabel("cp3")).eqls({
                label: "E2",
                labelFromParent: true,
            });

            // In a module copy, the input is labeled by the copy's answer, so
            // the renderer shows that answer's <label> child, with its markup,
            // once the div is shown
            await updateValue({
                componentIdx: await resolvePathToNodeIdx("m.show"),
                core,
            });
            expect(await inputLabel("m.ans")).eqls({
                label: "Estimate p",
                labelFromParent: true,
            });
        },
    );

    describe("a reference to a label keeps its markup", () => {
        type StateVariables = Awaited<
            ReturnType<
                Awaited<
                    ReturnType<typeof createTestCore>
                >["core"]["returnAllStateVariables"]
            >
        >;

        /**
         * The children of the one component in the paragraph `name`, as
         * strings and component types (with their children), so a label's
         * markup can be compared.
         */
        function describeChildren(
            stateVariables: StateVariables,
            componentIdx: number,
        ): any[] {
            return stateVariables[componentIdx].activeChildren.map(
                (child: any) =>
                    typeof child === "string"
                        ? child
                        : {
                              [child.componentType]: describeChildren(
                                  stateVariables,
                                  child.componentIdx,
                              ),
                          },
            );
        }

        async function setup(doenetML: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            /** The one component in the paragraph `name` */
            async function inParagraph(name: string) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const children =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .activeChildren;
                expect(children.length).eq(1);
                const child = children[0] as any;
                return {
                    componentType: child.componentType,
                    stateValues: stateVariables[child.componentIdx].stateValues,
                    children: describeChildren(
                        stateVariables,
                        child.componentIdx,
                    ),
                };
            }
            return { core, resolvePathToNodeIdx, inParagraph };
        }

        it(
            "the label of an input, a point, a button and a slider",
            { tags: ["internal"] },
            async () => {
                const { inParagraph } = await setup(`
<textInput name="ti"><label>T <delete>A</delete></label></textInput>
<p name="p1">$ti.label</p>
<point name="pointA"><label>P <em>Q</em></label></point>
<p name="p2">$pointA.label</p>
<callAction name="button" actionName="recordVisibilityChange" target="$ti"><label>B <alert>C</alert></label></callAction>
<p name="p3">$button.label</p>
<slider name="slider"><label>S <q>D</q></label></slider>
<p name="p4">$slider.label</p>
<answer name="ans"><label>Y <delete>Z</delete></label>x</answer>
<p name="p5">$ans.label</p>
<p name="p6"><group>$ti.label</group></p>
            `);

                const p1 = await inParagraph("p1");
                expect(p1.componentType).eq("label");
                expect(p1.stateValues.value).eq("T A");
                expect(p1.children).eqls(["T ", { delete: ["A"] }]);

                const p2 = await inParagraph("p2");
                expect(p2.componentType).eq("label");
                expect(p2.stateValues.value).eq("P Q");
                expect(p2.children).eqls(["P ", { em: ["Q"] }]);

                const p3 = await inParagraph("p3");
                expect(p3.componentType).eq("label");
                expect(p3.stateValues.value).eq("B C");
                expect(p3.children).eqls(["B ", { alert: ["C"] }]);

                const p4 = await inParagraph("p4");
                expect(p4.componentType).eq("label");
                expect(p4.stateValues.value).eq('S "D"');
                expect(p4.children).eqls(["S ", { q: ["D"] }]);

                const p5 = await inParagraph("p5");
                expect(p5.componentType).eq("label");
                expect(p5.stateValues.value).eq("Y Z");
                expect(p5.children).eqls(["Y ", { delete: ["Z"] }]);

                // in a composite, which passes it on to the paragraph
                const p6 = await inParagraph("p6");
                expect(p6.componentType).eq("label");
                expect(p6.children).eqls(["T ", { delete: ["A"] }]);
            },
        );

        it(
            "a label extending the label of an input",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await setup(`
<textInput name="ti"><label>T <delete>A</delete></label></textInput>
<p><label name="l2" extend="$ti.label" /></p>
            `);
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const l2 = await resolvePathToNodeIdx("l2");
                expect(stateVariables[l2].stateValues.value).eq("T A");
                expect(describeChildren(stateVariables, l2)).eqls([
                    "T ",
                    { delete: ["A"] },
                ]);
            },
        );

        it(
            "a reference to a label component",
            { tags: ["internal"] },
            async () => {
                const { inParagraph } = await setup(`
<label name="l">L <em>B</em></label>
<p name="p1">$l</p>
<p name="p2">$l.value</p>
            `);

                const p1 = await inParagraph("p1");
                expect(p1.componentType).eq("label");
                expect(p1.stateValues.value).eq("L B");
                expect(p1.children).eqls(["L ", { em: ["B"] }]);

                // `$l.value` is still a new label made from the string, which
                // takes none of `l`'s style or anchor
                const p2 = await inParagraph("p2");
                expect(p2.componentType).eq("label");
                expect(p2.stateValues.value).eq("L B");
                expect(p2.children).eqls([]);
            },
        );

        // `for` says what a label is, not what it shows, so, like `name`,
        // no reference to a label takes it: `$l` and `<label extend="$l"/>`
        // (which `$l` is shorthand for) and `<label copy="$l"/>` show the
        // label again without labeling its input a second time, which would
        // read the input's name twice. A `for` written on the extend itself
        // applies, and a label copied inside a larger copy keeps its `for`,
        // which then points to the input copied with it.
        it(
            "no reference to a label takes its for",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<textInput name="ti" />
<textInput name="ti2" />
<label name="l" for="$ti">L <em>B</em></label>
<p name="p1">$l</p>
<p name="p2"><label extend="$l" /></p>
<p name="p3"><label copy="$l" /></p>
<p name="p4"><label extend="$l" for="$ti2" /></p>
<label name="m">M</label>
<label name="em" extend="$m" for="$ti4" /><textInput name="ti4" />
<group name="g"><textInput name="ti3" /><label name="l3" for="$ti3">M</label></group>
<group name="g2" copy="$g" />
<p name="pg">$g</p>
<group name="g3" extend="$g" />
<p name="pgl">$g.l3</p>
<repeat name="r" for="1 2" valueName="v"><textInput name="tr" /><label name="lr" for="$tr">R</label></repeat>
<p name="prl">$r[1].lr</p>
            `);

                for (const name of ["p1", "p2", "p3"]) {
                    const p = await inParagraph(name);
                    expect(p.componentType, name).eq("label");
                    expect(p.children, name).eqls(["L ", { em: ["B"] }]);
                    expect(p.stateValues.forTargetInputComponentIdx, name).eq(
                        null,
                    );
                }
                const p4 = await inParagraph("p4");
                expect(p4.children).eqls(["L ", { em: ["B"] }]);
                expect(p4.stateValues.forTargetInputComponentIdx).eq(
                    await resolvePathToNodeIdx("ti2"),
                );

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                async function labelsOf(input: string) {
                    const sv =
                        stateVariables[await resolvePathToNodeIdx(input)]
                            .stateValues;
                    return sv.externalLabelsReferencingInputByFor.map(
                        (label: any) => label.componentIdx,
                    );
                }
                expect(await labelsOf("ti")).eqls([
                    await resolvePathToNodeIdx("l"),
                ]);
                expect(
                    stateVariables[await resolvePathToNodeIdx("ti")].stateValues
                        .externalLabelRendererIds,
                ).eqls(["l"]);
                expect(await labelsOf("ti2")).eqls([
                    (
                        stateVariables[await resolvePathToNodeIdx("p4")]
                            .activeChildren[0] as any
                    ).componentIdx,
                ]);

                // a `for` written on an extend of a label with none applies
                expect(
                    stateVariables[await resolvePathToNodeIdx("em")].stateValues
                        .forTargetInputComponentIdx,
                ).eq(await resolvePathToNodeIdx("ti4"));

                // `$g` is `<group extend="$g"/>`: the label it holds keeps its
                // `for` as the extend's does (REFERENCES-1.2), and only a reference that
                // names the label itself drops it
                const pgLabel = stateVariables[
                    await resolvePathToNodeIdx("pg")
                ].activeChildren.find(
                    (child: any) =>
                        stateVariables[child.componentIdx]?.componentType ===
                        "label",
                ) as any;
                expect(
                    stateVariables[pgLabel.componentIdx].stateValues
                        .forTargetInputComponentIdx,
                ).eq(
                    stateVariables[await resolvePathToNodeIdx("g3.l3")]
                        .stateValues.forTargetInputComponentIdx,
                );
                expect(
                    stateVariables[pgLabel.componentIdx].stateValues
                        .forTargetInputComponentIdx,
                ).not.eq(null);
                for (const name of ["pgl", "prl"]) {
                    const p = await inParagraph(name);
                    expect(p.componentType, name).eq("label");
                    expect(p.stateValues.forTargetInputComponentIdx, name).eq(
                        null,
                    );
                }

                // the label inside a copied group labels the copied input
                for (const group of ["g", "g2"]) {
                    expect(
                        stateVariables[
                            await resolvePathToNodeIdx(`${group}.l3`)
                        ].stateValues.forTargetInputComponentIdx,
                        group,
                    ).eq(await resolvePathToNodeIdx(`${group}.ti3`));
                }
                // (`g.ti3` also lists the labels in `$g` and `g3`, which point to
                // it: a label in an extended group labels the original input, a
                // known gap on `main`)
                expect(await labelsOf("g2.ti3")).eqls([
                    await resolvePathToNodeIdx("g2.l3"),
                ]);
            },
        );

        // The label a reference names can change (`$r[$n].lr` with `n`
        // changed): the label it is made from again does not take its `for`
        // either, while `$r[$n]`, whose label is among what it names, keeps
        // it.
        it(
            "a reference to a label made again from another label does not take its for",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await setup(`
<mathInput name="n" prefill="1" />
<textInput name="ti" />
<repeat name="r" for="a b" type="text" valueName="v"><label name="lr" for="$ti">R <text extend="$v" /></label></repeat>
<p name="p1">$r[$n].lr</p>
<p name="p2"><label extend="$r[$n].lr" /></p>
<p name="p3">$r[$n]</p>
            `);
                const ti = await resolvePathToNodeIdx("ti");

                async function check(letter: string) {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    for (const name of ["p1", "p2", "p3"]) {
                        const label = stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].activeChildren
                            .map(
                                (child: any) =>
                                    stateVariables[child.componentIdx],
                            )
                            .find(
                                (child: any) =>
                                    child?.componentType === "label",
                            );
                        expect(label.stateValues.value, name).eq(`R ${letter}`);
                        expect(
                            label.stateValues.forTargetInputComponentIdx,
                            name,
                        ).eq(name === "p3" ? ti : null);
                    }
                    // the two labels in the repeat and the one in `$r[$n]`
                    expect(
                        stateVariables[ti].stateValues
                            .externalLabelsReferencingInputByFor.length,
                    ).eq(3);
                }

                await check("a");
                await updateMathInputValue({
                    latex: "2",
                    componentIdx: await resolvePathToNodeIdx("n"),
                    core,
                });
                await check("b");
            },
        );

        // `<label copy="$ti.label"/>` is an unlinked copy of the `<label>`
        // child, as `<label copy="$l"/>` is of `l`: it keeps the child's
        // markup, and a reference inside it still follows its referent. (It
        // was a label made from the string when copied, which kept that
        // string.)
        it(
            "an unlinked copy of the label of an input",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<textInput name="ti" prefill="x"><label>T <em>$ti</em></label></textInput>
<label name="l">L <em>$ti</em></label>
<p name="p1"><label copy="$ti.label" /></p>
<p name="p2"><label copy="$l" /></p>
            `);

                for (const [value, text] of [
                    ["x", undefined],
                    ["y", "y"],
                ]) {
                    if (text) {
                        await updateTextInputValue({
                            text,
                            componentIdx: await resolvePathToNodeIdx("ti"),
                            core,
                        });
                    }
                    const p1 = await inParagraph("p1");
                    expect(p1.componentType).eq("label");
                    expect(p1.stateValues.value).eq(`T ${value}`);
                    expect(p1.children).eqls(["T ", { em: [{ _ref: [] }] }]);

                    const p2 = await inParagraph("p2");
                    expect(p2.stateValues.value).eq(`L ${value}`);
                    expect(p2.children).eqls(["L ", { em: [{ _ref: [] }] }]);
                }
            },
        );

        it("a label with math", { tags: ["internal"] }, async () => {
            const { inParagraph } = await setup(`
<textInput name="ti"><label>x <m>\\frac{1}{2}</m></label></textInput>
<p name="p1">$ti.label</p>
<textInput name="ti2"><label><m></m></label></textInput>
<p name="p2">$ti2.label</p>
            `);

            const p1 = await inParagraph("p1");
            expect(p1.componentType).eq("label");
            expect(p1.stateValues.value).eq("x \\(\\frac{1}{2}\\)");
            expect(p1.stateValues.hasLatex).eq(true);
            expect(p1.children).eqls(["x ", { m: ["\\frac{1}{2}"] }]);

            // a label holding only an empty math is the empty label
            const p2 = await inParagraph("p2");
            expect(p2.componentType).eq("label");
            expect(p2.stateValues.value).eq("");
            expect(p2.stateValues.hasLatex).eq(false);
            expect(p2.children).eqls([]);
        });

        it(
            "a label not from a label child",
            { tags: ["internal"] },
            async () => {
                const { inParagraph } = await setup(`
<textInput name="myInput" labelIsName />
<p name="p1">$myInput.label</p>
            `);

                const p1 = await inParagraph("p1");
                expect(p1.componentType).eq("label");
                expect(p1.stateValues.value).eq("my input");
                expect(p1.children).eqls([]);
            },
        );

        it(
            "a label where a string is wanted",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx } = await setup(`
<textInput name="ti"><label>T <delete>A</delete></label></textInput>
<text name="t">$ti.label</text>
<boolean name="b">$ti.label = T A</boolean>
<textInput name="ti2" bindValueTo="$ti.label" />
<graph name="g">$ti.label</graph>
            `);
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("t")].stateValues
                        .value,
                ).eq("T A");
                expect(
                    stateVariables[await resolvePathToNodeIdx("b")].stateValues
                        .value,
                ).eq(true);
                expect(
                    stateVariables[await resolvePathToNodeIdx("ti2")]
                        .stateValues.value,
                ).eq("T A");

                // a graph draws a label as text, so it is made from the string
                const graphChildren =
                    stateVariables[await resolvePathToNodeIdx("g")]
                        .activeChildren;
                expect(graphChildren.length).eq(1);
                const graphLabel = graphChildren[0] as any;
                expect(graphLabel.componentType).eq("label");
                expect(
                    stateVariables[graphLabel.componentIdx].stateValues.value,
                ).eq("T A");
                expect(
                    describeChildren(stateVariables, graphLabel.componentIdx),
                ).eqls([]);
            },
        );

        it(
            "the reference follows the label as it changes",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<textInput name="name" prefill="A" />
<booleanInput name="h" />
<textInput name="ti" labelIsName><label hide="$h">T <delete>$name</delete></label></textInput>
<p name="p1">$ti.label</p>
<p><updateValue name="uv" target="$ti.label" newValue="new" type="text" /></p>
            `);

                let p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("T A");
                expect(p1.children).eqls(["T ", { delete: [{ _ref: [] }] }]);

                // the child's content changes
                await updateTextInputValue({
                    text: "B",
                    componentIdx: await resolvePathToNodeIdx("name"),
                    core,
                });
                p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("T B");
                expect(p1.children).eqls(["T ", { delete: [{ _ref: [] }] }]);

                // the label child is hidden, so the label is empty
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx("h"),
                    core,
                });
                p1 = await inParagraph("p1");
                expect(p1.componentType).eq("label");
                expect(p1.stateValues.value).eq("");
                expect(p1.children).eqls([]);

                // shown again
                await updateBooleanInputValue({
                    boolean: false,
                    componentIdx: await resolvePathToNodeIdx("h"),
                    core,
                });
                p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("T B");
                expect(p1.children).eqls(["T ", { delete: [{ _ref: [] }] }]);
            },
        );

        it(
            "setting the label through updateValue",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<textInput name="ti"><label><text>Hello</text></label></textInput>
<p name="p1">$ti.label</p>
<p><updateValue name="uv" target="$ti.label" newValue="Bye" type="text" /></p>
            `);

                let p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("Hello");
                expect(p1.children).eqls([{ text: ["Hello"] }]);

                await updateValue({
                    componentIdx: await resolvePathToNodeIdx("uv"),
                    core,
                });

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("ti")].stateValues
                        .label,
                ).eq("Bye");
                p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("Bye");
                expect(p1.children).eqls([{ text: ["Bye"] }]);
            },
        );

        // A write lands on the one child that supplies the label, through
        // markup, so the markup is kept (#2537 item 5). Several children
        // refuse it, as a `<text>` with several children does (INTERACTION-1.3,
        // ATTRIBUTES-2.4: no one child supplies the value).
        it(
            "setting a label held in markup through updateValue",
            { tags: [...principle("INTERACTION-1.2"), "internal"] },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<textInput name="ti"><label><em>Hello</em></label></textInput>
<p name="p1">$ti.label</p>
<p><updateValue name="uv" target="$ti.label" newValue="Bye" type="text" /></p>
<textInput name="ti2"><label><q><em>Hi</em></q></label></textInput>
<p name="p2">$ti2.label</p>
<p><updateValue name="uv2" target="$ti2.label" newValue='"Ho"' type="text" /></p>
<textInput name="ti3"><label>T <em>A</em></label></textInput>
<p name="p3">$ti3.label</p>
<p><updateValue name="uv3" target="$ti3.label" newValue="Bye" type="text" /></p>
            `);

                let p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("Hello");
                expect(p1.children).eqls([{ em: ["Hello"] }]);
                let p2 = await inParagraph("p2");
                expect(p2.stateValues.value).eq('"Hi"');
                expect(p2.children).eqls([{ q: [{ em: ["Hi"] }] }]);

                for (const name of ["uv", "uv2", "uv3"]) {
                    await updateValue({
                        componentIdx: await resolvePathToNodeIdx(name),
                        core,
                    });
                }

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("ti")].stateValues
                        .label,
                ).eq("Bye");
                p1 = await inParagraph("p1");
                expect(p1.stateValues.value).eq("Bye");
                expect(p1.children).eqls([{ em: ["Bye"] }]);

                // a `<q>`'s quotes are its own, not its child's
                expect(
                    stateVariables[await resolvePathToNodeIdx("ti2")]
                        .stateValues.label,
                ).eq('"Ho"');
                p2 = await inParagraph("p2");
                expect(p2.children).eqls([{ q: [{ em: ["Ho"] }] }]);

                // several children: the write is refused
                expect(
                    stateVariables[await resolvePathToNodeIdx("ti3")]
                        .stateValues.label,
                ).eq("T A");
                const p3 = await inParagraph("p3");
                expect(p3.children).eqls(["T ", { em: ["A"] }]);
            },
        );

        // `$ti2.label` of a copy of an input with no `<label>` of its own
        // comes from its source, so it copies the source's `<label>` child,
        // as `$ti.label` does (#2537 item 4). It was a label made from the
        // string.
        it(
            "the label of a copy of an input",
            { tags: ["internal"] },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<textInput name="name" prefill="A" />
<textInput name="ti"><label>T <em>$name</em></label></textInput>
<textInput name="ti2" extend="$ti" />
<textInput name="ti3" extend="$ti2" />
<textInput name="ti4" extend="$ti"><label>Own <delete>B</delete></label></textInput>
<p name="p1">$ti.label</p>
<p name="p2">$ti2.label</p>
<p name="p3">$ti3.label</p>
<p name="p4">$ti4.label</p>
            `);

                for (const letter of ["A", "C"]) {
                    if (letter !== "A") {
                        await updateTextInputValue({
                            text: letter,
                            componentIdx: await resolvePathToNodeIdx("name"),
                            core,
                        });
                    }
                    for (const name of ["p1", "p2", "p3"]) {
                        const p = await inParagraph(name);
                        expect(p.componentType, name).eq("label");
                        expect(p.stateValues.value, name).eq(`T ${letter}`);
                        expect(p.children, name).eqls([
                            "T ",
                            { em: [{ _ref: [] }] },
                        ]);
                    }
                    // a copy with a label of its own shows that one
                    const p4 = await inParagraph("p4");
                    expect(p4.stateValues.value).eq("Own B");
                    expect(p4.children).eqls(["Own ", { delete: ["B"] }]);
                }
            },
        );

        // `$l.value` is the label's text (#2537 item 1, INHERITANCE-1.9, PROPERTIES-1.1: a
        // property is a new value). Math stays math: in a `<p>` it is a new
        // label whose value holds the math as LaTeX, so it is rendered; other
        // markup (`<em>`) is dropped. In a `<text>`, it is the text form.
        it(
            "the value of a label is its text, with math kept",
            {
                tags: [
                    ...principle("INHERITANCE-1.9", "PROPERTIES-1.1"),
                    "internal",
                ],
            },
            async () => {
                const { core, resolvePathToNodeIdx, inParagraph } =
                    await setup(`
<label name="l">Area <m>x^2</m> is <em>big</em></label>
<p name="p1">$l.value</p>
<p name="p2">$l</p>
<p name="p3"><text name="t">$l.value</text></p>
            `);

                const p1 = await inParagraph("p1");
                expect(p1.componentType).eq("label");
                expect(p1.stateValues.value).eq("Area \\(x^2\\) is big");
                expect(p1.stateValues.hasLatex).eq(true);
                expect(p1.children).eqls([]);

                // the label itself keeps its markup
                const p2 = await inParagraph("p2");
                expect(p2.children).eqls([
                    "Area ",
                    { m: ["x^2"] },
                    " is ",
                    { em: ["big"] },
                ]);

                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx("t")].stateValues
                        .value,
                ).eq("Area x² is big");
            },
        );
    });
});

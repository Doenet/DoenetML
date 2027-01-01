import { cesc } from "@doenet/utils";

/**
 * The value of a component, or of the one entry of a list component, such as
 * a `<selectFromSequence>`, which holds its values in an array.
 */
function valueOf(component) {
    const stateValues = component.stateValues;
    return (
        stateValues.value ??
        (stateValues.numbers ?? stateValues.maths ?? stateValues.texts)?.[0]
    );
}

describe(
    "Specifying single variant document tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("nested selects, reload", () => {
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_hostKeepsState").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            let doenetML = `
    <variantControl numVariants="100" uniqueVariants="false"/>

    <select name="p">
      <option><p name="par">Favorite color:
        <select name="item">
          <option><text>red</text></option>
          <option><text>orange</text></option>
          <option><text>green</text></option>
          <option><text>white</text></option>
          <option><text>chartreuse</text></option>
        </select>
      </p></option>
      <option><p name="par">Selected number: 
        <select name="item">
          <option><text><selectFromSequence from="1000" to="2000" /></text></option>
          <option><text><selectFromSequence from="-1000" to="-900" /></text></option>
        </select>
      </p></option>
      <!-- item and par are in every option, so $p.item and $p.par name them.
      item is a select of texts in every option, so it names a text (#2450).
      A one-pick select stands for what it picks, so a select of numbers here
      would be a number in one option and a text in the others, an error
      (#2745 item 3, LISTS-1.3, CHOICES-1.5) -->
      <option><p name="par">Chosen letter: <select name="item"><option><selectFromSequence type="letters" to="g" /></option></select></p></option>
      <option><p name="par">Variable: <select type="text" name="item">u v w x z y</select></p></option>
    </select>
    <p>Enter item $item as text: <answer><textInput name="textInput1"/><award><text>$(p.item)</text></award></answer></p>
    `;

            let firstStringsToInd = {
                "Favorite color:": 0,
                "Selected number:": 1,
                "Chosen letter:": 2,
                "Variable:": 3,
            };

            cy.log("Test a bunch of variants");
            for (let ind = 1; ind <= 5; ind++) {
                if (ind > 1) {
                    cy.get("#testRunner_toggleControls").click();
                    cy.get("#testRunner_newAttempt").click();
                    cy.wait(100);
                    cy.get("#testRunner_toggleControls").click();
                    cy.reload();
                }

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            doenetML: `<text name="a">${ind}</text>${doenetML}`,
                            requestedVariantIndex: 3 * ind,
                        },
                        "*",
                    );
                });
                // to wait for page to load
                cy.get("#a").should("have.text", `${ind}`);

                cy.window().then(async (win) => {
                    let stateVariables = await win.returnAllStateVariables1();
                    let p = stateVariables[await win.resolvePath1("p.par")];

                    let variantInd =
                        firstStringsToInd[p.activeChildren[0].trim()];
                    expect(variantInd).not.eq(undefined);

                    let secondValue = valueOf(
                        stateVariables[p.activeChildren[1].componentIdx],
                    );

                    if (variantInd === 0) {
                        let i = [
                            "red",
                            "orange",
                            "green",
                            "white",
                            "chartreuse",
                        ].indexOf(secondValue);
                        expect(i).not.eq(-1);
                    } else if (variantInd === 1) {
                        let num = Number(secondValue);
                        expect(Number.isInteger(num)).eq(true);
                        if (num > 0) {
                            expect(num).gte(1000);
                            expect(num).lte(2000);
                        } else {
                            expect(num).gte(-1000);
                            expect(num).lte(-900);
                        }
                    } else if (variantInd === 2) {
                        let i = ["a", "b", "c", "d", "e", "f", "g"].indexOf(
                            secondValue,
                        );
                        expect(i).not.eq(-1);
                    } else {
                        let i = ["u", "v", "w", "x", "z", "y"].indexOf(
                            secondValue,
                        );
                        expect(i).not.eq(-1);
                    }

                    cy.get("#textInput1_input").type(`${secondValue}{enter}`);
                    cy.get("#textInput1_button").should(
                        "contain.text",
                        "Correct",
                    );

                    cy.wait(2000); // wait for 2 second debounce
                    cy.reload();

                    // don't need to give requested variant here,
                    // as the page gives back the state kept for the attempt, with its variant
                    cy.window().then(async (win) => {
                        win.postMessage(
                            {
                                doenetML: `<text name="a">${ind}</text>${doenetML}`,
                            },
                            "*",
                        );
                    });
                    // to wait for page to load
                    cy.get("#a").should("have.text", `${ind}`);

                    // wait until core is loaded
                    cy.waitUntil(() =>
                        cy.window().then(async (win) => {
                            let stateVariables =
                                await win.returnAllStateVariables1();
                            return stateVariables[
                                await win.resolvePath1("textInput1")
                            ];
                        }),
                    );

                    cy.get("#textInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.window().then(async (win) => {
                        let stateVariables =
                            await win.returnAllStateVariables1();
                        let p = stateVariables[await win.resolvePath1("p.par")];

                        let variantInd2 =
                            firstStringsToInd[p.activeChildren[0].trim()];
                        expect(variantInd2).eq(variantInd);

                        let secondValue2 = valueOf(
                            stateVariables[p.activeChildren[1].componentIdx],
                        );
                        expect(secondValue2).eq(secondValue);

                        cy.get("#textInput1_input").type(`{end}X`);
                        cy.get("#textInput1_button").click();
                        cy.get("#textInput1_button").should(
                            "contain.text",
                            "Incorrect",
                        );
                        cy.get("#textInput1_input").type(`{end}{backspace}`);
                        cy.get("#textInput1_button").click();
                        cy.get("#textInput1_button").should(
                            "contain.text",
                            "Correct",
                        );
                    });
                });
            }
        });

        it("choiceInputs, reload", () => {
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_hostKeepsState").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            let doenetML = `
    <variantControl numVariants="100"/>
    <p><choiceInput shuffleOrder name="c1">
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
    </choiceInput></p>
    <p><choiceInput shuffleOrder inline name="c2">
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
    </choiceInput></p>
    <p><choiceInput name="c3">
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
    </choiceInput></p>
    <p><choiceInput inline name="c4">
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
      <choice><lorem generateWords="3" /></choice>
    </choiceInput></p>
    <p><text extend="$c1.selectedValue" name="c1v" /></p>
    `;

            // let generatedVariantInfo;
            let originalChoiceOrders;
            let originalChoiceTexts;

            cy.log("Test a bunch of variants");
            for (let ind = 1; ind <= 4; ind++) {
                if (ind > 1) {
                    cy.get("#testRunner_toggleControls").click();
                    cy.get("#testRunner_newAttempt").click();
                    cy.wait(100);
                    cy.get("#testRunner_toggleControls").click();
                    cy.reload();
                }

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            doenetML: `<text name="text1">${ind}</text>${doenetML}`,
                            requestedVariantIndex: ind,
                        },
                        "*",
                    );
                });
                // to wait for page to load
                cy.get("#text1").should("have.text", `${ind}`);

                cy.window().then(async (win) => {
                    let stateVariables = await win.returnAllStateVariables1();

                    let orderC1 =
                        stateVariables[await win.resolvePath1("c1")].stateValues
                            .choiceOrder;
                    let orderC2 =
                        stateVariables[await win.resolvePath1("c2")].stateValues
                            .choiceOrder;

                    let orderC3 =
                        stateVariables[await win.resolvePath1("c3")].stateValues
                            .choiceOrder;
                    let orderC4 =
                        stateVariables[await win.resolvePath1("c4")].stateValues
                            .choiceOrder;

                    let textC1 =
                        stateVariables[await win.resolvePath1("c1")].stateValues
                            .choiceTexts;
                    let textC2 =
                        stateVariables[await win.resolvePath1("c2")].stateValues
                            .choiceTexts;

                    let textC3 =
                        stateVariables[await win.resolvePath1("c3")].stateValues
                            .choiceTexts;
                    let textC4 =
                        stateVariables[await win.resolvePath1("c4")].stateValues
                            .choiceTexts;

                    let allOrders = [
                        ...orderC1,
                        ...orderC2,
                        ...orderC3,
                        ...orderC4,
                    ];
                    let allTexts = [...textC1, ...textC2, ...textC3, ...textC4];
                    expect(allOrders).not.eqls(originalChoiceOrders);
                    originalChoiceOrders = allOrders;
                    expect(allTexts).not.eqls(originalChoiceTexts);
                    originalChoiceTexts = allTexts;

                    // click a choice input so that data is saved to IndexedDB
                    cy.get(cesc(`#c1_choice1_input`)).click();
                    cy.get(cesc(`#c1v`)).should("have.text", textC1[0]);
                    cy.get(cesc(`#c1_choice1_input`)).should("be.checked");

                    cy.wait(2000); // wait for 2 second debounce
                    cy.reload();

                    // don't need to give requested variant here,
                    // as the page gives back the state kept for the attempt, with its variant
                    cy.window().then(async (win) => {
                        win.postMessage(
                            {
                                doenetML: `<text name="text1">${ind}</text>${doenetML}`,
                            },
                            "*",
                        );
                    });
                    // to wait for page to load
                    cy.get("#text1").should("have.text", `${ind}`);

                    // wait until core is loaded
                    cy.waitUntil(() =>
                        cy.window().then(async (win) => {
                            let stateVariables =
                                await win.returnAllStateVariables1();
                            return stateVariables[await win.resolvePath1("c1")];
                        }),
                    );

                    cy.window().then(async (win) => {
                        let stateVariables =
                            await win.returnAllStateVariables1();

                        let orderC1 =
                            stateVariables[await win.resolvePath1("c1")]
                                .stateValues.choiceOrder;
                        let orderC2 =
                            stateVariables[await win.resolvePath1("c2")]
                                .stateValues.choiceOrder;

                        let orderC3 =
                            stateVariables[await win.resolvePath1("c3")]
                                .stateValues.choiceOrder;
                        let orderC4 =
                            stateVariables[await win.resolvePath1("c4")]
                                .stateValues.choiceOrder;

                        let textC1 =
                            stateVariables[await win.resolvePath1("c1")]
                                .stateValues.choiceTexts;
                        let textC2 =
                            stateVariables[await win.resolvePath1("c2")]
                                .stateValues.choiceTexts;

                        let textC3 =
                            stateVariables[await win.resolvePath1("c3")]
                                .stateValues.choiceTexts;
                        let textC4 =
                            stateVariables[await win.resolvePath1("c4")]
                                .stateValues.choiceTexts;

                        let allOrders = [
                            ...orderC1,
                            ...orderC2,
                            ...orderC3,
                            ...orderC4,
                        ];
                        let allTexts = [
                            ...textC1,
                            ...textC2,
                            ...textC3,
                            ...textC4,
                        ];
                        expect(allOrders).eqls(originalChoiceOrders);
                        expect(allTexts).eqls(originalChoiceTexts);

                        // click a choice input so that data is saved to IndexedDB
                        cy.get(cesc(`#c1_choice1_input`)).should("be.checked");
                        cy.get(cesc(`#c1_choice2_input`)).click();
                        cy.get(cesc(`#c1v`)).should("have.text", textC1[1]);
                        cy.get(cesc(`#c1_choice1_input`)).should(
                            "not.be.checked",
                        );
                        cy.get(cesc(`#c1_choice2_input`)).should("be.checked");
                    });
                });
            }
        });

        it("excluded sequence items, reload", () => {
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_hostKeepsState").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            cy.log("Test a bunch of variants");
            for (let ind = 1; ind <= 4; ind++) {
                let doenetML = `
      <text name="text1">${ind}</text>
      <variantControl numVariants="100"/>
      <selectFromSequence from="1" to="2000000000" exclude="2000000000 3000000000 4000000000 5000000000 6000000000 8000000000 9000000000 1100000000 1200000000 1300000000 1400000000 1500000000 1600000000 1700000000 1900000000" name="m" />
      <selectFromSequence from="1" to="20" exclude="2 3 4 5 6 8 9 11 12 13 14 15 16 17 19" name="n" />
      <p>Enter $m: <answer><mathInput name="mathInput1" /><award>$m</award></answer></p>
      <p>Enter $n: <answer><mathInput name="mathInput2" /><award>$n</award></answer></p>

      `;
                if (ind > 1) {
                    cy.get("#testRunner_toggleControls").click();
                    cy.get("#testRunner_newAttempt").click();
                    cy.wait(100);
                    cy.get("#testRunner_toggleControls").click();
                    cy.reload();
                }

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            doenetML,
                            requestedVariantIndex: ind,
                        },
                        "*",
                    );
                });

                // to wait for page to load
                cy.get("#text1").should("have.text", `${ind}`);

                let indexChosen1, indexChosen2;
                let m, n;

                cy.window().then(async (win) => {
                    let stateVariables = await win.returnAllStateVariables1();
                    indexChosen1 =
                        stateVariables[await win.resolvePath1("m")].stateValues
                            .selectedIndices[0];
                    indexChosen2 =
                        stateVariables[await win.resolvePath1("n")].stateValues
                            .selectedIndices[0];
                    m = valueOf(stateVariables[await win.resolvePath1("m")]);
                    n = valueOf(stateVariables[await win.resolvePath1("n")]);

                    cy.get("#mathInput1" + " textarea").type(`${m}{enter}`, {
                        force: true,
                    });
                    cy.get("#mathInput2" + " textarea").type(`${n}{enter}`, {
                        force: true,
                    });
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Correct",
                    );

                    cy.wait(2000); // wait for 2 second debounce
                    cy.reload();

                    // don't need to give requested variant here,
                    // as the page gives back the state kept for the attempt, with its variant
                    cy.window().then(async (win) => {
                        win.postMessage(
                            {
                                doenetML,
                            },
                            "*",
                        );
                    });
                    // to wait for page to load
                    cy.get("#text1").should("have.text", `${ind}`);

                    // wait until core is loaded
                    cy.waitUntil(() =>
                        cy.window().then(async (win) => {
                            let stateVariables =
                                await win.returnAllStateVariables1();
                            return stateVariables[await win.resolvePath1("m")];
                        }),
                    );

                    cy.window().then(async (win) => {
                        let stateVariables =
                            await win.returnAllStateVariables1();
                        expect(
                            stateVariables[await win.resolvePath1("m")]
                                .stateValues.selectedIndices[0],
                        ).eq(indexChosen1);
                        expect(
                            stateVariables[await win.resolvePath1("n")]
                                .stateValues.selectedIndices[0],
                        ).eq(indexChosen2);
                        expect(
                            valueOf(
                                stateVariables[await win.resolvePath1("m")],
                            ),
                        ).eq(m);
                        expect(
                            valueOf(
                                stateVariables[await win.resolvePath1("n")],
                            ),
                        ).eq(n);
                    });

                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Correct",
                    );

                    cy.get("#mathInput1" + " textarea").type(`{end}X`, {
                        force: true,
                    });
                    cy.get("#mathInput2" + " textarea").type(`{end}X`, {
                        force: true,
                    });
                    cy.get("#mathInput1_button").click();
                    cy.get("#mathInput2_button").click();
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Incorrect",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Incorrect",
                    );

                    cy.get("#mathInput1" + " textarea").type(
                        `{end}{backspace}`,
                        {
                            force: true,
                        },
                    );
                    cy.get("#mathInput2" + " textarea").type(
                        `{end}{backspace}`,
                        {
                            force: true,
                        },
                    );
                    cy.get("#mathInput1_button").click();
                    cy.get("#mathInput2_button").click();
                    cy.get("#mathInput1_button").should(
                        "contain.text",
                        "Correct",
                    );
                    cy.get("#mathInput2_button").should(
                        "contain.text",
                        "Correct",
                    );
                });
            }
        });

        it("replacements of composites are not included in generated variant info, reload", () => {
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_hostKeepsState").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();

            let doenetML = `
    <group name="g">
      <choiceInput shuffleOrder name="ci">
        <choice>a</choice>
        <choice>b</choice>
        <choice>c</choice>
      </choiceInput>
      <p name="p1">Selected value: $ci</p>
      <p name="p2">Enter <selectFromSequence name="n" />. <answer name="ans">$n</answer></p>
    </group>

    <group extend="$g" name="g2" />

    <group copyWithState="$g" name="g3" />

    <p name="p3">Enter <selectFromSequence name="m" />. <answer name="ans">$m</answer></p>
    `;

            // Component indices follow the order in which components are
            // made, which can differ when a saved page is loaded again
            // (#2349). Look the inputs up by name after each load.
            async function getInputSelectors(win) {
                let stateVariables = await win.returnAllStateVariables1();
                let selectors = {};
                let paths = ["g.ans", "g2.ans", "g3.ans", "p3.ans"];
                for (let [i, path] of paths.entries()) {
                    let inputIdx =
                        stateVariables[await win.resolvePath1(path)].stateValues
                            .inputChildren[0].componentIdx;
                    selectors[`mathInput${i + 1}Anchor`] =
                        cesc("#_id_" + inputIdx) + " textarea";
                    selectors[`answer${i + 1}Button`] = cesc(
                        "#_id_" + inputIdx + "_button",
                    );
                }
                return selectors;
            }

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        doenetML: `
      <text name="text1">1</text>${doenetML}`,
                        requestedVariantIndex: 1,
                    },
                    "*",
                );
            });

            // to wait for page to load
            cy.get("#text1").should("have.text", `1`);

            let choices = ["a", "b", "c"];

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();

                let choiceOrder =
                    stateVariables[await win.resolvePath1("ci")].stateValues
                        .choiceOrder;
                let n = valueOf(stateVariables[await win.resolvePath1("n")]);
                let m = valueOf(stateVariables[await win.resolvePath1("m")]);

                let {
                    mathInput1Anchor,
                    answer1Button,
                    mathInput2Anchor,
                    answer2Button,
                    mathInput3Anchor,
                    answer3Button,
                    mathInput4Anchor,
                    answer4Button,
                } = await getInputSelectors(win);

                cy.get("#ci_choice1_input")
                    .parent()
                    .should("have.text", choices[choiceOrder[0] - 1]);
                cy.get("#ci_choice2_input")
                    .parent()
                    .should("have.text", choices[choiceOrder[1] - 1]);
                cy.get("#ci_choice3_input")
                    .parent()
                    .should("have.text", choices[choiceOrder[2] - 1]);
                cy.get(`#${cesc("g2.ci_choice1_input")}`)
                    .parent()
                    .should("have.text", choices[choiceOrder[0] - 1]);
                cy.get(`#${cesc("g2.ci_choice2_input")}`)
                    .parent()
                    .should("have.text", choices[choiceOrder[1] - 1]);
                cy.get(`#${cesc("g2.ci_choice3_input")}`)
                    .parent()
                    .should("have.text", choices[choiceOrder[2] - 1]);
                cy.get(`#${cesc("g3.ci_choice1_input")}`)
                    .parent()
                    .should("have.text", choices[choiceOrder[0] - 1]);
                cy.get(`#${cesc("g3.ci_choice2_input")}`)
                    .parent()
                    .should("have.text", choices[choiceOrder[1] - 1]);
                cy.get(`#${cesc("g3.ci_choice3_input")}`)
                    .parent()
                    .should("have.text", choices[choiceOrder[2] - 1]);

                cy.get(cesc(`#p2`)).should("contain.text", `Enter ${n}`);
                cy.get(cesc(`#g2.p2`)).should("contain.text", `Enter ${n}`);
                cy.get(cesc(`#g3.p2`)).should("contain.text", `Enter ${n}`);
                cy.get(cesc(`#p3`)).should("contain.text", `Enter ${m}`);

                cy.get(cesc(`#ci_choice2_input`)).click();
                cy.get(cesc(`#ci_choice2_input`)).should("be.checked");
                cy.get(cesc(`#g2.ci_choice2_input`)).should("be.checked");
                cy.get(cesc(`#g3.ci_choice2_input`)).should("not.be.checked");

                cy.get(cesc(`#p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[1] - 1]}`,
                );
                cy.get(cesc(`#g2.p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[1] - 1]}`,
                );
                cy.get(cesc(`#g3.p1`)).should(
                    "have.text",
                    `Selected value: ＿`,
                );

                cy.get(cesc(`#g3.ci_choice1_input`)).click();
                cy.get(cesc(`#ci_choice2_input`)).should("be.checked");
                cy.get(cesc(`#g2.ci_choice2_input`)).should("be.checked");
                cy.get(cesc(`#g3.ci_choice1_input`)).should("be.checked");

                cy.get(cesc(`#p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[1] - 1]}`,
                );
                cy.get(cesc(`#g2.p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[1] - 1]}`,
                );
                cy.get(cesc(`#g3.p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[0] - 1]}`,
                );

                cy.get(mathInput2Anchor).type(`${n}{enter}`, { force: true });
                cy.get(answer1Button).should("contain.text", "Correct");
                cy.get(answer2Button).should("contain.text", "Correct");
                cy.get(answer3Button).should("contain.text", "Check Work");
                cy.get(answer4Button).should("contain.text", "Check Work");

                cy.get(mathInput3Anchor).type(`${n}{enter}`, { force: true });
                cy.get(answer3Button).should("contain.text", "Correct");

                cy.get(mathInput4Anchor).type(`${m}{enter}`, { force: true });
                cy.get(answer4Button).should("contain.text", "Correct");

                cy.window().then(async (win) => {
                    let stateVariables = await win.returnAllStateVariables1();

                    expect(
                        valueOf(stateVariables[await win.resolvePath1("g2.n")]),
                    ).eq(n);
                    expect(
                        valueOf(stateVariables[await win.resolvePath1("g3.n")]),
                    ).eq(n);
                    expect(
                        stateVariables[await win.resolvePath1("g2.ci")]
                            .stateValues.choiceOrder,
                    ).eqls(choiceOrder);
                    expect(
                        stateVariables[await win.resolvePath1("g3.ci")]
                            .stateValues.choiceOrder,
                    ).eqls(choiceOrder);

                    expect(
                        stateVariables[await win.resolvePath1("g.ci")]
                            .stateValues.selectedValues,
                    ).eqls([choices[choiceOrder[1] - 1]]);
                    expect(
                        stateVariables[await win.resolvePath1("g2.ci")]
                            .stateValues.selectedValues,
                    ).eqls([choices[choiceOrder[1] - 1]]);
                    expect(
                        stateVariables[await win.resolvePath1("g3.ci")]
                            .stateValues.selectedValues,
                    ).eqls([choices[choiceOrder[0] - 1]]);

                    expect(
                        stateVariables[await win.resolvePath1("g.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([n]);
                    expect(
                        stateVariables[await win.resolvePath1("g2.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([n]);
                    expect(
                        stateVariables[await win.resolvePath1("g3.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([n]);
                    expect(
                        stateVariables[await win.resolvePath1("p3.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([m]);
                });

                cy.wait(2000); // wait for 1 second debounce
                cy.reload();

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            doenetML: `
      <text name="text1">1</text>${doenetML}`,
                            requestedVariantIndex: 1,
                        },
                        "*",
                    );
                });

                // to wait for page to load
                cy.get("#text1").should("have.text", `1`);

                // wait until core is loaded
                cy.waitUntil(() =>
                    cy.window().then(async (win) => {
                        let stateVariables =
                            await win.returnAllStateVariables1();
                        return stateVariables[await win.resolvePath1("p3.ans")];
                    }),
                );

                cy.window().then(async (win) => {
                    let stateVariables = await win.returnAllStateVariables1();

                    expect(
                        valueOf(stateVariables[await win.resolvePath1("g.n")]),
                    ).eq(n);
                    expect(
                        valueOf(stateVariables[await win.resolvePath1("g2.n")]),
                    ).eq(n);
                    expect(
                        valueOf(stateVariables[await win.resolvePath1("g3.n")]),
                    ).eq(n);
                    expect(
                        valueOf(stateVariables[await win.resolvePath1("m")]),
                    ).eq(m);

                    expect(
                        stateVariables[await win.resolvePath1("g.ci")]
                            .stateValues.choiceOrder,
                    ).eqls(choiceOrder);
                    expect(
                        stateVariables[await win.resolvePath1("g2.ci")]
                            .stateValues.choiceOrder,
                    ).eqls(choiceOrder);
                    expect(
                        stateVariables[await win.resolvePath1("g3.ci")]
                            .stateValues.choiceOrder,
                    ).eqls(choiceOrder);

                    expect(
                        stateVariables[await win.resolvePath1("g.ci")]
                            .stateValues.selectedValues,
                    ).eqls([choices[choiceOrder[1] - 1]]);
                    expect(
                        stateVariables[await win.resolvePath1("g2.ci")]
                            .stateValues.selectedValues,
                    ).eqls([choices[choiceOrder[1] - 1]]);
                    expect(
                        stateVariables[await win.resolvePath1("g3.ci")]
                            .stateValues.selectedValues,
                    ).eqls([choices[choiceOrder[0] - 1]]);

                    expect(
                        stateVariables[await win.resolvePath1("g.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([n]);
                    expect(
                        stateVariables[await win.resolvePath1("g2.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([n]);
                    expect(
                        stateVariables[await win.resolvePath1("g3.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([n]);
                    expect(
                        stateVariables[await win.resolvePath1("p3.ans")]
                            .stateValues.submittedResponses,
                    ).eqls([m]);
                });

                cy.get(cesc(`#ci_choice2_input`)).should("be.checked");
                cy.get(cesc(`#g2.ci_choice2_input`)).should("be.checked");
                cy.get(cesc(`#g3.ci_choice1_input`)).should("be.checked");

                cy.get(cesc(`#p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[1] - 1]}`,
                );
                cy.get(cesc(`#g2.p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[1] - 1]}`,
                );
                cy.get(cesc(`#g3.p1`)).should(
                    "have.text",
                    `Selected value: ${choices[choiceOrder[0] - 1]}`,
                );

                cy.window().then(async (win) => {
                    let {
                        mathInput1Anchor,
                        answer1Button,
                        mathInput2Anchor,
                        answer2Button,
                        mathInput3Anchor,
                        answer3Button,
                        mathInput4Anchor,
                        answer4Button,
                    } = await getInputSelectors(win);

                    cy.get(answer1Button).should("contain.text", "Correct");
                    cy.get(answer2Button).should("contain.text", "Correct");
                    cy.get(answer3Button).should("contain.text", "Correct");
                    cy.get(answer4Button).should("contain.text", "Correct");

                    cy.get(mathInput1Anchor).type(
                        `{end}{backspace}{backspace}${n + 1}`,
                        {
                            force: true,
                        },
                    );
                    cy.get(answer2Button).click();
                    cy.get(answer1Button).should("contain.text", "Incorrect");
                    cy.get(answer2Button).should("contain.text", "Incorrect");

                    cy.get(mathInput2Anchor).type(
                        `{end}{backspace}{backspace}${n}`,
                        {
                            force: true,
                        },
                    );
                    cy.get(answer1Button).click();
                    cy.get(answer1Button).should("contain.text", "Correct");
                    cy.get(answer2Button).should("contain.text", "Correct");

                    cy.get(mathInput3Anchor).type(
                        `{end}{backspace}{backspace}${n + 1}`,
                        {
                            force: true,
                        },
                    );
                    cy.get(answer3Button).click();
                    cy.get(answer3Button).should("contain.text", "Incorrect");
                    cy.get(mathInput3Anchor).type(
                        `{end}{backspace}{backspace}${n}`,
                        {
                            force: true,
                        },
                    );
                    cy.get(answer3Button).click();
                    cy.get(answer3Button).should("contain.text", "Correct");

                    cy.get(mathInput4Anchor).type(
                        `{end}{backspace}{backspace}${m + 1}`,
                        {
                            force: true,
                        },
                    );
                    cy.get(answer4Button).click();
                    cy.get(answer4Button).should("contain.text", "Incorrect");
                    cy.get(mathInput4Anchor).type(
                        `{end}{backspace}{backspace}${m}`,
                        {
                            force: true,
                        },
                    );
                    cy.get(answer4Button).click();
                    cy.get(answer4Button).should("contain.text", "Correct");
                });
            });
        });
    },
);

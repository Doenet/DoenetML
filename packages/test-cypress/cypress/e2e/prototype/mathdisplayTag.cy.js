/**
 * `tagSpecific/mathdisplay.cy.js`, ported to the prototype viewer on the cells core (#2934).
 * The numbers are read from the page, as in the original.
 */
import { cesc } from "@doenet/utils";
import {
    normalizeMathTextForComparison,
    toMathJaxString,
} from "../../../src/util/mathDisplay";

import { knownFailure, loadPrototype } from "./prototype";

describe(
    "Prototype Math Display Tag Tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("numbered equations", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <lorem generateParagraphs="2" />
    <men name="e1">\\sin(x)</men>
    <lorem generateParagraphs="2" />
    <men name="e2">\\cos(x)</men>
    <lorem generateParagraphs="2" />
    <men name="e3">\\tan(x)</men>
    <lorem generateParagraphs="2" />

    <p name="p1">We have equation <ref to="$e1" name="re1" />, equation <ref to="$e2" name="re2" />, and equation <ref to="$e3" name="re3" />.</p>
    <p name="p2">From copying properties: <text extend="$e1.equationTag" name="te1" />, <text extend="$e2.equationTag" name="te2" />, and <text extend="$e3.equationTag" name="te3" />.</p>

    <lorem generateParagraphs="8" />

    `,
                    },
                    "*",
                );
            });

            cy.log("Test value displayed in browser");
            cy.get("#e1").should("have.text", "sin⁡(𝑥)(1)");
            cy.get("#e2").should("have.text", "cos⁡(𝑥)(2)");
            cy.get("#e3").should("have.text", "tan⁡(𝑥)(3)");
            cy.get("#p1").should(
                "have.text",
                "We have equation (1), equation (2), and equation (3).",
            );
            cy.get("#re1").should("have.text", "(1)");
            cy.get("#re2").should("have.text", "(2)");
            cy.get("#re3").should("have.text", "(3)");

            cy.get("#p2").should(
                "have.text",
                "From copying properties: 1, 2, and 3.",
            );
            cy.get("#te1").should("have.text", "1");
            cy.get("#te2").should("have.text", "2");
            cy.get("#te3").should("have.text", "3");

            cy.get("#re1").click();

            cy.get("#e1").then((el) => {
                let rect = el[0].getBoundingClientRect();
                expect(rect.top).gt(-1).lt(5);
            });

            cy.get("#re2").click();

            cy.get("#e2").then((el) => {
                let rect = el[0].getBoundingClientRect();
                expect(rect.top).gt(-1).lt(5);
            });

            cy.get("#re3").click();

            cy.get("#e3").then((el) => {
                let rect = el[0].getBoundingClientRect();
                expect(rect.top).gt(-1).lt(5);
            });
        });

        it("dynamic numbered equations", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <p>Number of equations 1: <mathInput prefill="2" name="m" /></p>
    <p>Number of equations 2: <mathInput prefill="1" name="n" /></p>
    
    <men name="x">x</men>
    <repeatForSequence name="rm" length="$m" indexName="i">
      <men name='eq'>$i m</men>
    </repeatForSequence>
    <men name="y">y</men>
    <repeatForSequence name="rn" length="$n" indexName="i">
      <men name="eq">$i n</men>
    </repeatForSequence>
    <men name="z">z</men>
    
    <p name="px">x: <text name="etx" extend="$x.equationTag" />, equation <ref to="$x" name="rx" /></p>
    <p name="pm1">m1: <text name="etm1" extend="$rm[1].eq.equationTag" />, equation <ref to="$rm[1].eq" name="rm1" /></p>
    <p name="pm2">m2: <text name="etm2" extend="$rm[2].eq.equationTag" />, equation <ref to="$rm[2].eq" name="rm2" /></p>
    <p name="pm3">m3: <text name="etm3" extend="$rm[3].eq.equationTag" />, equation <ref to="$rm[3].eq" name="rm3" /></p>
    <p name="pm4">m4: <text name="etm4" extend="$rm[4].eq.equationTag" />, equation <ref to="$rm[4].eq" name="rm4" /></p>
    <p name="pm5">m5: <text name="etm5" extend="$rm[5].eq.equationTag" />, equation <ref to="$rm[5].eq" name="rm5" /></p>
    <p name="pm6">m6: <text name="etm6" extend="$rm[6].eq.equationTag" />, equation <ref to="$rm[6].eq" name="rm6" /></p>
    <p name="py">y: <text name="ety" extend="$y.equationTag" />, equation <ref to="$y" name="ry" /></p>
    <p name="pn1">n1: <text name="etn1" extend="$rn[1].eq.equationTag" />, equation <ref to="$rn[1].eq" name="rn1" /></p>
    <p name="pn2">n2: <text name="etn2" extend="$rn[2].eq.equationTag" />, equation <ref to="$rn[2].eq" name="rn2" /></p>
    <p name="pn3">n3: <text name="etn3" extend="$rn[3].eq.equationTag" />, equation <ref to="$rn[3].eq" name="rn3" /></p>
    <p name="pn4">n4: <text name="etn4" extend="$rn[4].eq.equationTag" />, equation <ref to="$rn[4].eq" name="rn4" /></p>
    <p name="pn5">n5: <text name="etn5" extend="$rn[5].eq.equationTag" />, equation <ref to="$rn[5].eq" name="rn5" /></p>
    <p name="pn6">n6: <text name="etn6" extend="$rn[6].eq.equationTag" />, equation <ref to="$rn[6].eq" name="rn6" /></p>
    <p name="pz">z: <text name="etz" extend="$z.equationTag" />, equation <ref to="$z" name="rz" /></p>
    <p>
      <math extend="$m" name="ma" />
      <math extend="$n" name="na" />
    </p>
    <lorem generateParagraphs="8" />
    `,
                    },
                    "*",
                );
            });

            cy.log("Test value displayed in browser");

            function checkEquationNumbering(m, n) {
                let counter = 1;

                cy.get("#x")
                    .scrollIntoView()
                    .should("have.text", toMathJaxString(`x(${counter})`));
                cy.get("#px").should(
                    "have.text",
                    `x: ${counter}, equation (${counter})`,
                );
                cy.get("#etx").should("have.text", `${counter}`);
                cy.get("#rx").should("have.text", `(${counter})`);
                cy.get("#rx").click();
                cy.get("#x").then((el) => {
                    let rect = el[0].getBoundingClientRect();
                    expect(rect.top).gt(-1).lt(5);
                });

                for (let i = 1; i <= m; i++) {
                    cy.window().then(async (win) => {
                        counter++;
                        cy.get(cesc(`#rm:${i}.eq`))
                            .scrollIntoView()
                            .should(
                                "have.text",
                                toMathJaxString(`${i}m(${counter})`),
                            );
                        if (i <= 6) {
                            cy.get(cesc(`#pm${i}`)).should(
                                "have.text",
                                `m${i}: ${counter}, equation (${counter})`,
                            );
                            cy.get(cesc(`#etm${i}`)).should(
                                "have.text",
                                `${counter}`,
                            );
                            cy.get(cesc(`#rm${i}`)).should(
                                "have.text",
                                `(${counter})`,
                            );
                            cy.get(cesc(`#rm${i}`)).click();
                            cy.get(cesc(`#rm:${i}.eq`)).then((el) => {
                                let rect = el[0].getBoundingClientRect();
                                expect(rect.top).gt(-1).lt(5);
                            });
                        }
                    });
                }
                for (let i = m + 1; i <= 6; i++) {
                    cy.window().then(async (win) => {
                        cy.get(cesc(`#pm${i}`)).should(
                            "have.text",
                            `m${i}: ＿, equation ???`,
                        );
                        cy.get(cesc(`#etm${i}`)).should("have.text", "＿");
                        cy.get(cesc(`#rm${i}`)).should("have.text", `???`);
                        // cy.get(cesc(`#rm${i}`)).click();
                        // cy.window().then(async (win) => {
                        //   expect(win.scrollY).eq(0);
                        // });
                    });
                }

                cy.window().then(async (win) => {
                    counter++;
                    cy.get("#y")
                        .scrollIntoView()
                        .should("have.text", toMathJaxString(`y(${counter})`));
                    cy.get("#py").should(
                        "have.text",
                        `y: ${counter}, equation (${counter})`,
                    );
                    cy.get("#ety").should("have.text", `${counter}`);
                    cy.get("#ry").should("have.text", `(${counter})`);
                    cy.get("#ry").click();
                    cy.get("#y").then((el) => {
                        let rect = el[0].getBoundingClientRect();
                        expect(rect.top).gt(-1).lt(5);
                    });
                });

                for (let i = 1; i <= n; i++) {
                    cy.window().then(async (win) => {
                        counter++;
                        cy.get(cesc(`#rn:${i}.eq`))
                            .scrollIntoView()
                            .should(
                                "have.text",
                                toMathJaxString(`${i}n(${counter})`),
                            );
                        if (i <= 6) {
                            cy.get(cesc(`#pn${i}`)).should(
                                "have.text",
                                `n${i}: ${counter}, equation (${counter})`,
                            );
                            cy.get(cesc(`#etn${i}`)).should(
                                "have.text",
                                `${counter}`,
                            );
                            cy.get(cesc(`#rn${i}`)).should(
                                "have.text",
                                `(${counter})`,
                            );
                            cy.get(cesc(`#rn${i}`)).click();
                            cy.get(cesc(`#rn:${i}.eq`)).then((el) => {
                                let rect = el[0].getBoundingClientRect();
                                expect(rect.top).gt(-1).lt(5);
                            });
                        }
                    });
                }

                for (let i = n + 1; i <= 6; i++) {
                    cy.window().then(async (win) => {
                        cy.get(cesc(`#pn${i}`)).should(
                            "have.text",
                            `n${i}: ＿, equation ???`,
                        );
                        cy.get(cesc(`#etn${i}`)).should("have.text", "＿");
                        cy.get(cesc(`#rn${i}`)).should("have.text", `???`);
                        // cy.get(cesc(`#rn${i}`)).click();
                        // cy.window().then(async (win) => {
                        //   expect(win.scrollY).eq(0);
                        // });
                    });
                }

                cy.window().then(async (win) => {
                    counter++;
                    cy.get("#z")
                        .scrollIntoView()
                        .should("have.text", toMathJaxString(`z(${counter})`));
                    cy.get("#pz").should(
                        "have.text",
                        `z: ${counter}, equation (${counter})`,
                    );
                    cy.get("#etz").should("have.text", `${counter}`);
                    cy.get("#rz").should("have.text", `(${counter})`);
                    cy.get("#rz").click();
                    cy.get("#z").then((el) => {
                        let rect = el[0].getBoundingClientRect();
                        expect(rect.top).gt(-1).lt(5);
                    });
                });
            }

            checkEquationNumbering(2, 1);

            cy.get("#m" + " textarea").type(`{end}{backspace}4{enter}`, {
                force: true,
            });
            cy.get("#ma").scrollIntoView().should("contain.text", "4");
            checkEquationNumbering(4, 1);

            cy.get("#n" + " textarea").type(`{end}{backspace}2{enter}`, {
                force: true,
            });
            cy.get("#na").scrollIntoView().should("contain.text", "2");
            checkEquationNumbering(4, 2);

            cy.get("#m" + " textarea").type(`{end}{backspace}0{enter}`, {
                force: true,
            });
            cy.get("#ma").scrollIntoView().should("contain.text", "0");
            checkEquationNumbering(0, 2);

            cy.get("#n" + " textarea").type(`{end}{backspace}6{enter}`, {
                force: true,
            });
            cy.get("#na").scrollIntoView().should("contain.text", "6");
            checkEquationNumbering(0, 6);

            cy.get("#m" + " textarea").type(`{end}{backspace}3{enter}`, {
                force: true,
            });
            cy.get("#ma").scrollIntoView().should("contain.text", "3");
            checkEquationNumbering(3, 6);

            cy.get("#n" + " textarea").type(`{end}{backspace}1{enter}`, {
                force: true,
            });
            cy.get("#na").scrollIntoView().should("contain.text", "1");
            checkEquationNumbering(3, 1);
        });

        knownFailure(
            "#2934",
            "an aligned display has no anchor for its rows (#rm:1.eq), so a link to a row goes nowhere, until the core sends rowHtmlIds",
            "dynamic numbered aligned equations",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
    <p>Number of equations 1: <mathInput prefill="2" name="m" /></p>
    <p>Number of equations 2: <mathInput prefill="1" name="n" /></p>
    
    <men name="x">x</men>
    <mdn name="ms">
      <repeatForSequence name="rm" length="$m" from="11" indexName="i" valueName="v">
        <mrow name='eq'>$i m &amp;= $v</mrow>
      </repeatForSequence>
    </mdn>
    <men name="y">y</men>
    <mdn name="ns">
      <repeatForSequence name="rn" length="$n" from="11" indexName="i" valueName="v">
        <mrow name="eq">$i n &= $v</mrow>
      </repeatForSequence>
    </mdn>
    <men name="z">z</men>
    
    <p name="px">x: <text name="etx" extend="$x.equationTag" />, equation <ref to="$x" name="rx" /></p>
    <p name="pm1">m1: <text name="etm1" extend="$rm[1].eq.equationTag" />, equation <ref to="$rm[1].eq" name="rm1" /></p>
    <p name="pm2">m2: <text name="etm2" extend="$rm[2].eq.equationTag" />, equation <ref to="$rm[2].eq" name="rm2" /></p>
    <p name="pm3">m3: <text name="etm3" extend="$rm[3].eq.equationTag" />, equation <ref to="$rm[3].eq" name="rm3" /></p>
    <p name="pm4">m4: <text name="etm4" extend="$rm[4].eq.equationTag" />, equation <ref to="$rm[4].eq" name="rm4" /></p>
    <p name="pm5">m5: <text name="etm5" extend="$rm[5].eq.equationTag" />, equation <ref to="$rm[5].eq" name="rm5" /></p>
    <p name="pm6">m6: <text name="etm6" extend="$rm[6].eq.equationTag" />, equation <ref to="$rm[6].eq" name="rm6" /></p>
    <p name="py">y: <text name="ety" extend="$y.equationTag" />, equation <ref to="$y" name="ry" /></p>
    <p name="pn1">n1: <text name="etn1" extend="$rn[1].eq.equationTag" />, equation <ref to="$rn[1].eq" name="rn1" /></p>
    <p name="pn2">n2: <text name="etn2" extend="$rn[2].eq.equationTag" />, equation <ref to="$rn[2].eq" name="rn2" /></p>
    <p name="pn3">n3: <text name="etn3" extend="$rn[3].eq.equationTag" />, equation <ref to="$rn[3].eq" name="rn3" /></p>
    <p name="pn4">n4: <text name="etn4" extend="$rn[4].eq.equationTag" />, equation <ref to="$rn[4].eq" name="rn4" /></p>
    <p name="pn5">n5: <text name="etn5" extend="$rn[5].eq.equationTag" />, equation <ref to="$rn[5].eq" name="rn5" /></p>
    <p name="pn6">n6: <text name="etn6" extend="$rn[6].eq.equationTag" />, equation <ref to="$rn[6].eq" name="rn6" /></p>
    <p name="pz">z: <text name="etz" extend="$z.equationTag" />, equation <ref to="$z" name="rz" /></p>
    <p>
      <math extend="$m" name="ma" />
      <math extend="$n" name="na" />
    </p>
    <lorem generateParagraphs="8" />
    `,
                        },
                        "*",
                    );
                });

                cy.log("Test value displayed in browser");

                function checkEquationNumbering(m, n) {
                    let counter = 1;

                    cy.get("#x")
                        .scrollIntoView()
                        .should("have.text", toMathJaxString(`x(${counter})`));
                    cy.get("#px").should(
                        "have.text",
                        `x: ${counter}, equation (${counter})`,
                    );
                    cy.get("#etx").should("have.text", `${counter}`);
                    cy.get("#rx").should("have.text", `(${counter})`);
                    cy.get("#rx").click();
                    cy.get("#x").then((el) => {
                        let rect = el[0].getBoundingClientRect();
                        expect(rect.top).gt(-1).lt(5);
                    });

                    cy.window().then(async (win) => {
                        cy.get("#ms").should(
                            "have.text",
                            [
                                ...[...Array(m).keys()]
                                    .map((v) => v + 1)
                                    .map((i) =>
                                        toMathJaxString(`${i}m=${i + 10}`),
                                    ),
                                ...[...Array(m).keys()]
                                    .map((v) => v + 1)
                                    .map((i) => `(${counter + i})`),
                            ].join(""),
                        );
                    });
                    for (let i = 1; i <= m; i++) {
                        cy.window().then(async (win) => {
                            counter++;
                            if (i <= 6) {
                                cy.get(cesc(`#pm${i}`)).should(
                                    "have.text",
                                    `m${i}: ${counter}, equation (${counter})`,
                                );
                                cy.get(cesc(`#etm${i}`)).should(
                                    "have.text",
                                    `${counter}`,
                                );
                                cy.get(cesc(`#rm${i}`)).should(
                                    "have.text",
                                    `(${counter})`,
                                );
                                cy.get(cesc(`#rm${i}`)).click();
                                cy.get(cesc(`#rm:${i}.eq`)).then((el) => {
                                    let rect = el[0].getBoundingClientRect();
                                    expect(rect.top).gt(-1).lt(5);
                                });
                            }
                        });
                    }
                    for (let i = m + 1; i <= 6; i++) {
                        cy.window().then(async (win) => {
                            cy.get(cesc(`#pm${i}`)).should(
                                "have.text",
                                `m${i}: ＿, equation ???`,
                            );
                            cy.get(cesc(`#etm${i}`)).should("have.text", "＿");
                            cy.get(cesc(`#rm${i}`)).should("have.text", `???`);
                            // cy.get(cesc(`#rm${i}`)).click();
                            // cy.window().then(async (win) => {
                            //   expect(win.scrollY).eq(0);
                            // });
                        });
                    }

                    cy.window().then(async (win) => {
                        counter++;
                        cy.get("#y")
                            .scrollIntoView()
                            .should(
                                "have.text",
                                toMathJaxString(`y(${counter})`),
                            );
                        cy.get("#py").should(
                            "have.text",
                            `y: ${counter}, equation (${counter})`,
                        );
                        cy.get("#ety").should("have.text", `${counter}`);
                        cy.get("#ry").should("have.text", `(${counter})`);
                        cy.get("#ry").click();
                        cy.get("#y").then((el) => {
                            let rect = el[0].getBoundingClientRect();
                            expect(rect.top).gt(-1).lt(5);
                        });
                    });

                    cy.window().then(async (win) => {
                        cy.get("#ns").should(
                            "have.text",
                            [
                                ...[...Array(n).keys()]
                                    .map((v) => v + 1)
                                    .map((i) =>
                                        toMathJaxString(`${i}n=${i + 10}`),
                                    ),
                                ...[...Array(n).keys()]
                                    .map((v) => v + 1)
                                    .map((i) => `(${counter + i})`),
                            ].join(""),
                        );
                    });

                    for (let i = 1; i <= n; i++) {
                        cy.window().then(async (win) => {
                            counter++;
                            if (i <= 6) {
                                cy.get(cesc(`#pn${i}`)).should(
                                    "have.text",
                                    `n${i}: ${counter}, equation (${counter})`,
                                );
                                cy.get(cesc(`#etn${i}`)).should(
                                    "have.text",
                                    `${counter}`,
                                );
                                cy.get(cesc(`#rn${i}`)).should(
                                    "have.text",
                                    `(${counter})`,
                                );
                                cy.get(cesc(`#rn${i}`)).click();
                                cy.get(cesc(`#rn:${i}.eq`)).then((el) => {
                                    let rect = el[0].getBoundingClientRect();
                                    expect(rect.top).gt(-1).lt(5);
                                });
                            }
                        });
                    }

                    for (let i = n + 1; i <= 6; i++) {
                        cy.window().then(async (win) => {
                            cy.get(cesc(`#pn${i}`)).should(
                                "have.text",
                                `n${i}: ＿, equation ???`,
                            );
                            cy.get(cesc(`#etn${i}`)).should("have.text", "＿");
                            cy.get(cesc(`#rn${i}`)).should("have.text", `???`);
                            // cy.get(cesc(`#rn${i}`)).click();
                            // cy.window().then(async (win) => {
                            //   expect(win.scrollY).eq(0);
                            // });
                        });
                    }

                    cy.window().then(async (win) => {
                        counter++;
                        cy.get("#z")
                            .scrollIntoView()
                            .should(
                                "have.text",
                                toMathJaxString(`z(${counter})`),
                            );
                        cy.get("#pz").should(
                            "have.text",
                            `z: ${counter}, equation (${counter})`,
                        );
                        cy.get("#etz").should("have.text", `${counter}`);
                        cy.get("#rz").should("have.text", `(${counter})`);
                        cy.get("#rz").click();
                        cy.get("#z").then((el) => {
                            let rect = el[0].getBoundingClientRect();
                            expect(rect.top).gt(-1).lt(5);
                        });
                    });
                }

                checkEquationNumbering(2, 1);

                cy.get("#m" + " textarea").type(`{end}{backspace}4{enter}`, {
                    force: true,
                });
                cy.get("#ma").scrollIntoView().should("contain.text", "4");
                checkEquationNumbering(4, 1);

                cy.get("#n" + " textarea").type(`{end}{backspace}2{enter}`, {
                    force: true,
                });
                cy.get("#na").scrollIntoView().should("contain.text", "2");
                checkEquationNumbering(4, 2);

                cy.get("#m" + " textarea").type(`{end}{backspace}0{enter}`, {
                    force: true,
                });
                cy.get("#ma").scrollIntoView().should("contain.text", "0");
                checkEquationNumbering(0, 2);

                cy.get("#n" + " textarea").type(`{end}{backspace}6{enter}`, {
                    force: true,
                });
                cy.get("#na").scrollIntoView().should("contain.text", "6");
                checkEquationNumbering(0, 6);

                cy.get("#m" + " textarea").type(`{end}{backspace}3{enter}`, {
                    force: true,
                });
                cy.get("#ma").scrollIntoView().should("contain.text", "3");
                checkEquationNumbering(3, 6);

                cy.get("#n" + " textarea").type(`{end}{backspace}1{enter}`, {
                    force: true,
                });
                cy.get("#na").scrollIntoView().should("contain.text", "1");
                checkEquationNumbering(3, 1);
            },
        );

        knownFailure(
            "#2934",
            "an aligned display has no anchor for its rows (#rm:1.eq), so a link to a row goes nowhere, until the core sends rowHtmlIds",
            "dynamic numbered aligned equations, numbering swapped",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
    <p>Number of equations 1: <mathInput prefill="2" name="m" /></p>
    <p>Number of equations 2: <mathInput prefill="1" name="n" /></p>
    
    <men name="x">x</men>
    <mdn name="ms">
      <repeatForSequence name="rm" length="$m" from="11" indexName="i" valueName="v">
        <mrow name='eq' number="mod($i,2)=1">$i m &amp;= $v</mrow>
      </repeatForSequence>
    </mdn>
    <men name="y">y</men>
    <mdn name="ns">
      <repeatForSequence name="rn" length="$n" from="11" indexName="i" valueName="v">
        <mrow name="eq" number="(-1)^$i = 1">$i n &= $v</mrow>
      </repeatForSequence>
    </mdn>
    <men name="z">z</men>
    
    <p name="px">x: <text name="etx" extend="$x.equationTag" />, equation <ref to="$x" name="rx" /></p>
    <p name="pm1">m1: <text name="etm1" extend="$rm[1].eq.equationTag" />, equation <ref to="$rm[1].eq" name="rm1" /></p>
    <p name="pm2">m2: <text name="etm2" extend="$rm[2].eq.equationTag" />, equation <ref to="$rm[2].eq" name="rm2" /></p>
    <p name="pm3">m3: <text name="etm3" extend="$rm[3].eq.equationTag" />, equation <ref to="$rm[3].eq" name="rm3" /></p>
    <p name="pm4">m4: <text name="etm4" extend="$rm[4].eq.equationTag" />, equation <ref to="$rm[4].eq" name="rm4" /></p>
    <p name="pm5">m5: <text name="etm5" extend="$rm[5].eq.equationTag" />, equation <ref to="$rm[5].eq" name="rm5" /></p>
    <p name="pm6">m6: <text name="etm6" extend="$rm[6].eq.equationTag" />, equation <ref to="$rm[6].eq" name="rm6" /></p>
    <p name="py">y: <text name="ety" extend="$y.equationTag" />, equation <ref to="$y" name="ry" /></p>
    <p name="pn1">n1: <text name="etn1" extend="$rn[1].eq.equationTag" />, equation <ref to="$rn[1].eq" name="rn1" /></p>
    <p name="pn2">n2: <text name="etn2" extend="$rn[2].eq.equationTag" />, equation <ref to="$rn[2].eq" name="rn2" /></p>
    <p name="pn3">n3: <text name="etn3" extend="$rn[3].eq.equationTag" />, equation <ref to="$rn[3].eq" name="rn3" /></p>
    <p name="pn4">n4: <text name="etn4" extend="$rn[4].eq.equationTag" />, equation <ref to="$rn[4].eq" name="rn4" /></p>
    <p name="pn5">n5: <text name="etn5" extend="$rn[5].eq.equationTag" />, equation <ref to="$rn[5].eq" name="rn5" /></p>
    <p name="pn6">n6: <text name="etn6" extend="$rn[6].eq.equationTag" />, equation <ref to="$rn[6].eq" name="rn6" /></p>
    <p name="pz">z: <text name="etz" extend="$z.equationTag" />, equation <ref to="$z" name="rz" /></p>
    <p>
      <math extend="$m" name="ma" />
      <math extend="$n" name="na" />
    </p>
    <lorem generateParagraphs="8" />
    `,
                        },
                        "*",
                    );
                });

                cy.log("Test value displayed in browser");

                function checkEquationNumbering(m, n) {
                    let counter = 1;

                    cy.get("#x")
                        .scrollIntoView()
                        .should("have.text", toMathJaxString(`x(${counter})`));
                    cy.get("#px").should(
                        "have.text",
                        `x: ${counter}, equation (${counter})`,
                    );
                    cy.get("#etx").should("have.text", `${counter}`);
                    cy.get("#rx").should("have.text", `(${counter})`);
                    cy.get("#rx").click();
                    cy.url().should("match", RegExp(cesc(`#x`) + "$"));
                    cy.get("#x").then((el) => {
                        let rect = el[0].getBoundingClientRect();
                        expect(rect.top).gt(-1).lt(5);
                    });

                    let labeledMs = 0;
                    let unlabeledMs = 0;
                    let mPieces = [];
                    let mCounterPieces = [];
                    for (let i = 1; i <= m; i++) {
                        cy.window().then(async (win) => {
                            if (i % 2 === 1) {
                                labeledMs++;
                                counter++;
                                mPieces.push(
                                    toMathJaxString(`${i}m=${i + 10}`),
                                );
                                mCounterPieces.push(`(${counter})`);

                                if (i <= 6) {
                                    cy.get(cesc(`#pm${i}`)).should(
                                        "have.text",
                                        `m${i}: ${counter}, equation (${counter})`,
                                    );
                                    cy.get(cesc(`#etm${i}`)).should(
                                        "have.text",
                                        `${counter}`,
                                    );
                                    cy.get(cesc(`#rm${i}`)).should(
                                        "have.text",
                                        `(${counter})`,
                                    );
                                    cy.get(cesc(`#rm${i}`)).click();
                                    cy.url().should(
                                        "match",
                                        RegExp(cesc(`#rm:${i}.eq`) + "$"),
                                    );
                                    cy.get(cesc(`#rm:${i}.eq`)).then((el) => {
                                        let rect =
                                            el[0].getBoundingClientRect();
                                        expect(rect.top).gt(-1).lt(5);
                                    });
                                }
                            } else {
                                unlabeledMs++;
                                mPieces.push(
                                    toMathJaxString(`${i}m=${i + 10}`),
                                );

                                if (i <= 6) {
                                    cy.get(cesc(`#pm${i}`)).should(
                                        "have.text",
                                        // an unnumbered row has no tag (`null`), so a
                                        // tag of it is missing (VALUES-2.3)
                                        `m${i}: ＿, equation ???`,
                                    );
                                    cy.get(cesc(`#etm${i}`)).should(
                                        "have.text",
                                        "＿",
                                    );
                                    cy.get(cesc(`#rm${i}`)).should(
                                        "have.text",
                                        `???`,
                                    );
                                    cy.get(cesc(`#rm${i}`)).click();
                                    cy.url().should(
                                        "match",
                                        RegExp(cesc(`#rm:${i}.eq`) + "$"),
                                    );
                                }
                            }
                        });
                    }
                    cy.window().then(async (win) => {
                        cy.get("#ms").should(
                            "have.text",
                            [...mPieces, ...mCounterPieces].join(""),
                        );
                    });

                    for (let i = m + 1; i <= 6; i++) {
                        cy.window().then(async (win) => {
                            cy.get(cesc(`#pm${i}`)).should(
                                "have.text",
                                `m${i}: ＿, equation ???`,
                            );
                            cy.get(cesc(`#etm${i}`)).should("have.text", "＿");
                            cy.get(cesc(`#rm${i}`)).should("have.text", `???`);
                            cy.get(cesc(`#rm${i}`)).click();
                            cy.url().should("match", RegExp(`#$`));
                            // cy.window().then(async (win) => {
                            //   expect(win.scrollY).eq(0);
                            // });
                        });
                    }

                    cy.window().then(async (win) => {
                        counter++;
                        cy.get("#y")
                            .scrollIntoView()
                            .should(
                                "have.text",
                                toMathJaxString(`y(${counter})`),
                            );
                        cy.get("#py").should(
                            "have.text",
                            `y: ${counter}, equation (${counter})`,
                        );
                        cy.get("#ety").should("have.text", `${counter}`);
                        cy.get("#ry").should("have.text", `(${counter})`);
                        cy.get("#ry").click();
                        cy.url().should("match", RegExp(cesc(`#y`) + "$"));
                        cy.get("#y").then((el) => {
                            let rect = el[0].getBoundingClientRect();
                            expect(rect.top).gt(-1).lt(5);
                        });
                    });

                    let labeledNs = 0;
                    let unlabeledNs = 0;
                    let nPieces = [];
                    let nCounterPieces = [];
                    for (let i = 1; i <= n; i++) {
                        cy.window().then(async (win) => {
                            if (i % 2 === 0) {
                                labeledNs++;
                                counter++;
                                nPieces.push(
                                    toMathJaxString(`${i}n=${i + 10}`),
                                );
                                nCounterPieces.push(`(${counter})`);
                                if (i <= 6) {
                                    cy.get(cesc(`#pn${i}`)).should(
                                        "have.text",
                                        `n${i}: ${counter}, equation (${counter})`,
                                    );
                                    cy.get(cesc(`#etn${i}`)).should(
                                        "have.text",
                                        `${counter}`,
                                    );
                                    cy.get(cesc(`#rn${i}`)).should(
                                        "have.text",
                                        `(${counter})`,
                                    );
                                    cy.get(cesc(`#rn${i}`)).click();
                                    cy.url().should(
                                        "match",
                                        RegExp(cesc(`#rn:${i}.eq`) + "$"),
                                    );
                                    cy.get(cesc(`#rn:${i}.eq`)).then((el) => {
                                        let rect =
                                            el[0].getBoundingClientRect();
                                        expect(rect.top).gt(-1).lt(5);
                                    });
                                }
                            } else {
                                unlabeledNs++;
                                nPieces.push(
                                    toMathJaxString(`${i}n=${i + 10}`),
                                );
                                if (i <= 6) {
                                    cy.get(cesc(`#pn${i}`)).should(
                                        "have.text",
                                        // an unnumbered row has no tag (`null`), so a
                                        // tag of it is missing (VALUES-2.3)
                                        `n${i}: ＿, equation ???`,
                                    );
                                    cy.get(cesc(`#etn${i}`)).should(
                                        "have.text",
                                        "＿",
                                    );
                                    cy.get(cesc(`#rn${i}`)).should(
                                        "have.text",
                                        `???`,
                                    );
                                    cy.get(cesc(`#rn${i}`)).click();
                                    cy.url().should(
                                        "match",
                                        RegExp(cesc(`#rn:${i}.eq`) + "$"),
                                    );
                                }
                            }
                        });
                    }

                    cy.window().then(async (win) => {
                        cy.get("#ns").should(
                            "have.text",
                            [...nPieces, ...nCounterPieces].join(""),
                        );
                    });

                    for (let i = n + 1; i <= 6; i++) {
                        cy.window().then(async (win) => {
                            cy.get(cesc(`#pn${i}`)).should(
                                "have.text",
                                `n${i}: ＿, equation ???`,
                            );
                            cy.get(cesc(`#etn${i}`)).should("have.text", "＿");
                            cy.get(cesc(`#rn${i}`)).should("have.text", `???`);
                            cy.get(cesc(`#rn${i}`)).click();
                            cy.url().should("match", RegExp(`#$`));
                            // cy.window().then(async (win) => {
                            //   expect(win.scrollY).eq(0);
                            // });
                        });
                    }

                    cy.window().then(async (win) => {
                        counter++;
                        cy.get("#z")
                            .scrollIntoView()
                            .should(
                                "have.text",
                                toMathJaxString(`z(${counter})`),
                            );
                        cy.get("#pz").should(
                            "have.text",
                            `z: ${counter}, equation (${counter})`,
                        );
                        cy.get("#etz").should("have.text", `${counter}`);
                        cy.get("#rz").should("have.text", `(${counter})`);
                        cy.get("#rz").click();
                        cy.url().should("match", RegExp(cesc(`#z`) + "$"));
                        cy.get("#z").then((el) => {
                            let rect = el[0].getBoundingClientRect();
                            expect(rect.top).gt(-1).lt(5);
                        });
                    });
                }

                checkEquationNumbering(2, 1);

                cy.get("#m" + " textarea").type(`{end}{backspace}4{enter}`, {
                    force: true,
                });
                cy.get("#ma").scrollIntoView().should("contain.text", "4");
                checkEquationNumbering(4, 1);

                cy.get("#n" + " textarea").type(`{end}{backspace}2{enter}`, {
                    force: true,
                });
                cy.get("#na").scrollIntoView().should("contain.text", "2");
                checkEquationNumbering(4, 2);

                cy.get("#m" + " textarea").type(`{end}{backspace}0{enter}`, {
                    force: true,
                });
                cy.get("#ma").scrollIntoView().should("contain.text", "0");
                checkEquationNumbering(0, 2);

                cy.get("#n" + " textarea").type(`{end}{backspace}6{enter}`, {
                    force: true,
                });
                cy.get("#na").scrollIntoView().should("contain.text", "6");
                checkEquationNumbering(0, 6);

                cy.get("#m" + " textarea").type(`{end}{backspace}3{enter}`, {
                    force: true,
                });
                cy.get("#ma").scrollIntoView().should("contain.text", "3");
                checkEquationNumbering(3, 6);

                cy.get("#n" + " textarea").type(`{end}{backspace}1{enter}`, {
                    force: true,
                });
                cy.get("#na").scrollIntoView().should("contain.text", "1");
                checkEquationNumbering(3, 1);
            },
        );

        it("mathjax has extension packages", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `

    <m name="bbox">\\bbox{R}</m>
    <m name="cancel">\\cancel{x}</m>
    <m name="bcancel">\\bcancel{y}</m>
    <m name="circle">\\enclose{circle}{\\kern .1em 1 \\kern .1em}</m>  
    `,
                    },
                    "*",
                );
            });

            cy.get("#cancel").should("have.text", toMathJaxString("x"));
            cy.get("#bcancel").should("have.text", toMathJaxString("y"));
            cy.get("#bbox").should("have.text", toMathJaxString("R"));
            cy.get("#circle").should("have.text", toMathJaxString("1"));
        });

        it("mathjax has the units extension", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `

    <m name="units">\\units{5}{\\text{m}/\\text{s}}</m>
    <m name="unitfrac">\\unitfrac[5]{\\text{m}}{\\text{s}}</m>
    <m name="nicefrac">\\nicefrac{1}{2}</m>
    `,
                    },
                    "*",
                );
            });

            // `units` is not one of the packages the combined MathJax component
            // carries, nor one `autoload` knows about, so it renders only if our
            // configuration actually asked for it. Without it, `noundefined` would
            // typeset the macro names themselves — `\units5m/s` rather than `5m/s`.
            cy.get("#units").should((el) => {
                expect(normalizeMathTextForComparison(el.text())).eq("5m/s");
            });
            cy.get("#unitfrac").should((el) => {
                expect(normalizeMathTextForComparison(el.text())).eq("5m/s");
            });
            cy.get("#nicefrac").should((el) => {
                expect(normalizeMathTextForComparison(el.text())).eq("1/2");
            });
        });

        it("rows that are all hidden show nothing until they are shown", () => {
            loadPrototype(`
    <booleanInput name="b"><label>Show the answers</label></booleanInput>
    <md name="aligned">
      <mrow hide="not $b">x \\amp = 42</mrow>
      <mrow hide="not $b">y \\amp = 43</mrow>
    </md>
    <mdn name="numbered"><mrow hide="not $b">z = 44</mrow></mdn>
    <p name="end">end</p>
    `);
            const shown = (id, texts) =>
                cy.get(id).should(($display) => {
                    const text = normalizeMathTextForComparison(
                        $display.text(),
                    );
                    for (const t of texts) {
                        expect(text).to.contain(t);
                    }
                });
            const hidden = () => {
                cy.wait(500); // time for a display to be typeset
                cy.get("#end").should("have.text", "end");
                cy.get("body")
                    .should("not.contain.text", "42")
                    .and("not.contain.text", "43")
                    .and("not.contain.text", "44")
                    .and("not.contain.text", "Misplaced");
            };

            cy.get("#end").should("have.text", "end");
            hidden();
            cy.get("#b_input").check({ force: true });
            shown("#aligned", ["x=42", "y=43"]);
            shown("#numbered", ["z=44"]);
            cy.get("#b_input").uncheck({ force: true });
            cy.get("body").should("not.contain.text", "42");
            hidden();
        });
    },
);

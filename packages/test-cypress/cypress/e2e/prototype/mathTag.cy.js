/**
 * `tagSpecific/math.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352). A copy made by a macro
 * is found by the id the prototype gives it, its parent's name and its place
 * (`p1:1`), where the original looked up `#_id_<idx>` in state variables; this
 * id is author-visible and differs from DoenetViewer's. The maths are dragged
 * with the pointer (`dragInGraph`) where the original called `callAction1`, and
 * values are read from the page, not from state variables.
 */
import { toMathJaxString } from "../../../src/util/mathDisplay";

import { cesc } from "@doenet/utils";
import { dragInGraph, knownFailure, setRunnerFlag } from "./prototype";

describe("Prototype Math Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    // show hidden math doesn't appear in DOM?

    knownFailure(
        "#2934",
        "a mathInput bound to a math with a math inside (x + <math>y</math>) doesn't take an edit (CORE-REQUESTS row 77)",
        "changes are reloaded correctly.",
        () => {
            let doenetML = `
    <p><math name="m1">w</math></p>
    <p><math name="m2">x + <math name="m3">y</math></math></p>
    <p><math name="m4">z</math></p>
    <p><math name="m5">a+$m4</math></p>
    <p><mathInput name="mi1" bindValueTo="$m1" /></p>
    <p><mathInput name="mi2" bindValueTo="$m2" /></p>
    <p><mathInput name="mi3" bindValueTo="$m3" /></p>
    <p><mathInput name="mi4" bindValueTo="$m4" /></p>
    <p><mathInput name="mi5" bindValueTo="$m5" /></p>
    `;

            setRunnerFlag("allowLocalState");

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#m1").should("have.text", toMathJaxString("w"));
            cy.get("#m2").should("have.text", toMathJaxString("x+y"));
            cy.get("#m4").should("have.text", toMathJaxString("z"));
            cy.get("#m5").should("have.text", toMathJaxString("a+z"));

            cy.get("#m1").should("have.text", toMathJaxString("w"));
            cy.get("#m2").should("have.text", toMathJaxString("x+y"));
            cy.get("#m4").should("have.text", toMathJaxString("z"));
            cy.get("#m5").should("have.text", toMathJaxString("a+z"));

            cy.get("#mi1" + " textarea").type("{end}{backspace}1{enter}", {
                force: true,
            });
            cy.get("#mi2" + " textarea").type("{end}{backspace}2{enter}", {
                force: true,
            });
            cy.get("#mi4" + " textarea").type("{end}{backspace}3{enter}", {
                force: true,
            });

            cy.get("#m4").should("contain.text", "3");

            cy.get("#m1").should("have.text", toMathJaxString("1"));
            cy.get("#m2").should("have.text", toMathJaxString("x+2"));
            cy.get("#m4").should("have.text", toMathJaxString("3"));
            cy.get("#m5").should("have.text", toMathJaxString("a+3"));

            cy.get("#m1").should("have.text", toMathJaxString("1"));
            cy.get("#m2").should("have.text", toMathJaxString("x+2"));
            cy.get("#m4").should("have.text", toMathJaxString("3"));
            cy.get("#m5").should("have.text", toMathJaxString("a+3"));

            cy.wait(1500); // wait for debounce

            cy.reload();

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#m1").should("have.text", "1");

            cy.get("#m1").should("have.text", toMathJaxString("1"));
            cy.get("#m2").should("have.text", toMathJaxString("x+2"));
            cy.get("#m4").should("have.text", toMathJaxString("3"));
            cy.get("#m5").should("have.text", toMathJaxString("a+3"));

            cy.get("#m1").should("have.text", toMathJaxString("1"));
            cy.get("#m2").should("have.text", toMathJaxString("x+2"));
            cy.get("#m4").should("have.text", toMathJaxString("3"));
            cy.get("#m5").should("have.text", toMathJaxString("a+3"));

            cy.get("#mi1" + " textarea").type("{end}{backspace}4+5{enter}", {
                force: true,
            });
            cy.get("#mi3" + " textarea").type("{end}{backspace}6+7{enter}", {
                force: true,
            });
            cy.get("#mi5" + " textarea").type("{end}{backspace}8+9{enter}", {
                force: true,
            });

            cy.get("#m5").should("contain.text", "17");

            cy.get("#m1").should("have.text", toMathJaxString("4+5"));
            cy.get("#m2").should("have.text", toMathJaxString("x+6+7"));
            cy.get("#m4").should("have.text", toMathJaxString("17"));
            cy.get("#m5").should("have.text", toMathJaxString("a+17"));

            cy.get("#m1").should("have.text", toMathJaxString("4+5"));
            cy.get("#m2").should("have.text", toMathJaxString("x+6+7"));
            cy.get("#m4").should("have.text", toMathJaxString("17"));
            cy.get("#m5").should("have.text", toMathJaxString("a+17"));

            cy.wait(1500); // wait for debounce

            cy.reload();

            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML,
                    },
                    "*",
                );
            });

            cy.get("#m1").should("have.text", toMathJaxString("4+5"));

            cy.get("#m1").should("have.text", toMathJaxString("4+5"));
            cy.get("#m2").should("have.text", toMathJaxString("x+6+7"));
            cy.get("#m4").should("have.text", toMathJaxString("17"));
            cy.get("#m5").should("have.text", toMathJaxString("a+17"));

            cy.get("#m1").should("have.text", toMathJaxString("4+5"));
            cy.get("#m2").should("have.text", toMathJaxString("x+6+7"));
            cy.get("#m4").should("have.text", toMathJaxString("17"));
            cy.get("#m5").should("have.text", toMathJaxString("a+17"));
        },
    );

    knownFailure(
        "#2934",
        "a math has no textStyleDescription prop on the cells core (CORE-REQUESTS row 67)",
        "color math via style",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <setup>
        <styleDefinition styleNumber="2" textColor="green" />
        <styleDefinition styleNumber="3" textColor="red" backgroundColor="blue" />
    </setup>

    <p>Style number: <mathInput prefill="1" name="sn" /></p>

    <p><math name="no_style">x^2</math> is <text name="tsd_no_style">$no_style.textStyleDescription</text>, i.e., the text color is <text name="tc_no_style">$no_style.textColor</text> and the background color is <text name="bc_no_style">$no_style.backgroundColor</text>.</p>
    <p><math name="fixed_style" styleNumber="2">x^3</math> is <text name="tsd_fixed_style">$fixed_style.textStyleDescription</text>, i.e., the text color is <text name="tc_fixed_style">$fixed_style.textColor</text> and the background color is <text name="bc_fixed_style">$fixed_style.backgroundColor</text>.</p>
    <p><math name="variable_style" styleNumber="$sn">x^4</math> is <text name="tsd_variable_style">$variable_style.textStyleDescription</text>, i.e., the text color is <text name="tc_variable_style">$variable_style.textColor</text> and the background color is <text name="bc_variable_style">$variable_style.backgroundColor</text>.</p>

    <graph>
      <math extend="$no_style" anchor="(1,2)"/>
      <math extend="$fixed_style" anchor="(3,4)"/>
      $variable_style
    </graph>

    `,
                    },
                    "*",
                );
            });

            cy.get("#tsd_no_style").should("have.text", "black");
            cy.get("#tc_no_style").should("have.text", "black");
            cy.get("#bc_no_style").should("have.text", "none");

            cy.get("#tsd_fixed_style").should("have.text", "green");
            cy.get("#tc_fixed_style").should("have.text", "green");
            cy.get("#bc_fixed_style").should("have.text", "none");

            cy.get("#tsd_variable_style").should("have.text", "blue");
            cy.get("#tc_variable_style").should("have.text", "blue");
            cy.get("#bc_variable_style").should("have.text", "none");

            cy.get("#no_style").should("have.css", "color", "rgb(0, 0, 0)");
            cy.get("#no_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#fixed_style").should(
                "have.css",
                "color",
                "rgb(0, 128, 0)",
            );
            cy.get("#fixed_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#variable_style").should(
                "have.css",
                "color",
                "rgb(41, 99, 255)",
            );
            cy.get("#variable_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            // TODO: how to test color in graph

            cy.get("#sn" + " textarea").type("{end}{backspace}2{enter}", {
                force: true,
            });

            cy.get("#tsd_variable_style").should("have.text", "green");
            cy.get("#tc_variable_style").should("have.text", "green");
            cy.get("#bc_variable_style").should("have.text", "none");

            cy.get("#tsd_no_style").should("have.text", "black");
            cy.get("#tc_no_style").should("have.text", "black");
            cy.get("#bc_no_style").should("have.text", "none");

            cy.get("#tsd_fixed_style").should("have.text", "green");
            cy.get("#tc_fixed_style").should("have.text", "green");
            cy.get("#bc_fixed_style").should("have.text", "none");

            cy.get("#no_style").should("have.css", "color", "rgb(0, 0, 0)");
            cy.get("#no_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#fixed_style").should(
                "have.css",
                "color",
                "rgb(0, 128, 0)",
            );
            cy.get("#fixed_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#variable_style").should(
                "have.css",
                "color",
                "rgb(0, 128, 0)",
            );
            cy.get("#variable_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#sn" + " textarea").type("{end}{backspace}3{enter}", {
                force: true,
            });

            cy.get("#tsd_variable_style").should(
                "have.text",
                "red with a blue background",
            );
            cy.get("#tc_variable_style").should("have.text", "red");
            cy.get("#bc_variable_style").should("have.text", "blue");

            cy.get("#tsd_no_style").should("have.text", "black");
            cy.get("#tc_no_style").should("have.text", "black");
            cy.get("#bc_no_style").should("have.text", "none");

            cy.get("#tsd_fixed_style").should("have.text", "green");
            cy.get("#tc_fixed_style").should("have.text", "green");
            cy.get("#bc_fixed_style").should("have.text", "none");

            cy.get("#no_style").should("have.css", "color", "rgb(0, 0, 0)");
            cy.get("#no_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#fixed_style").should(
                "have.css",
                "color",
                "rgb(0, 128, 0)",
            );
            cy.get("#fixed_style").should(
                "have.css",
                "background-color",
                "rgba(0, 0, 0, 0)",
            );

            cy.get("#variable_style").should(
                "have.css",
                "color",
                "rgb(255, 0, 0)",
            );
            cy.get("#variable_style").should(
                "have.css",
                "background-color",
                "rgb(0, 0, 255)",
            );
        },
    );

    knownFailure(
        "#2934",
        "a math's value copied into a graph ($m1.value) isn't drawn there, so its anchor reads as empty (CORE-REQUESTS row 68)",
        "math copied by plain macro, but not value, reflects style and anchor position",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <setup>
        <styleDefinition styleNumber="2" textColor="green" />
        <styleDefinition styleNumber="3" textColor="red" />
    </setup>

    <text name="a">a</text>

    <graph name="g1">
      <math styleNumber="2" name="m1">x^2</math>
      <math styleNumber="3" anchor="(3,4)" name="m2" >x^3</math>
    </graph>

    <coords extend="$m1.anchor" name="m1coords" />
    <coords extend="$m2.anchor" name="m2coords" />

    <graph name="g2">
      $m1
      $m2
    </graph>

    <collect componentType="math" from="$g2" name="col1" />
    <math extend="$col1[1].anchor" name="m1acoords" />
    <math extend="$col1[2].anchor" name="m2acoords" />

    <graph name="g3">
      $m1.value
      $m2.value
    </graph>

    <collect componentType="math" from="$g3" name="col2" />
    <math extend="$col2[1].anchor" name="m1bcoords" />
    <math extend="$col2[2].anchor" name="m2bcoords" />

    <p name="p1">$m1 $m2</p>

    <p name="p2">$m1.value $m2.value</p>

    `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "a"); // to wait until loaded

            cy.window().then(async (win) => {
                // a copy is drawn with its parent's id and its place in it
                let m1cAnchor = "#" + cesc("p1:1");
                let m2cAnchor = "#" + cesc("p1:2");
                let m1dAnchor = "#" + cesc("p2:1");
                let m2dAnchor = "#" + cesc("p2:2");

                cy.get(m1cAnchor)
                    .eq(0)
                    .should("have.text", toMathJaxString("x2"));
                cy.get(m1dAnchor)
                    .eq(0)
                    .should("have.text", toMathJaxString("x2"));
                cy.get(m2cAnchor)
                    .eq(0)
                    .should("have.text", toMathJaxString("x3"));
                cy.get(m2dAnchor)
                    .eq(0)
                    .should("have.text", toMathJaxString("x3"));

                cy.get(m1cAnchor).should("have.css", "color", "rgb(0, 128, 0)");
                cy.get(m1dAnchor).should("have.css", "color", "rgb(0, 0, 0)");
                cy.get(m2cAnchor).should("have.css", "color", "rgb(255, 0, 0)");
                cy.get(m2dAnchor).should("have.css", "color", "rgb(0, 0, 0)");

                cy.get("#m1coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#m2coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(3,4)");
                cy.get("#m1acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#m2acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(3,4)");
                cy.get("#m1bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#m2bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");

                cy.log("move first maths");
                dragInGraph("#g1", [0, 0], [-2, 3]);
                dragInGraph("#g1", [3, 4], [4, -5]);

                cy.get("#m2coords")
                    .scrollIntoView()
                    .should("contain.text", "(4,−5)");

                cy.get("#m1coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−2,3)");
                cy.get("#m2coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(4,−5)");
                cy.get("#m1acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−2,3)");
                cy.get("#m2acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(4,−5)");
                cy.get("#m1bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#m2bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");

                cy.log("move second maths");
                dragInGraph("#g2", [-2, 3], [7, 1]);
                dragInGraph("#g2", [4, -5], [-8, 2]);

                cy.get("#m2coords")
                    .scrollIntoView()
                    .should("contain.text", "(−8,2)");

                cy.get("#m1coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#m2coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#m1acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#m2acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#m1bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#m2bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(0,0)");

                cy.log("move third maths");
                // both start at (0,0): the one drawn last, m2b, is on top
                dragInGraph("#g3", [0, 0], [-5, -4]);
                dragInGraph("#g3", [0, 0], [-6, 3]);

                cy.get("#m2bcoords")
                    .scrollIntoView()
                    .should("contain.text", "(−5,−4)");

                cy.get("#m1coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#m2coords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#m1acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#m2acoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#m1bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−6,3)");
                cy.get("#m2bcoords")
                    .eq(0)
                    .scrollIntoView()
                    .should("have.text", "(−5,−4)");
            });
        },
    );
});

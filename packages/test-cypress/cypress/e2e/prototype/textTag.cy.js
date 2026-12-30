/**
 * `tagSpecific/text.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352). A copy made by a macro
 * is found by the id the prototype gives it, its parent's name and its place
 * (`p1:1`), where the original looked up `#_id_<idx>` in state variables; this
 * id is author-visible and differs from DoenetViewer's. The texts are dragged
 * with the pointer (`dragInGraph`) where the original called `callAction1`, and
 * values are read from the page, not from state variables.
 */
import { cesc } from "@doenet/utils";
import { dragInGraph, knownFailure } from "./prototype";

describe("Prototype Text Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("color text via style", () => {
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

    <p><text name="no_style">One</text> is <text name="tsd_no_style">$no_style.textStyleDescription</text>, i.e., the text color is <text name="tc_no_style">$no_style.textColor</text> and the background color is <text name="bc_no_style">$no_style.backgroundColor</text>.</p>
    <p><text name="fixed_style" styleNumber="2">Two</text> is <text name="tsd_fixed_style">$fixed_style.textStyleDescription</text>, i.e., the text color is <text name="tc_fixed_style">$fixed_style.textColor</text> and the background color is <text name="bc_fixed_style">$fixed_style.backgroundColor</text>.</p>
    <p><text name="variable_style" styleNumber="$sn">Three</text> is <text name="tsd_variable_style">$variable_style.textStyleDescription</text>, i.e., the text color is <text name="tc_variable_style">$variable_style.textColor</text> and the background color is <text name="bc_variable_style">$variable_style.backgroundColor</text>.</p>

    <graph>
      <text extend="$no_style" anchor="(1,2)" />
      <text extend="$fixed_style" anchor="(3,4)" />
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

        cy.get("#fixed_style").should("have.css", "color", "rgb(0, 128, 0)");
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

        cy.get("#fixed_style").should("have.css", "color", "rgb(0, 128, 0)");
        cy.get("#fixed_style").should(
            "have.css",
            "background-color",
            "rgba(0, 0, 0, 0)",
        );

        cy.get("#variable_style").should("have.css", "color", "rgb(0, 128, 0)");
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

        cy.get("#fixed_style").should("have.css", "color", "rgb(0, 128, 0)");
        cy.get("#fixed_style").should(
            "have.css",
            "background-color",
            "rgba(0, 0, 0, 0)",
        );

        cy.get("#variable_style").should("have.css", "color", "rgb(255, 0, 0)");
        cy.get("#variable_style").should(
            "have.css",
            "background-color",
            "rgb(0, 0, 255)",
        );
    });

    knownFailure(
        "#2934",
        "a text has no anchor prop on the cells core (CORE-REQUESTS row 67)",
        "text copied by plain macro, but not value, reflects style and anchor position",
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
      <text styleNumber="2" name="t1">One</text>
      <text styleNumber="3" anchor="(3,4)" name="t2" >Two</text>
    </graph>

    <coords extend="$t1.anchor" name="t1coords" />
    <coords extend="$t2.anchor" name="t2coords" />

    <graph name="g2">
      $t1
      $t2
    </graph>

    <collect componentType="text" from="$g2" name="col1" />
    <math extend="$col1[1].anchor" name="t1acoords" />
    <math extend="$col1[2].anchor" name="t2acoords" />

    <graph name="g3">
      $t1.value
      $t2.value
    </graph>

    <collect componentType="text" from="$g3" name="col2" />
    <math extend="$col2[1].anchor" name="t1bcoords" />
    <math extend="$col2[2].anchor" name="t2bcoords" />

    <p name="p1">$t1 $t2</p>

    <p name="p2">$t1.value $t2.value</p>

    `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "a"); // to wait until loaded

            cy.window().then(async (win) => {
                // a copy is drawn with its parent's id and its place in it
                let t1cAnchor = "#" + cesc("p1:1");
                let t2cAnchor = "#" + cesc("p1:2");
                let t1dAnchor = "#" + cesc("p2:1");
                let t2dAnchor = "#" + cesc("p2:2");

                cy.get(t1cAnchor).should("have.text", "One");
                cy.get(t1dAnchor).should("have.text", "One");
                cy.get(t2cAnchor).should("have.text", "Two");
                cy.get(t2dAnchor).should("have.text", "Two");

                cy.get(t1cAnchor).should("have.css", "color", "rgb(0, 128, 0)");
                cy.get(t1dAnchor).should("have.css", "color", "rgb(0, 0, 0)");
                cy.get(t2cAnchor).should("have.css", "color", "rgb(255, 0, 0)");
                cy.get(t2dAnchor).should("have.css", "color", "rgb(0, 0, 0)");

                cy.get("#t1coords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#t2coords")
                    .scrollIntoView()
                    .should("have.text", "(3,4)");
                cy.get("#t1acoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#t2acoords")
                    .scrollIntoView()
                    .should("have.text", "(3,4)");
                cy.get("#t1bcoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#t2bcoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");

                cy.log("move first texts");
                dragInGraph("#g1", [0, 0], [-2, 3]);
                dragInGraph("#g1", [3, 4], [4, -5]);

                cy.get("#t2coords")
                    .scrollIntoView()
                    .should("contain.text", "(4,−5)");

                cy.get("#t1coords")
                    .scrollIntoView()
                    .should("have.text", "(−2,3)");
                cy.get("#t2coords")
                    .scrollIntoView()
                    .should("have.text", "(4,−5)");
                cy.get("#t1acoords")
                    .scrollIntoView()
                    .should("have.text", "(−2,3)");
                cy.get("#t2acoords")
                    .scrollIntoView()
                    .should("have.text", "(4,−5)");
                cy.get("#t1bcoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#t2bcoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");

                cy.log("move second texts");
                dragInGraph("#g2", [-2, 3], [7, 1]);
                dragInGraph("#g2", [4, -5], [-8, 2]);

                cy.get("#t2coords")
                    .scrollIntoView()
                    .should("contain.text", "(−8,2)");

                cy.get("#t1coords")
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#t2coords")
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#t1acoords")
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#t2acoords")
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#t1bcoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");
                cy.get("#t2bcoords")
                    .scrollIntoView()
                    .should("have.text", "(0,0)");

                cy.log("move third texts");
                // both start at (0,0): the one drawn last, t2b, is on top
                dragInGraph("#g3", [0, 0], [-5, -4]);
                dragInGraph("#g3", [0, 0], [-6, 3]);

                cy.get("#t2bcoords")
                    .scrollIntoView()
                    .should("contain.text", "(−5,−4)");

                cy.get("#t1coords")
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#t2coords")
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#t1acoords")
                    .scrollIntoView()
                    .should("have.text", "(7,1)");
                cy.get("#t2acoords")
                    .scrollIntoView()
                    .should("have.text", "(−8,2)");
                cy.get("#t1bcoords")
                    .scrollIntoView()
                    .should("have.text", "(−6,3)");
                cy.get("#t2bcoords")
                    .scrollIntoView()
                    .should("have.text", "(−5,−4)");
            });
        },
    );

    it("a styled text, math or number in a graph is drawn in its style's colors (#4227)", () => {
        cy.window().then((win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <setup><styleDefinition styleNumber="3" textColor="green" backgroundColor="yellow"/></setup>
    <graph name="g" styleNumber="2">
        <text name="t" anchor="(-5,0)">bee</text>
        <text name="t3" anchor="(0,0)" styleNumber="3">sea</text>
        <number name="n3" anchor="(5,0)" styleNumber="3">7</number>
    </graph>
    <graph name="plain"><text name="u" anchor="(0,0)">plain</text></graph>
    `,
                },
                "*",
            );
        });

        // What a word in the graph is drawn in: its color and background.
        const drawn = (graph, words) =>
            cy
                .get(`${graph} .JXGtext`)
                .contains(words)
                .closest(".JXGtext")
                .then(($t) => {
                    const look = getComputedStyle($t[0]);
                    return [look.color, look.backgroundColor];
                });

        // Style 2's red, inherited from the graph, on no background.
        drawn("#g", "bee").should("deep.equal", [
            "rgb(212, 4, 45)",
            "rgba(0, 0, 0, 0)",
        ]);
        // Style 3's green on its yellow.
        drawn("#g", "sea").should("deep.equal", [
            "rgb(0, 128, 0)",
            "rgb(255, 255, 0)",
        ]);
        drawn("#g", "7").should("deep.equal", [
            "rgb(0, 128, 0)",
            "rgb(255, 255, 0)",
        ]);
        // No style written: the page's text color, as before.
        cy.get(".doenet-document").then(($doc) => {
            drawn("#plain", "plain").should("deep.equal", [
                getComputedStyle($doc[0]).color,
                "rgba(0, 0, 0, 0)",
            ]);
        });
    });

    it("a text, math or number in a graph is drawn on its layer (#5751)", () => {
        cy.window().then((win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <mathInput name="lay" prefill="1" />
    <graph>
        <text layer="$lay">AAAA</text>
        <text>BBBB</text>
        <number layer="2">7</number>
    </graph>
    `,
                },
                "*",
            );
        });

        // An HTML text's z-index is its board layer: 10 * layer + 6, the
        // text offset, as the current core's viewer draws it.
        cy.contains(".jxgbox .JXGtext", "AAAA").should(
            "have.css",
            "z-index",
            "16",
        );
        cy.contains(".jxgbox .JXGtext", "BBBB").should(
            "have.css",
            "z-index",
            "6",
        );
        cy.contains(".jxgbox .JXGtext", "7").should(
            "have.css",
            "z-index",
            "26",
        );

        cy.get("#lay textarea").type("{end}{backspace}3{enter}", {
            force: true,
        });
        cy.contains(".jxgbox .JXGtext", "AAAA").should(
            "have.css",
            "z-index",
            "36",
        );
    });
});

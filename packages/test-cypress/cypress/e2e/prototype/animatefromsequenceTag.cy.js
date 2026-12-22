/**
 * `tagSpecific/animatefromsequence.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Where the original read an animator's state, each case shows it in
 * the document (`<p name="x_value">$x.value</p>`, `x_index` for selectedIndex,
 * `x_on` for animationOn) and reads the page. A slider is moved as a reader
 * drags it, where the original called changeValue. A number inside a group is
 * drawn under its bare name when that name is unique, and otherwise qualified
 * by its nearest uniquely named ancestor: `#p1.n1` for a group's number inside
 * paragraph p1, where DoenetViewer used `grp.n1`.
 */
import { cesc } from "@doenet/utils";
import { getDiagnosticsByType } from "../../support/diagnostics";

import { knownFailure } from "./prototype";

/** A value as the page draws it: a minus sign for a negative number. */
function shown(value) {
    return String(value).replace("-", "−");
}

/** The value a drawn text shows: a number when it reads as one. */
function readShown(text) {
    const n = Number(text.replace("−", "-"));
    return text !== "" && !Number.isNaN(n) ? n : text;
}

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

describe(
    "Prototype AnimateFromSequence Tag Tests",
    { tags: ["@group3"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("increase from 1 to 10", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
            <p>value: <number name="a">1</number></p>

            <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$a' animationInterval='100' />

            <booleanInput name="b" />
            
            <p>copy: <number extend="$a" name="a2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");

            cy.window().then(() => {
                cy.get("#x_value").should("have.text", "1");
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");

                cy.get(`#b`).click();
                cy.get(`#a`).should("have.text", "2");
                cy.get(`#a2`).should("have.text", "2");
                cy.get(`#a`).should("have.text", "3");
                cy.get(`#a2`).should("have.text", "3");
                cy.get(`#a`).should("have.text", "4");
                cy.get(`#a2`).should("have.text", "4");
                cy.get(`#a`).should("have.text", "5");
                cy.get(`#a2`).should("have.text", "5");
                cy.get(`#a`).should("have.text", "6");
                cy.get(`#a2`).should("have.text", "6");
                cy.get(`#a`).should("have.text", "7");
                cy.get(`#a2`).should("have.text", "7");
                cy.get(`#a`).should("have.text", "8");
                cy.get(`#a2`).should("have.text", "8");
                cy.get(`#a`).should("have.text", "9");
                cy.get(`#a2`).should("have.text", "9");
                cy.get(`#a`).should("have.text", "10");
                cy.get(`#a2`).should("have.text", "10");
                cy.get(`#a`).should("have.text", "1");
                cy.get(`#a2`).should("have.text", "1");
                cy.get(`#a`).should("have.text", "2");
                cy.get(`#a2`).should("have.text", "2");

                cy.get(`#b`).click();

                cy.get("#x_on").should("have.text", "false");

                // should stop at 2 or 3
                cy.get(`#a`).contains(/2|3/);

                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        let lastValue = readShown(text);
                        expect(lastValue === 2 || lastValue === 3).be.true;
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get(`#a`).should("have.text", `${lastValue}`);
                        cy.get(`#a2`).should("have.text", `${lastValue}`);
                    });
            });
        });

        it("increase once from 1 to 10", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
            <p>value: <number name="a">1</number></p>

            <animateFromSequence name="x" animationMode='increase once' animationOn='$b' target='$a' animationInterval='100' />

            <booleanInput name="b" />
            
            <p>copy: <number extend="$a" name="a2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");
            cy.get("#x_value").should("have.text", "1");
            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");
            cy.get("#x_index").should("have.text", "1");
            cy.get("#x_on").should("have.text", "false");

            cy.get("#b").click();
            cy.get("#a").should("have.text", "2");
            cy.get("#a2").should("have.text", "2");
            cy.get("#a").should("have.text", "3");
            cy.get("#a2").should("have.text", "3");
            cy.get("#a").should("have.text", "4");
            cy.get("#a2").should("have.text", "4");
            cy.get("#a").should("have.text", "5");
            cy.get("#a2").should("have.text", "5");
            cy.get("#a").should("have.text", "6");
            cy.get("#a2").should("have.text", "6");
            cy.get("#a").should("have.text", "7");
            cy.get("#a2").should("have.text", "7");
            cy.get("#a").should("have.text", "8");
            cy.get("#a2").should("have.text", "8");
            cy.get("#a").should("have.text", "9");
            cy.get("#a2").should("have.text", "9");
            cy.get("#a").should("have.text", "10");
            cy.get("#a2").should("have.text", "10");

            cy.get("#x_on").should("have.text", "false");

            cy.get("#a").should("have.text", "10");
            cy.get("#a2").should("have.text", "10");
            cy.get("#x_value").should("have.text", "10");
            cy.get("#a").should("have.text", "10");
            cy.get("#a2").should("have.text", "10");
            cy.get("#x_index").should("have.text", "10");
            cy.get("#x_on").should("have.text", "false");
        });

        knownFailure(
            "#2934",
            "starting an animation doesn't first take its target's current value (CORE-REQUESTS row 86)",
            "decrease from z to e by 3",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
                <p>value: <text name="a">z</text></p>

                <animateFromSequence type="letters" name="x" animationMode='decrease' animationOn='$b' target='$a' animationInterval='100' from="e" to="z" step="3" />
                <booleanInput name="b" />
                
                <p>copy: <text extend="$a" name="a2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get("#a").should("have.text", "z");
                cy.get("#a2").should("have.text", "z");
                cy.get("#x_value").should("have.text", "e");
                cy.get("#a").should("have.text", "z");
                cy.get("#a2").should("have.text", "z");
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");

                cy.log("advance at most one when click twice");
                cy.get("#b").click();
                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");
                cy.get("#x_value").should(($el) => {
                    const lastValue = readShown($el.text());
                    expect(lastValue === "z" || lastValue === "w").be.true;
                });

                cy.get("#a").contains(/w|z/);

                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        let lastValue = readShown(text);
                        expect(lastValue === "z" || lastValue === "w").be.true;
                        cy.get("#a").should("have.text", shown(lastValue));
                        cy.get("#a2").should("have.text", shown(lastValue));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue === "z" ? 8 : 7),
                        );
                        cy.get("#x_on").should("have.text", "false");
                        cy.get("#a").should("have.text", lastValue);
                        cy.get("#a2").should("have.text", lastValue);
                    });

                cy.get("#b").click();
                cy.get("#a").should("have.text", "t");
                cy.get("#a2").should("have.text", "t");
                cy.get("#a").should("have.text", "q");
                cy.get("#a2").should("have.text", "q");
                cy.get("#a").should("have.text", "n");
                cy.get("#a2").should("have.text", "n");
                cy.get("#a").should("have.text", "k");
                cy.get("#a2").should("have.text", "k");
                cy.get("#a").should("have.text", "h");
                cy.get("#a2").should("have.text", "h");
                cy.get("#a").should("have.text", "e");
                cy.get("#a2").should("have.text", "e");
                cy.get("#a").should("have.text", "z");
                cy.get("#a2").should("have.text", "z");
                cy.get("#a").should("have.text", "w");
                cy.get("#a2").should("have.text", "w");
                cy.get("#a").should("have.text", "t");
                cy.get("#a2").should("have.text", "t");
                cy.get("#a").should("have.text", "q");
                cy.get("#a2").should("have.text", "q");

                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                cy.get("#a").contains(/q|n/);

                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        let lastValue = readShown(text);
                        expect(lastValue === "q" || lastValue === "n").be.true;
                        cy.get("#a").should("have.text", shown(lastValue));
                        cy.get("#a2").should("have.text", shown(lastValue));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue === "q" ? 5 : 4),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#a").should("have.text", lastValue);
                        cy.get("#a2").should("have.text", lastValue);
                    });
            },
        );

        knownFailure(
            "#2934",
            "starting an animation doesn't first take its target's current value (CORE-REQUESTS row 86)",
            "decrease once from z to e by 3",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
                <text>a</text>

                <p>value: <text name="a">z</text></p>

                <animateFromSequence type="letters" name="x" animationMode='decrease once' animationOn='$b' target='$a' animationInterval='100' from="e" to="z" step="3" />
                <booleanInput name="b" />
                
                <p>copy: <text extend="$a" name="a2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get("#a").should("have.text", "z");
                cy.get("#a2").should("have.text", "z");
                cy.get("#x_value").should("have.text", "e");
                cy.get("#a").should("have.text", "z");
                cy.get("#a2").should("have.text", "z");
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");

                cy.get("#b").click();
                cy.get("#a").should("have.text", "w");
                cy.get("#a2").should("have.text", "w");
                cy.get("#a").should("have.text", "t");
                cy.get("#a2").should("have.text", "t");
                cy.get("#a").should("have.text", "q");
                cy.get("#a2").should("have.text", "q");
                cy.get("#a").should("have.text", "n");
                cy.get("#a2").should("have.text", "n");
                cy.get("#a").should("have.text", "k");
                cy.get("#a2").should("have.text", "k");
                cy.get("#a").should("have.text", "h");
                cy.get("#a2").should("have.text", "h");
                cy.get("#a").should("have.text", "e");
                cy.get("#a2").should("have.text", "e");

                cy.get("#x_on").should("have.text", "false");

                cy.get("#a").should("have.text", "e");
                cy.get("#a2").should("have.text", "e");
                cy.get("#x_value").should("have.text", "e");
                cy.get("#a").should("have.text", "e");
                cy.get("#a2").should("have.text", "e");
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");
            },
        );

        knownFailure(
            "#2934",
            "the cells core refuses an animator that excludes more than 10 values (CORE-REQUESTS row 87)",
            "oscillate between -1000 and 1000 by 100s, skipping 0, +-200, +-300 +-400, +-700, +-800",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `

                    <p>value: <number name="a">-600</number></p>

                    <animateFromSequence name="x" animationMode='oscillate' animationOn='$b' target='$a' animationInterval='100' from="-1000" to="1000" step="100" exclude="0 200 -200 300 -300 400 -400 700 -700 800 -800" />
                    <booleanInput name="b" />
                    
                    <p>copy: <number extend="$a" name="a2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get("#a").should("have.text", "-600");
                cy.get("#a2").should("have.text", "-600");
                cy.get("#x_value").should("have.text", "−1000");
                cy.get("#a").should("have.text", "−600");
                cy.get("#a2").should("have.text", "−600");
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");

                cy.get("#b").click();
                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");
                cy.get("#x_value").should(($el) => {
                    const lastValue = readShown($el.text());
                    expect(lastValue === -600 || lastValue === -500).be.true;
                });

                cy.get("#a").contains(/-600|-500/);

                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        let lastValue = readShown(text);
                        expect(lastValue === -600 || lastValue === -500).be
                            .true;
                        cy.get("#a").should("have.text", shown(lastValue));
                        cy.get("#a2").should("have.text", shown(lastValue));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue === -600 ? 3 : 4),
                        );
                        cy.get("#x_on").should("have.text", "false");
                        cy.get("#a").should("have.text", `${lastValue}`);
                        cy.get("#a2").should("have.text", `${lastValue}`);
                    });

                cy.get("#b").click();
                cy.get("#a").should("have.text", "-100");
                cy.get("#a2").should("have.text", "-100");
                cy.get("#a").should("have.text", "100");
                cy.get("#a2").should("have.text", "100");
                cy.get("#a").should("have.text", "500");
                cy.get("#a2").should("have.text", "500");
                cy.get("#a").should("have.text", "600");
                cy.get("#a2").should("have.text", "600");
                cy.get("#a").should("have.text", "900");
                cy.get("#a2").should("have.text", "900");
                cy.get("#a").should("have.text", "1000");
                cy.get("#a2").should("have.text", "1000");
                cy.get("#a").should("have.text", "900");
                cy.get("#a2").should("have.text", "900");
                cy.get("#a").should("have.text", "600");
                cy.get("#a2").should("have.text", "600");
                cy.get("#a").should("have.text", "500");
                cy.get("#a2").should("have.text", "500");
                cy.get("#a").should("have.text", "100");
                cy.get("#a2").should("have.text", "100");
                cy.get("#a").should("have.text", "-100");
                cy.get("#a2").should("have.text", "-100");
                cy.get("#a").should("have.text", "-500");
                cy.get("#a2").should("have.text", "-500");
                cy.get("#a").should("have.text", "-600");
                cy.get("#a2").should("have.text", "-600");
                cy.get("#a").should("have.text", "-900");
                cy.get("#a2").should("have.text", "-900");
                cy.get("#a").should("have.text", "-1000");
                cy.get("#a2").should("have.text", "-1000");
                cy.get("#a").should("have.text", "-900");
                cy.get("#a2").should("have.text", "-900");
                cy.get("#a").should("have.text", "-600");
                cy.get("#a2").should("have.text", "-600");
                cy.get("#a").should("have.text", "-500");
                cy.get("#a2").should("have.text", "-500");
                cy.get("#a").should("have.text", "-100");
                cy.get("#a2").should("have.text", "-100");

                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                cy.get("#a").contains(/-100|100/);

                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        let lastValue = readShown(text);
                        expect(lastValue === -100 || lastValue === 100).be.true;
                        cy.get("#a").should("have.text", shown(lastValue));
                        cy.get("#a2").should("have.text", shown(lastValue));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue === -100 ? 5 : 6),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#a").should("have.text", `${lastValue}`);
                        cy.get("#a2").should("have.text", `${lastValue}`);
                    });
            },
        );

        knownFailure(
            "#2934",
            "starting an animation doesn't first take its target's current value (CORE-REQUESTS row 86)",
            "animation adjusts if value changed when paused",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
                <p name="pa">value: $a</p> 
                <slider name="a" initialValue="89.8" from="1" to="100" step="0.1" />

                <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$a' animationInterval='400' from="1" to="100" step="0.1" />

                <booleanInput name="b" />
                
                <p name="pa2">value: $a2</p>
                <slider extend="$a" name="a2" />
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get("#pa").should("have.text", "value: 89.8");
                cy.get("#pa2").should("have.text", "value: 89.8");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(1));
                    cy.get("#a").should("have.text", shown(89.8));
                    cy.get("#a2").should("have.text", shown(89.8));
                    cy.get("#x_index").should("have.text", "1");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get("#b").click();
                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");
                cy.get("#x_value").should(($el) => {
                    const lastValue = readShown($el.text());
                    expect(Math.abs(lastValue - 89.8) < 1e-12).be.true;
                });

                cy.get("#pa").should("have.text", "value: 89.8");
                cy.get("#pa2").should("have.text", "value: 89.8");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(89.8));
                    cy.get("#a").should("have.text", shown(89.8));
                    cy.get("#a2").should("have.text", shown(89.8));
                    cy.get("#x_index").should("have.text", "889");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get("#b").click();
                cy.get("#pa").should("have.text", "value: 89.8");
                cy.get("#pa2").should("have.text", "value: 89.8");
                cy.get("#pa").should("have.text", "value: 89.9");
                cy.get("#pa2").should("have.text", "value: 89.9");
                cy.get("#pa").should("have.text", "value: 90");
                cy.get("#pa2").should("have.text", "value: 90");
                cy.get("#pa").should("have.text", "value: 90.1");
                cy.get("#pa2").should("have.text", "value: 90.1");

                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                cy.get("#pa").should("have.text", "value: 90.1");
                cy.get("#pa2").should("have.text", "value: 90.1");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(90.1));
                    cy.get("#a").should("have.text", shown(90.1));
                    cy.get("#a2").should("have.text", shown(90.1));
                    cy.get("#x_index").should("have.text", "892");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get("#b").click();
                cy.get("#pa").should("have.text", "value: 90.1");
                cy.get("#pa2").should("have.text", "value: 90.1");
                cy.get("#pa").should("have.text", "value: 90.2");
                cy.get("#pa2").should("have.text", "value: 90.2");
                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(90.2));
                    cy.get("#a").should("have.text", shown(90.2));
                    cy.get("#a2").should("have.text", shown(90.2));
                    cy.get("#x_index").should("have.text", "893");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.log(`change value on with first slider`);
                drag("#a_input", 33.4);

                cy.get("#pa").should("have.text", "value: 33.4");
                cy.get("#pa2").should("have.text", "value: 33.4");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(90.2));
                    cy.get("#a").should("have.text", shown(33.4));
                    cy.get("#a2").should("have.text", shown(33.4));
                    cy.get("#x_index").should("have.text", "893");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get("#b").click();
                cy.get("#pa").should("have.text", "value: 33.4");
                cy.get("#pa2").should("have.text", "value: 33.4");
                cy.get("#pa").should("have.text", "value: 33.5");
                cy.get("#pa2").should("have.text", "value: 33.5");
                cy.get("#pa").should("have.text", "value: 33.6");
                cy.get("#pa2").should("have.text", "value: 33.6");
                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(33.6));
                    cy.get("#a").should("have.text", shown(33.6));
                    cy.get("#a2").should("have.text", shown(33.6));
                    cy.get("#x_index").should("have.text", "327");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.log(`change value on with second slider`);
                drag("#a2_input", 64.5);

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(33.6));
                    cy.get("#a").should("have.text", shown(64.5));
                    cy.get("#a2").should("have.text", shown(64.5));
                    cy.get("#x_index").should("have.text", "327");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get("#b").click();
                cy.get("#pa").should("have.text", "value: 64.5");
                cy.get("#pa2").should("have.text", "value: 64.5");
                cy.get("#pa").should("have.text", "value: 64.6");
                cy.get("#pa2").should("have.text", "value: 64.6");
                cy.get("#pa").should("have.text", "value: 64.7");
                cy.get("#pa2").should("have.text", "value: 64.7");
                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                cy.get("#pa").should("have.text", "value: 64.7");
                cy.get("#pa2").should("have.text", "value: 64.7");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(64.7));
                    cy.get("#a").should("have.text", shown(64.7));
                    cy.get("#a2").should("have.text", shown(64.7));
                    cy.get("#x_index").should("have.text", "638");
                    cy.get("#x_on").should("have.text", "false");
                });
            },
        );

        knownFailure(
            "#2934",
            "allowAdjustmentsWhileRunning can't be written with a reference (CORE-REQUESTS row 88)",
            "animation adjusts if value changed when running if allowAdjustmentsWhileRunning",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
                    <p name="pa">value: $a</p> 
                    <slider name="a" initialValue="89.8" from="1" to="100" step="0.1" />

                    <animateFromSequence name="x" animationMode='increase once' animationOn='$aon' target='$a' animationInterval='400' from="1" to="100" step="0.1" allowAdjustmentsWhileRunning="$aawr" />

                    <p>Animation on: <booleanInput name="aon" /></p>
                    <p>Allow adjustments while running: <booleanInput name="aawr" /> <boolean name="aawr2" extend="$aawr" /></p>
                    
                    <p name="pa2">value: $a2</p>
                    <slider extend="$a" name="a2" />
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get("#pa").should("have.text", "value: 89.8");
                cy.get("#pa2").should("have.text", "value: 89.8");

                cy.get("#aon").click();
                cy.get("#pa").should("have.text", "value: 89.8");
                cy.get("#pa2").should("have.text", "value: 89.8");
                cy.get("#pa").should("have.text", "value: 89.9");
                cy.get("#pa2").should("have.text", "value: 89.9");
                cy.get("#pa").should("have.text", "value: 90");
                cy.get("#pa2").should("have.text", "value: 90");

                cy.log(`can't change value on with first slider`);
                drag("#a_input", 33.4);

                cy.get("#pa").should("have.text", "value: 90.1");
                cy.get("#pa2").should("have.text", "value: 90.1");
                cy.get("#pa").should("have.text", "value: 90.2");
                cy.get("#pa2").should("have.text", "value: 90.2");
                cy.get("#pa").should("have.text", "value: 90.3");
                cy.get("#pa2").should("have.text", "value: 90.3");

                cy.log(`can't change value on with second slider`);
                drag("#a2_input", 4.5);

                cy.get("#pa").should("have.text", "value: 90.4");
                cy.get("#pa2").should("have.text", "value: 90.4");
                cy.get("#pa").should("have.text", "value: 90.5");
                cy.get("#pa2").should("have.text", "value: 90.5");
                cy.get("#pa").should("have.text", "value: 90.6");
                cy.get("#pa2").should("have.text", "value: 90.6");

                cy.log("allow adjustments");
                cy.get("#aawr").click();
                cy.get("#aawr2").should("have.text", "true");

                cy.log(`can now change value on with first slider`);
                drag("#a_input", 33.4);

                cy.get("#pa").should("have.text", "value: 33.4");
                cy.get("#pa2").should("have.text", "value: 33.4");
                cy.get("#pa").should("have.text", "value: 33.5");
                cy.get("#pa2").should("have.text", "value: 33.5");
                cy.get("#pa").should("have.text", "value: 33.6");
                cy.get("#pa2").should("have.text", "value: 33.6");

                cy.log(`can now change value on with second slider`);
                drag("#a2_input", 4.5);

                cy.get("#pa").should("have.text", "value: 4.5");
                cy.get("#pa2").should("have.text", "value: 4.5");
                cy.get("#pa").should("have.text", "value: 4.6");
                cy.get("#pa2").should("have.text", "value: 4.6");
                cy.get("#pa").should("have.text", "value: 4.7");
                cy.get("#pa2").should("have.text", "value: 4.7");
                cy.get("#aon").click();

                cy.get("#x_on").should("have.text", "false");

                cy.get("#pa").should("have.text", "value: 4.7");
                cy.get("#pa2").should("have.text", "value: 4.7");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", shown(4.7));
                    cy.get("#a").should("have.text", shown(4.7));
                    cy.get("#a2").should("have.text", shown(4.7));
                    cy.get("#x_index").should("have.text", "38");
                    cy.get("#x_on").should("have.text", "false");
                });
            },
        );

        knownFailure(
            "#2934",
            "animationMode can't be written with a reference, and there's no currentAnimationDirection (CORE-REQUESTS row 88)",
            "check that calculated default value does not change on reload",
            () => {
                let doenetML = `
            <p>Animation mode: <textInput name="anmode" prefill="increase" /></p>
            <animateFromSequence name="an" animationMode="$anmode" />
            <p>Animation direction: <text extend="$an.currentAnimationDirection" name="cad" /></p>
            <p name="an_mode">$an.animationMode</p>
            `;

                cy.get("#testRunner_toggleControls").click();
                cy.get("#testRunner_allowLocalState").click();
                cy.wait(100);
                cy.get("#testRunner_toggleControls").click();

                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML,
                        },
                        "*",
                    );
                });

                cy.get("#cad").should("have.text", "increase");
                cy.get("#anmode_input").should("have.value", "increase");

                cy.get("#an_mode").should("have.text", "increase");

                cy.get("#anmode_input").clear().type("decrease{enter}");

                cy.get("#cad").should("have.text", "decrease");
                cy.get("#anmode_input").should("have.value", "decrease");

                cy.get("#an_mode").should("have.text", "decrease");

                cy.wait(2000); // wait for 1 second debounce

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
                cy.get("#cad").should("exist");

                cy.get("#cad").should("have.text", "decrease");
                cy.get("#anmode_input").should("have.value", "decrease");

                cy.get("#an_mode").should("have.text", "decrease");
            },
        );

        it("call animation actions", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
                <p>value: <number name="a">1</number></p>

                <animateFromSequence name="x" animationMode='increase' target='$a' animationInterval='100' />

                <callAction target="$x" actionName="startAnimation" name="start" >
                    <label>start</label>
                </callAction>
                <callAction target="$x" actionName="stopAnimation" name="stop" >
                    <label>stop</label>
                </callAction>
                <callAction target="$x" actionName="toggleAnimation" name="toggle" >
                    <label>toggle</label>
                </callAction>

                <p>copy: <number extend="$a" name="a2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");
            cy.get("#x_value").should("have.text", "1");
            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");
            cy.get("#x_index").should("have.text", "1");
            cy.get("#x_on").should("have.text", "false");

            cy.get("#start_button").click();
            cy.get("#a").should("have.text", "2");
            cy.get("#a2").should("have.text", "2");
            cy.get("#a").should("have.text", "3");
            cy.get("#a2").should("have.text", "3");
            cy.get("#a").should("have.text", "4");
            cy.get("#a2").should("have.text", "4");
            cy.get("#a").should("have.text", "5");
            cy.get("#a2").should("have.text", "5");

            cy.get("#start_button").click();
            cy.get("#a").should("have.text", "6");
            cy.get("#a2").should("have.text", "6");
            cy.get("#a").should("have.text", "7");
            cy.get("#a2").should("have.text", "7");
            cy.get("#a").should("have.text", "8");
            cy.get("#a2").should("have.text", "8");
            cy.get("#a").should("have.text", "9");
            cy.get("#a2").should("have.text", "9");
            cy.get("#a").should("have.text", "10");
            cy.get("#a2").should("have.text", "10");
            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");
            cy.get("#a").should("have.text", "2");
            cy.get("#a2").should("have.text", "2");

            cy.get("#stop_button").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 2 or 3
            cy.get("#a").contains(/2|3/);

            cy.get("#x_value")
                .invoke("text")
                .then((text) => {
                    let lastValue = readShown(text);
                    expect(lastValue === 2 || lastValue === 3).be.true;
                    cy.get("#a").should("have.text", shown(lastValue));
                    cy.get("#a2").should("have.text", shown(lastValue));
                    cy.get("#x_index").should("have.text", shown(lastValue));
                    cy.get("#x_on").should("have.text", "false");

                    cy.get("#a").should("have.text", `${lastValue}`);
                    cy.get("#a2").should("have.text", `${lastValue}`);

                    cy.get("#stop_button").click();

                    cy.get("#x_on").should("have.text", "false");

                    cy.get("#a").should("have.text", `${lastValue}`);
                    cy.get("#a2").should("have.text", `${lastValue}`);
                });

            cy.get("#toggle_button").click();
            cy.get("#a").should("have.text", "4");
            cy.get("#a2").should("have.text", "4");
            cy.get("#a").should("have.text", "5");
            cy.get("#a2").should("have.text", "5");
            cy.get("#a").should("have.text", "6");
            cy.get("#a2").should("have.text", "6");
            cy.get("#a").should("have.text", "7");
            cy.get("#a2").should("have.text", "7");

            cy.get("#toggle_button").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 7 or 8
            cy.get("#a").contains(/7|8/);

            cy.get("#x_value")
                .invoke("text")
                .then((text) => {
                    let lastValue = readShown(text);
                    expect(lastValue === 7 || lastValue === 8).be.true;
                    cy.get("#a").should("have.text", shown(lastValue));
                    cy.get("#a2").should("have.text", shown(lastValue));
                    cy.get("#x_index").should("have.text", shown(lastValue));
                    cy.get("#x_on").should("have.text", "false");

                    cy.get("#a").should("have.text", `${lastValue}`);
                    cy.get("#a2").should("have.text", `${lastValue}`);
                });
        });

        it("call animation actions immediate update display of animationOn", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
                    <p>value: <number name="a">1</number></p>

                    <p name="pAnOn">Animation on: $x.animationOn</p>

                    <animateFromSequence name="x" animationMode='increase' target='$a' animationInterval='1000000' />

                    <callAction target="$x" actionName="startAnimation" name="start" >
                        <label>start</label>
                    </callAction>
                    <callAction target="$x" actionName="stopAnimation" name="stop" >
                        <label>stop</label>
                    </callAction>
                    <callAction target="$x" actionName="toggleAnimation" name="toggle" >
                        <label>toggle</label>
                    </callAction>


                    `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "1");
            cy.get("#pAnOn").should("have.text", "Animation on: false");

            cy.get("#start_button").click();
            cy.get("#pAnOn").should("have.text", "Animation on: true");

            cy.get("#stop_button").click();
            cy.get("#pAnOn").should("have.text", "Animation on: false");

            cy.get("#toggle_button").click();
            cy.get("#pAnOn").should("have.text", "Animation on: true");

            cy.get("#toggle_button").click();
            cy.get("#pAnOn").should("have.text", "Animation on: false");
        });

        it("animate sourceIndex, array notation", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
                <p name="p1">values: <group name="grp">
                    <number name="n1">1</number>
                    <number name="n2">2</number>
                    <number name="n3">3</number>
                </group>
                </p>

                <p name="plist"><collect componentType="number" from="$grp" name="col" /></p>
                <p name="p2">
                    <number name="n1" extend="$col[1]" />
                    <number name="n2" extend="$col[2]" />
                    <number name="n3" extend="$col[3]" />
                </p>
                    
                <p>Index to animate: <mathInput prefill="1" name="ind" /></p>

                <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$col[$ind]' animationInterval='100' />

                <booleanInput name="b" />

                <p>copy: <group extend="$grp" name="c2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                    },
                    "*",
                );
            });

            cy.get(cesc("#p1.n1")).should("have.text", "1");
            cy.get(cesc("#p1.n2")).should("have.text", "2");
            cy.get(cesc("#p1.n3")).should("have.text", "3");
            cy.get(cesc("#p2.n1")).should("have.text", "1");
            cy.get(cesc("#p2.n2")).should("have.text", "2");
            cy.get(cesc("#p2.n3")).should("have.text", "3");
            cy.get(cesc("#c2.n1")).should("have.text", "1");
            cy.get(cesc("#c2.n2")).should("have.text", "2");
            cy.get(cesc("#c2.n3")).should("have.text", "3");
            cy.get("#plist").should("have.text", "1, 2, 3");

            cy.window().then(() => {
                cy.get("#x_value").should("have.text", "1");
                cy.get(cesc("#p1.n1")).should("have.text", shown(1));
                cy.get(cesc("#p1.n2")).should("have.text", shown(2));
                cy.get(cesc("#p1.n3")).should("have.text", shown(3));
                cy.get(cesc("#p2.n1")).should("have.text", shown(1));
                cy.get(cesc("#p2.n2")).should("have.text", shown(2));
                cy.get(cesc("#p2.n3")).should("have.text", shown(3));
                cy.get(cesc("#c2.n1")).should("have.text", shown(1));
                cy.get(cesc("#c2.n2")).should("have.text", shown(2));
                cy.get(cesc("#c2.n3")).should("have.text", shown(3));
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");
            });

            cy.get("#b").click();
            cy.get(cesc("#p1.n1")).should("have.text", "2");
            cy.get(cesc("#p2.n1")).should("have.text", "2");
            cy.get(cesc("#c2.n1")).should("have.text", "2");
            cy.get(cesc("#p1.n1")).should("have.text", "3");
            cy.get(cesc("#p2.n1")).should("have.text", "3");
            cy.get(cesc("#c2.n1")).should("have.text", "3");
            cy.get(cesc("#p1.n1")).should("have.text", "4");
            cy.get(cesc("#p2.n1")).should("have.text", "4");
            cy.get(cesc("#c2.n1")).should("have.text", "4");
            cy.get(cesc("#p1.n1")).should("have.text", "5");
            cy.get(cesc("#p2.n1")).should("have.text", "5");
            cy.get(cesc("#c2.n1")).should("have.text", "5");
            cy.get(cesc("#p1.n1")).should("have.text", "6");
            cy.get(cesc("#p2.n1")).should("have.text", "6");
            cy.get(cesc("#c2.n1")).should("have.text", "6");
            cy.get(cesc("#p1.n1")).should("have.text", "7");
            cy.get(cesc("#p2.n1")).should("have.text", "7");
            cy.get(cesc("#c2.n1")).should("have.text", "7");
            cy.get(cesc("#p1.n1")).should("have.text", "8");
            cy.get(cesc("#p2.n1")).should("have.text", "8");
            cy.get(cesc("#c2.n1")).should("have.text", "8");
            cy.get(cesc("#p1.n1")).should("have.text", "9");
            cy.get(cesc("#p2.n1")).should("have.text", "9");
            cy.get(cesc("#c2.n1")).should("have.text", "9");
            cy.get(cesc("#p1.n1")).should("have.text", "10");
            cy.get(cesc("#p2.n1")).should("have.text", "10");
            cy.get(cesc("#c2.n1")).should("have.text", "10");
            cy.get(cesc("#p1.n1")).should("have.text", "1");
            cy.get(cesc("#p2.n1")).should("have.text", "1");
            cy.get(cesc("#c2.n1")).should("have.text", "1");
            cy.get(cesc("#p1.n1")).should("have.text", "2");
            cy.get(cesc("#p2.n1")).should("have.text", "2");
            cy.get(cesc("#c2.n1")).should("have.text", "2");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 2 or 3
            cy.get(cesc("#p1.n1")).contains(/2|3/);

            let lastValue1;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue1 = readShown(text);
                        expect(lastValue1 === 2 || lastValue1 === 3).be.true;

                        cy.get(cesc("#p1.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#p1.n2")).should("have.text", shown(2));
                        cy.get(cesc("#p1.n3")).should("have.text", shown(3));
                        cy.get(cesc("#p2.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#p2.n2")).should("have.text", shown(2));
                        cy.get(cesc("#p2.n3")).should("have.text", shown(3));
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#c2.n2")).should("have.text", shown(2));
                        cy.get(cesc("#c2.n3")).should("have.text", shown(3));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get(cesc("#p1.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#p1.n2")).should("have.text", "2");
                        cy.get(cesc("#p1.n3")).should("have.text", "3");
                        cy.get(cesc("#p2.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#p2.n2")).should("have.text", "2");
                        cy.get(cesc("#p2.n3")).should("have.text", "3");
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#c2.n2")).should("have.text", "2");
                        cy.get(cesc("#c2.n3")).should("have.text", "3");
                        cy.get("#plist").should(
                            "have.text",
                            `${lastValue1}, 2, 3`,
                        );
                    });
            });

            cy.log("Animate index 2");

            cy.get("#ind" + " textarea").type("{end}{backspace}2{enter}", {
                force: true,
            });

            cy.get("#b").click();
            cy.get(cesc("#p1.n2")).should("have.text", "3");
            cy.get(cesc("#p2.n2")).should("have.text", "3");
            cy.get(cesc("#c2.n2")).should("have.text", "3");
            cy.get(cesc("#p1.n2")).should("have.text", "4");
            cy.get(cesc("#p2.n2")).should("have.text", "4");
            cy.get(cesc("#c2.n2")).should("have.text", "4");
            cy.get(cesc("#p1.n2")).should("have.text", "5");
            cy.get(cesc("#p2.n2")).should("have.text", "5");
            cy.get(cesc("#c2.n2")).should("have.text", "5");
            cy.get(cesc("#p1.n2")).should("have.text", "6");
            cy.get(cesc("#p2.n2")).should("have.text", "6");
            cy.get(cesc("#c2.n2")).should("have.text", "6");
            cy.get(cesc("#p1.n2")).should("have.text", "7");
            cy.get(cesc("#p2.n2")).should("have.text", "7");
            cy.get(cesc("#c2.n2")).should("have.text", "7");
            cy.get(cesc("#p1.n2")).should("have.text", "8");
            cy.get(cesc("#p2.n2")).should("have.text", "8");
            cy.get(cesc("#c2.n2")).should("have.text", "8");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 9 or 0
            cy.get(cesc("#p1.n2")).contains(/8|9/);

            let lastValue2;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue2 = readShown(text);
                        expect(lastValue2 === 8 || lastValue2 === 9).be.true;

                        cy.get(cesc("#p1.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#p1.n2")).should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get(cesc("#p1.n3")).should("have.text", shown(3));
                        cy.get(cesc("#p2.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#p2.n2")).should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get(cesc("#p2.n3")).should("have.text", shown(3));
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#c2.n2")).should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get(cesc("#c2.n3")).should("have.text", shown(3));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get(cesc("#p1.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#p1.n2")).should(
                            "have.text",
                            `${lastValue2}`,
                        );
                        cy.get(cesc("#p1.n3")).should("have.text", "3");
                        cy.get(cesc("#p2.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#p2.n2")).should(
                            "have.text",
                            `${lastValue2}`,
                        );
                        cy.get(cesc("#p2.n3")).should("have.text", "3");
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#c2.n2")).should(
                            "have.text",
                            `${lastValue2}`,
                        );
                        cy.get(cesc("#c2.n3")).should("have.text", "3");
                        cy.get("#plist").should(
                            "have.text",
                            `${lastValue1}, ${lastValue2}, 3`,
                        );
                    });
            });

            cy.log("Switch to animate index 3 while animating");

            cy.get("#b").click();
            cy.get(cesc("#p1.n2")).should("have.text", "10");
            cy.get(cesc("#p2.n2")).should("have.text", "10");
            cy.get(cesc("#c2.n2")).should("have.text", "10");
            cy.get(cesc("#p1.n2")).should("have.text", "1");
            cy.get(cesc("#p2.n2")).should("have.text", "1");
            cy.get(cesc("#c2.n2")).should("have.text", "1");

            cy.get("#ind" + " textarea").type("{end}{backspace}3{enter}", {
                force: true,
            });

            cy.get(cesc("#p1.n3")).should("have.text", "4");
            cy.get(cesc("#p2.n3")).should("have.text", "4");
            cy.get(cesc("#c2.n3")).should("have.text", "4");
            cy.get(cesc("#p1.n3")).should("have.text", "5");
            cy.get(cesc("#p2.n3")).should("have.text", "5");
            cy.get(cesc("#c2.n3")).should("have.text", "5");
            cy.get(cesc("#p1.n3")).should("have.text", "6");
            cy.get(cesc("#p2.n3")).should("have.text", "6");
            cy.get(cesc("#c2.n3")).should("have.text", "6");
            cy.get(cesc("#p1.n3")).should("have.text", "7");
            cy.get(cesc("#p2.n3")).should("have.text", "7");
            cy.get(cesc("#c2.n3")).should("have.text", "7");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 7 or 8
            cy.get(cesc("#p1.n3")).contains(/7|8/);

            // previous should have stopped at 1 or 2
            cy.get(cesc("#p1.n2")).contains(/1|2/);

            let lastValue3;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue3 = readShown(text);
                        expect(lastValue3 === 7 || lastValue3 === 8).be.true;
                        cy.get(cesc("#p1.n2"))
                            .invoke("text")
                            .then((text) => {
                                lastValue2 = readShown(text);
                                expect(lastValue2 === 1 || lastValue2 === 2).be
                                    .true;

                                cy.get(cesc("#p1.n1")).should(
                                    "have.text",
                                    shown(lastValue1),
                                );
                                cy.get(cesc("#p1.n3")).should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get(cesc("#p2.n1")).should(
                                    "have.text",
                                    shown(lastValue1),
                                );
                                cy.get(cesc("#p2.n2")).should(
                                    "have.text",
                                    shown(lastValue2),
                                );
                                cy.get(cesc("#p2.n3")).should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get(cesc("#c2.n1")).should(
                                    "have.text",
                                    shown(lastValue1),
                                );
                                cy.get(cesc("#c2.n2")).should(
                                    "have.text",
                                    shown(lastValue2),
                                );
                                cy.get(cesc("#c2.n3")).should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get("#x_index").should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get("#x_on").should("have.text", "false");

                                cy.get(cesc("#p1.n1")).should(
                                    "have.text",
                                    `${lastValue1}`,
                                );
                                cy.get(cesc("#p1.n2")).should(
                                    "have.text",
                                    `${lastValue2}`,
                                );
                                cy.get(cesc("#p1.n3")).should(
                                    "have.text",
                                    `${lastValue3}`,
                                );
                                cy.get(cesc("#p2.n1")).should(
                                    "have.text",
                                    `${lastValue1}`,
                                );
                                cy.get(cesc("#p2.n2")).should(
                                    "have.text",
                                    `${lastValue2}`,
                                );
                                cy.get(cesc("#p2.n3")).should(
                                    "have.text",
                                    `${lastValue3}`,
                                );
                                cy.get(cesc("#c2.n1")).should(
                                    "have.text",
                                    `${lastValue1}`,
                                );
                                cy.get(cesc("#c2.n2")).should(
                                    "have.text",
                                    `${lastValue2}`,
                                );
                                cy.get(cesc("#c2.n3")).should(
                                    "have.text",
                                    `${lastValue3}`,
                                );
                                cy.get("#plist").should(
                                    "have.text",
                                    `${lastValue1}, ${lastValue2}, ${lastValue3}`,
                                );
                            });
                    });
            });
        });

        it("animate sourceIndex of numbers in a group", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
                <p>values: <group name="grp">
                    <number name="n1">1</number>
                    <number name="n2">2</number>
                    <number name="n3">3</number>
                </group>
                </p>

                <p>Index to animate: <mathInput prefill="1" name="ind" /></p>

                <!-- An index does not select a child of a group (NAMES-1.3), so
                the numbers are indexed through a collect of them -->
                <setup><collect componentType="number" from="$grp" name="col" /></setup>

                <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$col[$ind]' animationInterval='100' />

                <booleanInput name="b" />

                <p>copy: <group extend="$grp" name="c2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#n1").should("have.text", "1");
            cy.get("#n2").should("have.text", "2");
            cy.get("#n3").should("have.text", "3");
            cy.get(cesc("#c2.n1")).should("have.text", "1");
            cy.get(cesc("#c2.n2")).should("have.text", "2");
            cy.get(cesc("#c2.n3")).should("have.text", "3");

            cy.window().then(() => {
                cy.get("#x_value").should("have.text", "1");
                cy.get("#n1").should("have.text", "1");
                cy.get("#n2").should("have.text", "2");
                cy.get("#n3").should("have.text", "3");
                cy.get(cesc("#c2.n1")).should("have.text", shown(1));
                cy.get(cesc("#c2.n2")).should("have.text", shown(2));
                cy.get(cesc("#c2.n3")).should("have.text", shown(3));
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");
            });

            cy.get("#b").click();
            cy.get("#n1").should("have.text", "2");
            cy.get(cesc("#c2.n1")).should("have.text", "2");
            cy.get("#n1").should("have.text", "3");
            cy.get(cesc("#c2.n1")).should("have.text", "3");
            cy.get("#n1").should("have.text", "4");
            cy.get(cesc("#c2.n1")).should("have.text", "4");
            cy.get("#n1").should("have.text", "5");
            cy.get(cesc("#c2.n1")).should("have.text", "5");
            cy.get("#n1").should("have.text", "6");
            cy.get(cesc("#c2.n1")).should("have.text", "6");
            cy.get("#n1").should("have.text", "7");
            cy.get(cesc("#c2.n1")).should("have.text", "7");
            cy.get("#n1").should("have.text", "8");
            cy.get(cesc("#c2.n1")).should("have.text", "8");
            cy.get("#n1").should("have.text", "9");
            cy.get(cesc("#c2.n1")).should("have.text", "9");
            cy.get("#n1").should("have.text", "10");
            cy.get(cesc("#c2.n1")).should("have.text", "10");
            cy.get("#n1").should("have.text", "1");
            cy.get(cesc("#c2.n1")).should("have.text", "1");
            cy.get("#n1").should("have.text", "2");
            cy.get(cesc("#c2.n1")).should("have.text", "2");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 2 or 3
            cy.get("#n1").contains(/2|3/);

            let lastValue1;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue1 = readShown(text);
                        expect(lastValue1 === 2 || lastValue1 === 3).be.true;

                        cy.get("#n1").should("have.text", shown(lastValue1));
                        cy.get("#n2").should("have.text", "2");
                        cy.get("#n3").should("have.text", "3");
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#c2.n2")).should("have.text", shown(2));
                        cy.get(cesc("#c2.n3")).should("have.text", shown(3));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#n1").should("have.text", `${lastValue1}`);
                        cy.get("#n2").should("have.text", "2");
                        cy.get("#n3").should("have.text", "3");
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#c2.n2")).should("have.text", "2");
                        cy.get(cesc("#c2.n3")).should("have.text", "3");
                    });
            });

            cy.log("Animate index 2");

            cy.get("#ind" + " textarea").type("{end}{backspace}2{enter}", {
                force: true,
            });

            cy.get("#b").click();
            cy.get("#n2").should("have.text", "3");
            cy.get(cesc("#c2.n2")).should("have.text", "3");
            cy.get("#n2").should("have.text", "4");
            cy.get(cesc("#c2.n2")).should("have.text", "4");
            cy.get("#n2").should("have.text", "5");
            cy.get(cesc("#c2.n2")).should("have.text", "5");
            cy.get("#n2").should("have.text", "6");
            cy.get(cesc("#c2.n2")).should("have.text", "6");
            cy.get("#n2").should("have.text", "7");
            cy.get(cesc("#c2.n2")).should("have.text", "7");
            cy.get("#n2").should("have.text", "8");
            cy.get(cesc("#c2.n2")).should("have.text", "8");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 9 or 0
            cy.get("#n2").contains(/8|9/);

            let lastValue2;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue2 = readShown(text);
                        expect(lastValue2 === 8 || lastValue2 === 9).be.true;

                        cy.get("#n1").should("have.text", shown(lastValue1));
                        cy.get("#n2").should("have.text", shown(lastValue2));
                        cy.get("#n3").should("have.text", "3");
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get(cesc("#c2.n2")).should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get(cesc("#c2.n3")).should("have.text", shown(3));
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#n1").should("have.text", `${lastValue1}`);
                        cy.get("#n2").should("have.text", `${lastValue2}`);
                        cy.get("#n3").should("have.text", "3");
                        cy.get(cesc("#c2.n1")).should(
                            "have.text",
                            `${lastValue1}`,
                        );
                        cy.get(cesc("#c2.n2")).should(
                            "have.text",
                            `${lastValue2}`,
                        );
                        cy.get(cesc("#c2.n3")).should("have.text", "3");
                    });
            });

            cy.log("Switch to animate index 3 while animating");

            cy.get("#b").click();
            cy.get("#n2").should("have.text", "10");
            cy.get(cesc("#c2.n2")).should("have.text", "10");
            cy.get("#n2").should("have.text", "1");
            cy.get(cesc("#c2.n2")).should("have.text", "1");

            cy.get("#ind" + " textarea").type("{end}{backspace}3{enter}", {
                force: true,
            });

            cy.get("#n3").should("have.text", "4");
            cy.get(cesc("#c2.n3")).should("have.text", "4");
            cy.get("#n3").should("have.text", "5");
            cy.get(cesc("#c2.n3")).should("have.text", "5");
            cy.get("#n3").should("have.text", "6");
            cy.get(cesc("#c2.n3")).should("have.text", "6");
            cy.get("#n3").should("have.text", "7");
            cy.get(cesc("#c2.n3")).should("have.text", "7");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            // should stop at 7 or 8
            cy.get("#n3").contains(/7|8/);

            // previous should have stopped at 1 or 2
            cy.get("#n2").contains(/1|2/);

            let lastValue3;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue3 = readShown(text);
                        expect(lastValue3 === 7 || lastValue3 === 8).be.true;
                        cy.get("#n2")
                            .invoke("text")
                            .then((text) => {
                                lastValue2 = readShown(text);
                                expect(lastValue2 === 1 || lastValue2 === 2).be
                                    .true;

                                cy.get("#n1").should(
                                    "have.text",
                                    shown(lastValue1),
                                );
                                cy.get("#n3").should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get(cesc("#c2.n1")).should(
                                    "have.text",
                                    shown(lastValue1),
                                );
                                cy.get(cesc("#c2.n2")).should(
                                    "have.text",
                                    shown(lastValue2),
                                );
                                cy.get(cesc("#c2.n3")).should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get("#x_index").should(
                                    "have.text",
                                    shown(lastValue3),
                                );
                                cy.get("#x_on").should("have.text", "false");

                                cy.get("#n1").should(
                                    "have.text",
                                    `${lastValue1}`,
                                );
                                cy.get("#n2").should(
                                    "have.text",
                                    `${lastValue2}`,
                                );
                                cy.get("#n3").should(
                                    "have.text",
                                    `${lastValue3}`,
                                );
                                cy.get(cesc("#c2.n1")).should(
                                    "have.text",
                                    `${lastValue1}`,
                                );
                                cy.get(cesc("#c2.n2")).should(
                                    "have.text",
                                    `${lastValue2}`,
                                );
                                cy.get(cesc("#c2.n3")).should(
                                    "have.text",
                                    `${lastValue3}`,
                                );
                            });
                    });
            });
        });

        knownFailure(
            "#2934",
            "a collect of componentType p is refused, so $ps[$ind].n1 targets nothing (CORE-REQUESTS row 89)",
            "animate sourceIndex of paragraphs in a group with target subnames",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `

  <group name="grp">
    <p name="p1">Number <number name="n1">1</number> and number <number name="n2">2</number>.</p>
    <p name="p2">Just number <number name="n1">3</number>.</p>
  </group>

  <p>Index to animate: <mathInput prefill="1" name="ind" /></p>

  <!-- An index does not select a child of a group (NAMES-1.3), so the paragraphs
  are indexed through a collect of them -->
  <setup><collect componentType="p" from="$grp" name="ps" /></setup>

  <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$ps[$ind].n1' animationInterval='100' />
  <animateFromSequence name="x2" animationMode='increase' animationOn='$b2' target='$ps[$ind].n2' animationInterval='100' />

  <booleanInput name="b" />
  <booleanInput name="b2" />

  <p>copy: <group extend="$grp" name="c2" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    <p name="x2_value">$x2.value</p><p name="x2_index">$x2.selectedIndex</p><p name="x2_on">$x2.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get(cesc("#p1.n1")).should("have.text", "1");
                cy.get("#n2").should("have.text", "2");
                cy.get(cesc("#p2.n1")).should("have.text", "3");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "1");
                cy.get(cesc("#c2.n2")).should("have.text", "2");
                cy.get(cesc("#c2.p2.n1")).should("have.text", "3");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", "1");
                    cy.get(cesc("#p1.n1")).should("have.text", shown(1));
                    cy.get("#n2").should("have.text", shown(2));
                    cy.get(cesc("#p2.n1")).should("have.text", shown(3));
                    cy.get(cesc("#c2.p1.n1")).should("have.text", shown(1));
                    cy.get(cesc("#c2.n2")).should("have.text", shown(2));
                    cy.get(cesc("#c2.p2.n1")).should("have.text", shown(3));
                    cy.get("#x_index").should("have.text", "1");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get(cesc(`#b`)).click();
                cy.get(cesc("#p1.n1")).should("have.text", "2");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "2");
                cy.get(cesc("#p1.n1")).should("have.text", "3");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "3");
                cy.get(cesc("#p1.n1")).should("have.text", "4");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "4");
                cy.get(cesc("#p1.n1")).should("have.text", "5");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "5");
                cy.get(cesc("#p1.n1")).should("have.text", "6");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "6");
                cy.get(cesc("#p1.n1")).should("have.text", "7");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "7");
                cy.get(cesc("#p1.n1")).should("have.text", "8");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "8");
                cy.get(cesc("#p1.n1")).should("have.text", "9");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "9");
                cy.get(cesc("#p1.n1")).should("have.text", "10");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "10");
                cy.get(cesc("#p1.n1")).should("have.text", "1");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "1");
                cy.get(cesc("#p1.n1")).should("have.text", "2");
                cy.get(cesc("#c2.p1.n1")).should("have.text", "2");

                cy.get(cesc(`#b`)).click();

                cy.get("#x_on").should("have.text", "false");

                // should stop at 2 or 3
                cy.get(cesc("#p1.n1")).contains(/2|3/);

                let lastValue1;

                cy.window().then(() => {
                    cy.get("#x_value")
                        .invoke("text")
                        .then((text) => {
                            lastValue1 = readShown(text);
                            expect(lastValue1 === 2 || lastValue1 === 3).be
                                .true;

                            cy.get(cesc("#p1.n1")).should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get("#n2").should("have.text", shown(2));
                            cy.get(cesc("#p2.n1")).should(
                                "have.text",
                                shown(3),
                            );
                            cy.get(cesc("#c2.p1.n1")).should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get(cesc("#c2.n2")).should(
                                "have.text",
                                shown(2),
                            );
                            cy.get(cesc("#c2.p2.n1")).should(
                                "have.text",
                                shown(3),
                            );
                            cy.get("#x_index").should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get("#x_on").should("have.text", "false");

                            cy.get(cesc("#p1.n1")).should(
                                "have.text",
                                `${lastValue1}`,
                            );
                            cy.get("#n2").should("have.text", "2");
                            cy.get(cesc("#p2.n1")).should("have.text", "3");
                            cy.get(cesc("#c2.p1.n1")).should(
                                "have.text",
                                `${lastValue1}`,
                            );
                            cy.get(cesc("#c2.n2")).should("have.text", "2");
                            cy.get(cesc("#c2.p2.n1")).should("have.text", "3");
                        });
                });

                cy.log("Animate second number");

                cy.get(cesc(`#b2`)).click();
                cy.get("#n2").should("have.text", "3");
                cy.get(cesc("#c2.n2")).should("have.text", "3");
                cy.get("#n2").should("have.text", "4");
                cy.get(cesc("#c2.n2")).should("have.text", "4");
                cy.get("#n2").should("have.text", "5");
                cy.get(cesc("#c2.n2")).should("have.text", "5");
                cy.get("#n2").should("have.text", "6");
                cy.get(cesc("#c2.n2")).should("have.text", "6");
                cy.get("#n2").should("have.text", "7");
                cy.get(cesc("#c2.n2")).should("have.text", "7");
                cy.get("#n2").should("have.text", "8");
                cy.get(cesc("#c2.n2")).should("have.text", "8");

                cy.get(cesc(`#b2`)).click();

                cy.get("#x2_on").should("have.text", "false");

                // should stop at 9 or 0
                cy.get("#n2").contains(/8|9/);

                let lastValue2;

                cy.window().then(() => {
                    cy.get("#x2_value")
                        .invoke("text")
                        .then((text) => {
                            lastValue2 = readShown(text);
                            expect(lastValue2 === 8 || lastValue2 === 9).be
                                .true;

                            cy.get(cesc("#p1.n1")).should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get("#n2").should(
                                "have.text",
                                shown(lastValue2),
                            );
                            cy.get(cesc("#p2.n1")).should(
                                "have.text",
                                shown(3),
                            );
                            cy.get(cesc("#c2.p1.n1")).should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get(cesc("#c2.n2")).should(
                                "have.text",
                                shown(lastValue2),
                            );
                            cy.get(cesc("#c2.p2.n1")).should(
                                "have.text",
                                shown(3),
                            );
                            cy.get("#x2_index").should(
                                "have.text",
                                shown(lastValue2),
                            );
                            cy.get("#x2_on").should("have.text", "false");

                            cy.get(cesc("#p1.n1")).should(
                                "have.text",
                                `${lastValue1}`,
                            );
                            cy.get("#n2").should("have.text", `${lastValue2}`);
                            cy.get(cesc("#p2.n1")).should("have.text", "3");
                            cy.get(cesc("#c2.p1.n1")).should(
                                "have.text",
                                `${lastValue1}`,
                            );
                            cy.get(cesc("#c2.n2")).should(
                                "have.text",
                                `${lastValue2}`,
                            );
                            cy.get(cesc("#c2.p2.n1")).should("have.text", "3");
                        });
                });

                cy.log("Animate index 2");

                cy.get("#ind" + " textarea").type("{end}{backspace}2{enter}", {
                    force: true,
                });

                cy.get(cesc(`#b`)).click();
                cy.get(cesc("#p2.n1")).should("have.text", "4");
                cy.get(cesc("#c2.p2.n1")).should("have.text", "4");
                cy.get(cesc("#p2.n1")).should("have.text", "5");
                cy.get(cesc("#c2.p2.n1")).should("have.text", "5");
                cy.get(cesc("#p2.n1")).should("have.text", "6");
                cy.get(cesc("#c2.p2.n1")).should("have.text", "6");
                cy.get(cesc("#p2.n1")).should("have.text", "7");
                cy.get(cesc("#c2.p2.n1")).should("have.text", "7");

                cy.get(cesc(`#b`)).click();

                cy.get("#x_on").should("have.text", "false");

                // should stop at 7 or 8
                cy.get(cesc("#p2.n1")).contains(/7|8/);

                let lastValue3;

                cy.window().then(() => {
                    cy.get("#x_value")
                        .invoke("text")
                        .then((text) => {
                            lastValue3 = readShown(text);
                            expect(lastValue3 === 7 || lastValue3 === 8).be
                                .true;

                            cy.get(cesc("#p1.n1")).should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get("#n2").should(
                                "have.text",
                                shown(lastValue2),
                            );
                            cy.get(cesc("#p2.n1")).should(
                                "have.text",
                                shown(lastValue3),
                            );
                            cy.get(cesc("#c2.p1.n1")).should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get(cesc("#c2.n2")).should(
                                "have.text",
                                shown(lastValue2),
                            );
                            cy.get(cesc("#c2.p2.n1")).should(
                                "have.text",
                                shown(lastValue3),
                            );
                            cy.get("#x_index").should(
                                "have.text",
                                shown(lastValue3),
                            );
                            cy.get("#x_on").should("have.text", "false");

                            cy.get(cesc("#p1.n1")).should(
                                "have.text",
                                `${lastValue1}`,
                            );
                            cy.get("#n2").should("have.text", `${lastValue2}`);
                            cy.get(cesc("#p2.n1")).should(
                                "have.text",
                                `${lastValue3}`,
                            );
                            cy.get(cesc("#c2.p1.n1")).should(
                                "have.text",
                                `${lastValue1}`,
                            );
                            cy.get(cesc("#c2.n2")).should(
                                "have.text",
                                `${lastValue2}`,
                            );
                            cy.get(cesc("#c2.p2.n1")).should(
                                "have.text",
                                `${lastValue3}`,
                            );
                        });
                });
            },
        );

        knownFailure(
            "#2934",
            "a copied 3D point's xs shows two entries (CORE-REQUESTS row 90)",
            "animate propIndex, array notation",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `

  <p name="p1"><point name="A">(1, 2, 3)</point></p>
    
  <p>Component to animate: <mathInput prefill="1" name="ind" /></p>

  <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$A.xs[$ind]' animationInterval='100' />

  <booleanInput name="b" />

  <p name="p2"><point extend="$A" name="A2" /></p>

  <p><math extend="$A.x3" name="x3" /></p>
    <p name="A_xs">$A.xs</p><p name="A2_xs">$A2.xs</p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                        },
                        "*",
                    );
                });

                cy.get("#p1").should("have.text", "(1,2,3)");
                cy.get("#p2").should("have.text", "(1,2,3)");

                cy.window().then(() => {
                    cy.get("#x_value").should("have.text", "1");
                    cy.get("#A_xs").should(
                        "have.text",
                        [1, 2, 3].map(shown).join(", "),
                    );
                    cy.get("#A2_xs").should(
                        "have.text",
                        [1, 2, 3].map(shown).join(", "),
                    );
                    cy.get("#x_index").should("have.text", "1");
                    cy.get("#x_on").should("have.text", "false");
                });

                cy.get("#b").click();
                cy.get("#p1").should("have.text", "(2,2,3)");
                cy.get("#p2").should("have.text", "(2,2,3)");
                cy.get("#p1").should("have.text", "(3,2,3)");
                cy.get("#p2").should("have.text", "(3,2,3)");
                cy.get("#p1").should("have.text", "(4,2,3)");
                cy.get("#p2").should("have.text", "(4,2,3)");
                cy.get("#p1").should("have.text", "(5,2,3)");
                cy.get("#p2").should("have.text", "(5,2,3)");

                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                let lastValue1;

                cy.window().then(() => {
                    cy.get("#x_value")
                        .invoke("text")
                        .then((text) => {
                            lastValue1 = readShown(text);
                            expect(lastValue1 === 5 || lastValue1 === 6).be
                                .true;

                            cy.get("#A_xs").should(
                                "have.text",
                                [lastValue1, 2, 3].map(shown).join(", "),
                            );
                            cy.get("#A2_xs").should(
                                "have.text",
                                [lastValue1, 2, 3].map(shown).join(", "),
                            );
                            cy.get("#x_index").should(
                                "have.text",
                                shown(lastValue1),
                            );
                            cy.get("#x_on").should("have.text", "false");

                            cy.get("#p1").should(
                                "have.text",
                                `(${lastValue1},2,3)`,
                            );
                            cy.get("#p2").should(
                                "have.text",
                                `(${lastValue1},2,3)`,
                            );
                        });
                });

                cy.log("Animate index 2");

                cy.get("#ind" + " textarea").type("{end}{backspace}2{enter}", {
                    force: true,
                });

                cy.get("#b")
                    .click()
                    .then(() => {
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},3,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},3,3)`,
                        );
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},4,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},4,3)`,
                        );
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},5,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},5,3)`,
                        );
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},6,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},6,3)`,
                        );
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},7,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},7,3)`,
                        );
                    });

                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                let lastValue2;

                cy.window().then(() => {
                    cy.get("#x_value")
                        .invoke("text")
                        .then((text) => {
                            lastValue2 = readShown(text);
                            expect(lastValue2 === 7 || lastValue2 === 8).be
                                .true;

                            cy.get("#A_xs").should(
                                "have.text",
                                [lastValue1, lastValue2, 3]
                                    .map(shown)
                                    .join(", "),
                            );
                            cy.get("#A2_xs").should(
                                "have.text",
                                [lastValue1, lastValue2, 3]
                                    .map(shown)
                                    .join(", "),
                            );
                            cy.get("#x_index").should(
                                "have.text",
                                shown(lastValue2),
                            );
                            cy.get("#x_on").should("have.text", "false");

                            cy.get("#p1").should(
                                "have.text",
                                `(${lastValue1},${lastValue2},3)`,
                            );
                            cy.get("#p2").should(
                                "have.text",
                                `(${lastValue1},${lastValue2},3)`,
                            );
                        });
                });

                cy.log("Switch to animate index 3 while animating");

                cy.get("#b")
                    .click()
                    .then(() => {
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},9,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},9,3)`,
                        );
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},10,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},10,3)`,
                        );
                        cy.get("#p1").should(
                            "have.text",
                            `(${lastValue1},1,3)`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `(${lastValue1},1,3)`,
                        );
                    });

                cy.get("#ind" + " textarea").type("{end}{backspace}3{enter}", {
                    force: true,
                });

                cy.get("#x3").should("have.text", "4");
                cy.get("#x3").should("have.text", "5");
                cy.get("#x3").should("have.text", "6");
                cy.get("#x3").should("have.text", "7");

                cy.get("#b").click();

                cy.get("#x_on").should("have.text", "false");

                let lastValue3;

                cy.window().then(() => {
                    cy.get("#x_value")
                        .invoke("text")
                        .then((text) => {
                            lastValue3 = readShown(text);
                            expect(lastValue3 === 7 || lastValue3 === 8).be
                                .true;
                            lastValue2 = readShown(
                                Cypress.$("#A_xs").text().split(", ")[1],
                            );
                            expect(lastValue2 === 1 || lastValue2 === 2).be
                                .true;

                            cy.get("#A_xs").should(
                                "have.text",
                                [lastValue1, lastValue2, lastValue3]
                                    .map(shown)
                                    .join(", "),
                            );
                            cy.get("#A2_xs").should(
                                "have.text",
                                [lastValue1, lastValue2, lastValue3]
                                    .map(shown)
                                    .join(", "),
                            );

                            cy.get("#x_index").should(
                                "have.text",
                                shown(lastValue3),
                            );
                            cy.get("#x_on").should("have.text", "false");

                            cy.get("#p1").should(
                                "have.text",
                                `(${lastValue1},${lastValue2},${lastValue3})`,
                            );
                            cy.get("#p2").should(
                                "have.text",
                                `(${lastValue1},${lastValue2},${lastValue3})`,
                            );
                        });
                });
            },
        );

        it("animate property of property", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `

  <graph>
    <polygon vertices="(1,7) (2,5) (3,9)" name="pg" />
  </graph>

  <p name="p1"><numberList name="nl">$pg.vertices[1].x $pg.vertices[2].x $pg.vertices[3].x</numberList></p>
    
  <p>Component to animate: <mathInput prefill="1" name="ind" /></p>

  <animateFromSequence name="x" animationMode='increase' animationOn='$b' target='$pg.vertices[$ind].x' animationInterval='100' />

  <booleanInput name="b" />

  <p name="p2"><numberList extend="$nl" name="nl2" /></p>

  <p><number extend="$nl[3]" name="n3" /></p>
    <p name="x_value">$x.value</p><p name="x_index">$x.selectedIndex</p><p name="x_on">$x.animationOn</p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#p1").should("have.text", "1, 2, 3");
            cy.get("#p2").should("have.text", "1, 2, 3");

            cy.window().then(() => {
                cy.get("#x_value").should("have.text", "1");
                cy.get("#p1").should(
                    "have.text",
                    [1, 2, 3].map(shown).join(", "),
                );
                cy.get("#p2").should(
                    "have.text",
                    [1, 2, 3].map(shown).join(", "),
                );
                cy.get("#x_index").should("have.text", "1");
                cy.get("#x_on").should("have.text", "false");
            });

            cy.get("#b").click();
            cy.get("#p1").should("have.text", "2, 2, 3");
            cy.get("#p2").should("have.text", "2, 2, 3");
            cy.get("#p1").should("have.text", "3, 2, 3");
            cy.get("#p2").should("have.text", "3, 2, 3");
            cy.get("#p1").should("have.text", "4, 2, 3");
            cy.get("#p2").should("have.text", "4, 2, 3");
            cy.get("#p1").should("have.text", "5, 2, 3");
            cy.get("#p2").should("have.text", "5, 2, 3");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            let lastValue1;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue1 = readShown(text);
                        expect(lastValue1 === 5 || lastValue1 === 6).be.true;

                        cy.get("#p1").should(
                            "have.text",
                            [lastValue1, 2, 3].map(shown).join(", "),
                        );
                        cy.get("#p2").should(
                            "have.text",
                            [lastValue1, 2, 3].map(shown).join(", "),
                        );
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue1),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#p1").should(
                            "have.text",
                            `${lastValue1}, 2, 3`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `${lastValue1}, 2, 3`,
                        );
                    });
            });

            cy.log("Animate index 2");

            cy.get("#ind" + " textarea").type("{end}{backspace}2{enter}", {
                force: true,
            });

            cy.get("#b")
                .click()
                .then(() => {
                    cy.get("#p1").should("have.text", `${lastValue1}, 3, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 3, 3`);
                    cy.get("#p1").should("have.text", `${lastValue1}, 4, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 4, 3`);
                    cy.get("#p1").should("have.text", `${lastValue1}, 5, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 5, 3`);
                    cy.get("#p1").should("have.text", `${lastValue1}, 6, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 6, 3`);
                    cy.get("#p1").should("have.text", `${lastValue1}, 7, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 7, 3`);
                });

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            let lastValue2;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue2 = readShown(text);
                        expect(lastValue2 === 7 || lastValue2 === 8).be.true;

                        cy.get("#p1").should(
                            "have.text",
                            [lastValue1, lastValue2, 3].map(shown).join(", "),
                        );
                        cy.get("#p2").should(
                            "have.text",
                            [lastValue1, lastValue2, 3].map(shown).join(", "),
                        );
                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue2),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#p1").should(
                            "have.text",
                            `${lastValue1}, ${lastValue2}, 3`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `${lastValue1}, ${lastValue2}, 3`,
                        );
                    });
            });

            cy.log("Switch to animate index 3 while animating");

            cy.get("#b")
                .click()
                .then(() => {
                    cy.get("#p1").should("have.text", `${lastValue1}, 9, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 9, 3`);
                    cy.get("#p1").should("have.text", `${lastValue1}, 10, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 10, 3`);
                    cy.get("#p1").should("have.text", `${lastValue1}, 1, 3`);
                    cy.get("#p2").should("have.text", `${lastValue1}, 1, 3`);
                });

            cy.get("#ind" + " textarea").type("{end}{backspace}3{enter}", {
                force: true,
            });

            cy.get(cesc("#nl2:3")).should("have.text", "4");
            cy.get(cesc("#nl2:3")).should("have.text", "5");
            cy.get(cesc("#nl2:3")).should("have.text", "6");
            cy.get(cesc("#nl2:3")).should("have.text", "7");

            cy.get("#b").click();

            cy.get("#x_on").should("have.text", "false");

            let lastValue3;

            cy.window().then(() => {
                cy.get("#x_value")
                    .invoke("text")
                    .then((text) => {
                        lastValue3 = readShown(text);
                        expect(lastValue3 === 7 || lastValue3 === 8).be.true;
                        lastValue2 = readShown(
                            Cypress.$("#p1").text().split(", ")[1],
                        );
                        expect(lastValue2 === 1 || lastValue2 === 2).be.true;

                        cy.get("#p1").should(
                            "have.text",
                            [lastValue1, lastValue2, lastValue3]
                                .map(shown)
                                .join(", "),
                        );
                        cy.get("#p2").should(
                            "have.text",
                            [lastValue1, lastValue2, lastValue3]
                                .map(shown)
                                .join(", "),
                        );

                        cy.get("#x_index").should(
                            "have.text",
                            shown(lastValue3),
                        );
                        cy.get("#x_on").should("have.text", "false");

                        cy.get("#p1").should(
                            "have.text",
                            `${lastValue1}, ${lastValue2}, ${lastValue3}`,
                        );
                        cy.get("#p2").should(
                            "have.text",
                            `${lastValue1}, ${lastValue2}, ${lastValue3}`,
                        );
                    });
            });
        });

        knownFailure(
            "#2934",
            "invalid targets are errors with the cells core's messages, where the original expects 3 warnings (CORE-REQUESTS row 91)",
            "animate warnings with invalid targets",
            () => {
                cy.window().then(async (win) => {
                    win.postMessage(
                        {
                            usePrototype: true,
                            doenetML: `
  <number name="n">1</number>
  <p name="p">1</p>
  <line name="l" through="(1,2) (3,4)" />
  <animateFromSequence target='$n.invalid' animationOn="true" />
  <animateFromSequence target='$p' animationOn="true" />
  <animateFromSequence target='$l.points[1].bad' animationOn="true" />
  <booleanInput name="bi"><shortDescription>check core</shortDescription></booleanInput><boolean extend="$bi" name="b" />
  `,
                        },
                        "*",
                    );
                });

                cy.log("make sure core has responded");
                cy.get("#b").should("have.text", "false");
                cy.get("#bi").click();
                cy.get("#b").should("have.text", "true");

                cy.window().then(async (win) => {
                    let diagnosticsByType = getDiagnosticsByType(
                        win.returnDiagnostics1(),
                    );

                    expect(diagnosticsByType.errors.length).eq(0);
                    expect(diagnosticsByType.warnings.length).eq(3);

                    expect(diagnosticsByType.warnings[0].message).contain(
                        'Invalid target for `<animateFromSequence>`: cannot find a state variable named "invalid" on a `<number>`',
                    );
                    expect(
                        diagnosticsByType.warnings[0].position.start.line,
                    ).eq(5);
                    expect(
                        diagnosticsByType.warnings[0].position.start.column,
                    ).eq(3);
                    expect(diagnosticsByType.warnings[0].position.end.line).eq(
                        5,
                    );
                    expect(
                        diagnosticsByType.warnings[0].position.end.column,
                    ).eq(65);

                    expect(diagnosticsByType.warnings[1].message).contain(
                        'Invalid target for `<animateFromSequence>`: cannot find a state variable named "value" on a `<p>`',
                    );
                    expect(
                        diagnosticsByType.warnings[1].position.start.line,
                    ).eq(6);
                    expect(
                        diagnosticsByType.warnings[1].position.start.column,
                    ).eq(3);
                    expect(diagnosticsByType.warnings[1].position.end.line).eq(
                        6,
                    );
                    expect(
                        diagnosticsByType.warnings[1].position.end.column,
                    ).eq(57);

                    expect(diagnosticsByType.warnings[2].message).contain(
                        "Invalid target for `<animateFromSequence>`: cannot find target",
                    );
                    expect(
                        diagnosticsByType.warnings[2].position.start.line,
                    ).eq(7);
                    expect(
                        diagnosticsByType.warnings[2].position.start.column,
                    ).eq(3);
                    expect(diagnosticsByType.warnings[2].position.end.line).eq(
                        7,
                    );
                    expect(
                        diagnosticsByType.warnings[2].position.end.column,
                    ).eq(71);
                });
            },
        );

        it("animation stops when triggered by its own variable", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
  <number name="t">1</number>
  <animateFromSequence name="timeAnimation" target="$t" from="1" to="100" 
  animationMode="increase once" animationInterval='100'/>

  <updateValue name="start" target="$timeAnimation.animationOn"
   newValue="true" type="boolean" ><label>Start</label></updateValue>

  <updateValue triggerWhen="$t > 2" target="$timeAnimation.animationOn"
   newValue="false" type="boolean" />

  <boolean name="isOn" extend="$timeAnimation.animationOn" />


  `,
                    },
                    "*",
                );
            });

            cy.get("#isOn").should("have.text", "false");
            cy.get("#start").click();

            cy.get("#isOn").should("have.text", "true");
            cy.get("#t").should("have.text", "1");
            cy.get("#t").should("have.text", "2");
            cy.get("#t").should("have.text", "3");
            cy.get("#isOn").should("have.text", "false");

            cy.wait(500);

            cy.get("#t").should("have.text", "3");
            cy.get("#isOn").should("have.text", "false");
        });

        it("animate number adapted to math", () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `

  <p>value: <math name="a"><number>1</number></math></p>

  <animateFromSequence name="x" animationMode='increase once' animationOn='$b' target='$a' from="1" to="3" animationInterval='100' />

  <booleanInput name="b" />
  
  <p>copy: <number extend="$a" name="a2" /></p>

  `,
                    },
                    "*",
                );
            });

            cy.get("#a").should("have.text", "1");
            cy.get("#a2").should("have.text", "1");

            cy.get("#b").click();
            cy.get("#a").should("have.text", "2");
            cy.get("#a2").should("have.text", "2");
            cy.get("#a").should("have.text", "3");
            cy.get("#a2").should("have.text", "3");
        });
    },
);

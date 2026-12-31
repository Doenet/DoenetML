/**
 * `tagSpecific/updatevalue.cy.js`, ported whole to the prototype viewer on the cells
 * core (#2934): the same cases, each load sent to the prototype. Elements are
 * found by author name (#3352). A case that fails for a recorded reason is a
 * known failure naming its issue (`knownFailure` in `./prototype.js`).
 *
 * Not ported: "update value set to ignore read only flag", skipped in the
 * original, which reloads with host flags (family 7).
 */
import { knownFailure, loadPrototype } from "./prototype";
import me from "math-expressions";

describe("Prototype UpdateValue Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("action buttons are no taller than an inline check-work button", () => {
        // The callAction targets a sampleRandomNumbers, which has
        // `resample`: the cells core refuses a callAction whose target has
        // no such action (a <number>), which DoenetViewer draws anyway.
        // That difference is a CORE-REQUESTS row; this case is about the
        // buttons' height.
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <number name="m">1</number>
    <p><sampleRandomNumbers name="srn" numSamples="1" from="1" to="9" /></p>
    <p name="pButtons">District 1
      <updateValue name="uv" target="$m" newValue="$m+1"><label>Set district 1</label></updateValue>
      <callAction name="ca" target="$srn" actionName="resample"><label>Call</label></callAction>
      <triggerSet name="ts"><label>Trigger</label><updateValue target="$m" newValue="$m+1" /></triggerSet>
    </p>
    <p>x: <answer inline><mathInput name="mi" />x</answer></p>
    `,
                },
                "*",
            );
        });

        cy.get("#m").should("have.text", "1");

        cy.get("#mi_button").then((checkWork) => {
            const checkWorkHeight = checkWork[0].getBoundingClientRect().height;

            for (const id of ["uv", "ca", "ts"]) {
                cy.get(`#${id}`)
                    .should("have.css", "margin-top", "0px")
                    .and("have.css", "margin-bottom", "0px");
                cy.get(`#${id}_button`).should((button) => {
                    expect(
                        button[0].getBoundingClientRect().height,
                    ).to.be.at.most(checkWorkHeight);
                });
            }

            // The buttons leave the line they sit in no taller than a
            // check-work button would
            cy.get("#pButtons").should((p) => {
                expect(p[0].getBoundingClientRect().height).to.be.at.most(
                    checkWorkHeight,
                );
            });
        });

        // With no vertical padding, a focus ring drawn inside the button
        // would cross its label, so it must be drawn outside it
        cy.get("#uv_button").focus();
        cy.get("#uv_button").should((button) => {
            const style = window.getComputedStyle(button[0]);
            expect(style.outlineStyle).not.to.eq("none");
            expect(parseFloat(style.outlineOffset)).to.be.at.least(0);
        });
    });

    knownFailure(
        "#3346",
        "one click on a label over a shape runs the action twice: the cells core runs a chained action once per click, not once per gesture",
        "a click on a label over a rectangle runs an action listing both once",
        () => {
            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <graph name="g">
      <rectangle name="r" vertices="(0,0) (4,2)" filled />
      <text name="t" anchor="(2,1)">label</text>
    </graph>
    <p>Count: <number name="n">0</number></p>
    <updateValue triggerWhenObjectsClicked="$r $t" target="$n" newValue="$n+1" hide />
    <p><updateValue name="done" target="$m" newValue="$m+1"><label>Done</label></updateValue> <number name="m">0</number></p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#g").contains("label");
            cy.get("#g").then(($el) => {
                const rect = $el[0].getBoundingClientRect();
                // (2,1) in the default [-10, 10] bounding box
                cy.wrap($el).click(
                    (12 / 20) * rect.width,
                    (9 / 20) * rect.height,
                    {
                        force: true,
                    },
                );
            });
            cy.get("#n").should("have.text", "1");

            // Actions run in order, so once the button's has run, the click's
            // have all run too
            cy.get("#done_button").click();
            cy.get("#m").should("have.text", "1");
            cy.get("#n").should("have.text", "1");
        },
    );

    knownFailure(
        "#3346",
        "a curve sends no curveClicked, and the cells core runs a chained action once per click, not once per gesture",
        "a click on a label over a curve runs an action listing both once",
        () => {
            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <graph name="g">
      <curve name="c"><function>x-1</function></curve>
      <text name="t" anchor="(2,1)">label</text>
    </graph>
    <p>Count: <number name="n">0</number></p>
    <updateValue triggerWhenObjectsClicked="$c $t" target="$n" newValue="$n+1" hide />
    <p>Curve clicks: <number name="k">0</number></p>
    <updateValue triggerWhenObjectsClicked="$c" target="$k" newValue="$k+1" hide />
    <p><updateValue name="done" target="$m" newValue="$m+1"><label>Done</label></updateValue> <number name="m">0</number></p>
    `,
                    },
                    "*",
                );
            });

            cy.get("#g").contains("label");
            cy.get("#g").then(($el) => {
                const rect = $el[0].getBoundingClientRect();
                // (2,1) in the default [-10, 10] bounding box
                cy.wrap($el).click(
                    (12 / 20) * rect.width,
                    (9 / 20) * rect.height,
                    {
                        force: true,
                    },
                );
            });
            cy.get("#k").should("have.text", "1");
            cy.get("#n").should("have.text", "1");

            // Actions run in order, so once the button's has run, the click's
            // have all run too
            cy.get("#done_button").click();
            cy.get("#m").should("have.text", "1");
            cy.get("#k").should("have.text", "1");
            cy.get("#n").should("have.text", "1");
        },
    );

    it("a button placed in a graph is clicked by a press and moved by a drag (#3347)", () => {
        loadPrototype(`
    <number name="n">0</number>
    <graph name="g">
        <updateValue name="uv" anchor="(0,0)" target="$n" newValue="$n+1" type="number">
            <label>add</label>
        </updateValue>
    </graph>
    <p name="p">n: $n</p>
    `);
        const button = () => cy.get("#g button");
        button().should("be.visible");

        button().click();
        cy.get("#p").should("have.text", "n: 1");

        cy.get("#g").then(($g) => {
            const perUnit = $g[0].clientWidth / 20;
            button().then(($b) => {
                const start = $b[0].getBoundingClientRect();
                const x0 = start.left + start.width / 2;
                const y0 = start.top + start.height / 2;
                const pointer = (dx, dy, buttons) => ({
                    pointerId: 1,
                    pointerType: "mouse",
                    isPrimary: true,
                    button: 0,
                    buttons,
                    clientX: x0 + dx,
                    clientY: y0 + dy,
                    force: true,
                });
                cy.wrap($b).trigger("pointerdown", pointer(0, 0, 1));
                for (const t of [0, 0.5, 1]) {
                    cy.wait(50);
                    cy.get("#g").trigger(
                        "pointermove",
                        pointer(t * 4 * perUnit, t * -3 * perUnit, 1),
                    );
                }
                cy.wait(50);
                cy.document().trigger(
                    "pointerup",
                    pointer(4 * perUnit, -3 * perUnit, 0),
                );
                cy.wrap($b).trigger(
                    "click",
                    pointer(4 * perUnit, -3 * perUnit, 0),
                );

                cy.log("Moved, and kept where it was dragged to");
                cy.wait(300);
                button().should(($moved) => {
                    const end = $moved[0].getBoundingClientRect();
                    expect(end.left - start.left).to.be.closeTo(4 * perUnit, 3);
                    expect(end.top - start.top).to.be.closeTo(-3 * perUnit, 3);
                });
            });
        });
        cy.log("A drag is not a click");
        cy.get("#p").should("have.text", "n: 1");

        button().click();
        cy.get("#p").should("have.text", "n: 2");
    });
});

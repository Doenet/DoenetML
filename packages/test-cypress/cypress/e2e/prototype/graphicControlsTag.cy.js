/**
 * `tagSpecific/graphicControls.cy.js`, ported whole to the prototype viewer
 * on the cells core (#2934): the same cases, each load sent to the prototype.
 * Its prefigure cases load the prototype too, which has no prefigure graph
 * renderer yet. A case that fails for a recorded reason is a known failure
 * naming its issue (`knownFailure` in `./prototype.js`).
 */
import { knownFailure } from "./prototype";
import {
    installMockPrefigureModule,
    installPrefigureBuildIntercept,
    visitWithMockPrefigureModule,
} from "../../support/prefigure";

describe(
    "Prototype graph controls renderer-agnostic behavior @group4",
    { tags: ["@group4"] },
    () => {
        function postDoenetML(doenetML) {
            cy.window().then((win) => {
                win.postMessage({ usePrototype: true, doenetML }, "*");
            });
        }

        function keyboardStepRangeRight(selector) {
            cy.get(selector).trigger("keydown", {
                key: "ArrowRight",
                code: "ArrowRight",
                force: true,
            });
            cy.get(selector).then(($slider) => {
                const slider = $slider[0];
                slider.stepUp();
                slider.dispatchEvent(new Event("input", { bubbles: true }));
            });
        }

        function loadGraphTest(doenetML, options = {}) {
            const { prefigure = false, viewport = null } = options;

            cy.clearIndexedDB();

            if (Array.isArray(viewport) && viewport.length === 2) {
                cy.viewport(viewport[0], viewport[1]);
            }

            if (prefigure) {
                // These tests only check that graph controls behave the same
                // next to a prefigure graph; they never inspect the rendered
                // diagram. So stub every prefigure dependency: a local ES
                // module stands in for the CDN runtime, the build service is
                // intercepted, and `visitWithMockPrefigureModule` also serves
                // an empty diagcess bundle. Otherwise the page downloads the
                // real runtime and its pyodide wheels and initializes pyodide
                // on the main thread, which can starve the main thread long
                // enough for control interactions to time out.
                const modulePath = installMockPrefigureModule();
                installPrefigureBuildIntercept();
                visitWithMockPrefigureModule(modulePath);
            } else {
                cy.visit("/");
            }

            postDoenetML(doenetML);
            cy.get("#ready").should("have.text", "ready");
        }

        function escapeRegExp(value) {
            return value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
        }

        function expandControlCardIfCollapsed(headingText, graphName = "g") {
            const exactHeadingPattern = new RegExp(
                `^\\s*${escapeRegExp(headingText)}\\s*$`,
            );

            cy.contains(`#${graphName}-controls h3`, exactHeadingPattern)
                .find("button[aria-expanded]")
                .then(($button) => {
                    if ($button.attr("aria-expanded") === "false") {
                        cy.wrap($button).click();
                    }
                });
        }

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "supports addControls modes on default graph renderer",
            () => {
                loadGraphTest(
                    `
<text name="ready">ready</text>
<graph name="gAll" addControls="all" controlsPosition="left" width="640px">
  <point name="P" labelIsName>(3,4)</point>
</graph>
<graph name="gSliders" addControls="slidersOnly" controlsPosition="left" width="640px">
  <point name="Q" labelIsName>(3,4)</point>
</graph>
<graph name="gInputs" addControls="inputsOnly" controlsPosition="left" width="640px">
  <point name="R" labelIsName>(3,4)</point>
</graph>
<graph name="gNone" addControls="none" controlsPosition="left" width="640px">
  <point name="S" labelIsName>(3,4)</point>
</graph>
<graph name="gNoEligible" addControls="all" controlsPosition="left" width="640px">
  <point name="T" labelIsName draggable="false">(3,4)</point>
</graph>
`,
                    { viewport: [1400, 900] },
                );

                cy.get("#gAll-controls").within(() => {
                    cy.get('input[type="range"]').should("have.length", 2);
                    cy.get('input[type="text"]').should("have.length", 2);
                });
                cy.get('[id^="gAll-controls_control_"][id$="-points"]').should(
                    "exist",
                );

                cy.get("#gSliders-controls").within(() => {
                    cy.get('input[type="range"]').should("have.length", 2);
                    cy.get('input[type="text"]').should("have.length", 0);
                });

                cy.get("#gInputs-controls").within(() => {
                    cy.get('input[type="range"]').should("have.length", 0);
                    cy.get('input[type="text"]').should("have.length", 1);
                });

                cy.get("#gNone-controls").should("not.exist");
                cy.get("#gNoEligible-controls").should("not.exist");

                cy.get("#gNone").should(($graph) => {
                    expect(
                        $graph[0].getBoundingClientRect().width,
                    ).to.be.greaterThan(500);
                });

                cy.get("#gNoEligible").should(($graph) => {
                    expect(
                        $graph[0].getBoundingClientRect().width,
                    ).to.be.greaterThan(500);
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "collapses long control lists with first two cards expanded by default",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly" controlsPosition="left" width="640px">
  <point name="A" labelIsName>(1,1)</point>
  <point name="B" labelIsName>(2,2)</point>
  <point name="C" labelIsName>(3,3)</point>
  <point name="D" labelIsName>(4,4)</point>
  <point name="E" labelIsName>(5,5)</point>
  <point name="F" labelIsName>(6,6)</point>
  <point name="G" labelIsName>(7,7)</point>
</graph>
`);

                cy.get("#g-controls h3 button[aria-expanded]").should(
                    "have.length",
                    7,
                );
                cy.get("#g-controls h3 button[aria-expanded]")
                    .eq(0)
                    .should("have.attr", "aria-expanded", "true");
                cy.get("#g-controls h3 button[aria-expanded]")
                    .eq(1)
                    .should("have.attr", "aria-expanded", "true");
                cy.get("#g-controls h3 button[aria-expanded]")
                    .eq(2)
                    .should("have.attr", "aria-expanded", "false");

                cy.get('[aria-label="x coordinate for A"]').should("exist");
                cy.get('[aria-label="x coordinate for C"]').should("not.exist");

                cy.contains("#g-controls h3", "C")
                    .find("button[aria-expanded]")
                    .should("have.attr", "aria-expanded", "false")
                    .click()
                    .should("have.attr", "aria-expanded", "true");

                cy.get('[aria-label="x coordinate for C"]').should("exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "uses the same collapse defaults on prefigure renderer",
            () => {
                loadGraphTest(
                    `
<text name="ready">ready</text>
<graph name="g" renderer="prefigure" addControls="slidersOnly" controlsPosition="left">
  <point name="A" labelIsName>(1,1)</point>
  <point name="B" labelIsName>(2,2)</point>
  <point name="C" labelIsName>(3,3)</point>
  <point name="D" labelIsName>(4,4)</point>
  <point name="E" labelIsName>(5,5)</point>
  <point name="F" labelIsName>(6,6)</point>
  <point name="G" labelIsName>(7,7)</point>
</graph>
`,
                    { prefigure: true },
                );

                cy.get("#g-controls h3 button[aria-expanded]")
                    .eq(0)
                    .should("have.attr", "aria-expanded", "true");
                cy.get("#g-controls h3 button[aria-expanded]")
                    .eq(1)
                    .should("have.attr", "aria-expanded", "true");
                cy.get("#g-controls h3 button[aria-expanded]")
                    .eq(2)
                    .should("have.attr", "aria-expanded", "false");

                cy.get('[aria-label="x coordinate for C"]').should("not.exist");

                cy.contains("#g-controls h3", "C")
                    .find("button[aria-expanded]")
                    .click();

                cy.get('[aria-label="x coordinate for C"]').should("exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "updates from sliders and inline inputs on default graph renderer",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all">
  <point name="P" labelIsName>(3,4)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
`);

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerdown",
                );
                cy.get('[aria-label="x coordinate for P"]')
                    .invoke("val", "5")
                    .trigger("input");
                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerup",
                );

                cy.get("#Px").scrollIntoView().should("have.text", "5");
                cy.get('input[aria-label="x value input for P"]').should(
                    "have.value",
                    "5",
                );

                cy.get('input[aria-label="x value input for P"]')
                    .clear()
                    .type("8{enter}");

                cy.get("#Px").scrollIntoView().should("have.text", "8");
                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "8",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "validates inputsOnly controls on default graph renderer",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="inputsOnly">
  <point name="P" labelIsName>(3,4)</point>
  <point name="Q" labelIsName addControls="xOnly">(1,2)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
<p>Qx: <number name="Qx">$Q.x</number></p>
<p>Qy: <number name="Qy">$Q.y</number></p>
`);

                cy.get('#g-controls input[type="range"]').should(
                    "have.length",
                    0,
                );
                cy.get('[aria-label="coordinates for P"]').should(
                    "have.value",
                    "(3,4)",
                );
                cy.get('[aria-label="x input for Q"]').should(
                    "have.value",
                    "1",
                );

                cy.get('[aria-label="coordinates for P"]')
                    .clear()
                    .type("(6,7){enter}");
                cy.get("#Px").scrollIntoView().should("have.text", "6");
                cy.get("#Py").scrollIntoView().should("have.text", "7");

                cy.get('[aria-label="coordinates for P"]')
                    .clear()
                    .type("not-a-pair{enter}");
                cy.get('[aria-label="coordinates for P"]').should(
                    "have.attr",
                    "aria-invalid",
                    "true",
                );
                cy.get("#Px").scrollIntoView().should("have.text", "6");
                cy.get("#Py").scrollIntoView().should("have.text", "7");

                cy.get('[aria-label="x input for Q"]')
                    .clear()
                    .type("2+3{enter}");
                cy.get("#Qx").scrollIntoView().should("have.text", "5");
                cy.get("#Qy").scrollIntoView().should("have.text", "2");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "propagates avoidScientificNotation to controls input formatting",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="inputsOnly">
  <point name="A" labelIsName addControls="xOnly">(0.000000000007, 1)</point>
  <point name="B" labelIsName addControls="xOnly" avoidScientificNotation>(0.000000000007, 1)</point>
</graph>
`);

                cy.get('[aria-label="x input for A"]')
                    .invoke("val")
                    .should("match", /10\^\(-12\)/);
                cy.get('[aria-label="x input for B"]').should(
                    "have.value",
                    "0.000000000007",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "applies controlsPosition fallback on default graph renderer",
            () => {
                loadGraphTest(
                    `
<text name="ready">ready</text>
<graph name="gLeft" addControls controlsPosition="left" width="640px">
  <point name="P" labelIsName>(2,3)</point>
</graph>
<graph name="gRight" addControls controlsPosition="right" width="640px">
  <point name="Q" labelIsName>(2,3)</point>
</graph>
`,
                    { viewport: [1400, 900] },
                );

                cy.get("#gLeft-description > div").should(
                    "have.css",
                    "flex-direction",
                    "row",
                );
                cy.get("#gRight-description > div").should(
                    "have.css",
                    "flex-direction",
                    "row",
                );

                cy.viewport(420, 900);

                cy.get("#gLeft-description > div").should(
                    "have.css",
                    "flex-direction",
                    "column",
                );
                cy.get("#gRight-description > div").should(
                    "have.css",
                    "flex-direction",
                    "column",
                );

                cy.get("#gLeft").parent().should("have.css", "order", "2");
                cy.get("#gRight").parent().should("have.css", "order", "1");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders and updates circle, regular polygon, rectangle, line segment, and vector controls",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <circle name="C" labelIsName center="(1,2)" radius="3" addControls="centerAndRadius" />
    <regularPolygon name="RP" labelIsName vertices="(1,0) (3,0)" numSides="5" addControls="centerAndRadius" />
    <rectangle name="R" labelIsName center="(0,0)" width="2" height="4" addControls="centerWidthAndHeight" />
  <lineSegment name="L" labelIsName endpoints="(0,0) (2,2)" addControls="endpoints" />
  <vector name="V" labelIsName tail="(0,0)" displacement="(2,3)" addControls="displacement" />
</graph>
<number name="CRadius" extend="$C.radius" />
<number name="RPRadius" extend="$RP.circumRadius" />
<number name="RWidth" extend="$R.width" />
<number name="LEndpoint1X" extend="$L.endpoint1.x" />
<number name="VHeadX" extend="$V.head.x" />
`);
                expandControlCardIfCollapsed("R");
                expandControlCardIfCollapsed("L");
                expandControlCardIfCollapsed("V");

                cy.get("#CRadius").scrollIntoView().should("have.text", "3");
                cy.get("#RPRadius")
                    .scrollIntoView()
                    .should("not.have.text", "NaN");
                cy.get("#RWidth").scrollIntoView().should("have.text", "2");
                cy.get("#LEndpoint1X")
                    .scrollIntoView()
                    .should("have.text", "0");
                cy.get("#VHeadX").scrollIntoView().should("have.text", "2");

                cy.get('[aria-label="center x coordinate for C"]').should(
                    "exist",
                );
                cy.get('[aria-label="radius for C"]').should("exist");
                cy.get('[aria-label="center x coordinate for RP"]').should(
                    "exist",
                );
                cy.get('[aria-label="radius for RP"]').should("exist");
                cy.get('[aria-label="center x coordinate for R"]').should(
                    "exist",
                );
                cy.get('[aria-label="width for R"]').should("exist");
                cy.get('[aria-label="height for R"]').should("exist");
                cy.get('[aria-label="endpoint 1 x coordinate for L"]').should(
                    "exist",
                );
                cy.get('[aria-label="endpoint 2 y coordinate for L"]').should(
                    "exist",
                );
                cy.get('[aria-label="displacement x for V"]').should("exist");
                cy.get('[aria-label="displacement y for V"]').should("exist");

                cy.get("#g-controls").should("exist");
                cy.get('[id^="g-controls_control_"][id$="-circles"]').should(
                    "exist",
                );
                cy.get(
                    '[id^="g-controls_control_"][id$="-regularPolygons"]',
                ).should("exist");
                cy.get('[id^="g-controls_control_"][id$="-rectangles"]').should(
                    "exist",
                );
                cy.get(
                    '[id^="g-controls_control_"][id$="-lineSegments"]',
                ).should("exist");
                cy.get('[id^="g-controls_control_"][id$="-vectors"]').should(
                    "exist",
                );
                cy.get('[id^="g-controls_control_"][id$="-points"]').should(
                    "not.exist",
                );

                cy.get('[aria-label="radius for C"]').trigger("pointerdown");
                cy.get('[aria-label="radius for C"]')
                    .invoke("val", "5")
                    .trigger("input");
                cy.get('[aria-label="radius for C"]').trigger("pointerup");
                cy.get("#CRadius").scrollIntoView().should("have.text", "5");
                cy.get('[aria-label="radius for C"]').should("have.value", "5");

                cy.get('[aria-label="radius input for C"]').clear().type("6");
                cy.get('[aria-label="radius input for C"]').blur();
                cy.get("#CRadius").scrollIntoView().should("have.text", "6");
                cy.get('[aria-label="radius for C"]').should("have.value", "6");

                cy.get('[aria-label="center x coordinate for RP"]').trigger(
                    "pointerdown",
                );
                cy.get('[aria-label="center x coordinate for RP"]')
                    .invoke("val", "3")
                    .trigger("input");
                cy.get('[aria-label="center x coordinate for RP"]').trigger(
                    "pointerup",
                );

                cy.get('[aria-label="radius input for RP"]').clear().type("4");
                cy.get('[aria-label="radius input for RP"]').blur();
                cy.get("#RPRadius").scrollIntoView().should("have.text", "4");

                cy.get('[aria-label="width input for R"]').clear().type("5");
                cy.get('[aria-label="width input for R"]').blur();
                cy.get("#RWidth").scrollIntoView().should("have.text", "5");

                cy.get('[aria-label="endpoint 1 x coordinate for L"]').trigger(
                    "pointerdown",
                    { pointerId: 1, buttons: 1 },
                );
                cy.get('[aria-label="endpoint 1 x coordinate for L"]')
                    .invoke("val", "4")
                    .trigger("input");
                cy.get('[aria-label="endpoint 1 x coordinate for L"]').trigger(
                    "pointerup",
                    { pointerId: 1, buttons: 0 },
                );
                cy.get("#LEndpoint1X")
                    .scrollIntoView()
                    .should("have.text", "4");
                cy.get('[aria-label="endpoint 1 x coordinate for L"]').should(
                    "have.value",
                    "4",
                );

                cy.get('[aria-label="displacement x for V"]').trigger(
                    "pointerdown",
                );
                cy.get('[aria-label="displacement x for V"]')
                    .invoke("val", "1")
                    .trigger("input");
                cy.get('[aria-label="displacement x for V"]').trigger(
                    "pointerup",
                );
                cy.get("#VHeadX").scrollIntoView().should("have.text", "1");
                cy.get('[aria-label="displacement x for V"]').should(
                    "have.value",
                    "1",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders regular polygon control modes and preserves fallback numbering",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<booleanInput name="middleDraggable" prefill="true" />
<graph name="g" addControls="all" controlsPosition="left">
  <regularPolygon center="(0,0)" circumRadius="2" numSides="5" addControls="center" />
  <regularPolygon draggable="$middleDraggable.value" center="(2,0)" circumRadius="3" numSides="5" addControls="centerAndRadius" />
  <regularPolygon center="(4,0)" circumRadius="4" numSides="5" addControls="radius" />
  <regularPolygon center="(6,0)" circumRadius="5" numSides="5" addControls="none" />
</graph>
`);
                expandControlCardIfCollapsed("Regular polygon 3");

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 1"]',
                ).should("exist");
                cy.get('[aria-label="radius for Regular polygon 1"]').should(
                    "not.exist",
                );

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 2"]',
                ).should("exist");
                cy.get('[aria-label="radius for Regular polygon 2"]').should(
                    "exist",
                );

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 3"]',
                ).should("not.exist");
                cy.get('[aria-label="radius for Regular polygon 3"]').should(
                    "exist",
                );

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 4"]',
                ).should("not.exist");
                cy.get('[aria-label="radius for Regular polygon 4"]').should(
                    "not.exist",
                );

                cy.get("#middleDraggable").click();
                expandControlCardIfCollapsed("Regular polygon 3");

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 2"]',
                ).should("not.exist");
                cy.get('[aria-label="radius for Regular polygon 2"]').should(
                    "not.exist",
                );
                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 3"]',
                ).should("not.exist");
                cy.get('[aria-label="radius for Regular polygon 3"]').should(
                    "exist",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "downgrades composite controls when center or size dragging is disabled",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<booleanInput name="allowCenter" prefill="true" />
<booleanInput name="allowSize" prefill="true" />
<graph name="g" addControls="all" controlsPosition="left">
  <regularPolygon
    center="(1,0)"
    circumRadius="2"
    numSides="6"
    addControls="centerAndRadius"
    draggable="$allowCenter.value"
    verticesDraggable="$allowSize.value"
  />
  <rectangle
    center="(4,0)"
    width="3"
    height="2"
    addControls="centerWidthAndHeight"
    draggable="$allowCenter.value"
    verticesDraggable="$allowSize.value"
  />
</graph>
`);

                // both draggable and verticesDraggable => full composite controls
                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 1"]',
                ).should("exist");
                cy.get('[aria-label="radius for Regular polygon 1"]').should(
                    "exist",
                );
                cy.get(
                    '[aria-label="center x coordinate for Rectangle 1"]',
                ).should("exist");
                cy.get('[aria-label="width for Rectangle 1"]').should("exist");
                cy.get('[aria-label="height for Rectangle 1"]').should("exist");

                // center dragging disabled => keep only size controls
                cy.get("#allowCenter").click();

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 1"]',
                ).should("not.exist");
                cy.get('[aria-label="radius for Regular polygon 1"]').should(
                    "exist",
                );
                cy.get(
                    '[aria-label="center x coordinate for Rectangle 1"]',
                ).should("not.exist");
                cy.get('[aria-label="width for Rectangle 1"]').should("exist");
                cy.get('[aria-label="height for Rectangle 1"]').should("exist");

                // enable center dragging, disable size dragging => keep only center controls
                cy.get("#allowCenter").click();
                cy.get("#allowSize").click();

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 1"]',
                ).should("exist");
                cy.get('[aria-label="radius for Regular polygon 1"]').should(
                    "not.exist",
                );
                cy.get(
                    '[aria-label="center x coordinate for Rectangle 1"]',
                ).should("exist");
                cy.get('[aria-label="width for Rectangle 1"]').should(
                    "not.exist",
                );
                cy.get('[aria-label="height for Rectangle 1"]').should(
                    "not.exist",
                );

                // both disabled => no controls
                cy.get("#allowCenter").click();

                cy.get(
                    '[aria-label="center x coordinate for Regular polygon 1"]',
                ).should("not.exist");
                cy.get('[aria-label="radius for Regular polygon 1"]').should(
                    "not.exist",
                );
                cy.get(
                    '[aria-label="center x coordinate for Rectangle 1"]',
                ).should("not.exist");
                cy.get('[aria-label="width for Rectangle 1"]').should(
                    "not.exist",
                );
                cy.get('[aria-label="height for Rectangle 1"]').should(
                    "not.exist",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders and updates polygon and triangle center controls",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <polygon name="PG" labelIsName vertices="(0,0) (4,0) (4,2) (0,2)" addControls="center" />
  <triangle name="TR" labelIsName vertices="(2,0) (4,0) (3,2)" addControls="center" />
</graph>
<number name="PGVertex1X">$PG.vertices[1].x</number>
<number name="TRVertex1X">$TR.vertices[1].x</number>
`);

                cy.get("#PGVertex1X").scrollIntoView().should("have.text", "0");
                cy.get("#TRVertex1X").scrollIntoView().should("have.text", "2");

                cy.get('[aria-label="x coordinate for center of PG"]').should(
                    "exist",
                );
                cy.get('[aria-label="x coordinate for center of TR"]').should(
                    "exist",
                );
                cy.get('[id^="g-controls_control_"][id$="-polygons"]').should(
                    "exist",
                );
                cy.get('[id^="g-controls_control_"][id$="-triangles"]').should(
                    "exist",
                );

                cy.get('[aria-label="x coordinate for center of PG"]').trigger(
                    "pointerdown",
                    { pointerId: 1, buttons: 1, force: true },
                );
                cy.get('[aria-label="x coordinate for center of PG"]')
                    .invoke("val", "5")
                    .trigger("input", { force: true });
                cy.get('[aria-label="x coordinate for center of PG"]').trigger(
                    "pointerup",
                    { pointerId: 1, force: true },
                );

                cy.get('[aria-label="center x input for TR"]')
                    .clear()
                    .type("6");
                cy.get('[aria-label="center x input for TR"]').blur();

                cy.get("#PGVertex1X").scrollIntoView().should("have.text", "3");
                cy.get("#TRVertex1X").scrollIntoView().should("have.text", "5");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders polygon and triangle center modes with stable fallback numbering",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<booleanInput name="middleDraggable" prefill="true" />
<graph name="g" addControls="all" controlsPosition="left">
  <polygon vertices="(0,0) (2,0) (2,2) (0,2)" addControls="center" />
  <polygon draggable="$middleDraggable.value" vertices="(3,0) (5,0) (5,2) (3,2)" addControls="center" />
  <polygon vertices="(6,0) (8,0) (8,2) (6,2)" addControls="none" />
  <triangle vertices="(0,3) (2,3) (1,5)" addControls="center" />
  <triangle draggable="$middleDraggable.value" vertices="(3,3) (5,3) (4,5)" addControls="center" />
  <triangle vertices="(6,3) (8,3) (7,5)" addControls="none" />
</graph>
`);
                expandControlCardIfCollapsed("Triangle 1");
                expandControlCardIfCollapsed("Triangle 2");

                cy.get(
                    '[aria-label="x coordinate for center of Polygon 1"]',
                ).should("exist");
                cy.get(
                    '[aria-label="x coordinate for center of Polygon 2"]',
                ).should("exist");
                cy.get(
                    '[aria-label="x coordinate for center of Polygon 3"]',
                ).should("not.exist");

                cy.get(
                    '[aria-label="x coordinate for center of Triangle 1"]',
                ).should("exist");
                cy.get(
                    '[aria-label="x coordinate for center of Triangle 2"]',
                ).should("exist");
                cy.get(
                    '[aria-label="x coordinate for center of Triangle 3"]',
                ).should("not.exist");

                cy.get("#middleDraggable").click();

                cy.get(
                    '[aria-label="x coordinate for center of Polygon 2"]',
                ).should("not.exist");
                cy.get(
                    '[aria-label="x coordinate for center of Triangle 2"]',
                ).should("not.exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "keeps polygon fallback numbering stable when polygon descendants are interleaved",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <triangle vertices="(0,3) (2,3) (1,5)" addControls="center" />
  <rectangle center="(0,0)" width="2" height="1" addControls="center" />
  <polygon vertices="(3,0) (5,0) (5,2) (3,2)" addControls="center" />
  <polygon vertices="(9,0) (11,0) (11,2) (9,2)" addControls="none" />
  <triangle vertices="(6,3) (8,3) (7,5)" addControls="center" />
  <polygon vertices="(6,0) (8,0) (8,2) (6,2)" addControls="center" />
</graph>
`);
                expandControlCardIfCollapsed("Polygon 1");
                expandControlCardIfCollapsed("Polygon 3");

                cy.get(
                    '[aria-label="x coordinate for center of Polygon 1"]',
                ).should("exist");
                cy.get(
                    '[aria-label="x coordinate for center of Polygon 2"]',
                ).should("not.exist");
                cy.get(
                    '[aria-label="x coordinate for center of Polygon 3"]',
                ).should("exist");
                cy.get(
                    '[aria-label="x coordinate for center of Polygon 4"]',
                ).should("not.exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders and updates rectangle center and dimensions controls",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <rectangle name="R" labelIsName center="(1,1)" width="2" height="4" addControls="centerWidthAndHeight" />
</graph>
<number name="RVertex1X">$R.vertices[1].x</number>
<number name="RWidth" extend="$R.width" />
<number name="RHeight" extend="$R.height" />
`);

                cy.get('[aria-label="center x coordinate for R"]').should(
                    "exist",
                );
                cy.get('[aria-label="width for R"]').should("exist");
                cy.get('[aria-label="height for R"]').should("exist");

                cy.get("#RVertex1X").scrollIntoView().should("have.text", "0");
                cy.get("#RWidth").scrollIntoView().should("have.text", "2");
                cy.get("#RHeight").scrollIntoView().should("have.text", "4");

                cy.get('[aria-label="center x coordinate for R"]').trigger(
                    "pointerdown",
                    { pointerId: 1, buttons: 1, force: true },
                );
                cy.get('[aria-label="center x coordinate for R"]')
                    .invoke("val", "3")
                    .trigger("input", { force: true });
                cy.get('[aria-label="center x coordinate for R"]').trigger(
                    "pointerup",
                    { pointerId: 1, force: true },
                );

                cy.get('[aria-label="width input for R"]').clear().type("6");
                cy.get('[aria-label="width input for R"]').blur();
                cy.get('[aria-label="height input for R"]').clear().type("5");
                cy.get('[aria-label="height input for R"]').blur();

                cy.get("#RVertex1X").scrollIntoView().should("have.text", "0");
                cy.get("#RWidth").scrollIntoView().should("have.text", "6");
                cy.get("#RHeight").scrollIntoView().should("have.text", "5");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders rectangle control modes and preserves fallback numbering",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<booleanInput name="middleDraggable" prefill="false" />
<booleanInput name="middleVerticesDraggable" prefill="false" />
<graph name="g" addControls="all" controlsPosition="left">
  <rectangle center="(0,0)" width="2" height="1" addControls="center" />
  <rectangle draggable="$middleDraggable.value" center="(3,0)" width="2" height="1" addControls="centerWidthAndHeight" />
    <rectangle verticesDraggable="$middleVerticesDraggable.value" center="(6,0)" width="2" height="1" addControls="widthAndHeight" />
  <rectangle center="(9,0)" width="2" height="1" addControls="none" />
</graph>
`);

                cy.get(
                    '[aria-label="center x coordinate for Rectangle 1"]',
                ).should("exist");
                cy.get('[aria-label="width for Rectangle 1"]').should(
                    "not.exist",
                );

                cy.get(
                    '[aria-label="center x coordinate for Rectangle 2"]',
                ).should("not.exist");
                cy.get('[aria-label="width for Rectangle 2"]').should(
                    "not.exist",
                );
                cy.get('[aria-label="height for Rectangle 2"]').should(
                    "not.exist",
                );

                cy.get(
                    '[aria-label="center x coordinate for Rectangle 3"]',
                ).should("not.exist");
                cy.get('[aria-label="width for Rectangle 3"]').should(
                    "not.exist",
                );
                cy.get('[aria-label="height for Rectangle 3"]').should(
                    "not.exist",
                );

                cy.get(
                    '[aria-label="center x coordinate for Rectangle 4"]',
                ).should("not.exist");
                cy.get('[aria-label="width for Rectangle 4"]').should(
                    "not.exist",
                );

                cy.get("#middleDraggable").click();
                cy.get("#middleVerticesDraggable").click();
                expandControlCardIfCollapsed("Rectangle 3");

                cy.get(
                    '[aria-label="center x coordinate for Rectangle 2"]',
                ).should("exist");
                cy.get('[aria-label="width for Rectangle 2"]').should("exist");
                cy.get('[aria-label="height for Rectangle 2"]').should("exist");
                cy.get(
                    '[aria-label="center x coordinate for Rectangle 3"]',
                ).should("not.exist");
                cy.get('[aria-label="width for Rectangle 3"]').should("exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "regular polygon radius slider dragged to zero and back recovers shape",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <regularPolygon name="RP" labelIsName vertices="(1,0) (3,0)" numSides="5" addControls="centerAndRadius" />
</graph>
<number name="RPRadius" extend="$RP.circumRadius" />
`);

                const radiusSlider = '[aria-label="radius for RP"]';
                const radiusInput = '[aria-label="radius input for RP"]';

                cy.get("#RPRadius")
                    .scrollIntoView()
                    .should("not.have.text", "NaN");

                cy.get(radiusSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(radiusSlider).invoke("val", "0").trigger("input", {
                    force: true,
                });
                cy.get(radiusSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#RPRadius").scrollIntoView().should("have.text", "0");
                cy.get(radiusInput).should("have.attr", "value", "0");
                cy.get(radiusSlider).should("have.attr", "aria-valuetext", "0");

                // Now drag back to a positive radius and verify the polygon recovers
                cy.get(radiusSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(radiusSlider).invoke("val", "3").trigger("input", {
                    force: true,
                });
                cy.get(radiusSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                // Radius should recover close to the target value. Known drift after
                // collapsing to near-zero is tracked in issue #1019.
                cy.get("#RPRadius")
                    .scrollIntoView()
                    .should(($el) => {
                        const radius = Number($el.text());
                        expect(Number.isFinite(radius)).to.equal(true);
                        expect(radius).to.be.closeTo(3, 0.5);
                    });
                cy.get(radiusInput)
                    .invoke("val")
                    .then((displayedValue) => {
                        cy.get(radiusSlider).should(
                            "have.attr",
                            "aria-valuetext",
                            String(displayedValue),
                        );
                    });

                cy.get(radiusSlider).invoke("val", "3").trigger("input", {
                    force: true,
                });
                cy.get(radiusSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#RPRadius").scrollIntoView().should("have.text", "3");
                cy.get(radiusInput).should("have.attr", "value", "3");
                cy.get(radiusSlider).should("have.attr", "aria-valuetext", "3");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders headOnly and tailOnly vector controls",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
  <vector name="Vh" labelIsName tail="(0,0)" head="(2,3)" addControls="headOnly" />
  <vector name="Vt" labelIsName tail="(1,1)" head="(3,4)" addControls="tailOnly" />
</graph>
<point name="VhHead" extend="$Vh.head" />
<number name="VhHeadX" extend="$VhHead.x" />
<point name="VtTail" extend="$Vt.tail" />
<number name="VtTailY" extend="$VtTail.y" />
`);

                cy.get("#ready").should("have.text", "ready");
                cy.get("#VhHeadX").scrollIntoView().should("have.text", "2");
                cy.get("#VtTailY").scrollIntoView().should("have.text", "1");

                // headOnly vector: head x and head y sliders present, no tail sliders
                cy.get('[aria-label="head x for Vh"]').should("exist");
                cy.get('[aria-label="head y for Vh"]').should("exist");
                cy.get('[aria-label="tail x for Vh"]').should("not.exist");
                cy.get('[aria-label="tail y for Vh"]').should("not.exist");

                // tailOnly vector: tail x and tail y sliders present, no head sliders
                cy.get('[aria-label="tail x for Vt"]').should("exist");
                cy.get('[aria-label="tail y for Vt"]').should("exist");
                cy.get('[aria-label="head x for Vt"]').should("not.exist");
                cy.get('[aria-label="head y for Vt"]').should("not.exist");

                // Interact with head x slider
                cy.get('[aria-label="head x for Vh"]').trigger("pointerdown");
                cy.get('[aria-label="head x for Vh"]')
                    .invoke("val", "5")
                    .trigger("input");
                cy.get('[aria-label="head x for Vh"]').trigger("pointerup");
                cy.get("#VhHeadX").scrollIntoView().should("have.text", "5");
                cy.get('[aria-label="head x for Vh"]').should(
                    "have.value",
                    "5",
                );

                // Interact with tail y slider
                cy.get('[aria-label="tail y for Vt"]').trigger("pointerdown");
                cy.get('[aria-label="tail y for Vt"]')
                    .invoke("val", "-2")
                    .trigger("input");
                cy.get('[aria-label="tail y for Vt"]').trigger("pointerup");
                cy.get("#VtTailY").scrollIntoView().should("have.text", "-2");
                cy.get('[aria-label="tail y for Vt"]').should(
                    "have.value",
                    "-2",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders headAndTail vector controls with all four sliders",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
  <vector name="V" labelIsName tail="(0,0)" head="(2,3)" addControls="headAndTail" />
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="head x for V"]').should("exist");
                cy.get('[aria-label="head y for V"]').should("exist");
                cy.get('[aria-label="tail x for V"]').should("exist");
                cy.get('[aria-label="tail y for V"]').should("exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "headAndTail with only head draggable shows headOnly controls",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
  <vector name="V" labelIsName tail="(0,0)" head="(2,3)" addControls="headAndTail" tailDraggable="false" />
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                // Only head controls should appear
                cy.get('[aria-label="head x for V"]').should("exist");
                cy.get('[aria-label="head y for V"]').should("exist");
                cy.get('[aria-label="tail x for V"]').should("not.exist");
                cy.get('[aria-label="tail y for V"]').should("not.exist");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "headAndTail with only tail draggable shows tailOnly controls",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
  <vector name="V" labelIsName tail="(0,0)" head="(2,3)" addControls="headAndTail" headDraggable="false" />
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                // Only tail controls should appear
                cy.get('[aria-label="tail x for V"]').should("exist");
                cy.get('[aria-label="tail y for V"]').should("exist");
                cy.get('[aria-label="head x for V"]').should("not.exist");
                cy.get('[aria-label="head y for V"]').should("not.exist");
            },
        );

        it("headAndTail with neither head nor tail draggable shows no controls", () => {
            cy.clearIndexedDB();
            cy.visit("/");

            postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
  <vector name="V" labelIsName tail="(0,0)" head="(2,3)" addControls="headAndTail" headDraggable="false" tailDraggable="false" />
</graph>
`);

            cy.get("#ready").should("have.text", "ready");

            cy.get('[aria-label="head x for V"]').should("not.exist");
            cy.get('[aria-label="head y for V"]').should("not.exist");
            cy.get('[aria-label="tail x for V"]').should("not.exist");
            cy.get('[aria-label="tail y for V"]').should("not.exist");
            cy.get("#g-controls").should("not.exist");
        });

        it("displacement with headDraggable=false shows no controls", () => {
            cy.clearIndexedDB();
            cy.visit("/");

            postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
  <vector name="V" labelIsName tail="(0,0)" displacement="(2,3)" addControls="displacement" headDraggable="false" />
</graph>
`);

            cy.get("#ready").should("have.text", "ready");

            cy.get('[aria-label="displacement x for V"]').should("not.exist");
            cy.get('[aria-label="displacement y for V"]').should("not.exist");
            cy.get("#g-controls").should("not.exist");
        });

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "normalizes slider min and max for reversed graph bounds",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls xMin="10" xMax="-10" yMin="5" yMax="-5">
  <point name="P" labelIsName>(1,2)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]')
                    .should("have.attr", "min", "-10")
                    .and("have.attr", "max", "10");
                cy.get('[aria-label="y coordinate for P"]')
                    .should("have.attr", "min", "-5")
                    .and("have.attr", "max", "5");

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerdown",
                );
                cy.get('[aria-label="x coordinate for P"]')
                    .invoke("val", "7")
                    .trigger("input");
                cy.get("#Px").scrollIntoView().should("have.text", "7");
                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerup",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "keeps fallback numbering stable when a point becomes non-draggable",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<booleanInput name="middleDraggable" prefill="true" />
<graph name="g" addControls>
    <point>(1,1)</point>
    <point draggable="$middleDraggable.value">(2,2)</point>
    <point>(3,3)</point>
</graph>
`);
                expandControlCardIfCollapsed("Point 3");

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for Point 1"]').should(
                    "exist",
                );
                cy.get('[aria-label="x coordinate for Point 2"]').should(
                    "exist",
                );
                cy.get('[aria-label="x coordinate for Point 3"]').should(
                    "exist",
                );

                cy.get("#middleDraggable").click();

                cy.get('[aria-label="x coordinate for Point 2"]').should(
                    "not.exist",
                );
                cy.get('[aria-label="x coordinate for Point 1"]').should(
                    "exist",
                );
                cy.get('[aria-label="x coordinate for Point 3"]').should(
                    "exist",
                );
                cy.get('input[type="range"]').should("have.length", 4);
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "displays slider values with point display rounding rules",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly">
    <point name="P" labelIsName displayDecimals="1">(1.555, 2.777)</point>
    <point name="Q" labelIsName displayDigits="2">(3.456, 4.789)</point>
    <point name="R" labelIsName displayDecimals="2" padZeros="true">(1.5, 2)</point>
</graph>
<p>P.x: <number name="refPx" displayDecimals="1">$P.x</number></p>
<p>Q.x: <number name="refQx" displayDigits="2">$Q.x</number></p>
<p>R.x: <number name="refRx" displayDecimals="2" padZeros="true">$R.x</number></p>
`);
                expandControlCardIfCollapsed("R");

                cy.get("#ready").should("have.text", "ready");

                cy.get("#refPx").then(($ref) => {
                    cy.get('input[aria-label="x coordinate for P"]')
                        .parent()
                        .parent()
                        .contains(`x: ${$ref.text()}`)
                        .should("exist");
                    cy.get('input[aria-label="x coordinate for P"]').should(
                        "have.attr",
                        "aria-valuetext",
                        $ref.text(),
                    );
                });

                cy.get("#refQx").then(($ref) => {
                    cy.get('input[aria-label="x coordinate for Q"]')
                        .parent()
                        .parent()
                        .contains(`x: ${$ref.text()}`)
                        .should("exist");
                    cy.get('input[aria-label="x coordinate for Q"]').should(
                        "have.attr",
                        "aria-valuetext",
                        $ref.text(),
                    );
                });

                cy.get("#refRx").then(($ref) => {
                    cy.get('input[aria-label="x coordinate for R"]')
                        .parent()
                        .parent()
                        .contains(`x: ${$ref.text()}`)
                        .should("exist");
                    cy.get('input[aria-label="x coordinate for R"]').should(
                        "have.attr",
                        "aria-valuetext",
                        $ref.text(),
                    );
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "per-point addControls none and yOnly suppress expected sliders",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls>
    <point name="P" labelIsName addControls="none">(1,1)</point>
    <point name="Q" labelIsName addControls="yOnly">(2,2)</point>
    <point name="R" labelIsName>(3,3)</point>
</graph>
<p>Qy: <number name="Qy">$Q.y</number></p>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]').should("not.exist");
                cy.get('[aria-label="y coordinate for P"]').should("not.exist");
                cy.get('[aria-label="x coordinate for Q"]').should("not.exist");
                cy.get('[aria-label="y coordinate for Q"]').should("exist");
                cy.get('[aria-label="x coordinate for R"]').should("exist");
                cy.get('[aria-label="y coordinate for R"]').should("exist");

                cy.get('[aria-label="y coordinate for Q"]').trigger(
                    "pointerdown",
                );
                cy.get('[aria-label="y coordinate for Q"]')
                    .invoke("val", "7")
                    .trigger("input");
                cy.get("#Qy").scrollIntoView().should("have.text", "7");
                cy.get('[aria-label="y coordinate for Q"]').trigger(
                    "pointerup",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "addControls=false string on point is equivalent to none",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls>
    <point name="P" labelIsName addControls="false">(3,4)</point>
    <point name="Q" labelIsName>(1,2)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]').should("not.exist");
                cy.get('[aria-label="y coordinate for P"]').should("not.exist");
                cy.get('[aria-label="x coordinate for Q"]').should("exist");
                cy.get('[aria-label="y coordinate for Q"]').should("exist");
                cy.get('input[type="range"]').should("have.length", 2);
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders controls in 1-indexed controlOrder slot order",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly" controlsPosition="left">
  <point name="A" labelIsName controlOrder="3">(1,1)</point>
  <vector
    name="B"
    labelIsName
    tail="(0,0)"
    displacement="(2,3)"
    addControls="displacement"
    controlOrder="1"
  />
  <point name="C" labelIsName>(2,2)</point>
  <point name="D" labelIsName controlOrder="2">(3,3)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get("#g-controls h3").then(($headings) => {
                    const headings = [...$headings].map((el) =>
                        (el.textContent ?? "").trim(),
                    );
                    expect(headings).to.eql(["B", "D", "A", "C"]);
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "falls back to next higher controlOrder when current slot has no candidates",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly" controlsPosition="left">
  <point name="A" labelIsName controlOrder="3">(1,1)</point>
  <point name="B" labelIsName controlOrder="2">(2,2)</point>
  <point name="C" labelIsName controlOrder="3">(3,3)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get("#g-controls h3").then(($headings) => {
                    const headings = [...$headings].map((el) =>
                        (el.textContent ?? "").trim(),
                    );
                    expect(headings).to.eql(["B", "A", "C"]);
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "uses controlOrder 0 to fill early slot gaps before controlOrder >= 2",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly" controlsPosition="left">
  <point name="A" labelIsName controlOrder="3">(1,1)</point>
  <point name="B" labelIsName controlOrder="2">(2,2)</point>
  <point name="C" labelIsName>(3,3)</point>
  <point name="D" labelIsName controlOrder="3">(4,4)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get("#g-controls h3").then(($headings) => {
                    const headings = [...$headings].map((el) =>
                        (el.textContent ?? "").trim(),
                    );
                    expect(headings).to.eql(["C", "B", "A", "D"]);
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "uses descendant order as tie-breaker for controlOrder ties",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly" controlsPosition="left">
  <point name="A" labelIsName controlOrder="2">(1,1)</point>
  <point name="B" labelIsName>(2,2)</point>
  <point name="C" labelIsName controlOrder="2">(3,3)</point>
  <point name="D" labelIsName>(4,4)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get("#g-controls h3").then(($headings) => {
                    const headings = [...$headings].map((el) =>
                        (el.textContent ?? "").trim(),
                    );
                    expect(headings).to.eql(["B", "A", "C", "D"]);
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "places controls with very large controlOrder at the end",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls="slidersOnly" controlsPosition="left">
  <point name="A" labelIsName controlOrder="99">(1,1)</point>
  <point name="B" labelIsName>(2,2)</point>
  <point name="C" labelIsName controlOrder="1">(3,3)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get("#g-controls h3").then(($headings) => {
                    const headings = [...$headings].map((el) =>
                        (el.textContent ?? "").trim(),
                    );
                    expect(headings).to.eql(["C", "B", "A"]);
                });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "controls layout restores to side-by-side after narrow viewport widens",
            () => {
                cy.clearIndexedDB();
                cy.viewport(1400, 900);
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls controlsPosition="left" width="640px">
  <point name="P" labelIsName>(2,3)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");
                cy.get("#g-description > div").should(
                    "have.css",
                    "flex-direction",
                    "row",
                );

                cy.viewport(420, 900);
                cy.get("#g-description > div").should(
                    "have.css",
                    "flex-direction",
                    "column",
                );

                cy.viewport(1400, 900);
                cy.get("#g-description > div").should(
                    "have.css",
                    "flex-direction",
                    "row",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "keeps graph first in DOM order even when controls are visually on top",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph name="g" addControls controlsPosition="top">
  <shortDescription>Semantic order test graph</shortDescription>
  <point name="P" labelIsName>(2,3)</point>
</graph>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get("#g-description > div").then(($layout) => {
                    const children = $layout.children();
                    expect(children.length).to.eq(2);
                    expect(children.eq(0).find("#g").length).to.eq(1);
                    expect(
                        children.eq(1).find('input[type="range"]').length,
                    ).to.be.greaterThan(0);
                });

                cy.get("#g-controls").parent().should("have.css", "order", "1");
                cy.get("#g").parent().should("have.css", "order", "2");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "renders point sliders and updates an unconstrained point on prefigure renderer",
            () => {
                loadGraphTest(
                    `
<text name="ready">ready</text>
<graph name="g" renderer="prefigure" addControls>
  <point name="Q">(3,4)</point>
  <point name="P" labelIsName>(-2,1)</point>
</graph>
<p>Qx: <number name="Qx">$Q.x</number></p>
<p>Qy: <number name="Qy">$Q.y</number></p>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
`,
                    { prefigure: true },
                );

                cy.get('[aria-label="x coordinate for Point 1"]').should(
                    "have.value",
                    "3",
                );
                cy.get('[aria-label="y coordinate for Point 1"]').should(
                    "have.value",
                    "4",
                );
                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "-2",
                );
                cy.get('[aria-label="y coordinate for P"]').should(
                    "have.value",
                    "1",
                );

                cy.get('[aria-label="x coordinate for Point 1"]').trigger(
                    "pointerdown",
                    { pointerId: 1, buttons: 1 },
                );
                cy.get('[aria-label="x coordinate for Point 1"]')
                    .invoke("val", "5.6")
                    .trigger("input");

                cy.get("#Qx").scrollIntoView().should("have.text", "5.6");
                cy.get("#Qy").scrollIntoView().should("have.text", "4");
                cy.get('[aria-label="x coordinate for Point 1"]').should(
                    "have.value",
                    "5.6",
                );

                cy.get('[aria-label="x coordinate for Point 1"]').trigger(
                    "pointerup",
                    { pointerId: 1, buttons: 0 },
                );
                cy.get("#Qx").scrollIntoView().should("have.text", "5.6");
                cy.get("#Qy").scrollIntoView().should("have.text", "4");
                cy.get('[aria-label="x coordinate for Point 1"]').should(
                    "have.value",
                    "5.6",
                );
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "snaps a constrained point slider to the core value on mouseup",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph addControls="slidersOnly">
  <point name="Q">(3,4)</point>
  <point name="P" labelIsName>
    <constrainToGrid />
    (3,4)
  </point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "3",
                );
                cy.get("#Px").scrollIntoView().should("have.text", "3");

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerdown",
                );
                cy.get('[aria-label="x coordinate for P"]')
                    .invoke("val", "3.6")
                    .trigger("input");

                cy.get("#Px").scrollIntoView().should("have.text", "4");
                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "3.6",
                );

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerup",
                );

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "4",
                );
                cy.get("#Px").scrollIntoView().should("have.text", "4");
                cy.get("#Py").scrollIntoView().should("have.text", "4");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "keeps transient local value on first pointer drag input, then snaps on pointerup",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph addControls="slidersOnly">
  <point name="P" labelIsName>
    <constrainToGrid />
    (3,4)
  </point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "3",
                );
                cy.get("#Px").scrollIntoView().should("have.text", "3");

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerdown",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        buttons: 1,
                        force: true,
                    },
                );

                cy.get('[aria-label="x coordinate for P"]')
                    .invoke("val", "3.6")
                    .trigger("input", { force: true });

                cy.get("#Px").scrollIntoView().should("have.text", "4");
                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "3.6",
                );

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerup",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        force: true,
                    },
                );

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "4",
                );
                cy.get("#Px").scrollIntoView().should("have.text", "4");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "preserves latest other-axis value across rapid slider interactions",
            () => {
                loadGraphTest(
                    `
<text name="ready">ready</text>
<graph renderer="prefigure" addControls="slidersOnly">
  <point name="P" labelIsName>(1,2)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
`,
                    { prefigure: true },
                );

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerdown",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        buttons: 1,
                        force: true,
                    },
                );
                cy.get('[aria-label="x coordinate for P"]')
                    .invoke("val", "4.2")
                    .trigger("input", { force: true });

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerup",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        force: true,
                    },
                );

                cy.get("#Px").scrollIntoView().should("have.text", "4.2");

                cy.get('[aria-label="y coordinate for P"]').trigger(
                    "pointerdown",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        buttons: 1,
                        force: true,
                    },
                );
                cy.get('[aria-label="y coordinate for P"]')
                    .invoke("val", "6.4")
                    .trigger("input", { force: true });

                cy.get('[aria-label="y coordinate for P"]').trigger(
                    "pointerup",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        force: true,
                    },
                );

                cy.get("#Px").scrollIntoView().should("have.text", "4.2");
                cy.get("#Py").scrollIntoView().should("have.text", "6.4");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "syncs non-dragged axis while constrained drag is still transient",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph addControls size="small">
  <line name="l">y=x</line>
    <point name="P" labelIsName><constrainTo>$l</constrainTo>(0,0)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "0",
                );
                cy.get('[aria-label="y coordinate for P"]').should(
                    "have.value",
                    "0",
                );

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerdown",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        buttons: 1,
                        force: true,
                    },
                );

                cy.get('[aria-label="x coordinate for P"]')
                    .invoke("val", "4")
                    .trigger("input", { force: true });

                cy.get("#Px").scrollIntoView().should("have.text", "2");
                cy.get("#Py").scrollIntoView().should("have.text", "2");
                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "4",
                );
                cy.get('[aria-label="y coordinate for P"]').should(
                    "have.value",
                    "2",
                );

                cy.get('[aria-label="x coordinate for P"]').trigger(
                    "pointerup",
                    {
                        pointerId: 1,
                        pointerType: "mouse",
                        force: true,
                    },
                );

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "2",
                );
                cy.get('[aria-label="y coordinate for P"]').should(
                    "have.value",
                    "2",
                );
                cy.get("#Px").scrollIntoView().should("have.text", "2");
                cy.get("#Py").scrollIntoView().should("have.text", "2");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "keyboard arrow keys accumulate as transient and commit final value on blur",
            () => {
                loadGraphTest(
                    `
<text name="ready">ready</text>
<graph renderer="prefigure" addControls size="small">
  <point name="P" labelIsName><constrainToGrid/>(0,0)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
`,
                    { prefigure: true },
                );

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "0",
                );

                const xSlider = '[aria-label="x coordinate for P"]';
                const xNumberInput = 'input[aria-label="x value input for P"]';
                cy.get(xSlider).focus();

                for (let i = 1; i <= 4; i++) {
                    keyboardStepRangeRight(xSlider);
                }

                // Before blur the slider holds the accumulated, unconstrained
                // transient value, and the number input mirrors it. Read both
                // elements in a single retried callback: capturing the slider
                // value with a non-retrying command and then asserting the input
                // against that captured string can pin a value the slider has
                // already moved past. `cy.$$` queries the application under test,
                // so both reads see the same document as `cy.get`.
                //
                // The slider step is (xMax - xMin) / 100 = 0.2 on the default
                // -10..10 graph (`size` sets the graph's width, not its axis
                // bounds), so four accumulated steps give 0.8. The lower bound is
                // deliberately loose rather than pinned to 0.8: each step round
                // trips through the worker, and `keyboardStepRangeRight` calls
                // `stepUp()` on whatever value React last wrote to the slider, so
                // a slow round trip legitimately drops one step and leaves 0.6.
                // That was measured on cold page loads, so requiring 0.8 here
                // reintroduces exactly the kind of flake this spec setup fixes.
                // What the bounds do establish is that steps accumulated past a
                // single 0.2 nudge and that the slider is not already showing the
                // constrained value of 1.
                cy.get(xSlider).should(($slider) => {
                    const transientValue = $slider.val();
                    const transientNumber = Number(transientValue);
                    expect(transientNumber).to.be.greaterThan(0.5);
                    expect(transientNumber).to.be.lessThan(0.9);
                    expect(
                        cy.$$(xNumberInput).val(),
                        "number input mirrors the transient slider value",
                    ).to.equal(transientValue);
                });

                // Actual point snaps to 1 even during the transient
                cy.get("#Px").scrollIntoView().should("have.text", "1");

                cy.get(xSlider).blur();

                // After blur: slider and input both snap to constrained value
                cy.get(xSlider).should("have.value", "1");
                cy.get(xNumberInput).should("have.value", "1");
                cy.get("#Px").scrollIntoView().should("have.text", "1");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "keyboard blur on constrained point does not send another movePoint",
            () => {
                cy.clearIndexedDB();
                cy.visit("/");

                postDoenetML(`
<text name="ready">ready</text>
<graph addControls size="small">
  <line name="l">y=x</line>
  <point name="P" labelIsName><constrainTo>$l</constrainTo>(0,0)</point>
</graph>
<p>Px: <number name="Px">$P.x</number></p>
<p>Py: <number name="Py">$P.y</number></p>
`);

                cy.get("#ready").should("have.text", "ready");

                cy.get('[aria-label="x coordinate for P"]').should(
                    "have.value",
                    "0",
                );
                cy.get('[aria-label="y coordinate for P"]').should(
                    "have.value",
                    "0",
                );

                const xSlider = '[aria-label="x coordinate for P"]';
                const ySlider = '[aria-label="y coordinate for P"]';

                cy.get(xSlider).focus();
                keyboardStepRangeRight(xSlider);

                cy.get(xSlider)
                    .invoke("val")
                    .then((xBeforeBlurRaw) => {
                        const xBeforeBlur = Number(xBeforeBlurRaw);

                        cy.get("#Px")
                            .invoke("text")
                            .then((pxBeforeBlurRaw) => {
                                const pxBeforeBlur = Number(
                                    pxBeforeBlurRaw.trim(),
                                );
                                expect(pxBeforeBlur).to.be.at.least(0);
                                expect(xBeforeBlur).to.be.at.least(
                                    pxBeforeBlur,
                                );

                                cy.get("#Py")
                                    .invoke("text")
                                    .then((pyBeforeBlurRaw) => {
                                        const pyBeforeBlur = Number(
                                            pyBeforeBlurRaw.trim(),
                                        );
                                        expect(pyBeforeBlur).to.equal(
                                            pxBeforeBlur,
                                        );

                                        cy.get(ySlider).focus();

                                        cy.get("#Px")
                                            .scrollIntoView()
                                            .should(
                                                "have.text",
                                                String(pxBeforeBlur),
                                            );
                                        cy.get("#Py")
                                            .scrollIntoView()
                                            .should(
                                                "have.text",
                                                String(pyBeforeBlur),
                                            );
                                    });
                            });
                    });
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "circle radius slider dragged to zero and back recovers circle",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <circle name="C" labelIsName center="(1,2)" radius="2" addControls="centerAndRadius" />
</graph>
<number name="Cr" extend="$C.radius" />
`);

                const radiusSlider = '[aria-label="radius for C"]';
                const radiusInput = '[aria-label="radius input for C"]';

                cy.get("#Cr").scrollIntoView().should("have.text", "2");

                cy.get(radiusSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(radiusSlider).invoke("val", "0").trigger("input", {
                    force: true,
                });
                cy.get(radiusSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#Cr").scrollIntoView().should("have.text", "0");
                cy.get(radiusSlider).should("have.attr", "value", "0");

                // Now drag back to a positive radius and verify the circle recovers
                cy.get(radiusSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(radiusSlider).invoke("val", "3").trigger("input", {
                    force: true,
                });
                cy.get(radiusSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#Cr").scrollIntoView().should("have.text", "3");
                cy.get(radiusSlider).should("have.attr", "value", "3");
                cy.get(radiusInput).should("have.attr", "value", "3");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "snaps constrained circle radius slider and input to grid-constrained value",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <circle name="C" labelIsName center="(1,2)" radius="$P.x" addControls="centerAndRadius" />
  <point name="P" labelIsName><constrainToGrid/>(3,4)</point>
</graph>
<number name="Cr" extend="$C.radius" />
`);

                const radiusSlider = '[aria-label="radius for C"]';
                const radiusInput = '[aria-label="radius input for C"]';

                cy.get("#Cr").scrollIntoView().should("have.text", "3");
                cy.get(radiusSlider).should("have.attr", "value", "3");

                cy.get(radiusSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(radiusSlider).invoke("val", "3.6").trigger("input", {
                    force: true,
                });

                cy.get("#Cr").scrollIntoView().should("have.text", "4");
                cy.get(radiusSlider).should("have.attr", "value", "3.6");

                cy.get(radiusSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#Cr").scrollIntoView().should("have.text", "4");
                cy.get(radiusSlider).should("have.attr", "value", "4");
                cy.get(radiusInput).should("have.attr", "value", "4");

                cy.get(radiusInput).clear().type("5.6").blur();
                cy.get("#Cr").scrollIntoView().should("have.text", "6");
                cy.get(radiusSlider).should("have.attr", "value", "6");
                cy.get(radiusInput).should("have.attr", "value", "6");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "clears transient constrained circle radius slider value on blur",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <circle name="C" labelIsName center="(1,2)" radius="$P.x" addControls="centerAndRadius" />
  <point name="P" labelIsName><constrainToGrid/>(3,4)</point>
</graph>
<number name="Cr" extend="$C.radius" />
`);

                const radiusSlider = '[aria-label="radius for C"]';
                const centerXSlider =
                    '[aria-label="center x coordinate for C"]';

                cy.get(radiusSlider).focus();
                keyboardStepRangeRight(radiusSlider);
                keyboardStepRangeRight(radiusSlider);
                keyboardStepRangeRight(radiusSlider);

                cy.get("#Cr").scrollIntoView().should("have.text", "3");
                cy.get(radiusSlider).should("have.attr", "value", "3.6");

                cy.get(centerXSlider).focus();

                cy.get("#Cr").scrollIntoView().should("have.text", "3");
                cy.get(radiusSlider).should("have.attr", "value", "3");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "snaps constrained circle center slider and input to grid-constrained value",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <circle name="C" labelIsName center="$P" radius="3" addControls="centerAndRadius" />
  <point name="P" labelIsName><constrainToGrid/>(3,4)</point>
</graph>
<number name="Cx" extend="$C.center.x" />
`);

                const centerXSlider =
                    '[aria-label="center x coordinate for C"]';
                const centerXInput = '[aria-label="center x input for C"]';

                cy.get("#Cx").scrollIntoView().should("have.text", "3");
                cy.get(centerXSlider).should("have.attr", "value", "3");

                cy.get(centerXSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(centerXSlider)
                    .invoke("val", "3.6")
                    .trigger("input", { force: true });

                cy.get("#Cx").scrollIntoView().should("have.text", "4");
                cy.get(centerXSlider).should("have.attr", "value", "3.6");

                cy.get(centerXSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#Cx").scrollIntoView().should("have.text", "4");
                cy.get(centerXSlider).should("have.attr", "value", "4");
                cy.get(centerXInput).should("have.attr", "value", "4");

                cy.get(centerXInput).clear().type("5.6").blur();
                cy.get("#Cx").scrollIntoView().should("have.text", "6");
                cy.get(centerXSlider).should("have.attr", "value", "6");
                cy.get(centerXInput).should("have.attr", "value", "6");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "snaps constrained line-segment endpoint slider and input to grid-constrained value",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <lineSegment name="L" labelIsName endpoints="$P (2,2)" addControls="endpoints" />
  <point name="P" labelIsName><constrainToGrid/>(3,4)</point>
</graph>
<number name="Lx" extend="$L.endpoint1.x" />
`);

                const endpointXSlider =
                    '[aria-label="endpoint 1 x coordinate for L"]';
                const endpointXInput =
                    '[aria-label="endpoint 1 x input for L"]';

                cy.get("#Lx").scrollIntoView().should("have.text", "3");
                cy.get(endpointXSlider).should("have.attr", "value", "3");

                cy.get(endpointXSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(endpointXSlider)
                    .invoke("val", "3.6")
                    .trigger("input", { force: true });

                cy.get("#Lx").scrollIntoView().should("have.text", "4");
                cy.get(endpointXSlider).should("have.attr", "value", "3.6");

                cy.get(endpointXSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#Lx").scrollIntoView().should("have.text", "4");
                cy.get(endpointXSlider).should("have.attr", "value", "4");
                cy.get(endpointXInput).should("have.attr", "value", "4");

                cy.get(endpointXInput).clear().type("5.6").blur();
                cy.get("#Lx").scrollIntoView().should("have.text", "6");
                cy.get(endpointXSlider).should("have.attr", "value", "6");
                cy.get(endpointXInput).should("have.attr", "value", "6");
            },
        );

        knownFailure(
            "#2985",
            "the cells core refuses addControls and controlsPosition",
            "snaps constrained vector displacement slider and input to grid-constrained value",
            () => {
                loadGraphTest(`
<text name="ready">ready</text>
<graph name="g" addControls="all" controlsPosition="left">
  <vector name="V" labelIsName tail="(0,0)" displacement="$P" addControls="displacement" />
  <point name="P" labelIsName><constrainToGrid/>(3,4)</point>
</graph>
<number name="Vdx" extend="$V.displacement.x" />
`);

                const displacementXSlider =
                    '[aria-label="displacement x for V"]';
                const displacementXInput =
                    '[aria-label="displacement x for V input"]';

                cy.get("#Vdx").scrollIntoView().should("have.text", "3");
                cy.get(displacementXSlider).should("have.attr", "value", "3");

                cy.get(displacementXSlider).trigger("pointerdown", {
                    pointerId: 1,
                    pointerType: "mouse",
                    buttons: 1,
                    force: true,
                });
                cy.get(displacementXSlider)
                    .invoke("val", "3.6")
                    .trigger("input", { force: true });

                cy.get("#Vdx").scrollIntoView().should("have.text", "4");
                cy.get(displacementXSlider).should("have.attr", "value", "3.6");

                cy.get(displacementXSlider).trigger("pointerup", {
                    pointerId: 1,
                    pointerType: "mouse",
                    force: true,
                });

                cy.get("#Vdx").scrollIntoView().should("have.text", "4");
                cy.get(displacementXSlider).should("have.attr", "value", "4");
                cy.get(displacementXInput).should("have.attr", "value", "4");

                cy.get(displacementXInput).clear().type("5.6").blur();
                cy.get("#Vdx").scrollIntoView().should("have.text", "6");
                cy.get(displacementXSlider).should("have.attr", "value", "6");
                cy.get(displacementXInput).should("have.attr", "value", "6");
            },
        );
    },
);

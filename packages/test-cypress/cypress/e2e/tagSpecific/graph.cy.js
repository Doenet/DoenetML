import { cesc } from "@doenet/utils";

describe("Graph Tag Tests", { tags: ["@group1"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("changing bounding box", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <text name="a">a</text>
    <graph name="graph1"><point>(0,0)</point>
    </graph>

    <p>xmin: <number extend="$graph1.xMin" name="xmin" /></p>
    <p>xmax: <number extend="$graph1.xMax" name="xmax" /></p>
    <p>ymin: <number extend="$graph1.yMin" name="ymin" /></p>
    <p>ymax: <number extend="$graph1.yMax" name="ymax" /></p>

    <p>Change xmin: <mathInput name="xminInput" bindValueTo="$graph1.xMin" /></p>
    <p>Change xmax: <mathInput name="xmaxInput" bindValueTo="$graph1.xMax" /></p>
    <p>Change ymin: <mathInput name="yminInput" bindValueTo="$graph1.yMin" /></p>
    <p>Change ymax: <mathInput name="ymaxInput" bindValueTo="$graph1.yMax" /></p>
    
    `,
                },
                "*",
            );
        });

        cy.get("#a").should("have.text", "a"); //wait for page to load

        function checkLimits(xmin, xmax, ymin, ymax) {
            cy.get("#xmin").should("have.text", String(xmin));
            cy.get("#xmax").should("have.text", String(xmax));
            cy.get("#ymin").should("have.text", String(ymin));
            cy.get("#ymax").should("have.text", String(ymax));

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("graph1")].stateValues
                        .xMin,
                ).eq(xmin);
                expect(
                    stateVariables[await win.resolvePath1("graph1")].stateValues
                        .xMax,
                ).eq(xmax);
                expect(
                    stateVariables[await win.resolvePath1("graph1")].stateValues
                        .yMin,
                ).eq(ymin);
                expect(
                    stateVariables[await win.resolvePath1("graph1")].stateValues
                        .yMax,
                ).eq(ymax);
            });
        }

        let xmin = -10,
            xmax = 10,
            ymin = -10,
            ymax = 10;

        checkLimits(xmin, xmax, ymin, ymax);

        // TODO: since longer have pan buttons, cannot pan with navigation bar.
        // Can we pan with the mouse in cypress?

        // Zoom in
        cy.get("#graph1_navigationbar" + " > :nth-child(3)")
            .click()
            .then((_) => {
                let meanx = (xmax + xmin) / 2;
                xmin = meanx + 0.8 * (xmin - meanx);
                xmax = meanx + 0.8 * (xmax - meanx);
                let meany = (ymax + ymin) / 2;
                ymin = meany + 0.8 * (ymin - meany);
                ymax = meany + 0.8 * (ymax - meany);
                checkLimits(xmin, xmax, ymin, ymax);
            });

        // Zoom in
        cy.get("#graph1_navigationbar" + " > :nth-child(3)")
            .click()
            .then((_) => {
                let meanx = (xmax + xmin) / 2;
                xmin = meanx + 0.8 * (xmin - meanx);
                xmax = meanx + 0.8 * (xmax - meanx);
                let meany = (ymax + ymin) / 2;
                ymin = meany + 0.8 * (ymin - meany);
                ymax = meany + 0.8 * (ymax - meany);
                checkLimits(xmin, xmax, ymin, ymax);
            });

        // Zoom out
        cy.get("#graph1_navigationbar" + " > :nth-child(1)")
            .click()
            .then((_) => {
                let meanx = (xmax + xmin) / 2;
                xmin = meanx + (xmin - meanx) / 0.8;
                xmax = meanx + (xmax - meanx) / 0.8;
                let meany = (ymax + ymin) / 2;
                ymin = meany + (ymin - meany) / 0.8;
                ymax = meany + (ymax - meany) / 0.8;
                checkLimits(xmin, xmax, ymin, ymax);
            });

        cy.get("#xminInput" + " textarea")
            .type(`{end}{backspace}{backspace}-8{enter}`, { force: true })
            .then((_) => {
                xmin = -8;
                checkLimits(xmin, xmax, ymin, ymax);
            });

        cy.get("#xmaxInput" + " textarea")
            .type(`{end}{backspace}{backspace}12{enter}`, { force: true })
            .then((_) => {
                xmax = 12;
                checkLimits(xmin, xmax, ymin, ymax);
            });

        cy.get("#yminInput" + " textarea")
            .type(`{end}{backspace}{backspace}-4{enter}`, { force: true })
            .then((_) => {
                ymin = -4;
                checkLimits(xmin, xmax, ymin, ymax);
            });

        cy.get("#ymaxInput" + " textarea")
            .type(`{end}{backspace}{backspace}16{enter}`, { force: true })
            .then((_) => {
                ymax = 16;
                checkLimits(xmin, xmax, ymin, ymax);
            });

        // Zoom out
        cy.get("#graph1_navigationbar" + " > :nth-child(1)")
            .click()
            .then((_) => {
                let meanx = (xmax + xmin) / 2;
                xmin = meanx + (xmin - meanx) / 0.8;
                xmax = meanx + (xmax - meanx) / 0.8;
                let meany = (ymax + ymin) / 2;
                ymin = meany + (ymin - meany) / 0.8;
                ymax = meany + (ymax - meany) / 0.8;
                checkLimits(xmin, xmax, ymin, ymax);
            });

        // Zoom in
        cy.get("#graph1_navigationbar" + " > :nth-child(3)")
            .click()
            .then((_) => {
                let meanx = (xmax + xmin) / 2;
                xmin = meanx + 0.8 * (xmin - meanx);
                xmax = meanx + 0.8 * (xmax - meanx);
                let meany = (ymax + ymin) / 2;
                ymin = meany + 0.8 * (ymin - meany);
                ymax = meany + 0.8 * (ymax - meany);
                checkLimits(xmin, xmax, ymin, ymax);
            });
    });

    it("tick scale factor", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <text name="a">a</text>

    <graph name="none" />

    <graph name="xpi" xTickScaleFactor="pi" />
    <graph name="ypi" yTickScaleFactor="pi" />
    <graph name="bothPi" xTickScaleFactor="pi" yTickScaleFactor="pi" />

    <graph name="xe" xTickScaleFactor="e" />
    <graph name="ye" yTickScaleFactor="e" />
    <graph name="bothE" xTickScaleFactor="e" yTickScaleFactor="e" />

    <graph name="ignoreBad" xTickScaleFactor="x" yTickScaleFactor="/" displayDigits="5" />

    <number extend="$ignoreBad.xMin" name="xmin" />
    <number extend="$ignoreBad.xMax" name="xmax" />
    <number extend="$ignoreBad.yMin" name="ymin" />
    <number extend="$ignoreBad.yMax" name="ymax" />



    `,
                },
                "*",
            );
        });

        cy.get("#a").should("have.text", "a"); //wait for page to load

        // Note: these are brittle tests and could start failing if internals of jsxgraph changes

        cy.get("#none").should("not.contain.text", "π");
        cy.get("#none").should("not.contain.text", "e");
        cy.get("#none").should("contain.text", "68");
        cy.get("#none").should("contain.text", "−2−4−6−8");

        cy.get("#xpi").should("contain.text", "π2π3π");
        cy.get("#xpi").should("contain.text", "−π−2π−3π");
        cy.get("#xpi").should("contain.text", "24");
        cy.get("#xpi").should("contain.text", "68");
        cy.get("#xpi").should("contain.text", "−2−4−6−8");

        cy.get("#ypi").should("contain.text", "π2π3π");
        cy.get("#ypi").should("contain.text", "−π−2π−3π");
        cy.get("#ypi").should("contain.text", "24");
        cy.get("#ypi").should("contain.text", "68");
        cy.get("#ypi").should("contain.text", "−2−4−6−8");

        cy.get("#bothPi").should("contain.text", "π2π3π");
        cy.get("#bothPi").should("contain.text", "−π−2π−3π");
        cy.get("#bothPi").should("not.contain.text", "24");
        cy.get("#bothPi").should("not.contain.text", "68");
        cy.get("#bothPi").should("not.contain.text", "−2−4−6−8");

        cy.get("#xe").should("contain.text", "e2e3e");
        cy.get("#xe").should("contain.text", "−e−2e−3e");
        cy.get("#xe").should("contain.text", "24");
        cy.get("#xe").should("contain.text", "68");
        cy.get("#xe").should("contain.text", "−2−4−6−8");

        cy.get("#ye").should("contain.text", "e2e3e");
        cy.get("#ye").should("contain.text", "−e−2e−3e");
        cy.get("#ye").should("contain.text", "24");
        cy.get("#ye").should("contain.text", "68");
        cy.get("#ye").should("contain.text", "−2−4−6−8");

        cy.get("#bothE").should("contain.text", "e2e3e");
        cy.get("#bothE").should("contain.text", "−e−2e−3e");
        cy.get("#bothE").should("not.contain.text", "24");
        cy.get("#bothE").should("not.contain.text", "68");
        cy.get("#bothE").should("not.contain.text", "−2−4−6−8");

        cy.get("#ignoreBad").should("not.contain.text", "π");
        cy.get("#ignoreBad").should("not.contain.text", "e");
        cy.get("#ignoreBad").should("contain.text", "68");
        cy.get("#ignoreBad").should("contain.text", "−2−4−6−8");

        // Zoom out
        cy.get("#none_navigationbar" + " > :nth-child(1)").click();
        cy.get("#xpi_navigationbar" + " > :nth-child(1)").click();
        cy.get("#ypi_navigationbar" + " > :nth-child(1)").click();
        cy.get("#bothPi_navigationbar" + " > :nth-child(1)").click();
        cy.get("#xe_navigationbar" + " > :nth-child(1)").click();
        cy.get("#ye_navigationbar" + " > :nth-child(1)").click();
        cy.get("#bothE_navigationbar" + " > :nth-child(1)").click();
        cy.get("#ignoreBad_navigationbar" + " > :nth-child(1)").click();

        cy.get("#xmax").should("have.text", "12.5");

        cy.get("#none").should("not.contain.text", "π");
        cy.get("#none").should("not.contain.text", "e");
        cy.get("#none").should("contain.text", "10");
        cy.get("#none").should("contain.text", "−10");

        cy.get("#xpi").should("contain.text", "π2π3π");
        cy.get("#xpi").should("contain.text", "−π−2π−3π");
        cy.get("#xpi").should("contain.text", "10");
        cy.get("#xpi").should("contain.text", "−10");

        cy.get("#ypi").should("contain.text", "π2π3π");
        cy.get("#ypi").should("contain.text", "−π−2π−3π");
        cy.get("#ypi").should("contain.text", "10");
        cy.get("#ypi").should("contain.text", "−10");

        cy.get("#bothPi").should("contain.text", "π2π3π");
        cy.get("#bothPi").should("contain.text", "−π−2π−3π");
        cy.get("#bothPi").should("not.contain.text", "10");
        cy.get("#bothPi").should("not.contain.text", "−10");

        cy.get("#xe").should("contain.text", "e2e3e4e");
        cy.get("#xe").should("contain.text", "−e−2e");
        cy.get("#xe").should("contain.text", "−3e−4e");
        cy.get("#xe").should("contain.text", "10");
        cy.get("#xe").should("contain.text", "−10");

        cy.get("#ye").should("contain.text", "e2e3e4e");
        cy.get("#ye").should("contain.text", "−e−2e");
        cy.get("#ye").should("contain.text", "−3e−4e");
        cy.get("#ye").should("contain.text", "10");
        cy.get("#ye").should("contain.text", "−10");

        cy.get("#bothE").should("contain.text", "e2e3e4e");
        cy.get("#bothE").should("contain.text", "−e−2e");
        cy.get("#bothE").should("contain.text", "−3e−4e");
        cy.get("#bothE").should("not.contain.text", "10");
        cy.get("#bothE").should("not.contain.text", "−10");

        cy.get("#ignoreBad").should("not.contain.text", "π");
        cy.get("#ignoreBad").should("not.contain.text", "e");
        cy.get("#ignoreBad").should("contain.text", "10");
        cy.get("#ignoreBad").should("contain.text", "−10");

        // Zoom out
        cy.get("#none_navigationbar" + " > :nth-child(1)").click();
        cy.get("#xpi_navigationbar" + " > :nth-child(1)").click();
        cy.get("#ypi_navigationbar" + " > :nth-child(1)").click();
        cy.get("#bothPi_navigationbar" + " > :nth-child(1)").click();
        cy.get("#xe_navigationbar" + " > :nth-child(1)").click();
        cy.get("#ye_navigationbar" + " > :nth-child(1)").click();
        cy.get("#bothE_navigationbar" + " > :nth-child(1)").click();
        cy.get("#ignoreBad_navigationbar" + " > :nth-child(1)").click();

        cy.get("#xmax").should("have.text", "15.625");

        cy.get("#none").should("not.contain.text", "π");
        cy.get("#none").should("not.contain.text", "e");
        cy.get("#none").should("contain.text", "10");
        cy.get("#none").should("contain.text", "−10");

        cy.get("#xpi").should("contain.text", "π2π3π4π");
        cy.get("#xpi").should("contain.text", "−π−2π");
        cy.get("#xpi").should("contain.text", "−3π−4π");
        cy.get("#xpi").should("contain.text", "10");
        cy.get("#xpi").should("contain.text", "−10");

        cy.get("#ypi").should("contain.text", "π2π3π4π");
        cy.get("#ypi").should("contain.text", "−π−2π");
        cy.get("#ypi").should("contain.text", "−3π−4π");
        cy.get("#ypi").should("contain.text", "10");
        cy.get("#ypi").should("contain.text", "−10");

        cy.get("#bothPi").should("contain.text", "π2π3π4π");
        cy.get("#bothPi").should("contain.text", "−π−2π");
        cy.get("#bothPi").should("contain.text", "−3π−4π");
        cy.get("#bothPi").should("not.contain.text", "10");
        cy.get("#bothPi").should("not.contain.text", "−10");

        cy.get("#xe").should("contain.text", "e2e3e4e5e");
        cy.get("#xe").should("contain.text", "−e");
        cy.get("#xe").should("contain.text", "−2e−3e");
        cy.get("#xe").should("contain.text", "−4e−5e");
        cy.get("#xe").should("contain.text", "10");
        cy.get("#xe").should("contain.text", "−10");

        cy.get("#ye").should("contain.text", "e2e3e4e5e");
        cy.get("#ye").should("contain.text", "−e");
        cy.get("#ye").should("contain.text", "−2e−3e");
        cy.get("#ye").should("contain.text", "−4e−5e");
        cy.get("#ye").should("contain.text", "10");
        cy.get("#ye").should("contain.text", "−10");

        cy.get("#bothE").should("contain.text", "e2e3e4e5e");
        cy.get("#bothE").should("contain.text", "−e−2e");
        cy.get("#bothE").should("contain.text", "−3e−4e−5e");
        cy.get("#bothE").should("not.contain.text", "10");
        cy.get("#bothE").should("not.contain.text", "−10");

        cy.get("#ignoreBad").should("not.contain.text", "π");
        cy.get("#ignoreBad").should("not.contain.text", "e");
        cy.get("#ignoreBad").should("contain.text", "10");
        cy.get("#ignoreBad").should("contain.text", "−10");
    });

    it("display axis ticks and tick labels combinations", () => {
        function assertVisibleTickLabelCount(graphName, matcher) {
            cy.get(cesc(`#${graphName}`)).should(($graph) => {
                const visibleLabels = [
                    ...$graph[0].querySelectorAll(".JXGtext"),
                ].filter((label) => {
                    const labelWindow = label.ownerDocument?.defaultView;
                    const style = (labelWindow || window).getComputedStyle(
                        label,
                    );
                    return (
                        style.display !== "none" &&
                        style.visibility !== "hidden"
                    );
                });

                matcher(visibleLabels.length);
            });
        }

        function assertAxisTickHeights(graphName, axis, matcher) {
            cy.get(cesc(`#${graphName}`)).then(($graph) => {
                const graphElement = $graph[0];
                cy.window().should((win) => {
                    const boardRegistry =
                        win.JXG?.boards || win.JXG?.JSXGraph?.boards || {};
                    const boards = Object.values(boardRegistry);
                    const board = boards.find(
                        (b) => b?.containerObj === graphElement,
                    );
                    expect(board, `board for ${graphName}`).to.exist;

                    const axisObjects = Object.values(
                        board.objects || {},
                    ).filter(
                        (obj) => obj?.elType === "axis" && obj?.defaultTicks,
                    );
                    const axisObj = axisObjects.find((obj) => {
                        const p1 = obj.point1?.coords?.usrCoords;
                        const p2 = obj.point2?.coords?.usrCoords;
                        if (!p1 || !p2) return false;

                        const dx = Math.abs(p2[1] - p1[1]);
                        const dy = Math.abs(p2[2] - p1[2]);
                        return axis === "x" ? dx > dy : dy > dx;
                    });
                    expect(axisObj, `${axis} axis for ${graphName}`).to.exist;

                    const ticks = axisObj.defaultTicks;
                    expect(ticks, `${axis} ticks for ${graphName}`).to.exist;

                    matcher({
                        majorHeight: ticks.visProp.majorheight,
                        minorHeight: ticks.visProp.minorheight,
                    });
                });
            });
        }

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <text name="a">a</text>
    
    <graph name="g1" showNavigation="false" displayYAxis="false" displayXAxisTicks="true" displayXAxisTickLabels="true" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    <graph name="g2" showNavigation="false" displayYAxis="false" displayXAxisTicks="true" displayXAxisTickLabels="false" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    <graph name="g3" showNavigation="false" displayYAxis="false" displayXAxisTicks="false" displayXAxisTickLabels="true" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    <graph name="g4" showNavigation="false" displayYAxis="false" displayXAxisTicks="false" displayXAxisTickLabels="false" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    
    <graph name="g5" showNavigation="false" displayXAxis="false" displayYAxisTicks="true" displayYAxisTickLabels="true" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    <graph name="g6" showNavigation="false" displayXAxis="false" displayYAxisTicks="false" displayYAxisTickLabels="false" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    
    <booleanInput name="xTicks" prefill="true" />
    <booleanInput name="xLabels" prefill="true" />
    <graph name="dynamic" showNavigation="false" displayYAxis="false" displayXAxisTicks="$xTicks" displayXAxisTickLabels="$xLabels" xMin="-5" xMax="5" yMin="-5" yMax="5" />
    `,
                },
                "*",
            );
        });

        cy.get("#a").should("have.text", "a"); //wait for page to load

        // g1: ticks and labels both on - should have tick marks with labels
        assertVisibleTickLabelCount("g1", (count) =>
            expect(count).to.be.greaterThan(0),
        );
        assertAxisTickHeights("g1", "x", ({ majorHeight, minorHeight }) => {
            expect(majorHeight).to.equal(12);
            expect(minorHeight).to.equal(10);
        });

        // g2: ticks on, labels off - should have tick marks but no labels
        assertVisibleTickLabelCount("g2", (count) => expect(count).to.equal(0));
        assertAxisTickHeights("g2", "x", ({ majorHeight, minorHeight }) => {
            expect(majorHeight).to.equal(12);
            expect(minorHeight).to.equal(10);
        });

        // g3: ticks off, labels on - should have labels but no tick marks
        assertVisibleTickLabelCount("g3", (count) =>
            expect(count).to.be.greaterThan(0),
        );
        assertAxisTickHeights("g3", "x", ({ majorHeight, minorHeight }) => {
            expect(majorHeight).to.equal(0);
            expect(minorHeight).to.equal(0);
        });

        // g4: ticks and labels both off - should have neither
        assertVisibleTickLabelCount("g4", (count) => expect(count).to.equal(0));
        assertAxisTickHeights("g4", "x", ({ majorHeight, minorHeight }) => {
            expect(majorHeight).to.equal(0);
            expect(minorHeight).to.equal(0);
        });

        // g5: Y-axis with ticks and labels on
        assertVisibleTickLabelCount("g5", (count) =>
            expect(count).to.be.greaterThan(0),
        );
        assertAxisTickHeights("g5", "y", ({ majorHeight, minorHeight }) => {
            expect(majorHeight).to.equal(12);
            expect(minorHeight).to.equal(10);
        });

        // g6: Y-axis with ticks and labels off
        assertVisibleTickLabelCount("g6", (count) => expect(count).to.equal(0));
        assertAxisTickHeights("g6", "y", ({ majorHeight, minorHeight }) => {
            expect(majorHeight).to.equal(0);
            expect(minorHeight).to.equal(0);
        });

        // Test dynamic toggling
        // Initial: both on - should have labels and tick marks
        assertVisibleTickLabelCount("dynamic", (count) =>
            expect(count).to.be.greaterThan(0),
        );
        assertAxisTickHeights(
            "dynamic",
            "x",
            ({ majorHeight, minorHeight }) => {
                expect(majorHeight).to.equal(12);
                expect(minorHeight).to.equal(10);
            },
        );

        // Turn off labels
        cy.get("#xLabels_input").click({ force: true });
        assertVisibleTickLabelCount("dynamic", (count) =>
            expect(count).to.equal(0),
        );
        assertAxisTickHeights(
            "dynamic",
            "x",
            ({ majorHeight, minorHeight }) => {
                expect(majorHeight).to.equal(12);
                expect(minorHeight).to.equal(10);
            },
        );

        // Turn off ticks (labels are already off)
        cy.get("#xTicks_input").click({ force: true });
        assertVisibleTickLabelCount("dynamic", (count) =>
            expect(count).to.equal(0),
        );
        assertAxisTickHeights(
            "dynamic",
            "x",
            ({ majorHeight, minorHeight }) => {
                expect(majorHeight).to.equal(0);
                expect(minorHeight).to.equal(0);
            },
        );

        // Turn on labels (ticks still off)
        cy.get("#xLabels_input").click({ force: true });
        assertVisibleTickLabelCount("dynamic", (count) =>
            expect(count).to.be.greaterThan(0),
        );
        assertAxisTickHeights(
            "dynamic",
            "x",
            ({ majorHeight, minorHeight }) => {
                expect(majorHeight).to.equal(0);
                expect(minorHeight).to.equal(0);
            },
        );

        // Turn on ticks (labels already on)
        cy.get("#xTicks_input").click({ force: true });
        assertVisibleTickLabelCount("dynamic", (count) =>
            expect(count).to.be.greaterThan(0),
        );
        assertAxisTickHeights(
            "dynamic",
            "x",
            ({ majorHeight, minorHeight }) => {
                expect(majorHeight).to.equal(12);
                expect(minorHeight).to.equal(10);
            },
        );
    });

    it("changing show navigation", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <booleanInput name="showControls" prefill="true" />
    <graph showNavigation="$showControls" name="g" />
    <boolean name="showControls2" extend="$g.showNavigation" />
    `,
                },
                "*",
            );
        });

        // Make sure render doesn't crash when remove or add navigation buttons
        cy.get("#showControls2").should("have.text", "true");

        cy.get("#showControls").click();
        cy.get("#showControls2").should("have.text", "false");

        cy.get("#showControls").click();
        cy.get("#showControls2").should("have.text", "true");
    });

    it("graph short description is aria-label", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="g"><shortDescription>A blank graph</shortDescription></graph>
    `,
                },
                "*",
            );
        });
        cy.get("#g-description").should(
            "have.attr",
            "aria-label",
            "A blank graph",
        );
    });

    it("graph shrinks to fit", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
        <graph name="graph1" size="full" />
        <sideBySide>
            <graph name="graph2a" size="full" />
            <graph name="graph2b" size="full" />
        </sideBySide>
        <sideBySide>
            <graph name="graph3a" size="full" />
            <graph name="graph3b" size="full" />
            <graph name="graph3c" size="full" />
            <graph name="graph3d" size="full" />
        </sideBySide>

    `,
                },
                "*",
            );
        });

        const fullWidth = 850;

        cy.get("#graph1")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", fullWidth);

        cy.get("#graph1")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", fullWidth);

        cy.get("#graph2a")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", fullWidth / 2);
        cy.get("#graph2b")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", fullWidth / 2);

        cy.get("#graph2a")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", fullWidth / 2);
        cy.get("#graph2b")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", fullWidth / 2);

        cy.get("#graph3a")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", Math.floor(fullWidth / 4));
        cy.get("#graph3b")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", Math.floor(fullWidth / 4));
        cy.get("#graph3c")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", Math.floor(fullWidth / 4));
        cy.get("#graph3d")
            .invoke("css", "width")
            .then((width) => parseInt(width))
            .should("be.equal", Math.floor(fullWidth / 4));

        cy.get("#graph3a")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", Math.floor(fullWidth / 4));
        cy.get("#graph3b")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", Math.floor(fullWidth / 4));
        cy.get("#graph3c")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", Math.floor(fullWidth / 4));
        cy.get("#graph3d")
            .invoke("css", "height")
            .then((height) => parseInt(height))
            .should("be.equal", Math.floor(fullWidth / 4));
    });

    it("with description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="graph">
        <shortDescription>A graph</shortDescription>
        <description>
            <p>A blank graph.</p>
        </description>
    </graph>

    `,
                },
                "*",
            );
        });

        cy.get("#graph-container [data-test='Description']").should(
            "not.have.attr",
            "open",
        );
        cy.get("#graph-description").should(
            "have.attr",
            "aria-details",
            `graph-description-content`,
        );
        cy.get(`#graph-description-content`).should(
            "contain.text",
            "A blank graph.",
        );

        cy.get("#graph-container [data-test='Description Summary']").click();

        cy.get("#graph-container [data-test='Description']").should(
            "have.attr",
            "open",
        );

        cy.get("#graph-container [data-test='Description']").should(
            "contain.text",
            "A blank graph.",
        );

        cy.get("#graph").click();
        cy.get("#graph-container [data-test='Description']").should(
            "have.attr",
            "open",
        );

        cy.get("#graph-container [data-test='Description Summary']").click();

        cy.get("#graph-container [data-test='Description']").should(
            "not.have.attr",
            "open",
        );
    });

    it("with description, inline", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="graph" displayMode="inline">
        <shortDescription>A graph</shortDescription>
        <description>
            <p>A blank graph.</p>
        </description>
    </graph>

    `,
                },
                "*",
            );
        });

        cy.get("#graph-container [data-test='Description Button']").should(
            "be.visible",
        );
        cy.get("#graph-container [data-test='Description']").should(
            "not.be.visible",
        );
        cy.get("#graph-description").should(
            "have.attr",
            "aria-details",
            `graph-description-content`,
        );
        cy.get(`#graph-description-content`).should(
            "contain.text",
            "A blank graph.",
        );

        cy.get("#graph-container [data-test='Description Button']").click();

        cy.get("#graph-container [data-test='Description']").should(
            "contain.text",
            "A blank graph.",
        );

        cy.get("#graph").click();

        cy.get("#graph-container [data-test='Description']").should(
            "not.be.visible",
        );
    });

    it("without description", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="graph">
        <shortDescription>A graph</shortDescription>
    </graph>

    `,
                },
                "*",
            );
        });

        cy.get("#graph").should("be.visible");
        cy.get("#graph-container [data-test='Description']").should(
            "not.exist",
        );
        cy.get("#graph-container [data-test='Description Button']").should(
            "not.exist",
        );
        cy.get("#graph-description").should("not.have.attr", "aria-details");
    });

    it("without description, inline", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <graph name="graph" displayMode="inline">
        <shortDescription>A graph</shortDescription>
    </graph>

    `,
                },
                "*",
            );
        });

        cy.get("#graph").should("be.visible");
        cy.get("#graph-container [data-test='Description']").should(
            "not.exist",
        );
        cy.get("#graph-container [data-test='Description Button']").should(
            "not.exist",
        );
        cy.get("#graph-description").should("not.have.attr", "aria-details");
    });

    it("half of an axis, with its labels, as it is switched", () => {
        // What is drawn of an axis, in the graph's coordinates: its span, the
        // numbers on its ticks, and which end its label is by.
        function assertAxis(graphName, axis, expected) {
            cy.get(cesc(`#${graphName}`)).then(($graph) => {
                cy.window().should((win) => {
                    const board = Object.values(
                        win.JXG?.boards || win.JXG?.JSXGraph?.boards || {},
                    ).find((b) => b?.containerObj === $graph[0]);
                    expect(board, `board for ${graphName}`).to.exist;

                    const coord = axis === "x" ? 1 : 2;
                    const drawn = Object.values(board.objects).filter(
                        (obj) =>
                            obj.elType === "axis" &&
                            obj.point1.coords.usrCoords[coord] !==
                                obj.point2.coords.usrCoords[coord],
                    );
                    expect(drawn.length, `${axis} axes drawn`).to.equal(
                        expected ? 1 : 0,
                    );
                    if (!expected) {
                        return;
                    }

                    const numbers = drawn[0].defaultTicks.labels
                        .filter((label) => label?.visPropCalc.visible)
                        .map((label) =>
                            Number(label.plaintext.replace("\u2212", "-")),
                        );
                    expect(numbers.length).to.be.greaterThan(1);
                    expect(
                        numbers.some((n) => n < 0),
                        `negative numbers on ${axis}`,
                    ).to.equal(expected.negative);
                    expect(
                        numbers.some((n) => n > 0),
                        `positive numbers on ${axis}`,
                    ).to.equal(expected.positive);

                    const anchor = drawn[0].getLabelAnchor().usrCoords[coord];
                    expect(anchor, `${axis} label`).to.be.closeTo(
                        expected.labelAt,
                        1,
                    );
                });
            });
        }

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <text name="a">a</text>
    <graph name="ends" displayXAxis="negativeOnly" displayYAxis="negativeOnly" showNavigation="false">
      <xLabel>x</xLabel><yLabel>y</yLabel>
    </graph>
    <graph name="starts" displayXAxis="negativeOnly" displayYAxis="negativeOnly" xLabelPosition="left" yLabelPosition="bottom" showNavigation="false">
      <xLabel>x</xLabel><yLabel>y</yLabel>
    </graph>
    <textInput name="disp" prefill="full" />
    <graph name="switched" displayXAxis="$disp" displayYAxis="$disp" showNavigation="false">
      <xLabel>x</xLabel><yLabel>y</yLabel>
    </graph>
    `,
                },
                "*",
            );
        });
        cy.get("#a").should("have.text", "a"); //wait for page to load

        const full = { negative: true, positive: true, labelAt: 10 };
        const positive = { negative: false, positive: true, labelAt: 10 };
        // its label is at the right or the top by default, which is the origin
        const negative = { negative: true, positive: false, labelAt: 0 };

        for (const axis of ["x", "y"]) {
            assertAxis("ends", axis, negative);
            assertAxis("starts", axis, { ...negative, labelAt: -10 });
            assertAxis("switched", axis, full);
        }

        for (const [word, expected] of [
            ["positiveOnly", positive],
            ["negativeOnly", negative],
            ["full", full],
            ["negativeOnly", negative],
            ["none", null],
            ["positiveOnly", positive],
        ]) {
            cy.get("#disp_input").clear().type(`${word}{enter}`);
            for (const axis of ["x", "y"]) {
                assertAxis("switched", axis, expected);
            }
        }
    });
});

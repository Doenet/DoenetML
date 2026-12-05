import { expectNoColorContrastViolations } from "../../support/colorContrast";

/**
 * Dark-mode accessibility coverage for renderers.
 *
 * Each case loads a small DoenetML document exercising one renderer category,
 * switches the harness into dark mode, and runs axe's `color-contrast` rule
 * against the rendered viewer. The grouped, iterating structure keeps every
 * renderer category under WCAG AA contrast enforcement in dark mode without a
 * separate spec file per renderer.
 *
 * Note: axe's `color-contrast` rule evaluates DOM/HTML text. Pure SVG/canvas
 * graphics (JSXGraph interiors) are covered for their HTML labels here; their
 * stroke visibility is driven by the `--canvasText` custom property, which the
 * `data-theme="dark"` switch (set by the viewer) now resolves correctly.
 */
describe(
    "Dark-mode renderer accessibility checks",
    { tags: ["@group5"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.injectAxe();
        });

        function waitForCypressHarness() {
            cy.get("#testRunner_toggleControls").should("exist");
        }

        function loadInDarkMode(doenetML, settleSelector) {
            waitForCypressHarness();
            cy.window().then((win) => {
                win.postMessage({ doenetML, darkMode: "dark" }, "*");
            });
            cy.get('[data-theme="dark"]').should("exist");
            if (settleSelector) {
                cy.get(settleSelector).should("exist");
            }
            // Let JSXGraph / MathJax settle.
            cy.wait(200);
        }

        const cases = [
            {
                name: "inline text, number, boolean, math",
                doenetML: `
<p name="p">Text <number>3.14</number>, <boolean>true</boolean>,
<math>x^2+y^2</math>, <m>\\frac{1}{2}</m>, <em>emphasis</em>,
<q>quote</q>, <c>code</c>.</p>`,
                settle: "#p",
            },
            {
                name: "block & layout: section, list, blockquote, figure",
                doenetML: `
<section name="sec"><title>Heading</title>
<p>Paragraph in a section.</p>
<ol><li>First</li><li>Second</li></ol>
<ul><li>Bullet</li></ul>
<blockQuote>Quoted block.</blockQuote>
</section>`,
                settle: "#sec",
            },
            {
                name: "boxed section — not started (default dark-mode heading color)",
                doenetML: `
<section name="prob" boxed>
  <title>A boxed section</title>
  <p>Some content.</p>
</section>`,
                settle: "#prob",
            },
            {
                name: "collapsible section — not started (default dark-mode heading color)",
                doenetML: `
<aside name="as" collapsible>
  <title>Collapsible aside</title>
  <p>Some content.</p>
</aside>`,
                settle: "#as",
            },
            {
                name: "tabular / table",
                doenetML: `
<tabular name="t">
<row><cell>a</cell><cell>b</cell></row>
<row><cell>1</cell><cell>2</cell></row>
</tabular>`,
                settle: "#t",
            },
            {
                name: "text & math inputs",
                doenetML: `
<p>Text: <textInput name="ti" prefill="hello" /></p>
<p>Math: <mathInput name="mi" prefill="x+1" /></p>`,
                settle: "#ti",
            },
            {
                name: "boolean & choice inputs",
                doenetML: `
<p>Bool: <booleanInput name="bi" /></p>
<choiceInput name="ci">
  <choice>alpha</choice><choice>beta</choice>
</choiceInput>`,
                settle: "#bi",
            },
            {
                name: "slider",
                doenetML: `<slider name="s" from="0" to="10" /><text>after</text>`,
                settle: "#s",
            },
            {
                name: "graph with point, line, circle, polygon, label",
                doenetML: `
<graph name="g">
  <point>(1,2)</point>
  <line through="(0,0) (3,1)" />
  <circle center="(0,0)" radius="2" />
  <polygon vertices="(-3,-3) (-1,-3) (-2,-1)" />
  <label anchor="(2,2)">A label</label>
</graph>`,
                settle: "#g",
            },
            {
                name: "graph with vector, ray, curve, function, angle",
                doenetML: `
<graph name="g2">
  <vector head="(2,3)" tail="(0,0)" />
  <ray endpoint="(0,0)" through="(2,1)" />
  <curve through="(-3,0) (0,2) (3,0)" />
  <function>sin(x)</function>
  <angle radius="1" through="(1,0) (0,0) (0,1)" />
</graph>`,
                settle: "#g2",
            },
            {
                name: "answer with feedback",
                doenetML: `
<problem name="prob"><title>Q</title>
<p>Enter 2: <answer name="ans">2</answer></p>
<feedback condition="true"><p>Some feedback.</p></feedback>
</problem>`,
                settle: "#prob",
            },
            {
                name: "hint and solution",
                doenetML: `
<hint name="h"><title>Hint</title><p>A hint.</p></hint>
<solution name="sol"><p>The solution.</p></solution>`,
                settle: "#h",
            },
            {
                name: "footnote and preformatted text",
                doenetML: `
<p name="fp">A claim<footnote>supporting note</footnote> here.</p>
<pre>preformatted code block</pre>`,
                settle: "#fp",
            },
            {
                name: "graph with curve and function",
                doenetML: `
<graph name="gc">
  <curve through="(-3,2) (0,-2) (3,2)" />
  <function>x^2-3</function>
</graph>`,
                settle: "#gc",
            },
            {
                name: "displayed math with fractions and roots",
                doenetML: `
<p name="dm"><math>(a+b)/(c+d) + sqrt(x^2+y^2)</math></p>
<me name="dme">\\frac{1}{2} + \\sqrt{3}</me>`,
                settle: "#dm",
            },
            {
                name: "orbital diagram",
                doenetML: `
<orbitalDiagram name="od" labels="2s 2p">(u,d) (u, u, u)</orbitalDiagram>`,
                settle: "#od",
            },
            {
                name: "image, list, and reference text",
                doenetML: `
<ul name="ul"><li>alpha</li><li>beta</li></ul>
<p>An <em>emphasized</em> and <alert>alert</alert> phrase.</p>`,
                settle: "#ul",
            },
            {
                name: "external and internal reference links",
                doenetML: `
<p name="rp">See <ref to="http://doenet.org">Doenet</ref> and
<ref to="http://example.com">an example</ref>.</p>`,
                settle: "#rp",
            },
            {
                name: "subsetOfRealsInput number line",
                doenetML: `
<subsetOfRealsInput name="sri" variable="t" prefill="t > 0" />`,
                settle: "#sri",
            },
            {
                name: "matrix and fraction inputs",
                doenetML: `
<p><matrixInput name="m" numRows="2" numColumns="2" /></p>
<p><fractionInput name="f" /></p>`,
                settle: "#m",
            },
            {
                name: "DoenetML tag elements (.doenet-tag green text)",
                doenetML: `
<p name="tp">Use <tag>point</tag> for a point,
<tage>image</tage> for a self-closing tag,
and <tagc>section</tagc> to close one.</p>`,
                settle: "#tp",
            },
            {
                name: "orbitalDiagramInput (interactive orbital diagram)",
                doenetML: `
<orbitalDiagramInput name="odi" />`,
                settle: "#odi",
            },
            {
                name: "spreadsheet with headers and formula",
                doenetML: `
<spreadsheet name="ss">
    <row header>
        <cell>Item</cell>
        <cell>Value</cell>
        <cell>Double</cell>
    </row>
    <row>
        <cell>Alpha</cell>
        <cell>42</cell>
        <cell>=B2*2</cell>
    </row>
    <row>
        <cell>Beta</cell>
        <cell>7</cell>
        <cell>=B3*2</cell>
    </row>
</spreadsheet>`,
                settle: "#ss",
            },
            {
                name: "parsons",
                doenetML: `
<parsons name="p">
  <label>Order the steps</label>
  <statement><p>Start here</p></statement>
  <block><p>first</p></block>
  <block><p>second</p></block>
  <block isDistractor><p>wrong</p></block>
</parsons>`,
                settle: "#p",
            },
            {
                name: "matching",
                doenetML: `
<matching name="m">
  <label>Match each event with its year</label>
  <match><premise>Louisiana Purchase</premise><response>1803</response></match>
  <match><premise>Battle of Gettysburg</premise><response>1863</response></match>
  <match><response>1776</response></match>
</matching>`,
                settle: "#m",
            },
            {
                name: "cardSort",
                doenetML: `
<cardSort name="s" shuffleOrder="false" matchPartial showItemFeedback showNumPiles>
  <label>Sort the cards by kind</label>
  <pile><card>apple</card><card>banana</card></pile>
  <pile><card>carrot</card><card>potato</card></pile>
  <card>granite</card>
</cardSort>`,
                settle: "#s",
                // Piles, a "Check this card" mark and the pool notice.
                act() {
                    const card = (slot) =>
                        `#s [data-test="matching-premises"] [data-premise-slot="${slot}"]`;
                    for (const [slot, choice] of [
                        [1, "New pile"],
                        [2, "Pile 1: apple"],
                        [5, "Pile 1: apple and 1 more"],
                    ]) {
                        cy.get(
                            `${card(slot)} [data-test="matching-select"]`,
                        ).select(choice);
                        cy.get(
                            `${card(slot)} [data-test="matching-apply"]`,
                        ).click();
                    }
                    cy.get("#s_button").click();
                    cy.get('#s [data-test="matching-feedback"]').should(
                        "exist",
                    );
                    cy.get('#s [data-test="cardsort-not-placed"]').should(
                        "exist",
                    );
                },
            },
        ];

        for (const testCase of cases) {
            it(`dark mode: ${testCase.name}`, () => {
                loadInDarkMode(testCase.doenetML, testCase.settle);
                // Some cases act first, to bring up what only shows later.
                testCase.act?.();
                expectNoColorContrastViolations(".doenet-viewer");
            });
        }

        // axe does not measure outlines, so the matching's focus ring and
        // drop-target outline are measured here (WCAG 1.4.11, at least 3:1
        // against the canvas), in both modes.
        function relativeLuminance(cssColor) {
            const [r, g, b] = cssColor
                .match(/rgba?\(([^)]+)\)/)[1]
                .split(",")
                .slice(0, 3)
                .map((x) => parseFloat(x) / 255)
                .map((c) =>
                    c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
                );
            return 0.2126 * r + 0.7152 * g + 0.0722 * b;
        }
        function contrast(a, b) {
            const [l1, l2] = [relativeLuminance(a), relativeLuminance(b)].sort(
                (x, y) => y - x,
            );
            return (l1 + 0.05) / (l2 + 0.05);
        }
        function canvasColor() {
            return cy.get(".doenet-viewer").then(($viewer) => {
                const bg = getComputedStyle($viewer[0]).backgroundColor;
                // a transparent viewer shows the page's white
                return /rgba\([^)]*,\s*0\)$/.test(bg) || bg === "transparent"
                    ? "rgb(255, 255, 255)"
                    : bg;
            });
        }

        for (const mode of ["dark", "light"]) {
            it(`${mode} mode: matching focus ring and drop-target outline reach 3:1`, () => {
                waitForCypressHarness();
                cy.window().then((win) => {
                    win.postMessage(
                        {
                            doenetML: `
<matching name="m">
  <label>Match each event with its year</label>
  <match><premise>Louisiana Purchase</premise><response>1803</response></match>
  <match><premise>Battle of Gettysburg</premise><response>1863</response></match>
</matching>`,
                            darkMode: mode,
                        },
                        "*",
                    );
                });
                cy.get(`[data-theme="${mode}"]`).should("exist");
                cy.get("#m").should("exist");
                canvasColor().then((canvas) => {
                    // A real Tab from the select reaches its Match button
                    // with :focus-visible.
                    cy.get('#m [data-test="matching-select"]').first().focus();
                    cy.press(Cypress.Keyboard.Keys.TAB);
                    cy.focused()
                        .should("have.attr", "data-test", "matching-apply")
                        .then(($button) => {
                            // jQuery has no :focus-visible; ask the element
                            expect(
                                $button[0].matches(":focus-visible"),
                            ).to.equal(true);
                            const style = getComputedStyle($button[0]);
                            expect(style.outlineStyle).to.equal("solid");
                            expect(
                                contrast(style.outlineColor, canvas),
                                `focus ring ${style.outlineColor} on ${canvas}`,
                            ).to.be.at.least(3);
                        });
                    cy.get('#m [data-test="matching-response"]')
                        .first()
                        .then(($response) => {
                            $response.addClass("matching-drop-target");
                            const style = getComputedStyle($response[0]);
                            expect(
                                contrast(style.outlineColor, canvas),
                                `drop target ${style.outlineColor} on ${canvas}`,
                            ).to.be.at.least(3);
                            $response.removeClass("matching-drop-target");
                        });
                });
                // the pending cue and the Check Work refusal pass axe too
                cy.get('#m [data-test="matching-select"]').first().select(1);
                cy.get('#m [data-test="matching-pending-note"]').should(
                    "exist",
                );
                cy.get("#m_button").click();
                cy.get('#m [data-test="matching-check-blocked"]').should(
                    "exist",
                );
                expectNoColorContrastViolations(".doenet-viewer");
            });
        }

        it("dark mode: parsons with the keyboard shortcuts open", () => {
            loadInDarkMode(
                `
<parsons name="p">
  <label>Order the steps</label>
  <block><p>first</p></block>
  <block><p>second</p></block>
</parsons>`,
                "#p",
            );
            cy.get('#p [data-test="parsons-shortcuts-toggle"]').click();
            cy.get('#p [data-test="parsons-shortcuts"]').should("be.visible");
            expectNoColorContrastViolations(".doenet-viewer");
        });

        // axe's `color-contrast` rule reads text only, so the focus rings and
        // the drag-and-drop indicators (WCAG 1.4.11, 3:1 against the canvas)
        // are measured here from their computed colors.
        it("dark mode: parsons focus rings and drop indicators reach 3:1", () => {
            function luminance(rgb) {
                const [r, g, b] = rgb
                    .match(/[\d.]+/g)
                    .slice(0, 3)
                    .map((v) => {
                        const c = Number(v) / 255;
                        return c <= 0.04045
                            ? c / 12.92
                            : ((c + 0.055) / 1.055) ** 2.4;
                    });
                return 0.2126 * r + 0.7152 * g + 0.0722 * b;
            }
            function contrast(a, b) {
                const [la, lb] = [luminance(a), luminance(b)];
                return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
            }
            function canvasColor() {
                return getComputedStyle(
                    Cypress.$('#p [data-test="parsons-solution"]')[0],
                ).backgroundColor;
            }
            function pressTab(shift = false) {
                for (const type of ["keyDown", "keyUp"]) {
                    cy.wrap(null).then(() =>
                        Cypress.automation("remote:debugger:protocol", {
                            command: "Input.dispatchKeyEvent",
                            params: {
                                type,
                                key: "Tab",
                                code: "Tab",
                                windowsVirtualKeyCode: 9,
                                modifiers: shift ? 8 : 0,
                            },
                        }),
                    );
                }
            }
            function expectVisibleFocusRing() {
                cy.focused().should(($el) => {
                    expect($el[0].closest("#p"), "focus inside the parsons").to
                        .exist;
                    const style = getComputedStyle($el[0]);
                    expect(style.outlineStyle).eq("solid");
                    const ratio = contrast(style.outlineColor, canvasColor());
                    expect(
                        ratio,
                        `focus ring ${style.outlineColor} on ${canvasColor()}`,
                    ).gte(3);
                });
            }

            loadInDarkMode(
                `
<parsons name="p">
  <label>Order the steps</label>
  <block><p>first</p></block>
  <block><p>second</p></block>
</parsons>`,
                "#p",
            );

            // From the keyboard, so `:focus-visible` applies. The blocks and
            // their buttons come before the shortcuts toggle, so step back
            // from it: the last block's button, then that block, then
            // forward again to the toggle. (The check-work button after the
            // toggle is the shared one every answer uses, not drawn here.)
            cy.get('#p [data-test="parsons-shortcuts-toggle"]').focus();
            pressTab(true);
            cy.focused().should("have.class", "parsons-control");
            expectVisibleFocusRing();
            pressTab(true);
            cy.focused().should("have.attr", "data-test", "parsons-block");
            expectVisibleFocusRing();
            pressTab();
            pressTab();
            cy.focused().should(
                "have.attr",
                "data-test",
                "parsons-shortcuts-toggle",
            );
            expectVisibleFocusRing();

            // The drag-and-drop indicators exist only mid-drag, so their
            // classes are given to stand-ins inside the viewer.
            cy.get("#p").then(($p) => {
                const holder = document.createElement("div");
                holder.innerHTML = `
<div class="parsons-area parsons-area-drop-target"></div>
<div class="parsons-block parsons-block-dragging">x</div>
<div class="parsons-drop-indicator"></div>`;
                $p[0].closest(".doenet-viewer").appendChild(holder);
                const canvas = canvasColor();
                const [area, dragged, indicator] = holder.children;
                for (const [what, color] of [
                    ["drop outline", getComputedStyle(area).outlineColor],
                    ["dragged outline", getComputedStyle(dragged).outlineColor],
                    [
                        "drop indicator",
                        getComputedStyle(indicator).backgroundColor,
                    ],
                ]) {
                    expect(
                        contrast(color, canvas),
                        `${what} ${color} on ${canvas}`,
                    ).gte(3);
                }
                expect(getComputedStyle(area).outlineStyle).eq("dashed");
                expect(getComputedStyle(dragged).outlineStyle).eq("solid");
                holder.remove();
            });
        });
    },
);

describe(
    "Virtual keyboard dark-mode appearance and accessibility",
    { tags: ["@group5"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.injectAxe();
        });

        function waitForCypressHarness() {
            cy.get("#testRunner_toggleControls").should("exist");
        }

        function loadWithMathInput(darkMode) {
            waitForCypressHarness();
            cy.window().then((win) => {
                win.postMessage(
                    {
                        doenetML: `<p><mathInput name="mi" /></p>`,
                        darkMode,
                    },
                    "*",
                );
            });
            cy.get("#mi").should("exist");
        }

        function openKeyboardTray() {
            // The open-keyboard-button peeks above the tray.
            cy.get(".open-keyboard-button").click();
            cy.get("#virtual-keyboard-tray.open").should("exist");
        }

        it("tray uses white background in light mode (regression)", () => {
            loadWithMathInput("light");
            openKeyboardTray();
            cy.get("#virtual-keyboard-tray").should(
                "have.css",
                "background-color",
                "rgb(255, 255, 255)",
            );
        });

        it("tray uses dark background in dark mode", () => {
            loadWithMathInput("dark");
            openKeyboardTray();
            cy.get("#virtual-keyboard-tray").should(
                "have.css",
                "background-color",
                "rgb(30, 30, 30)",
            );
        });

        it("tray updates when dark mode changes after mount", () => {
            loadWithMathInput("light");
            openKeyboardTray();
            cy.get("#virtual-keyboard-tray").should(
                "have.css",
                "background-color",
                "rgb(255, 255, 255)",
            );

            cy.window().then((win) => {
                win.postMessage({ darkMode: "dark" }, "*");
            });

            cy.get("#virtual-keyboard-tray").should(
                "have.css",
                "background-color",
                "rgb(30, 30, 30)",
            );
        });

        it("key faces use dark background in dark mode", () => {
            loadWithMathInput("dark");
            openKeyboardTray();
            // Key buttons don't carry the keyboard-button class in HTML — it
            // comes from @apply in CSS. Use .keyboard-region button to target
            // regular (non-special) keys in the grid area.
            cy.get("#virtual-keyboard-tray .keyboard-region button")
                .first()
                .should("have.css", "background-color", "rgb(45, 45, 45)");
        });

        it("key text is white in dark mode", () => {
            loadWithMathInput("dark");
            openKeyboardTray();
            cy.get("#virtual-keyboard-tray .keyboard-region button")
                .first()
                .should("have.css", "color", "rgb(255, 255, 255)");
        });

        it("virtual keyboard passes axe color-contrast in dark mode", () => {
            loadWithMathInput("dark");
            openKeyboardTray();
            // Let MathJax finish rendering math key labels.
            cy.wait(300);
            cy.checkA11y(
                ["#virtual-keyboard-tray"],
                {
                    runOnly: { type: "rule", values: ["color-contrast"] },
                    includedImpacts: ["critical", "serious", "moderate"],
                },
                (violations) => {
                    expect(
                        violations,
                        violations
                            .map(
                                (v) =>
                                    `${v.id}: ${v.nodes.map((n) => n.html).join(", ")}`,
                            )
                            .join("\n"),
                    ).to.have.length(0);
                },
            );
        });
    },
);

describe(
    "Check-work button states — dark-mode contrast",
    { tags: ["@group5"] },
    () => {
        const DOENETML = `
<p>Enter <m>2</m>: <answer name="ans"><mathInput name="mi" />2</answer></p>
<p>Enter <m>x+y</m>: <answer name="ans2"><mathInput name="mi2" />x+y</answer></p>
<p>Disabled: <answer name="ans_disabled" disabled><mathInput name="mi_disabled" />42</answer></p>`;

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.injectAxe();
            cy.get("#testRunner_toggleControls").should("exist");
            cy.window().then((win) => {
                win.postMessage({ doenetML: DOENETML, darkMode: "dark" }, "*");
            });
            cy.get('[data-theme="dark"]').should("exist");
            cy.get("#mi").should("exist");
        });

        function checkContrast() {
            cy.checkA11y(
                [".doenet-viewer"],
                {
                    runOnly: { type: "rule", values: ["color-contrast"] },
                    includedImpacts: [
                        "critical",
                        "serious",
                        "moderate",
                        "minor",
                    ],
                },
                (violations) => {
                    expect(
                        violations,
                        JSON.stringify(
                            violations.map((v) => ({
                                id: v.id,
                                nodes: v.nodes.map((n) => n.html),
                            })),
                            null,
                            2,
                        ),
                    ).to.have.length(0);
                },
                true,
            );
        }

        it("dark mode: correct check-work button", () => {
            cy.get("#mi textarea").type("2{enter}", { force: true });
            cy.get(".check-work-correct").should("exist");
            checkContrast();
        });

        it("dark mode: incorrect check-work button", () => {
            cy.get("#mi textarea").type("99{enter}", { force: true });
            cy.get(".check-work-incorrect").should("exist");
            checkContrast();
        });

        it("dark mode: mixed correct and incorrect check-work buttons", () => {
            cy.get("#mi textarea").type("2{enter}", { force: true });
            cy.get(".check-work-correct").should("exist");
            cy.get("#mi2 textarea").type("99{enter}", { force: true });
            cy.get(".check-work-incorrect").should("exist");
            checkContrast();
        });

        it("dark mode: disabled check-work button", () => {
            cy.get(".check-work-unvalidated:disabled").should("exist");
            checkContrast();
        });
    },
);

describe(
    "Graph handles react to live dark-mode changes",
    { tags: ["@group5"] },
    () => {
        const DOENETML = `
<graph name="g">
  <curve through="(1,5) (-3,-6) (1,0) (-6,3)">
    <bezierControls alwaysVisible>(3,-3) (-2,4) (5,3) (3,3)</bezierControls>
  </curve>
</graph>`;

        function assertVisiblePointFillIncludesColor(expectedColor) {
            cy.window().should((win) => {
                const boards = Object.values(win.JXG?.boards ?? {});
                expect(
                    boards.length,
                    "number of JSXGraph boards",
                ).to.be.greaterThan(0);

                const colors = boards.flatMap((board) =>
                    (board.objectsList ?? [])
                        .filter(
                            (obj) =>
                                obj?.elType === "point" &&
                                obj?.visProp?.visible &&
                                obj?.visProp?.fillcolor &&
                                obj.visProp.fillcolor !== "none",
                        )
                        .map((obj) =>
                            String(obj.visProp.fillcolor).toLowerCase(),
                        ),
                );
                expect(
                    colors,
                    `visible point fills (expecting ${expectedColor}): ${colors.join(", ")}`,
                ).to.include(expectedColor);
            });
        }

        it("bezier handles update after a dark-mode toggle", () => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.get("#testRunner_toggleControls").should("exist");

            cy.window().then((win) => {
                win.postMessage({ doenetML: DOENETML, darkMode: "light" }, "*");
            });
            cy.get("#g").should("exist");

            assertVisiblePointFillIncludesColor("#404040");

            cy.window().then((win) => {
                win.postMessage({ darkMode: "dark" }, "*");
            });
            cy.get('[data-theme="dark"]').should("exist");

            assertVisiblePointFillIncludesColor("#b0b0b0");
        });
    },
);

describe(
    "Error banner — light and dark mode contrast",
    { tags: ["@group5"] },
    () => {
        // <bad> is an unrecognised tag; the core emits an error diagnostic which
        // causes DocViewer to render the "This document contains errors!" banner.
        const ERROR_DOENETML = `<p name="p">Hello</p><bad />`;

        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.injectAxe();
        });

        function loadAndWaitForErrorBanner(darkMode) {
            cy.get("#testRunner_toggleControls").should("exist");
            cy.window().then((win) => {
                win.postMessage({ doenetML: ERROR_DOENETML, darkMode }, "*");
            });
            if (darkMode === "dark") {
                cy.get('[data-theme="dark"]').should("exist");
            }
            // The error banner appears once the document and diagnostics are ready.
            cy.contains("This document contains errors!").should("be.visible");
        }

        it("light mode: error banner passes color-contrast", () => {
            loadAndWaitForErrorBanner("light");
            cy.checkA11y(
                [".doenet-viewer"],
                {
                    runOnly: { type: "rule", values: ["color-contrast"] },
                    includedImpacts: [
                        "critical",
                        "serious",
                        "moderate",
                        "minor",
                    ],
                },
                (violations) => {
                    expect(
                        violations,
                        JSON.stringify(
                            violations.map((v) => ({
                                id: v.id,
                                nodes: v.nodes.map((n) => n.html),
                            })),
                            null,
                            2,
                        ),
                    ).to.have.length(0);
                },
                true,
            );
        });

        it("dark mode: error banner passes color-contrast", () => {
            loadAndWaitForErrorBanner("dark");
            cy.checkA11y(
                [".doenet-viewer"],
                {
                    runOnly: { type: "rule", values: ["color-contrast"] },
                    includedImpacts: [
                        "critical",
                        "serious",
                        "moderate",
                        "minor",
                    ],
                },
                (violations) => {
                    expect(
                        violations,
                        JSON.stringify(
                            violations.map((v) => ({
                                id: v.id,
                                nodes: v.nodes.map((n) => n.html),
                            })),
                            null,
                            2,
                        ),
                    ).to.have.length(0);
                },
                true,
            );
        });
    },
);

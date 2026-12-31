/**
 * `EditorViewer/editorViewerAccessibilityReport.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 */
import { loadPrototype } from "./prototype";
describe(
    "Prototype EditorViewer WCAG Violations notification and accessibility report",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");

            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_showEditor").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();
        });

        function hoverAccessibilityDiagnostic(selector) {
            cy.get(selector)
                .should("exist")
                .then(($marker) => {
                    const rect = $marker[0].getBoundingClientRect();

                    cy.get(".cm-content")
                        .trigger("mousemove", {
                            clientX: rect.left + rect.width / 2,
                            clientY: rect.top + rect.height / 2,
                            force: true,
                        })
                        .wait(200);
                });
        }

        function postDiagnosticsFixture() {
            loadPrototype(`
            <styleDefinition styleNumber="200" textColor="#ff9900" />
            <text name="p200" styleNumber="200">Low contrast text</text>
            <sequence length="n" />
            <p><figure /></p>
            <bad />
            `);
        }

        it("displays WCAG Violation notification when contrast violations exist", () => {
            loadPrototype(`
<styleDefinition styleNumber="100" textColor="#ff9900" />
<text name="p100" styleNumber="100">Low contrast text</text>
`);

            cy.get("#p100").should("contain.text", "Low contrast text");

            cy.get(".accessibility-status-button.has-level-1-issues").should(
                "exist",
            );
            cy.get(".accessibility-status-button.has-level-1-issues").should(
                "contain.text",
                "WCAG",
            );
            cy.get(".accessibility-status-button")
                .invoke("attr", "title")
                .should(
                    "match",
                    /WCAG AA accessibility violation identified\. Click to open accessibility report\./,
                );
        });

        it("does not display WCAG Violation notification when no violations exist", () => {
            loadPrototype(`
<styleDefinition styleNumber="101" textColor="#111111" />
<text name="p101" styleNumber="101">Good contrast text</text>
`);

            cy.get("#p101").should("contain.text", "Good contrast text");

            cy.get(".accessibility-status-button.has-level-1-issues").should(
                "not.exist",
            );
            cy.get(".accessibility-status-button.no-level-1-issues").should(
                "exist",
            );
            cy.get(".accessibility-status-button")
                .invoke("attr", "title")
                .should(
                    "match",
                    /Click to open accessibility report\. No accessibility issues were found\./,
                );
        });

        it("diagnosticsSummaryCallback reports level 1 accessibility issue", () => {
            loadPrototype(`
<styleDefinition styleNumber="112" textColor="#ff9900" />
<text name="p112" styleNumber="112">Low contrast text</text>
`);

            cy.get("#p112").should("contain.text", "Low contrast text");

            cy.window().should((win) => {
                expect(
                    win.returnDiagnosticsSummaryCallbackValue()
                        ?.accessibilityLevel1Count,
                ).eq(1);
            });
        });

        it("diagnosticsSummaryCallback reports no level 1 accessibility issue", () => {
            loadPrototype(`
<styleDefinition styleNumber="113" textColor="#111111" />
<text name="p113" styleNumber="113">Good contrast text</text>
`);

            cy.get("#p113").should("contain.text", "Good contrast text");

            cy.window().should((win) => {
                expect(
                    win.returnDiagnosticsSummaryCallbackValue()
                        ?.accessibilityLevel1Count,
                ).eq(0);
            });
        });

        it("diagnosticsSummaryCallback reports warning", () => {
            loadPrototype(`
    <text name="t">hello</text>
    <ray endpoint="(0,0)" direction="(1,1)" through="(2,3)" />
`);

            cy.get("#t").should("contain.text", "hello");

            cy.window().should((win) => {
                const diagnosticsSummary =
                    win.returnDiagnosticsSummaryCallbackValue();
                expect(diagnosticsSummary?.warningsCount).eq(1);
                expect(diagnosticsSummary?.errorsCount).eq(0);
                expect(diagnosticsSummary?.infosCount).eq(0);
            });
        });

        it("diagnosticsSummaryCallback reports error", () => {
            loadPrototype(`
    <text name="t">hello</text>
    <abc />
`);

            cy.get("#t").should("contain.text", "hello");

            cy.window().should((win) => {
                const diagnosticsSummary =
                    win.returnDiagnosticsSummaryCallbackValue();
                expect(diagnosticsSummary?.warningsCount).eq(0);
                expect(diagnosticsSummary?.errorsCount).eq(1);
                expect(diagnosticsSummary?.infosCount).eq(0);
            });
        });

        it("diagnosticsSummaryCallback fires on each diagnostics update, including when counts are unchanged", () => {
            const sourceA = `<textInput /><text name="t">hello</text>`;
            loadPrototype(sourceA);

            cy.get("#t").should("contain.text", "hello");

            // First call: textInput without a label is one level-1 violation.
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                expect(calls).to.have.length(1);
                expect(calls[0].summary.accessibilityLevel1Count).to.eq(1);
                expect(calls[0].doenetML).to.eq(sourceA);
            });

            // Type at the end of the editor and force a viewer update.
            cy.get(".cm-content").click().type("{ctrl+end}abc", { delay: 10 });
            cy.get('[data-test="Viewer Update Button"]').click();

            // Second call: same accessibility counts, but the callback must
            // still fire because diagnostics were re-emitted by the viewer.
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                expect(calls).to.have.length(2);
                expect(calls[1].summary.accessibilityLevel1Count).to.eq(1);
                expect(calls[1].doenetML).to.eq(sourceA + "abc");
            });

            // Add a second unlabeled input and update again.
            cy.get(".cm-content")
                .click()
                .type("{ctrl+end}<mathInput />", { delay: 10 });
            cy.get('[data-test="Viewer Update Button"]').click();

            // Third call: a new violation, so the count goes up.
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                expect(calls).to.have.length(3);
                expect(
                    calls[2].summary.accessibilityLevel1Count,
                ).to.be.greaterThan(calls[1].summary.accessibilityLevel1Count);
                expect(calls[2].doenetML).to.eq(
                    sourceA + "abc" + "<mathInput />",
                );
            });

            // Toggling an unrelated parent control re-renders CypressTest (and
            // thus EditorViewer) without changing diagnostics. The callback
            // must not fire — guards against `initialDiagnostics`'s default
            // `[]` (or an inline-callback identity) refiring the effect.
            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_darkMode").click();
            cy.get("#testRunner_darkMode").click();
            cy.get("#testRunner_toggleControls").click();
            cy.wait(200);
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                expect(calls).to.have.length(3);
            });
        });

        it("diagnosticsSummaryCallback's doenetML pairs with the source the viewer rendered, not the editor buffer", () => {
            const sourceA = `<textInput /><text name="t">hello</text>`;
            loadPrototype(sourceA);

            cy.get("#t").should("contain.text", "hello");

            // First call: viewer just rendered sourceA, so doenetML must be sourceA.
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                expect(calls).to.have.length(1);
                expect(calls[0].doenetML).to.eq(sourceA);
            });

            // Type into the editor WITHOUT clicking the viewer update button.
            // The viewer is still rendering sourceA, so any callback that fires
            // now must report sourceA — not the (newer) editor buffer.
            const appended = "<mathInput />";
            cy.get(".cm-content")
                .click()
                .type("{ctrl+end}" + appended, { delay: 10 });
            cy.wait(300);
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                for (const call of calls) {
                    expect(call.doenetML).to.eq(sourceA);
                }
            });

            // Now click the viewer update button: viewer re-renders with the
            // buffer, and the next callback's doenetML must be the new source.
            cy.get('[data-test="Viewer Update Button"]').click();
            cy.window().should((win) => {
                const calls = win.returnDiagnosticsSummaryCallbackCalls();
                const last = calls[calls.length - 1];
                expect(last.doenetML).to.eq(sourceA + appended);
            });
        });

        it("displays accessibility report with WCAG AA Violations section", () => {
            loadPrototype(`
<styleDefinition styleNumber="102" textColor="#ff9900" />
<text name="p102" styleNumber="102">Low contrast text</text>
`);

            cy.get("#p102").should("contain.text", "Low contrast text");

            cy.get(".accessibility-status-button").click();

            cy.contains("h3", /Accessibility violations\s*\(WCAG AA\)/i).should(
                "exist",
            );
            cy.contains("Style definition 102").should("exist");
            cy.contains("insufficient contrast").should("exist");
        });

        it("displays Other Accessibility Issues section when level 2 issues exist", () => {
            loadPrototype(`
<textInput name="ti"><shortDescription>have math <math>x^2</math></shortDescription></textInput>
`);

            cy.get("#ti").should("be.visible");

            cy.get(".accessibility-status-button").click();

            cy.contains("None found").should("exist");
            cy.contains("h3", "Other accessibility issues").should("exist");
            cy.contains(
                "Short descriptions should not contain math components",
            ).should("exist");
        });

        it("matches the tooltip heading color to level 1 accessibility diagnostics", () => {
            loadPrototype(`
<styleDefinition styleNumber="108" textColor="#ff9900" />
<text name="p108" styleNumber="108">Contrast violation</text>
`);

            cy.get("#p108").should("contain.text", "Contrast violation");
            cy.get(".accessibility-status-button").click();

            hoverAccessibilityDiagnostic(
                ".cm-doenet-accessibility-diagnostic-level-1",
            );

            cy.get(".cm-tooltip-lint .cm-lint-tooltip .heading")
                .should("contain.text", "WCAG AA Accessibility Violation")
                .should("have.css", "color", "rgb(91, 33, 182)");

            cy.get(
                ".cm-tooltip-lint .cm-diagnostic:has(.cm-lint-tooltip .heading.accessibility-level-1)",
            ).should("have.css", "border-left-color", "rgb(91, 33, 182)");
        });

        it("exposes accessible tab semantics and labels in diagnostics tab strip", () => {
            postDiagnosticsFixture();

            cy.get("#errors").click();

            cy.get(".footer-icons")
                .should("have.attr", "role", "tablist")
                .and("have.class", "is-open");

            cy.get("#errors")
                .should("have.attr", "role", "tab")
                .invoke("attr", "aria-label")
                .should("match", /^Errors: \d+$/);
            cy.get("#warnings")
                .should("have.attr", "role", "tab")
                .invoke("attr", "aria-label")
                .should("match", /^Warnings: \d+$/);
            cy.get("#info")
                .should("have.attr", "role", "tab")
                .invoke("attr", "aria-label")
                .should("match", /^Info: \d+$/);
            cy.get("#accessibility")
                .should("have.attr", "role", "tab")
                .invoke("attr", "aria-label")
                .should("match", /^Accessibility: \d+$/);

            cy.get(".footer-icons [role='tab'][aria-selected='true']").should(
                "have.length",
                1,
            );
            cy.get("#errors")
                .click()
                .should("have.attr", "aria-selected", "true");
            cy.get("#warnings")
                .click()
                .should("have.attr", "aria-selected", "true");
            cy.get("#errors").should("have.attr", "aria-selected", "false");
        });

        it("supports keyboard navigation and keyboard close for diagnostics tab strip", () => {
            postDiagnosticsFixture();

            // Posting the fixture mounts a new editor, and Ariakit registers
            // its tabs for arrow-key navigation only on the next animation
            // frame: an arrow key before then is ignored. Wait for the
            // fixture's diagnostics (the document has loaded) and for the
            // strip's roving tabindex (a single tab stop: Ariakit sets
            // tabindex -1 on the other tabs once it has registered them)
            // before pressing a key.
            cy.get("#errors")
                .invoke("attr", "aria-label")
                .should("match", /^Errors: [1-9]\d*$/);
            cy.get(".footer-icons [role='tab']:not([tabindex='-1'])").should(
                "have.length",
                1,
            );

            cy.get("#errors").focus();
            cy.focused().should("have.attr", "id", "errors");

            // Ariakit's TabList uses selectOnMove by default: arrow keys move
            // focus AND select the new tab. With the panel mounted open on
            // help by default, right-arrowing to "warnings" both selects it
            // and switches the visible panel content — no Enter required to
            // open.
            cy.focused().type("{rightarrow}");
            cy.focused().should("have.attr", "id", "warnings");
            cy.get("#warnings").should("have.attr", "aria-selected", "true");
            // A warning's entry in the open panel. Not `cy.contains("Warning")`,
            // which also finds the empty panel's "No Warnings", and so passed
            // only when it looked before the diagnostics came.
            cy.get("[data-test='Warning 0']").should("be.visible");

            // Close affordance: pressing Enter on the focused active tab
            // closes the panel (the close-X button was removed in the footer
            // redesign).
            cy.focused().type("{enter}");

            cy.get(".footer-icons").should("not.have.class", "is-open");
            cy.get(".diagnostics-response-tabs-panels").should("not.exist");
        });

        it("passes full axe scan on diagnostics tab strip", () => {
            postDiagnosticsFixture();

            cy.injectAxe();
            cy.get(".footer-icons").should("be.visible");
            cy.checkA11y(".footer-icons", {
                includedImpacts: ["critical", "serious", "moderate", "minor"],
            });
        });

        it("displays error message with proper contrast for code formatting in backticks", () => {
            loadPrototype(`<bad />`);

            // Open the errors tab by finding the tab with id="errors"
            cy.get("#errors").should("exist").click();

            // Verify error message appears in the diagnostic list with backtick formatting
            cy.contains("Invalid component type:")
                .should("exist")
                .invoke("parent")
                .then(($messageSpan) => {
                    // Check that the code element exists within the message
                    cy.wrap($messageSpan)
                        .find("code")
                        .should("contain.text", "<bad>");
                });

            // Find and hover over the error diagnostic in the editor (find any cm-lintRange)
            cy.get(".cm-lintRange")
                .should("exist")
                .first()
                .then(($marker) => {
                    const rect = $marker[0].getBoundingClientRect();

                    cy.get(".cm-content")
                        .trigger("mousemove", {
                            clientX: rect.left + rect.width / 2,
                            clientY: rect.top + rect.height / 2,
                            force: true,
                        })
                        .wait(200);
                });

            // Verify tooltip is visible with the error message
            // Note: There may be multiple diagnostics (LSP warning + Doenet error),
            // so we check that at least one contains the error with backtick formatting
            cy.get(".cm-tooltip-lint .cm-lint-body").should("exist");

            cy.get(".cm-tooltip-lint")
                .should("contain.text", "Invalid component type:")
                .find("code")
                .should("exist")
                .should("contain.text", "<bad>");

            // Run accessibility checks on the diagnostic list and tooltip
            // Focus on color-contrast rule to ensure code formatting meets WCAG AA
            cy.injectAxe();
            cy.get(".diagnostics-response-tabs-container").should("be.visible");
            cy.checkA11y(".diagnostics-response-tabs-container", {
                runOnly: {
                    type: "rule",
                    values: ["color-contrast"],
                },
                includedImpacts: ["critical", "serious", "moderate", "minor"],
            });
            cy.get(".cm-tooltip-lint").should("be.visible");
            cy.checkA11y(".cm-tooltip-lint", {
                runOnly: {
                    type: "rule",
                    values: ["color-contrast"],
                },
                includedImpacts: ["critical", "serious", "moderate", "minor"],
            });
        });

        it("displays warning tooltip for figure inside paragraph and passes accessibility scan", () => {
            loadPrototype(`<p><figure /></p>`);

            // Open warnings panel to show warning list entry
            cy.get("#warnings").should("exist").click();
            cy.get("[data-test='Warning 0']")
                .should("be.visible")
                .and("contain.text", "<figure>");

            // Hover warning marker for <figure> and verify warning tooltip heading
            hoverAccessibilityDiagnostic(".cm-lintRange-warning");
            cy.get(".cm-tooltip-lint .cm-lint-tooltip .heading")
                .should("exist")
                .should("contain.text", "Warning");

            // Run accessibility scanner on warning panel and tooltip
            cy.injectAxe();
            cy.get(".diagnostics-response-tabs-container").should("be.visible");
            cy.checkA11y(".diagnostics-response-tabs-container", {
                runOnly: {
                    type: "rule",
                    values: ["color-contrast"],
                },
                includedImpacts: ["critical", "serious", "moderate", "minor"],
            });
            cy.get(".cm-tooltip-lint").should("be.visible");
            cy.checkA11y(".cm-tooltip-lint", {
                runOnly: {
                    type: "rule",
                    values: ["color-contrast"],
                },
                includedImpacts: ["critical", "serious", "moderate", "minor"],
            });
        });

        // The author text below is markdown and HTML that must stay inert
        // wherever a diagnostic shows it: no link, no javascript: href, no
        // image. The original reaches "Invalid value" through an
        // updateValue's target; the cells core rejects that updateValue at
        // load (it can never act, ACTIONS-1.6), so the safety check is run on
        // that load error and on a repro that still reaches "Invalid value"
        // with the author text in it (a displayDigits that isn't a number).
        const unsafeAuthorText =
            "[click](javascript:alert(1)) <img src=x onerror=alert(1)>";

        function shouldBeInert(container) {
            cy.get(`${container} img`).should("not.exist");
            cy.get(`${container} a[href^="javascript:"]`).should("not.exist");
            cy.get(`${container} a[href*="alert"]`).should("not.exist");
            cy.get(container)
                .find("a")
                .each(($a) => {
                    expect($a.text()).not.to.include("click");
                });
        }

        function shouldBeInertInTooltip(rangeSelector) {
            cy.get("body").then(($body) => {
                if ($body.find(`${rangeSelector}:visible`).length > 0) {
                    hoverAccessibilityDiagnostic(`${rangeSelector}:visible`);
                    cy.get("body").then(($bodyAfterHover) => {
                        if (
                            $bodyAfterHover.find(
                                ".cm-tooltip-lint .cm-lint-body",
                            ).length > 0
                        ) {
                            shouldBeInert(".cm-tooltip-lint");
                        }
                    });
                }
            });
        }

        it("renders diagnostic markdown safely without HTML injection or javascript links", () => {
            loadPrototype(`
<number displayDigits="${unsafeAuthorText}">1</number>
`);

            cy.get("#errors").should("exist").click();
            cy.get(".diagnostics-response-tabs-container")
                .should("contain.text", "Invalid value")
                .and("contain.text", unsafeAuthorText);
            shouldBeInert(".diagnostics-response-tabs-container");
            shouldBeInertInTooltip(".cm-lintRange-error");
        });

        it("renders the load error of an updateValue with a markdown target safely", () => {
            loadPrototype(`
<updateValue target="${unsafeAuthorText}" newValue="1" />
`);

            cy.get("#errors").should("exist").click();
            cy.get(".diagnostics-response-tabs-container").should(
                "contain.text",
                "can never act: it has no target",
            );
            shouldBeInert(".diagnostics-response-tabs-container");
            shouldBeInertInTooltip(".cm-lintRange-error");
        });
    },
);

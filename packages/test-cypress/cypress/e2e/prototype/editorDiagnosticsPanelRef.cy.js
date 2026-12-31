/**
 * `packages/doenetml-legacy/test/cypress/component/DoenetEditor.diagnosticsPanelRef.cy.tsx`
 * ported to the prototype's `DoenetEditor` (#2934): the legacy editor with
 * the prototype's viewer, mounted by the test app (`usePrototype`). The
 * original's harness buttons call the editor's handle; here the spec calls
 * it, as the test app exposes it on its window (`openDiagnosticsTab`,
 * `closeDiagnosticsPanel`). The lazy mount posts the source, with
 * `initialOpenTab`, at the first "click".
 */
import { mountPrototypeEditor } from "./editorChrome";

const SAMPLE_DOENETML = "<p>hello</p>";

function openTab(tab) {
    cy.window().then((win) => win.openDiagnosticsTab(tab));
}

function closePanel() {
    cy.window().then((win) => win.closeDiagnosticsPanel());
}

/** The panel's container, once the editor is up. */
function container() {
    return cy.get(".diagnostics-response-tabs-container", { timeout: 15_000 });
}

describe(
    "Prototype DoenetEditor imperative ref handle",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            mountPrototypeEditor({
                doenetML: SAMPLE_DOENETML,
                initialOpenTab: null,
            });
            container().should("not.have.class", "is-open");
        });

        it("opens a tab via openDiagnosticsTab", () => {
            openTab("accessibility");
            container().should("have.class", "is-open");
            cy.get('[id="accessibility"][role="tab"]').should(
                "have.attr",
                "aria-selected",
                "true",
            );
        });

        it("closes the panel via closeDiagnosticsPanel", () => {
            openTab("accessibility");
            container().should("have.class", "is-open");
            closePanel();
            container().should("not.have.class", "is-open");
        });

        it("re-opens after the user closes the panel", () => {
            // open via ref
            openTab("accessibility");
            container().should("have.class", "is-open");

            // user clicks the active tab to close the panel (the close-X is
            // gone; clicking the selected tab is now the close affordance)
            cy.get('[data-test="footer-tab-accessibility"]').click();
            container().should("not.have.class", "is-open");

            // ref handle reopens the same tab
            openTab("accessibility");
            container().should("have.class", "is-open");
            cy.get('[id="accessibility"][role="tab"]').should(
                "have.attr",
                "aria-selected",
                "true",
            );
        });

        it("switches between tabs", () => {
            openTab("accessibility");
            cy.get('[id="accessibility"][role="tab"]').should(
                "have.attr",
                "aria-selected",
                "true",
            );
            openTab("warnings");
            cy.get('[id="warnings"][role="tab"]').should(
                "have.attr",
                "aria-selected",
                "true",
            );
        });
    },
);

// Mirrors the README "lazy-mount / link in a different panel" pattern:
// before the editor is mounted, set `initialOpenTab` to the requested tab;
// once mounted, subsequent clicks drive the panel via the ref handle.
describe(
    "Prototype DoenetEditor lazy-mount with initialOpenTab + ref handle",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("first click mounts the editor with the requested tab open; subsequent clicks switch tabs via ref", () => {
            // Editor is not mounted yet.
            cy.get(".diagnostics-response-tabs-container").should("not.exist");

            // First click: mount with `initialOpenTab` set to "accessibility".
            mountPrototypeEditor({
                doenetML: SAMPLE_DOENETML,
                initialOpenTab: "accessibility",
            });
            container().should("have.class", "is-open");
            cy.get('[id="accessibility"][role="tab"]').should(
                "have.attr",
                "aria-selected",
                "true",
            );

            // Second click on a different link: editor is already mounted, so
            // this takes the ref-handle branch and switches tabs in place.
            openTab("warnings");
            cy.get('[id="warnings"][role="tab"]').should(
                "have.attr",
                "aria-selected",
                "true",
            );
            container().should("have.class", "is-open");
        });
    },
);

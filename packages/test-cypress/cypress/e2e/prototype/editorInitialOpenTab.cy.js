/**
 * `packages/doenetml-legacy/test/cypress/component/DoenetEditor.initialOpenTab.cy.tsx`
 * ported to the prototype's `DoenetEditor` (#2934): the legacy editor with
 * the prototype's viewer, mounted by the test app (`usePrototype`), its
 * props posted as `editorProps`. `console.warn` is stubbed on the app's
 * window, the one the editor warns in.
 */
import { mountPrototypeEditor } from "./editorChrome";

const SAMPLE_DOENETML = "<p>hello</p>";

describe("Prototype DoenetEditor initialOpenTab", { tags: ["@group3"] }, () => {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("opens the diagnostics panel on the requested tab when initialOpenTab is set", () => {
        mountPrototypeEditor({
            doenetML: SAMPLE_DOENETML,
            initialOpenTab: "accessibility",
        });

        cy.get(".diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('[id="accessibility"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
    });

    it("opens on errors when initialOpenTab='errors'", () => {
        mountPrototypeEditor({
            doenetML: SAMPLE_DOENETML,
            initialOpenTab: "errors",
        });

        cy.get(".diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('[id="errors"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
    });

    it("falls back to default and warns when initialOpenTab refers to a disabled tab", () => {
        const warnSpy = cy.stub().as("consoleWarn");
        cy.window().then((win) => {
            cy.stub(win.console, "warn").callsFake(warnSpy);
        });

        mountPrototypeEditor({
            doenetML: SAMPLE_DOENETML,
            initialOpenTab: "accessibility",
            showDiagnostics: false,
        });

        // With showHelp defaulting to true, the fallback default tab is
        // "help" — the panel opens there and the warning still fires.
        cy.get(".diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('[id="help"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
        cy.get("@consoleWarn").should("have.been.called");
    });

    it("falls back to default and warns when initialOpenTab='responses' but showResponses={false}", () => {
        const warnSpy = cy.stub().as("consoleWarn");
        cy.window().then((win) => {
            cy.stub(win.console, "warn").callsFake(warnSpy);
        });

        mountPrototypeEditor({
            doenetML: SAMPLE_DOENETML,
            initialOpenTab: "responses",
            showResponses: false,
        });

        // Fallback default tab is "help" (showHelp defaults to true).
        cy.get(".diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('[id="help"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
        cy.get("@consoleWarn").should("have.been.called");
    });

    it("opens on errors when showHelp={false} and initialOpenTab is omitted", () => {
        mountPrototypeEditor({ doenetML: SAMPLE_DOENETML, showHelp: false });

        // Fallback chain when help is disabled: errors (first remaining tab).
        cy.get(".diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('[id="errors"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
    });

    it("does not render the help tab when showHelp={false}", () => {
        mountPrototypeEditor({ doenetML: SAMPLE_DOENETML, showHelp: false });

        cy.get('[data-test="footer-tab-help"]').should("not.exist");
    });

    it("falls back to default and warns when initialOpenTab='help' but showHelp={false}", () => {
        const warnSpy = cy.stub().as("consoleWarn");
        cy.window().then((win) => {
            cy.stub(win.console, "warn").callsFake(warnSpy);
        });

        mountPrototypeEditor({
            doenetML: SAMPLE_DOENETML,
            initialOpenTab: "help",
            showHelp: false,
        });

        // Fallback chain when help is disabled: errors (first remaining tab).
        cy.get(".diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('[id="errors"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
        cy.get("@consoleWarn").should("have.been.called");
    });

    it("stays closed at mount when initialOpenTab={null}", () => {
        mountPrototypeEditor({
            doenetML: SAMPLE_DOENETML,
            initialOpenTab: null,
        });

        cy.get(".diagnostics-response-tabs-container").should(
            "not.have.class",
            "is-open",
        );
    });
});

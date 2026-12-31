/**
 * `packages/doenetml-legacy/test/cypress/component/DoenetEditor.diagnosticHoverLocale.cy.tsx`
 * ported to the prototype's `DoenetEditor` (#2934): the legacy editor with
 * the prototype's viewer, mounted by the test app (`usePrototype`). A
 * language picked once the editor is up is posted to the test app, which
 * hands it to the editor in place of the original's switch button.
 */
import { mountPrototypeEditor } from "./editorChrome";

// The tooltip over a squiggle in the editor is the last place a diagnostic
// was still English regardless of who was reading (Doenet/DoenetML#1569's
// "not in scope"). The language server that produces these has no locale and
// renders nothing; the viewer supplies the formatter and the headings, and
// this asserts they arrive.
//
// `<abc></abc>` is squiggled by the language server's own schema check — the
// family that gained codes in #1569 — and that is the copy under test: it has
// no worker counterpart to be translated on its behalf, so before this it
// stayed English no matter what.

/** Long enough for the language server to start and answer the first check. */
const EDITOR_TIMEOUT = 15_000;

/** Long enough for the viewer to put its first content on screen. */
const VIEWER_BOOT_TIMEOUT = 40_000;

function mountEditor({ uiLocale, doenetML = "<abc></abc>" }) {
    mountPrototypeEditor({
        doenetML,
        initialOpenTab: null,
        ...(uiLocale === undefined ? {} : { uiLocale }),
    });
}

/**
 * Hover the first squiggle and yield the tooltip it opens.
 *
 * CodeMirror's hover tooltip tracks the pointer's coordinates and opens only
 * once it has been still for `hoverTime`, so a bare `mouseover` on the marked
 * text never opens it — the move has to land on the editor's content at the
 * squiggle's own position, and then wait.
 */
function hoverFirstSquiggle() {
    cy.get(".cm-lintRange", { timeout: EDITOR_TIMEOUT })
        .first()
        .then(($mark) => {
            const box = $mark[0].getBoundingClientRect();
            const clientX = box.left + box.width / 2;
            const clientY = box.top + box.height / 2;
            cy.get(".cm-content").trigger("mousemove", {
                clientX,
                clientY,
                force: true,
            });
        });
    return cy.get(".cm-lint-tooltip", { timeout: EDITOR_TIMEOUT });
}

/**
 * Move the pointer off the squiggle, so the next `hoverFirstSquiggle` is a
 * fresh arrival there rather than a move to where the pointer already is.
 */
function unhover() {
    cy.get(".cm-content").trigger("mousemove", {
        clientX: 0,
        clientY: 0,
        force: true,
    });
    cy.get(".cm-lint-tooltip").should("not.exist");
}

describe(
    "Prototype DoenetEditor: the editor's diagnostic tooltip follows the reader's language",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
        });

        it("renders a schema violation and its heading in Spanish", () => {
            mountEditor({ uiLocale: "es" });

            hoverFirstSquiggle().should(
                "contain.text",
                "no es un elemento de Doenet reconocido",
            );
            cy.get(".cm-lint-tooltip .heading").should(
                "contain.text",
                "Advertencia",
            );
            cy.get(".cm-lint-tooltip").should(
                "not.contain.text",
                "is not a recognized Doenet element",
            );
        });

        it("follows an authored `<document lang>` when the host sets no locale", () => {
            // The language the tooltip needs is the one the *viewer* resolved:
            // `uiLocale` falls back to the content's language, and only the viewer
            // has parsed the source far enough to know it. Getting this from the
            // editor's own props instead would put the hover in English while the
            // Diagnostics tab beside it, whose records the viewer rendered, is in
            // Spanish.
            cy.viewport(1000, 600);
            mountEditor({
                doenetML: '<document lang="es"><abc></abc></document>',
            });

            // Wait for the viewer to render before hovering. It is what parses the
            // source, and replacing the diagnostics with their Spanish rendering
            // closes any tooltip open at the time — the same as any other edit
            // does. Its red error box is the signal that it has resolved Spanish.
            cy.contains("[style*='mainRed']", "Tipo de componente no válido", {
                timeout: VIEWER_BOOT_TIMEOUT,
            });

            hoverFirstSquiggle().should(
                "contain.text",
                "no es un elemento de Doenet reconocido",
            );
            cy.get(".cm-lint-tooltip .heading").should(
                "contain.text",
                "Advertencia",
            );
        });

        it("renders the same violation in English when no locale is set", () => {
            mountEditor({});

            hoverFirstSquiggle().should(
                "contain.text",
                "is not a recognized Doenet element",
            );
            cy.get(".cm-lint-tooltip .heading").should(
                "contain.text",
                "Warning",
            );
        });

        it("follows a language chosen after the editor is already up", () => {
            // A tooltip's words are built when its batch of diagnostics arrives,
            // not when it is drawn, so a squiggle that has already been checked
            // would keep reading in the old language until the next edit unless
            // something says otherwise. What says so is `EditorViewer` handing
            // `CodeMirror` a presentation built from the new translator, which
            // redraws the diagnostics on screen without reconfiguring the editor.
            mountEditor({});

            hoverFirstSquiggle().should(
                "contain.text",
                "is not a recognized Doenet element",
            );
            unhover();

            // The host picks Spanish: the test app hands the new `uiLocale` to
            // the editor that is already up.
            cy.window().then((win) => {
                win.postMessage({ uiLocale: "es" }, "*");
            });
            // The switch has reached the editor once its chrome reads
            // Spanish; a hover before it lands is closed by the redraw.
            cy.get('[data-test="footer-tab-errors"]').should(
                "have.attr",
                "title",
                "Errores",
            );

            hoverFirstSquiggle().should(
                "contain.text",
                "no es un elemento de Doenet reconocido",
            );
            cy.get(".cm-lint-tooltip .heading").should(
                "contain.text",
                "Advertencia",
            );
            cy.get(".cm-lint-tooltip").should(
                "not.contain.text",
                "is not a recognized Doenet element",
            );
        });
    },
);

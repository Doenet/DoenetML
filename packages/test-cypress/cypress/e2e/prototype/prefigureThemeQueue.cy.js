/**
 * `prefigure/prefigureThemeQueue.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is drawn by the new viewer (`/`).
 *
 * The prototype draws a graph with `renderer="prefigure"`, and a chart,
 * through PreFigure (`doenet/prefigure.tsx`, #2925), its diagram XML made
 * from the core's view by the shared converter (`@doenet/utils/prefigure`).
 */
import {
    installMockPrefigureModule,
    PREFIGURE_BUILD_URL_PATTERN,
    visitWithMockPrefigureModule,
} from "../../support/prefigure";

const PREFIGURE_EDITOR_DOENETML = `
<text name="ready">ready</text>
<graph name="g">
  <line styleNumber="2" through="(1,2) (3,4)" />
</graph>
<graph name="prefig" renderer="prefigure" extend="$g" />
`;

function themeFromBuildRequestBody(body) {
    const xml = typeof body === "string" ? body : String(body ?? "");

    if (xml.includes('<axes axes="all" stroke="#ffffff" />')) {
        return "dark";
    }

    if (xml.includes('<axes axes="all" />')) {
        return "light";
    }

    return "unknown";
}

describe(
    "Prototype PreFigure theme queue refresh regression",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();

            const modulePath = installMockPrefigureModule({
                modulePath: "/mock-prefigure-never-ready-theme-queue.js",
                initDelayMs: 60000,
                renderLabel: "unused-local-render",
            });

            visitWithMockPrefigureModule(modulePath);

            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_showEditor").click();
            cy.wait(100);
            cy.get("#testRunner_toggleControls").click();
        });

        it("does not replay a stale light-theme action after Ctrl+S rebuilds a dark-mode viewer", () => {
            const requestThemes = [];

            cy.intercept("POST", PREFIGURE_BUILD_URL_PATTERN, (req) => {
                const theme = themeFromBuildRequestBody(req.body);
                requestThemes.push(theme);

                req.reply({
                    statusCode: 200,
                    headers: { "content-type": "application/json" },
                    body: {
                        svg: `<svg xmlns="http://www.w3.org/2000/svg"><text>${theme}-${requestThemes.length}</text></svg>`,
                        annotationsXml: "<annotations></annotations>",
                    },
                });
            }).as("prefigureBuild");

            cy.window().then((win) => {
                win.postMessage(
                    {
                        doenetML: PREFIGURE_EDITOR_DOENETML,
                    },
                    "*",
                );
            });

            cy.get("#ready").should("have.text", "ready");
            cy.wait("@prefigureBuild");
            cy.get("#prefig").should("contain.text", "light-1");

            cy.get("#testRunner_toggleControls").click();
            cy.get("#testRunner_darkMode").click();
            cy.get("#testRunner_toggleControls").click();

            cy.wrap(null).should(() => {
                expect(requestThemes).to.include("dark");
            });
            cy.get("#prefig").should("contain.text", "dark");

            cy.then(() => requestThemes.length).then((refreshStartIndex) => {
                // The save also moves the line's second point, (3,4) to
                // (3,5), so the refresh makes new XML.
                cy.contains(".cm-line", 'through="(1,2) (3,4)"')
                    .click()
                    .type(
                        "{end}{leftarrow}{leftarrow}{leftarrow}{leftarrow}{leftarrow}{backspace}5",
                        { force: true },
                    );
                cy.get(".cm-content")
                    .type("{ctrl}{end}", { force: true })
                    .type('\n<p name="after">after</p>', {
                        force: true,
                    });

                cy.get(".cm-activeLine").type("{ctrl+s}");

                cy.wrap(null).should(() => {
                    expect(requestThemes.length).to.be.greaterThan(
                        refreshStartIndex,
                    );
                });

                cy.wait(1300);

                cy.then(() => {
                    const themesAfterRefresh =
                        requestThemes.slice(refreshStartIndex);
                    expect(themesAfterRefresh.length).to.be.greaterThan(0);
                    expect(themesAfterRefresh).to.not.include("light");
                    expect(themesAfterRefresh.at(-1)).to.equal("dark");
                });

                cy.get("#prefig").should("contain.text", "dark");
                cy.get("#prefig").should("not.contain.text", "light");
                cy.get("#after").should("have.text", "after");
            });

            // A save draws the document afresh, so a graph whose XML it
            // leaves unchanged is built again too, and dark again.
            cy.then(() => requestThemes.length).then((savedCount) => {
                cy.get(".cm-content")
                    .click()
                    .type("{ctrl}{end}", { force: true })
                    .type('\n<p name="after2">after2</p>', {
                        force: true,
                    });

                cy.get(".cm-activeLine").type("{ctrl+s}");

                cy.get("#after2").should("have.text", "after2");
                cy.wait(1300);

                cy.then(() => {
                    const themesAfterSave = requestThemes.slice(savedCount);
                    expect(themesAfterSave.length).to.be.greaterThan(0);
                    expect(themesAfterSave.every((t) => t === "dark")).to.equal(
                        true,
                    );
                });
                cy.get("#prefig").should("contain.text", "dark");
                cy.get("#prefig").should("not.contain.text", "light");
            });
        });
    },
);

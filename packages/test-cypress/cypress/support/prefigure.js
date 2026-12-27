export const PREFIGURE_BUILD_DEBOUNCE_MS = 1000;
export const REQUEST_SETTLE_BUFFER_MS = 300;
export const PREFIGURE_BUILD_URL_PATTERN = "**/build";

/**
 * Answer the build requests and count them. `responseForRequest` can give the
 * response of each by its number; one with `sendAfter`, a promise, is held
 * until that resolves (at most `defaultCommandTimeout`).
 */
export function installPrefigureBuildIntercept(responseForRequest) {
    const tracker = { count: 0 };

    cy.intercept("POST", PREFIGURE_BUILD_URL_PATTERN, async (req) => {
        const requestNumber = ++tracker.count;

        const customResponse = responseForRequest?.(requestNumber);
        await customResponse?.sendAfter;

        req.reply({
            statusCode: 200,
            headers: { "content-type": "application/json" },
            body: {
                svg:
                    customResponse?.svg ??
                    `<svg xmlns=\"http://www.w3.org/2000/svg\"><text>${requestNumber}</text></svg>`,
                annotationsXml:
                    customResponse?.annotationsXml ??
                    "<annotations></annotations>",
            },
            delay: customResponse?.delay ?? 0,
        });
    });

    return tracker;
}

export function expectBuildRequestCount(tracker, count) {
    cy.then(() => {
        expect(tracker.count).eq(count);
    });
}

/** Wait until `count` build requests were sent, then that no more follow at once. */
export function waitForBuildRequestCount(tracker, count) {
    cy.wrap(tracker, { log: false }).its("count").should("be.gte", count);
    cy.wait(REQUEST_SETTLE_BUFFER_MS);
    expectBuildRequestCount(tracker, count);
}

export function waitPastDebounceWindow() {
    cy.wait(PREFIGURE_BUILD_DEBOUNCE_MS + REQUEST_SETTLE_BUFFER_MS);
}

/**
 * Stop the page's `setTimeout`, so that a debounced build is never sent and an
 * immediate one still is. With this, a test can wait as long as a slow machine
 * needs for an immediate build and not mistake a debounced one for it.
 */
export function holdDebouncedBuilds() {
    cy.clock(null, ["setTimeout", "clearTimeout"]);
}

/**
 * Visit the harness with a local PreFigure runtime that never becomes ready.
 * A ready runtime builds in the page and sends no request to count.
 */
export function visitWithPrefigureRuntimeNeverReady() {
    visitWithMockPrefigureModule(
        installMockPrefigureModule({ initDelayMs: 24 * 60 * 60 * 1000 }),
    );
}

/**
 * Load a document with a PreFigure graph, or with `withPrefigure: false` the
 * same without it, and wait until it is on the page. The page shows the old
 * document until the new one is ready, so each load needs a `marker` of its own.
 * `#Px` shows where P is. `extra` is merged into the message:
 * `{ usePrototype: true }` loads the document into the prototype viewer.
 */
export function loadDebounceTestDocument({
    marker,
    withPrefigure = true,
    extra = {},
}) {
    cy.window().then((win) => {
        win.postMessage(
            {
                ...extra,
                doenetML: `
<text name="${marker}">${marker}</text>
<graph name="g">
  <point name="P">(0,0)</point>
</graph>
<number name="Px" displayDigits="2">$P.x</number>
${withPrefigure ? '<graph name="prefig" renderer="prefigure" extend="$g" />' : ""}
`,
            },
            "*",
        );
    });

    cy.get(`#${marker}`).should("have.text", marker);
    cy.get("#prefig").should(withPrefigure ? "exist" : "not.exist");
}

/** The same document for a test that loads only one. */
export function postDebounceTestDoenetML(extra = {}) {
    loadDebounceTestDocument({ marker: "ready", extra });
}

/**
 * Serve a fake `@doenet/prefigure` ES module so the page never downloads the
 * real pyodide runtime. Returns the path the stub is served from; pass it to
 * {@link visitWithMockPrefigureModule}, which points the renderer at it.
 */
export function installMockPrefigureModule({
    modulePath = "/mock-prefigure-module.js",
    initDelayMs = 0,
    compileDelayMs = 0,
    renderLabel = "local-render",
} = {}) {
    const serializedRenderLabel = JSON.stringify(renderLabel);

    const moduleBody = `
let isReady = false;
const renderLabelValue = ${serializedRenderLabel};

export async function initPrefigure() {
  await new Promise((resolve) => setTimeout(resolve, ${initDelayMs}));
  isReady = true;
}

export async function compilePrefigure(_diagramXML, _options) {
  if (!isReady) {
    throw new Error("compilePrefigure called before initPrefigure");
  }

    await new Promise((resolve) => setTimeout(resolve, ${compileDelayMs}));

  return {
        svg: '<svg xmlns="http://www.w3.org/2000/svg"><text>' + renderLabelValue + '</text></svg>',
        annotationsXml: '<diagram><annotation>' + renderLabelValue + '-cml</annotation></diagram>',
  };
}
`;

    cy.intercept("GET", `**${modulePath}*`, {
        statusCode: 200,
        headers: { "content-type": "application/javascript" },
        body: moduleBody,
    });

    return modulePath;
}

/**
 * Serve an empty diagcess bundle instead of letting the page pull the real one
 * from the CDN. The stub still loads, so the renderer's one-time script-load
 * effect settles as usual, but `window.diagcess` is never defined and the
 * diagcess re-init is skipped.
 */
function installDiagcessScriptStub() {
    cy.intercept("GET", "**/diagcess*.js*", {
        statusCode: 200,
        headers: { "content-type": "application/javascript" },
        body: "",
    });
}

/**
 * Visit the harness with every prefigure CDN dependency stubbed out: the
 * renderer imports `modulePath` (see {@link installMockPrefigureModule})
 * instead of the published pyodide build, gets no pyodide index URL, and gets
 * an empty diagcess bundle.
 *
 * Because `window.diagcess` is never defined, the diagcess re-init is skipped.
 * Tests that exercise annotations should instead define `window.diagcess`
 * themselves in an `onBeforeLoad` hook, and tests that need the real diagcess
 * script should visit the harness directly.
 */
export function visitWithMockPrefigureModule(modulePath) {
    installDiagcessScriptStub();

    cy.visit("/", {
        onBeforeLoad(win) {
            win.__DOENET_PREFIGURE_MODULE_URL__ = new URL(
                modulePath,
                win.location.href,
            ).toString();
            win.__DOENET_PREFIGURE_INDEX_URL__ = "";
        },
    });
}

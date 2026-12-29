/**
 * The prototype's keyboard tray never shows a key as raw TeX.
 *
 * In a document without a math input, the tray draws its keys only once the
 * reader opens it, by its tab (`deferKeysUntilOpened`), and slides in only
 * once MathJax has typeset them: drawn as it opens, they would otherwise
 * slide in as `\(x^2\)` and the like for the half second MathJax takes. A
 * document with a math input draws the keys as it loads, as before. In both,
 * on every animation frame from the press to the tray settling open, no key
 * of a tray shown open lacks its typeset math.
 */

function load(doenetML) {
    cy.clearIndexedDB();
    cy.visit("/");
    cy.get("#testRunner_toggleControls").should("exist");
    cy.window().then((win) => {
        win.postMessage({ usePrototype: true, doenetML }, "*");
    });
    cy.get(".open-keyboard-button").should("exist");
}

/** Watches every frame for a tray shown open with a key not yet typeset. */
function watchForRawKeys() {
    cy.window().then((win) => {
        win.__rawKeyFrames = [];
        const t0 = win.performance.now();
        const tick = () => {
            const tray = win.document.querySelector(
                "#virtual-keyboard-tray.open",
            );
            if (tray) {
                const raw = [...tray.querySelectorAll(".key.math")].filter(
                    (key) => !key.querySelector("mjx-container"),
                );
                if (raw.length > 0) {
                    win.__rawKeyFrames.push({
                        t: Math.round(win.performance.now() - t0),
                        keys: raw.map((key) => key.textContent),
                    });
                }
            }
            if (win.performance.now() - t0 < 4000) {
                win.requestAnimationFrame(tick);
            } else {
                win.__rawKeyWatchDone = true;
            }
        };
        win.requestAnimationFrame(tick);
    });
}

function openAndCheck() {
    watchForRawKeys();
    cy.get(".open-keyboard-button").click();
    cy.get("#virtual-keyboard-tray").should("have.class", "open");
    cy.get("#virtual-keyboard-tray .keyboard-container").should(
        "not.have.attr",
        "inert",
    );
    cy.get("#virtual-keyboard-tray .key.math")
        .should("have.length.greaterThan", 10)
        .each((key) => {
            cy.wrap(key).find("mjx-container").should("exist");
        });
    cy.window({ timeout: 10000 }).should("have.property", "__rawKeyWatchDone");
    cy.window().then((win) => {
        expect(
            win.__rawKeyFrames,
            "frames of an open tray showing a key as raw TeX",
        ).to.deep.equal([]);
    });
}

describe(
    "Prototype virtual keyboard: no key shown as raw TeX",
    { tags: ["@group3"] },
    () => {
        it("in a document without a math input, the keys wait for the tray's opening", () => {
            load(`<p name="p">No math input here.</p>`);
            cy.get("#p").should("exist");
            cy.get("#virtual-keyboard-tray .keyboard-container").should(
                "have.attr",
                "inert",
            );
            cy.get("#virtual-keyboard-tray .key").should("not.exist");
            openAndCheck();
        });

        it("in a document with a math input, the keys are drawn as it loads", () => {
            load(`<p><mathInput name="mi" /></p>`);
            cy.get("#mi").should("exist");
            cy.get("#virtual-keyboard-tray .key.math").should(
                "have.length.greaterThan",
                10,
            );
            openAndCheck();
        });
    },
);

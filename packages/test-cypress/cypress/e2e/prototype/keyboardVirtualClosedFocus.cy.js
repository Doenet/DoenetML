/**
 * `accessibility/virtualKeyboardClosedFocus.cy.js` ported to the prototype viewer on the cells core (#2934):
 * each load is sent to the prototype (`usePrototype`).
 *
 * A closed virtual keyboard takes no Tab stops.
 *
 * A closed tray is only slid below the fold, so its close button and every
 * key used to stay in the Tab order: from an answer box, a keyboard user
 * tabbed through several dozen controls that could not be seen (WCAG 2.4.7,
 * 2.4.11). The closed tray's keyboard container is now `inert`; the tab that
 * opens the tray stays reachable, and an open tray's keys are Tab stops again.
 */

const TAB = Cypress.Keyboard.Keys.TAB;

describe(
    "Prototype Virtual keyboard closed: no hidden Tab stops",
    { tags: ["@group3"] },
    () => {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.get("#testRunner_toggleControls").should("exist");
            cy.window().then((win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `<p><mathInput name="mi" /></p>`,
                    },
                    "*",
                );
            });
            cy.get("#mi").should("exist");
            cy.get(".open-keyboard-button").should("exist");
        });

        it("from the answer box, Tab passes the closed tray in at most 3 stops", () => {
            cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
            cy.get("#virtual-keyboard-tray .keyboard-container").should(
                "have.attr",
                "inert",
            );
            cy.get("#mi textarea").focus();

            let leftTray = false;
            for (let i = 0; i < 3; i++) {
                cy.press(TAB);
                cy.document().then((doc) => {
                    const el = doc.activeElement;
                    const container = doc.querySelector(
                        "#virtual-keyboard-tray .keyboard-container",
                    );
                    expect(
                        container?.contains(el) ?? false,
                        `Tab ${i + 1} is not on a control of the closed tray`,
                    ).to.equal(false);
                    if (
                        !el ||
                        el === doc.body ||
                        !doc
                            .getElementById("virtual-keyboard-tray")
                            ?.contains(el)
                    ) {
                        if (i > 0) leftTray = true;
                    }
                });
            }
            cy.then(() => {
                expect(
                    leftTray,
                    "the focus left the tray within 3 Tabs",
                ).to.equal(true);
            });
        });

        it("the tab that opens the tray is reachable, and an open tray's controls are Tab stops", () => {
            cy.get("#mi textarea").focus();
            cy.press(TAB);
            cy.focused().should("have.class", "open-keyboard-button");

            cy.get(".open-keyboard-button").click();
            cy.get("#virtual-keyboard-tray").should("have.class", "open");
            cy.get("#virtual-keyboard-tray .keyboard-container").should(
                "not.have.attr",
                "inert",
            );
            cy.get(".open-keyboard-button").focus();
            cy.press(TAB);
            cy.focused().should("have.class", "close-keyboard-button");
            cy.press(TAB);
            cy.focused().then(($el) => {
                expect(
                    $el.closest("#virtual-keyboard-tray .keyboard-container")
                        .length,
                    "the next Tab stays among the open keyboard's controls",
                ).to.equal(1);
            });
        });

        it("closing the tray from its Close button hands focus to the tab that reopens it", () => {
            cy.get(".open-keyboard-button").click();
            cy.get("#virtual-keyboard-tray").should("have.class", "open");
            cy.get(".close-keyboard-button").focus();
            cy.press(Cypress.Keyboard.Keys.SPACE);
            cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
            // Without the hand-off the focus sits on a control of the now
            // inert container until the browser drops it to the page body.
            cy.focused().should("have.class", "open-keyboard-button");
            cy.press(TAB);
            cy.document().then((doc) => {
                const container = doc.querySelector(
                    "#virtual-keyboard-tray .keyboard-container",
                );
                expect(
                    container?.contains(doc.activeElement) ?? false,
                    "the next Tab does not enter the closed tray",
                ).to.equal(false);
            });
        });

        it("closing the tray with a click on its tab, while focus is on a key, hands focus to that tab", () => {
            cy.get(".open-keyboard-button").click();
            cy.get("#virtual-keyboard-tray").should("have.class", "open");
            cy.get("#virtual-keyboard-tray .key-x").focus();
            // The tray cancels the pointer press, so the click leaves focus on
            // the key until the tray hands it on.
            cy.get(".open-keyboard-button").click();
            cy.get("#virtual-keyboard-tray").should("not.have.class", "open");
            cy.focused().should("have.class", "open-keyboard-button");
        });
    },
);

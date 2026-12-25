/**
 * The time each component is on screen, sent as the current core's
 * `isVisible` events (CORE-REQUESTS row 136), on the prototype viewer and
 * the cells core, compared with `DoenetViewer` and the current core's
 * payload for the same document. The page hidden sends the totals at once
 * (`Core.handleVisibilityChange` suspends measuring); the minute's cadence
 * and the three minutes' suspend are the bridge's unit test
 * (`doenetml-core/src/cells/bridge/visibility.test.ts`), the worker's timers
 * being out of `cy.clock`'s reach.
 */
import { knownFailure } from "./prototype";

const doenetML = `<p name="p1">Hello</p>
<section name="s"><title>S</title><p name="p2">There</p></section>
<m>x</m>`;

/** Load `doenetML` in either viewer, wait `seconds`, hide the page, and
 * give the `isVisible` events it sent, each `[componentType, seconds]` of
 * the components it names, by their html ids. */
function isVisibleEvents(usePrototype, seconds) {
    const events = [];
    cy.get("#testRunner_toggleControls").click();
    // The test app keeps its settings in localStorage: on the second
    // load, events are already allowed.
    cy.get("#testRunner_allowSaveEvents").then(($box) => {
        if (!$box.prop("checked")) cy.wrap($box).click();
    });
    cy.wait(100);
    cy.get("#testRunner_toggleControls").click();
    cy.window().then((win) => {
        win.addEventListener("message", (e) => {
            if (
                e.data.subject === "SPLICE.sendEvent" &&
                e.data.data.verb === "isVisible"
            ) {
                events.push({
                    object: JSON.parse(e.data.data.object),
                    result: JSON.parse(e.data.data.result),
                });
            }
        });
        win.postMessage({ usePrototype, doenetML }, "*");
    });
    cy.get("#p2").should("contain.text", "There");
    cy.wait(seconds * 1000);
    cy.document().then((doc) => {
        Object.defineProperty(doc, "visibilityState", {
            configurable: true,
            get: () => "hidden",
        });
        doc.dispatchEvent(new Event("visibilitychange"));
    });
    return cy
        .wrap(null)
        .should(() => expect(events).to.have.length(1))
        .then(() => events);
}

/** The components an event names, by name: both cores number the
 * document 0, `p1` 1, the section 2, its title 3 and `p2` 4. */
const NAMES = { 0: "document", 1: "p1", 2: "s", 4: "p2" };
function byName(event) {
    const named = {};
    for (const [idx, seconds] of Object.entries(event.result)) {
        named[NAMES[idx] ?? `#${idx}`] = seconds;
    }
    return named;
}

describe("Prototype visibility events", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("the page hidden sends the time the document and its paragraphs were on screen, as the current core does", () => {
        let current;
        isVisibleEvents(false, 3).then((events) => {
            current = events[0];
        });
        cy.then(() => {
            const named = byName(current);
            // The current core's payload: the document, both paragraphs and
            // the section, 3 or 4 seconds each; an <m> isn't measured.
            expect(current.object.componentType).eq("document");
            expect(Object.keys(named).sort()).eql([
                "document",
                "p1",
                "p2",
                "s",
            ]);
        });

        cy.visit("/");
        isVisibleEvents(true, 3).then((events) => {
            const [event] = events;
            expect(event.object).eql(current.object);
            const named = byName(event);
            expect(named.document).within(3, 5);
            expect(named.p1).within(3, 5);
            expect(named.p2).within(3, 5);
            // No component the current core doesn't measure.
            for (const key of Object.keys(named)) {
                expect(["document", "p1", "p2", "s"]).to.include(key);
            }
        });
    });

    knownFailure(
        "#2862",
        "the cells core measures only the types that declare recordVisibilityChange themselves (current_actions.rs), not section, div, ol, li, problem and the rest that inherit it from the current core's SectioningComponent, Div and Lists",
        "a section on screen is measured, as the current core measures it",
        () => {
            isVisibleEvents(true, 2).then((events) => {
                expect(byName(events[0]).s).within(2, 4);
            });
        },
    );
});

import { cesc } from "@doenet/utils";

/**
 * The computed `align-items` of `style`, with the spelling of `flex-start`
 * made the same across browser versions: Chrome 158 reports `align-items:
 * flex-start` as `flow-start` (Chrome 157 and earlier as `flex-start`), for a
 * flex container and a grid alike. The layout is the same; only the string
 * changed. Compare the result with `"flex-start"`, `"baseline"`, ….
 *
 * @param {CSSStyleDeclaration} style A computed style.
 * @returns {string}
 */
export function computedAlignItems(style) {
    const value = style.getPropertyValue("align-items");
    return value === "flow-start" ? "flex-start" : value;
}

/**
 * Verifies the layout of a `<sideBySide>` that leads a list item: its panels sit
 * at the top of the row, each panel's content fits inside the panel, and the
 * item's number is placed the way `expectedAlignment` says.
 *
 * `expectedAlignment` is where the list item's *number* goes (on the leading
 * panel's first line of text, or beside the top of the content); it is not an
 * alignment of the panels against each other. The panels are top-aligned either
 * way: aligning them by baseline put a `<p>` panel level with the bottom of a
 * `<graph>` panel beside it, since a panel with no text takes its bottom edge as
 * its baseline. In an `<li>` the number's placement shows as the item's
 * `list-item-marker-anchored` class; in a list-item section (a `<task>` of a
 * `<problem>`) it shows as the section grid's `align-items`, which the
 * `<sideBySide>` decides only when it is the section's first child, as it is
 * for every caller of this helper.
 *
 * The panels are column flexboxes. A row flexbox kept a panel's content at its
 * natural width (a flex item's `min-width: auto`), so a default-sized `<graph>`
 * overflowed its panel into the next one; the width check catches that.
 *
 * Everything is asserted inside `should` callbacks, never `then`/`each`: the
 * alignment this reads is `listItemInlineAlignment`, which arrives from the
 * worker, so a callback run exactly once races the first paint — the flake
 * tracked as #1320, and the same reason `problem.cy.js`'s `withBeforeStyle()`
 * uses `should`. Every callback here only asserts, so retrying one has no other
 * effect.
 *
 * @param {Object} options
 * @param {string} options.sideBySideId Doenet component id for the sideBySide.
 * @param {"baseline"|"flex-start"} [options.expectedAlignment="flex-start"]
 * Expected list-item alignment of the item's number.
 * @param {number} [options.maxVerticalDriftPx=2.5] Maximum allowed top-edge drift in px.
 */
export function verifySideBySideColumnTopAlignment({
    sideBySideId,
    expectedAlignment = "flex-start",
    maxVerticalDriftPx = 2.5,
}) {
    const escapedSideBySideId = cesc(sideBySideId);

    cy.get(`#${escapedSideBySideId}`).should(($el) => {
        const win = $el[0].ownerDocument.defaultView;
        const style = win.getComputedStyle($el[0]);
        expect(style.getPropertyValue("display")).to.equal("flex");
        expect(computedAlignItems(style)).to.equal("flex-start");

        const li = $el[0].closest("li");
        if (li) {
            expect(
                li.classList.contains("list-item-marker-anchored"),
                "marker anchored at the top of the item",
            ).to.equal(expectedAlignment === "flex-start");
        } else {
            const section = $el[0].closest(
                '[id$="-content-wrapper"]',
            )?.parentElement;
            expect(section, "enclosing list-item section").to.exist;
            expect(
                computedAlignItems(win.getComputedStyle(section)),
                "section number alignment",
            ).to.equal(expectedAlignment);
        }
    });

    cy.get(`#${escapedSideBySideId} > span`).should(($spans) => {
        $spans.each((_, el) => {
            const win = el.ownerDocument.defaultView;
            const style = win.getComputedStyle(el);
            expect(style.getPropertyValue("display")).to.equal("flex");
            expect(style.getPropertyValue("flex-direction")).to.equal("column");

            const panelRect = el.getBoundingClientRect();
            for (const child of el.children) {
                const childRect = child.getBoundingClientRect();
                if (childRect.width === 0) {
                    continue;
                }
                expect(
                    childRect.right,
                    "panel content stays inside its panel",
                ).to.be.at.most(panelRect.right + 1);
            }
        });

        const tops = [...$spans].map((el) => el.getBoundingClientRect().top);
        // Allow small browser/font variance while preventing staircase drift.
        expect(Math.max(...tops) - Math.min(...tops)).to.be.lessThan(
            maxVerticalDriftPx,
        );
    });
}

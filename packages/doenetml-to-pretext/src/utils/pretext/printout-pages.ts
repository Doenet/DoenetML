/**
 * A `<page>` marks what a printout puts on one sheet of paper. PreTeXt spells that the same
 * way, but only for a `<page>` that is a child of a printout (`worksheet/page` and
 * `handout/page` in `pretext-html.xsl`), so a document with pages becomes a `<worksheet>`
 * with its pages directly inside it.
 *
 * An author writes a page where it reads naturally — around each problem of a `<problems>`,
 * say — so the containers between the document and its pages are dissolved to bring the
 * pages up to the worksheet: a `<problems>` or `<exercises>` list, and the `<div>`s and
 * `<cascade>`s that show nothing of their own. A page that cannot be brought up, because it
 * sits inside a section or a block, is left to export as its children.
 *
 * A worksheet rather than a handout, because a problem that was an item of a list keeps the
 * look of one: it is written out as an `<exercise>`, which PreTeXt heads with its number
 * alone ("1.") only inside a worksheet (`worksheet//exercise` in `pretext-html.xsl`). Inside
 * a handout's page no heading template matches it, and it is rendered as a collapsed knowl
 * with an empty link, so it does not print at all. The numbers run on from page to page,
 * since a page is not a division and so restarts no count.
 */
import type { FlatDastElement, FlatDastRoot } from "@doenet/doenetml-worker";
import {
    buildParentMap,
    documentElement,
    elementOf,
    makeDocumentPrintout,
    mutableProps,
    propsOf,
} from "./writing-space";
import { wrapRuns } from "./loose-text";

/** The lists whose items are problems. */
const LISTS = new Set(["problems", "exercises"]);

/** Containers that are dissolved to bring the pages inside them up to the worksheet. */
const DISSOLVABLE = new Set([...LISTS, "div", "cascade", "_fragment"]);

/** The list items that print as a worksheet `<exercise>`. */
const LIST_ITEM_PROBLEMS = new Set(["problem", "exercise"]);

/**
 * Turn a document written with `<page>`s into a PreTeXt `<worksheet>` whose children are
 * those pages. `flatDast` is mutated in place. A document with no page is left as it was.
 */
export function arrangePrintoutPages(flatDast: FlatDastRoot) {
    // The core API sends a page as a `div` that says it is one (on screen
    // it is a block); the current core sends a `page`.
    for (const element of flatDast.elements) {
        if (element?.name === "div" && propsOf(element).page === true) {
            element.name = "page";
        }
    }
    const pages = flatDast.elements.filter(
        (element): element is FlatDastElement => element?.name === "page",
    );
    if (pages.length === 0) {
        return;
    }

    const container = documentElement(flatDast) ?? flatDast;
    // Which problems are items of a list, decided before the lists are
    // dissolved below.
    const parentsBefore = buildParentMap(flatDast);
    const listItems = new Set(
        flatDast.elements.filter(
            (element): element is FlatDastElement =>
                element != null &&
                LIST_ITEM_PROBLEMS.has(kindOf(element)) &&
                isListItem(element, parentsBefore),
        ),
    );

    // Dissolve, from the top down, every container that stands between the document and a
    // page, until none is left.
    let dissolved = true;
    while (dissolved) {
        dissolved = false;
        const children: typeof container.children = [];
        for (const child of container.children) {
            const element = elementOf(child, flatDast);
            if (
                element &&
                DISSOLVABLE.has(kindOf(element)) &&
                containsPage(element, flatDast)
            ) {
                // A list's title heads the list, which is gone; its items stand on their
                // own pages.
                children.push(
                    ...element.children.filter(
                        (c) => elementOf(c, flatDast)?.name !== "title",
                    ),
                );
                // The container stays in `flatDast.elements`, so it must no longer claim
                // the children it gave up, or it would still be found as their parent.
                element.children = [];
                dissolved = true;
            } else {
                children.push(child);
            }
        }
        container.children = children;
    }

    // A page left inside something else cannot be a page in PreTeXt; it exports as what it
    // holds.
    const topLevel = new Set(
        container.children.map((child) => elementOf(child, flatDast)),
    );
    for (const page of pages) {
        if (!topLevel.has(page)) {
            page.name = "div";
        }
    }
    // With no page left to print, there is no worksheet to make.
    if (!pages.some((page) => page.name === "page")) {
        return;
    }

    // A problem that was an item of a list that is now dissolved prints headed by its
    // number alone, as the item it was. One still inside its list is left to the list.
    const parents = buildParentMap(flatDast);
    for (const element of flatDast.elements) {
        if (
            element &&
            listItems.has(element) &&
            !hasListAncestor(element, parents)
        ) {
            if (element.name === "division") {
                mutableProps(element).divisionType = "exercise";
            } else {
                element.name = "exercise";
            }
        }
    }

    const worksheet = makeDocumentPrintout(container, flatDast, "worksheet");
    // Text the document or a dissolved container held beside the pages is now text in the
    // worksheet, which PreTeXt drops unless it is in a paragraph.
    wrapRuns(worksheet, flatDast);
}

/**
 * Whether `element` has a page inside it that dissolving would bring up: one reached
 * through dissolvable containers alone. A page behind a section stays where it is, so it
 * is no reason to dissolve the list around that section.
 */
function containsPage(
    element: FlatDastElement,
    flatDast: FlatDastRoot,
): boolean {
    return element.children.some((child) => {
        const inner = elementOf(child, flatDast);
        return (
            inner !== undefined &&
            (inner.name === "page" ||
                (DISSOLVABLE.has(kindOf(inner)) &&
                    containsPage(inner, flatDast)))
        );
    });
}

function hasListAncestor(
    element: FlatDastElement,
    parents: Map<number, FlatDastElement>,
) {
    for (
        let current = parents.get(element.data.id);
        current;
        current = parents.get(current.data.id)
    ) {
        if (LISTS.has(kindOf(current))) {
            return true;
        }
    }
    return false;
}

/**
 * What `element` is: its name, or for a division as the core API sends one
 * (a `<problems>`, a `<problem>`, a `<section>`, ...) its `divisionType`.
 * The current core sends a list of problems as its own element.
 */
function kindOf(element: FlatDastElement): string {
    const type = propsOf(element).divisionType;
    return element.name === "division" && typeof type === "string"
        ? type
        : element.name;
}

/**
 * Whether a problem is an item of a list: as the current core says
 * (`isListItem`), or, for the core API's, which does not say, one with a
 * list around it.
 */
function isListItem(
    element: FlatDastElement,
    parents: Map<number, FlatDastElement>,
): boolean {
    const own = propsOf(element).isListItem;
    return typeof own === "boolean" ? own : hasListAncestor(element, parents);
}

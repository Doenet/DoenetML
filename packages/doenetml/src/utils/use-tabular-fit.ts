import React from "react";

/** How a `<tabular>`'s table is laid out in the room it has. */
export type TabularFit = {
    /** Whether each cell's content fits in its column at the widths the
     * author gave. */
    contentFits: boolean;
    /** Whether the table is wider than its room, so its block scrolls. */
    scrolls: boolean;
    /** The table's width in pixels at the author's widths; none before it
     * has been measured. */
    width: number | null;
};

const UNMEASURED: TabularFit = {
    contentFits: true,
    scrolls: false,
    width: null,
};

/** Rounded widths differ by up to a pixel without anything being cut. */
const ROUNDING_PX = 1;

/** Whether what a cell of `table` holds runs past the cell's edge, or a
 * table nested in it past the room the cell gives it. */
function contentRunsOver(table: HTMLTableElement): boolean {
    for (const row of table.rows) {
        for (const cell of row.cells) {
            if (cell.scrollWidth > cell.clientWidth + ROUNDING_PX) {
                return true;
            }
        }
    }
    for (const nested of table.querySelectorAll<HTMLElement>(
        "[data-tabular-block]",
    )) {
        if (nested.scrollWidth > nested.clientWidth + ROUNDING_PX) {
            return true;
        }
    }
    return false;
}

/** `block` and the blocks of the tabulars it is nested in. */
function enclosingBlocks(block: HTMLElement): HTMLElement[] {
    const blocks: HTMLElement[] = [];
    let at: HTMLElement | null | undefined = block;
    while (at) {
        blocks.push(at);
        at = at.parentElement?.closest<HTMLElement>("[data-tabular-block]");
    }
    return blocks;
}

/**
 * Measures how `table` fits in `block`, its parent, and leaves it laid out
 * so. The table is always measured in the fixed layout, whatever it has
 * now, and so are the tables it is nested in: the answer follows from the
 * room and the content alone, and can't swing between the two layouts. (A
 * nested table of content-sized columns widens the cell it is in, where
 * equal columns would fit; those give the cell its width back.)
 */
function measureFit(block: HTMLElement, table: HTMLTableElement): TabularFit {
    // The layouts tried are not for show: what is scrolled stays so.
    const blocks = enclosingBlocks(block).map((element) => ({
        element,
        scrollLeft: element.scrollLeft,
        height: element.offsetHeight,
    }));
    const outerTables = blocks.slice(1).map(({ element }) => {
        const outer =
            element.querySelector<HTMLTableElement>(":scope > table")!;
        return { outer, tableLayout: outer.style.tableLayout };
    });
    for (const { element, height } of blocks) {
        element.style.height = `${height}px`;
    }
    for (const { outer } of outerTables) {
        outer.style.tableLayout = "fixed";
    }
    table.style.tableLayout = "fixed";
    const width = table.getBoundingClientRect().width;
    const contentFits = !contentRunsOver(table);

    table.style.tableLayout = contentFits ? "fixed" : "auto";
    for (const { outer, tableLayout } of outerTables) {
        outer.style.tableLayout = tableLayout;
    }
    const scrolls = table.offsetWidth > block.clientWidth + ROUNDING_PX;
    for (const { element, scrollLeft } of blocks) {
        element.style.height = "";
        if (element.scrollLeft !== scrollLeft) {
            element.scrollLeft = scrollLeft;
        }
    }
    return { contentFits, scrolls, width };
}

/**
 * Keeps a `<tabular>`'s `TabularFit` (#5907): measured before each paint the
 * table is drawn for, and again when its room, its size or anything in it
 * changes (math is typeset and inputs are typed in without a render).
 */
export function useTabularFit(
    blockRef: React.RefObject<HTMLElement | null>,
    tableRef: React.RefObject<HTMLTableElement | null>,
): TabularFit {
    const [fit, setFit] = React.useState(UNMEASURED);

    const measure = React.useCallback(() => {
        const block = blockRef.current;
        const table = tableRef.current;
        // Not laid out (in a closed section): it is measured when shown.
        if (!block || !table || block.clientWidth === 0) {
            return;
        }
        const next = measureFit(block, table);
        setFit((was) =>
            was.contentFits === next.contentFits &&
            was.scrolls === next.scrolls &&
            was.width === next.width
                ? was
                : next,
        );
    }, [blockRef, tableRef]);

    // With each render, as the cells' padding follows the measured width.
    React.useLayoutEffect(measure);

    React.useLayoutEffect(() => {
        const block = blockRef.current;
        const table = tableRef.current;
        if (!block || !table || typeof ResizeObserver === "undefined") {
            return;
        }
        const resizes = new ResizeObserver(measure);
        resizes.observe(block);
        resizes.observe(table);
        const changes = new MutationObserver(measure);
        changes.observe(table, {
            childList: true,
            characterData: true,
            subtree: true,
        });
        return () => {
            resizes.disconnect();
            changes.disconnect();
        };
    }, [blockRef, tableRef, measure]);

    return fit;
}

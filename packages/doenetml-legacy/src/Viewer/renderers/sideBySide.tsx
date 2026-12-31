import React, { useRef } from "react";

import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { useRecordVisibilityChanges } from "../../utils/visibility";
import { getBlockMarginWithOptionalTopSuppression } from "./utils/nonInlineMediaLayout";

function isWhitespaceTextChild(child: unknown): child is string {
    return typeof child === "string" && child.trim() === "";
}

function isRenderablePanelChild(child: unknown): child is React.ReactElement {
    if (!child) {
        return false;
    }
    if (typeof child === "string") {
        return false;
    }
    return typeof child === "object" && "key" in child;
}

interface SideBySideSVs {
    [key: string]: any;
    hidden: boolean;
    gapWidth?: any;
    listItemInlineAlignment?: any;
    margins?: any;
    numPanels: number;
    widths?: any;
}

export default React.memo(function sideBySide(props: UseDoenetRendererProps) {
    let { id, SVs, children, actions, callAction } =
        useDoenetRenderer<SideBySideSVs>(props);
    const ref = useRef(null);

    useRecordVisibilityChanges(ref, callAction, actions);

    if (SVs.hidden) {
        return null;
    }

    let styledChildren = [];
    // The two entries of `margins` are applied to every panel: the first on the
    // panel's leading side and the second on its trailing side. They are read in
    // the direction the panels are laid out, so they mirror with the writing
    // direction along with the panels.
    const marginStart = SVs.margins[0];
    const marginEnd = SVs.margins[1];
    const listItemInlineAlignment =
        SVs.listItemInlineAlignment === "none"
            ? null
            : SVs.listItemInlineAlignment;

    // Preserve panel-slot indices from worker order. Null placeholders can appear
    // while lazy-loaded children are resolving; they should still consume a slot.
    let panelSlotCount = 0;
    for (const child of children) {
        if (!isWhitespaceTextChild(child)) {
            panelSlotCount += 1;
        }
    }
    const numColumns = SVs.numPanels ?? panelSlotCount;

    let panelIndex = 0;
    for (const child of children) {
        if (isWhitespaceTextChild(child)) {
            continue;
        }

        const currentPanelIndex = panelIndex;
        panelIndex += 1;

        if (!isRenderablePanelChild(child)) {
            continue;
        }

        let width = SVs.widths[currentPanelIndex];

        let thisMarginStart = marginStart;
        let thisMarginEnd = marginEnd;

        if (currentPanelIndex > 0) {
            thisMarginStart += SVs.gapWidth / 2;
        }
        if (currentPanelIndex < numColumns - 1) {
            thisMarginEnd += SVs.gapWidth / 2;
        }

        styledChildren.push(
            <span
                style={{
                    // A column, not a row: in a row the panel's child is a flex
                    // item whose `min-width: auto` keeps it at its natural
                    // width, so a `<graph>` (425px by default) overflows its
                    // panel instead of shrinking to it. A column stretches the
                    // child to the panel's width, so the graph's own
                    // `max-width: 100%` holds it to the panel. The panel's first
                    // baseline is still its first child's, which is what the
                    // list item's marker lines up with.
                    ...(listItemInlineAlignment && {
                        display: "flex",
                        flexDirection: "column",
                    }),
                    marginInlineStart: `${thisMarginStart}%`,
                    marginInlineEnd: `${thisMarginEnd}%`,
                    width: `${width}%`,
                }}
                key={child.key}
            >
                {child}
            </span>,
        );
    }

    return (
        <div
            id={id}
            style={{
                display: "flex",
                // Panels sit at the top of the row whatever the alignment the
                // list item asked for. `listItemInlineAlignment` only says where
                // the list item's marker goes; using `baseline` here would
                // line the panels up with each other by their baselines, and a
                // panel with no text (a `<graph>`) takes its bottom edge as
                // its baseline, so a leading `<p>` would be pushed down to the
                // bottom of the graph beside it. With `flex-start` the row's
                // baseline is still its first panel's, so a leading `<p>`
                // keeps the marker on its first line.
                ...(listItemInlineAlignment && {
                    alignItems: "flex-start",
                }),
                maxWidth: "850px",
                margin: getBlockMarginWithOptionalTopSuppression({
                    suppressTopMargin: Boolean(listItemInlineAlignment),
                }),
            }}
            ref={ref}
        >
            {styledChildren}
        </div>
    );
});

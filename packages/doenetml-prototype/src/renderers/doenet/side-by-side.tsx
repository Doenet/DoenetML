import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { PanelAttributes, sideBySideLayout } from "./_layout";
import { elementChildren, storedElement } from "./_layout-store";
import "./side-by-side.css";

/** What the JavaScript core sends: the layout resolved by its state
 * variables. */
type Resolved = {
    widths: number[];
    margins?: number[];
    gapWidth?: number;
    vAligns?: string[];
};

type SideBySideData = {
    props: (PanelAttributes | Resolved) & {
        /** The `<sbsGroup>` it sits in, by its element id: its widths,
         * margins and alignments are the group's where it gives none. */
        sbsGroup?: number | null;
    };
};

const ALIGN_SELF: Record<string, string> = {
    top: "flex-start",
    middle: "center",
    bottom: "flex-end",
};

/** The attributes of the `<sbsGroup>` `group`, and how many panels its
 * widest side-by-side has. */
function useGroup(group: number | null | undefined) {
    const attributes = useAppSelector((state) =>
        group == null
            ? null
            : ((storedElement(state, group)?.data?.props ??
                  null) as PanelAttributes | null),
    );
    const panels = useAppSelector((state) => {
        if (group == null) return 0;
        const sideBySides = elementChildren(storedElement(state, group)).map(
            (id) => storedElement(state, id),
        );
        return Math.max(
            0,
            ...sideBySides
                .filter((e) => e?.name === "sideBySide")
                .map((e) => elementChildren(e).length),
        );
    });
    return { attributes, panels };
}

/**
 * SideBySide renders its children in a row, each its width, between its
 * margins, aligned as its `valigns` say: as it writes them, else as its
 * `<sbsGroup>` does, fitted to the row (`_layout.ts`).
 *
 * Sample code
 * -----------
 * ```
   <sideBySide widths="40% 50%" margins="2% 3%" valigns="top bottom"><p>left</p><p>right</p></sideBySide>
  ```
 */
export const SideBySide: BasicComponentWithPassthroughChildren<
    SideBySideData
> = ({ node, children, htmlId }) => {
    const group = useGroup(node.data.props.sbsGroup);
    const panels = React.Children.toArray(children).filter(
        (child) => typeof child !== "string" || child.trim(),
    );
    // Its panels are its element children: text beside them is no panel,
    // as the core counts its component children.
    const numPanels = elementChildren(node).length;
    const props = node.data.props;
    const { widths, margins, gapWidth, valigns } = React.useMemo(
        () =>
            // The cells core sends the attributes as written, with the
            // group it sits in; the JavaScript core, the layout resolved.
            "sbsGroup" in props
                ? sideBySideLayout(
                      props as PanelAttributes,
                      numPanels,
                      group.attributes,
                      // At least its own: the group's widest side-by-side.
                      Math.max(numPanels, group.panels),
                  )
                : {
                      widths: (props as Resolved).widths ?? [],
                      margins: (props as Resolved).margins ?? [0, 0],
                      gapWidth: (props as Resolved).gapWidth ?? 0,
                      valigns: (props as Resolved).vAligns ?? [],
                  },
        [props, numPanels, group.attributes, group.panels],
    );
    const [marginStart, marginEnd] = margins;

    return (
        <div className="side-by-side" id={htmlId} style={{ gap: 0 }}>
            {panels.map((child, i) => (
                <div
                    key={i}
                    style={{
                        flex: Number.isFinite(widths[i])
                            ? `0 0 ${widths[i]}%`
                            : "1 1 0",
                        marginInlineStart: `${marginStart + (i > 0 ? gapWidth / 2 : 0)}%`,
                        marginInlineEnd: `${marginEnd + (i < panels.length - 1 ? gapWidth / 2 : 0)}%`,
                        alignSelf: ALIGN_SELF[valigns[i]] ?? "flex-start",
                    }}
                >
                    {child}
                </div>
            ))}
        </div>
    );
};

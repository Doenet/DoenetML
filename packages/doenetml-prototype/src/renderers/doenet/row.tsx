import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import {
    CellAttributes,
    RowAttributes,
    rowColumns,
    rowLayout,
} from "./_layout";
import { elementChildren, storedElement } from "./_layout-store";
import { TabularContext } from "./tabular";
import classNames from "classnames";

type RowData = {
    props: RowAttributes;
};

/** What a row's cells fall back on: its attributes, and the column each
 * of its cells starts in, by the cell's element id. */
export const RowContext = React.createContext<{
    attributes: RowAttributes;
    starts: Map<number, number>;
}>({ attributes: {}, starts: new Map() });

/** The column each cell of the row starts in, from the cells' `colSpan`s
 * as written. Read from the store as a key, so a change elsewhere does
 * not draw the row again. */
function useCellStarts(ids: number[]): Map<number, number> {
    const key = useAppSelector((state) =>
        JSON.stringify(
            ids.flatMap((id) => {
                const e = storedElement(state, id);
                return e?.name === "cell"
                    ? [[id, e.data?.props?.colSpan ?? null]]
                    : [];
            }),
        ),
    );
    return React.useMemo(() => {
        const cells = JSON.parse(key) as [number, string | number | null][];
        const { starts } = rowColumns(
            cells.map(([, colSpan]) => ({ colSpan }) as CellAttributes),
        );
        return new Map(cells.map(([id], i) => [id, starts[i]]));
    }, [key]);
}

/** What the JavaScript core sends: a row's settings resolved. */
type Resolved = { startBorder?: string; vAlign?: string };

/** The renderer's names for a row's vertical alignment. */
const VALIGN_CLASS: Record<string, string> = {
    top: "top",
    middle: "center",
    bottom: "bottom",
};

export const Row: BasicComponentWithPassthroughChildren<RowData> = ({
    node,
    children,
    htmlId,
}) => {
    const tabular = React.useContext(TabularContext);
    const attributes = node.data.props;
    // The cells core sends the attributes as written (`valign`); the
    // JavaScript core, the row's settings resolved (`vAlign`).
    const resolved = node.data.props as unknown as Resolved;
    const { startBorder, valign } =
        "vAlign" in resolved
            ? {
                  startBorder: resolved.startBorder,
                  valign:
                      resolved.vAlign === "center" ? "middle" : resolved.vAlign,
              }
            : rowLayout(attributes, tabular.attributes);
    const starts = useCellStarts(elementChildren(node));
    const context = React.useMemo(
        () => ({ attributes, starts }),
        [attributes, starts],
    );
    return (
        <RowContext.Provider value={context}>
            <tr
                id={htmlId}
                className={classNames({
                    [`border-inline-start-${startBorder}`]: startBorder,
                    [`vertical-align-${VALIGN_CLASS[valign ?? ""] ?? valign}`]:
                        valign,
                })}
            >
                {children}
            </tr>
        </RowContext.Provider>
    );
};

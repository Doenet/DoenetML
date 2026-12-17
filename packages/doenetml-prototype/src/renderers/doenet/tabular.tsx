import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { sizeToCSS } from "../../utils/size-to-css";
import { useAppSelector } from "../../state/hooks";
import {
    CellAttributes,
    ColumnAttributes,
    TabularAttributes,
    tabularLayout,
} from "./_layout";
import {
    childPropsNamed,
    elementChildren,
    storedElement,
} from "./_layout-store";
import "./tabular.css";
import classNames from "classnames";

export type BorderStyle = "none" | "minor" | "medium" | "major";

/** A border's weight as a CSS width. */
const BORDER_WIDTH: Record<BorderStyle, string> = {
    none: "0",
    minor: "thin",
    medium: "medium",
    major: "thick",
};

type TabularData = {
    props: TabularAttributes & {
        /** Each `<column>`'s attributes as written. */
        columns?: ColumnAttributes[];
    };
};

/** What the JavaScript core sends: a tabular's layout resolved by its
 * state variables. */
type Resolved = {
    width?: { size: number | string; isAbsolute: boolean };
    height?: { size: number | string; isAbsolute: boolean } | null;
    topBorder?: string;
    columnSpecs?: {
        width: { size: number | string; isAbsolute: boolean } | null;
        topBorder: string | null;
    }[];
};

/** A tabular with no `<column>`s, the same array each draw. */
const NO_COLUMNS: ColumnAttributes[] = [];

/** What a tabular's rows and cells fall back on: its attributes and its
 * columns'. */
export const TabularContext = React.createContext<{
    attributes: TabularAttributes;
    columns: ColumnAttributes[];
}>({ attributes: {}, columns: [] });

/** The cells of each row of a tabular, as written. Read from the store as
 * a key, so a change elsewhere does not draw the tabular again. */
function useRowCells(ids: number[]): CellAttributes[][] {
    const key = useAppSelector((state) =>
        JSON.stringify(
            ids
                .map((id) => storedElement(state, id))
                .filter((e) => e?.name === "row")
                .map((row) =>
                    childPropsNamed(state, elementChildren(row), "cell").map(
                        (cell) => ({ colSpan: cell.colSpan ?? null }),
                    ),
                ),
        ),
    );
    return React.useMemo(() => JSON.parse(key), [key]);
}

/**
 * Renders a table from `<tabular>` elements.
 *
 * Sample code
 * -----------
 ```
<tabular>
  <row>
    <cell>1</cell>
    <cell>2</cell>
    <cell>3</cell>
  </row>
  <row>
    <cell>A</cell>
    <cell>B</cell>
    <cell>C</cell>
  </row>
</tabular>

<tabular topBorder="minor" bottomBorder="minor" startBorder="minor" endBorder="minor">
  <row header="true">
    <cell>Name</cell>
    <cell>Occupation</cell>
  </row>
  <row>
    <cell>Jeremiah</cell>
    <cell>Bullfrog</cell>
  </row>
</tabular>

<tabular topBorder="major" bottomBorder="minor" startBorder="medium" endBorder="minor">
  <row>
    <cell endBorder="medium">🟣</cell>
    <cell>🔵</cell>
    <cell>🔴</cell>
  </row>
  <row bottomBorder="medium">
    <cell>😆</cell>
    <cell bottomBorder="minor">🥲</cell>
    <cell bottomBorder="major">😠</cell>
  </row>
</tabular>

<tabular
  startBorder="minor"
  endBorder="minor"
  topBorder="minor"
  bottomBorder="minor"
  height="200"
  vAlign="top"
>
  <row>
    <cell>1</cell>
    <cell>2</cell>
    <cell>3</cell>
  </row>
  <row>
    <cell>a</cell>
    <cell>b</cell>
    <cell>c</cell>
  </row>
</tabular>

<tabular topBorder="minor" bottomBorder="minor" startBorder="minor" endBorder="minor">
  <row hAlign="start">
    <cell>1</cell>
    <cell>2</cell>
  </row>
  <row hAlign="center">
    <cell>3</cell>
    <cell>4</cell>
  </row>
  <row hAlign="end">
    <cell>5</cell>
    <cell>6</cell>
  </row>
</tabular>
```
 */
export const Tabular: BasicComponentWithPassthroughChildren<TabularData> = ({
    node,
    children,
    htmlId,
}) => {
    const props = node.data.props;
    const columns = props.columns ?? NO_COLUMNS;
    const rows = useRowCells(elementChildren(node));
    const { width, height, topBorder, columnSpecs } = React.useMemo(
        () =>
            // The cells core sends the attributes as written, with its
            // columns'; the JavaScript core, its layout resolved.
            "columns" in props
                ? tabularLayout(props, columns, rows)
                : (props as unknown as Resolved),
        [props, columns, rows],
    );
    const context = React.useMemo(
        () => ({ attributes: props, columns }),
        [props, columns],
    );
    return (
        <TabularContext.Provider value={context}>
            <table
                id={htmlId}
                style={{
                    width: sizeToCSS(width ?? undefined),
                    height: sizeToCSS(height ?? undefined),
                }}
                className={classNames({
                    [`border-top-${topBorder}`]:
                        !!topBorder && topBorder !== "none",
                })}
            >
                {columnSpecs?.length ? (
                    <colgroup>
                        {columnSpecs.map((spec, i) => (
                            <col
                                key={i}
                                style={{
                                    width: sizeToCSS(spec.width ?? undefined),
                                    ...(spec.topBorder &&
                                        spec.topBorder !== "none" && {
                                            borderTopStyle: "solid",
                                            borderTopWidth:
                                                BORDER_WIDTH[
                                                    spec.topBorder as BorderStyle
                                                ],
                                        }),
                                }}
                            />
                        ))}
                    </colgroup>
                ) : null}
                <tbody>{children}</tbody>
            </table>
        </TabularContext.Provider>
    );
};

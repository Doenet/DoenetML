import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { CellAttributes, cellLayout } from "./_layout";
import { TabularContext } from "./tabular";
import { RowContext } from "./row";
import classNames from "classnames";

/** What the JavaScript core sends: a cell's settings resolved. */
type Resolved = {
    bottomBorder?: string;
    endBorder?: string;
    colSpan?: number;
    hAlign?: string;
    header?: boolean;
};

type CellData = {
    props: CellAttributes;
};

export const Cell: BasicComponentWithPassthroughChildren<CellData> = ({
    node,
    children,
    htmlId,
}) => {
    const tabular = React.useContext(TabularContext);
    const row = React.useContext(RowContext);
    // The cells core sends the attributes as written (`halign`); the
    // JavaScript core, the cell's settings resolved (`hAlign`).
    const resolved = node.data.props as unknown as Resolved;
    const { bottomBorder, endBorder, colSpan, halign, inHeader } =
        "hAlign" in resolved
            ? {
                  bottomBorder: resolved.bottomBorder,
                  endBorder: resolved.endBorder,
                  colSpan: resolved.colSpan,
                  halign: resolved.hAlign,
                  inHeader: resolved.header,
              }
            : cellLayout(
                  node.data.props,
                  row.attributes,
                  tabular.attributes,
                  tabular.columns,
                  row.starts.get(node.data.id) ?? null,
              );
    const ContainerElement = inHeader ? "th" : "td";
    return (
        <ContainerElement
            id={htmlId}
            className={classNames({
                [`border-bottom-${bottomBorder}`]: bottomBorder,
                [`border-inline-end-${endBorder}`]: endBorder,
                [`text-align-${halign}`]: halign,
            })}
            colSpan={colSpan}
        >
            {children}
        </ContainerElement>
    );
};

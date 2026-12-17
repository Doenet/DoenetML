import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { CellAttributes, cellLayout } from "./_layout";
import { TabularContext } from "./tabular";
import { RowContext } from "./row";
import classNames from "classnames";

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
    const { bottomBorder, endBorder, colSpan, halign, inHeader } = cellLayout(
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
            className={classNames(
                `border-bottom-${bottomBorder}`,
                `border-inline-end-${endBorder}`,
                `text-align-${halign}`,
            )}
            colSpan={colSpan}
        >
            {children}
        </ContainerElement>
    );
};

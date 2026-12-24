import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import "./chart.css";
import { asArray, asText } from "./_view-values";

type ChartData = {
    props: {
        /** `bar`, `line`, `scatter`, `pie`, `box` or `histogram`; null for
         * no chart type, when nothing is drawn. */
        chartType: string | null;
        /** The categories as written, one per value. */
        categories: string[];
        shortDescription: string;
    };
};

/**
 * Chart: the current viewer draws a chart with PreFigure, which the cells
 * core cannot drive, so here it is the data the chart would show, as a
 * table: a heading row of its categories (when it names them) over a row
 * of its values, captioned by its type. A screen reader reads the same
 * table. With no chart type nothing is drawn, as the current viewer draws
 * nothing.
 */
export const Chart: BasicComponentWithPassthroughChildren<ChartData> = ({
    node,
    children,
    htmlId,
}) => {
    const { shortDescription } = node.data.props;
    const chartType = asText(node.data.props.chartType);
    const categories = asArray<string>(node.data.props.categories);
    if (!chartType) {
        return null;
    }
    const values = React.Children.toArray(children).filter(
        (child) => !(typeof child === "string" && child.trim() === ""),
    );
    const name = `${chartType[0].toUpperCase()}${chartType.slice(1)} chart`;
    return (
        <div className="chart-data">
            <table id={htmlId}>
                <caption>
                    {shortDescription ? `${name}: ${shortDescription}` : name}
                </caption>
                {categories.length > 0 ? (
                    <thead>
                        <tr>
                            {values.map((_, i) => (
                                <th key={i} scope="col">
                                    {categories[i] ?? ""}
                                </th>
                            ))}
                        </tr>
                    </thead>
                ) : null}
                <tbody>
                    <tr>
                        {values.map((value, i) => (
                            <td key={i}>{value}</td>
                        ))}
                    </tr>
                </tbody>
            </table>
        </div>
    );
};

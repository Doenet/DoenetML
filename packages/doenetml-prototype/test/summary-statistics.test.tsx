// @vitest-environment jsdom
/**
 * `<summaryStatistics>`'s table: its columns are in the order the statistics
 * are documented in, whatever order the core sends them (#5735).
 */
import "../src/index";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { SummaryStatistics } from "../src/renderers/doenet/summary-statistics";

it("draws the statistics in their documented order, each over its value", () => {
    const container = document.createElement("div");
    container.innerHTML = renderToStaticMarkup(
        React.createElement(SummaryStatistics as any, {
            node: {
                data: {
                    props: {
                        // Sorted by name, as the core's view sends them.
                        summaryStatistics: {
                            count: "4",
                            maximum: "9",
                            mean: "3.75",
                            median: "2.5",
                            minimum: "1",
                            quartile1: "1.5",
                            quartile3: "6",
                            range: "8",
                            stderr: "1.8",
                            stdev: "3.59",
                            sum: "15",
                            variance: "12.92",
                        },
                    },
                },
            },
            htmlId: "s",
        }),
    );
    const cells = (selector: string) =>
        [...container.querySelectorAll(selector)].map((c) => c.textContent);
    expect(cells("th")).toEqual([
        "mean",
        "stdev",
        "variance",
        "stderr",
        "count",
        "minimum",
        "quartile1",
        "median",
        "quartile3",
        "maximum",
        "range",
        "sum",
    ]);
    expect(cells("td")).toEqual([
        "3.75",
        "3.59",
        "12.92",
        "1.8",
        "4",
        "1",
        "1.5",
        "2.5",
        "6",
        "9",
        "8",
        "15",
    ]);
});

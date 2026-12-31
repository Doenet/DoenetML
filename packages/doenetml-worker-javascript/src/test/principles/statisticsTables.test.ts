/**
 * What a statistics table draws (`./statisticsTables.ts`), on props written by
 * hand in the forms the cores send them, and through the case runner on both
 * cores.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDastElement } from "@doenet/utils";
import type { CoreName } from "../utils/headless-cores";
import {
    describeStatisticsTable,
    statisticsProblems,
    statisticsTableDifferences,
} from "./statisticsTables";
import { runCase } from "./runCase";

const element = (
    name: string,
    props: Record<string, unknown>,
): HeadlessFlatDastElement => ({
    type: "element",
    name,
    attributes: {},
    children: [],
    data: { id: 1, props },
});
const table = (summaryStatistics: unknown) =>
    describeStatisticsTable(
        element("summaryStatistics", { summaryStatistics }),
    );

describe("describeStatisticsTable", () => {
    it("has the columns in the order the renderer draws them, a count sent as a number or as text", () => {
        const statistics = [
            ["mean", "1.50"],
            ["count", "2"],
            ["sum", ""],
        ];
        for (const sent of [
            { mean: "1.50", count: 2, sum: null },
            { count: "2", mean: "1.50", sum: null },
        ]) {
            expect(table(sent)).toEqual({
                kind: "summaryStatistics",
                statistics,
            });
        }
        expect(table({ mode: "3", sum: "4" })?.statistics).toEqual([
            ["sum", "4"],
            ["mode", "3"],
        ]);
    });

    it("has no columns when none are sent, and describes nothing else", () => {
        expect(table(undefined)?.statistics).toBeUndefined();
        expect(table({})?.statistics).toEqual([]);
        expect(describeStatisticsTable(element("text", {}))).toBeNull();
    });
});

describe("statisticsTableDifferences", () => {
    const drawn = table({ mean: "1.5", sum: null })!;
    const differ = (want: Record<string, unknown>) =>
        statisticsTableDifferences(want, drawn);

    it("compares the whole table, its values as they are written", () => {
        const statistics = [
            ["mean", "1.5"],
            ["sum", ""],
        ];
        expect(differ({ kind: "summaryStatistics", statistics })).toEqual([]);
        expect(differ({ statistics: [["mean", "1.50"]] })).toEqual([
            'statistics: "mean 1.5, sum (empty)", expected "mean 1.50"',
        ]);
        expect(
            statisticsTableDifferences({ statistics: [] }, table(undefined)!),
        ).toEqual(['statistics: not sent, expected ""']);
    });

    it("names another kind, and a field it hasn't", () => {
        expect(differ({ kind: "tabular", rows: [] })).toEqual([
            "it is drawn as a summaryStatistics, expected a tabular",
            "it is drawn as a summaryStatistics, which has no rows",
        ]);
    });
});

describe("a check of a statistics table", () => {
    it("lists its columns, each a name and a text", () => {
        expect(statisticsProblems([["mean", "2"]])).toEqual([]);
        expect(statisticsProblems([])).toEqual([]);
        for (const wrong of [{ mean: "2" }, [["mean", 2]], [["mean"]], "2"]) {
            expect(statisticsProblems(wrong)).toHaveLength(1);
        }
    });

    it.each<CoreName>(["js", "cells"])(
        "reads what the %s core draws",
        async (core) => {
            const failures = (value: string) =>
                runCase(
                    {
                        doenetML: `<summaryStatistics name="s" statisticsToDisplay="count mean">1 2</summaryStatistics>`,
                        expect: {
                            renders: {
                                s: {
                                    kind: "summaryStatistics",
                                    statistics: [
                                        ["mean", value],
                                        ["count", "2"],
                                    ],
                                },
                            },
                        },
                    },
                    core,
                );
            expect(await failures("1.5")).toEqual([]);
            expect(await failures("2")).toEqual([
                'after the load: renders s: statistics: "mean 1.5, count 2", expected "mean 2, count 2"',
            ]);
        },
    );
});

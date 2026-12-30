/**
 * What a `<summaryStatistics>` draws, as the cases check it (`renders` in
 * `docs/principles/README.md`): a table with one column for each statistic it
 * shows, its name over its value. Both cores send the table's cells, by name
 * (`summaryStatistics`), and the renderer (`summaryStatistics.tsx`) draws them
 * in one order, whatever order they are sent in.
 */
import type { HeadlessFlatDastElement } from "@doenet/utils";

/** One column: a statistic's name, and its value as drawn, `""` for none. */
export type StatisticDrawn = [name: string, value: string];

export type StatisticsTableDescription = {
    kind: "summaryStatistics";
    /** Its columns from left to right, `undefined` when a core sends none. */
    statistics: StatisticDrawn[] | undefined;
};

/** The order of the columns (`STATISTIC_ORDER` in the renderer). */
const ORDER = [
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
];

/** What a statistics table's element draws; `null` for any other element. */
export function describeStatisticsTable(
    element: HeadlessFlatDastElement,
): StatisticsTableDescription | null {
    if (element.name !== "summaryStatistics") return null;
    const sent = (element.data?.props as Record<string, unknown> | undefined)
        ?.summaryStatistics;
    const rank = (name: string) =>
        ORDER.includes(name) ? ORDER.indexOf(name) : ORDER.length;
    return {
        kind: "summaryStatistics",
        statistics:
            typeof sent === "object" && sent !== null
                ? Object.entries(sent)
                      .map(([name, value]): StatisticDrawn => [
                          name,
                          String(value ?? ""),
                      ])
                      .sort(([a], [b]) => rank(a) - rank(b))
                : undefined,
    };
}

const written = (statistics: StatisticDrawn[]) =>
    statistics.map(([name, value]) => `${name} ${value || "(empty)"}`);

/** How a table drawn differs from the `statistics` a check gives, whole. */
export function statisticsTableDifferences(
    want: Record<string, unknown>,
    got: StatisticsTableDescription,
): string[] {
    return Object.entries(want).flatMap(([field, value]) => {
        if (field === "kind") {
            return value === got.kind
                ? []
                : [`it is drawn as a summaryStatistics, expected a ${value}`];
        }
        if (field !== "statistics") {
            return [
                `it is drawn as a summaryStatistics, which has no ${field}`,
            ];
        }
        const expected = written(value as StatisticDrawn[]).join(", ");
        const drawn = got.statistics && written(got.statistics).join(", ");
        return drawn === expected
            ? []
            : [
                  `statistics: ${drawn === undefined ? "not sent" : JSON.stringify(drawn)}, expected ${JSON.stringify(expected)}`,
              ];
    });
}

/** What is wrong with a check's `statistics`, each the end of a sentence. */
export function statisticsProblems(statistics: unknown): string[] {
    const isColumn = (column: unknown) =>
        Array.isArray(column) &&
        column.length === 2 &&
        column.every((text) => typeof text === "string");
    return Array.isArray(statistics) && statistics.every(isColumn)
        ? []
        : [
              'statistics is not a list of columns [name, value], each value a text ("" for an empty cell)',
          ];
}

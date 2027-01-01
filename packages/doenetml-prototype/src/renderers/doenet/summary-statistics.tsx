import React from "react";
import { BasicComponent } from "../types";
import { useChromeLangDir, useT } from "../../i18n";

type SummaryStatisticsData = {
    props: {
        /** The statistics shown, each by its name, as text. The core
         * sends them in the order of their names. */
        summaryStatistics: Record<string, string>;
    };
};

/** The statistics in the order the table shows them, as `DoenetViewer`'s
 * does and `docs/tags/summaryStatistics.md` lists them (#5735). */
const STATISTIC_ORDER = [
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

/** A statistic's place in `STATISTIC_ORDER`; after them all if not there. */
function statisticRank(statistic: string): number {
    const k = STATISTIC_ORDER.indexOf(statistic);
    return k < 0 ? STATISTIC_ORDER.length : k;
}

/**
 * SummaryStatistics: a table of the statistics it shows, a heading row of
 * their names over a row of their values, as the current core draws it.
 */
export const SummaryStatistics: BasicComponent<SummaryStatisticsData> = ({
    node,
    htmlId,
}) => {
    const t = useT();
    // The reader's language, re-declared where its direction differs
    // from the document's (#2930), as `DoenetViewer`'s does.
    const chromeLangDir = useChromeLangDir();
    const statistics = Object.entries(
        node.data.props.summaryStatistics ?? {},
    ).sort(([a], [b]) => statisticRank(a) - statisticRank(b));
    return (
        <div className="summary-statistics">
            <table id={htmlId}>
                <caption {...chromeLangDir}>
                    {t(
                        "summary-statistics-caption",
                        undefined,
                        "Summary statistics",
                    )}
                </caption>
                <thead>
                    <tr>
                        {statistics.map(([name]) => (
                            <th key={name} scope="col">
                                {name}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        {statistics.map(([name, value]) => (
                            <td key={name}>{value}</td>
                        ))}
                    </tr>
                </tbody>
            </table>
        </div>
    );
};

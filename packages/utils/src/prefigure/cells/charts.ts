/**
 * A `<chart>` of the cells core's view converted to PreFigure (#2925): the
 * same XML as the JS core's `prefigureXML` (`Chart.js`). Stream PF2.
 *
 * The JS core builds a chart's drawing in two state variables:
 * `chartGeometry`, which picks the geometry by `type`, and `prefigureXML`,
 * which draws it. Both are restated here over the values the view sends, in
 * the JS core's names ({@link ChartInput}), so `chart/*` draws them unchanged.
 *
 * What this does not restate is the diagnostics `chartGeometry` raises (a
 * value with no bar, a pie of negative values, …). Those belong to the core,
 * which raises them at compile (#2925), so the only warnings returned here are
 * the ones the drawing itself raises.
 *
 * Expected view props of a `chart` element. Those marked * are sent only
 * where written or used, and each one absent falls back to the JS core's
 * default:
 * - `chartType`: `bar`, `line`, `scatter`, `pie`, `box`, `histogram`, or null.
 * - `values`: a chart of bare values' values, numbers (null for none).
 * - `series`*: its `<series>` children, each `{ label, labelHasLatex,
 *   values, x, styleNumber, selectedStyle }`, hidden ones left out; `x` is
 *   absent where none is written.
 * - `categories`: the categories as written (the view sends them split), or
 *   as resolved; positions past them are named by number, as the JS core's.
 * - `aspectRatio`, `barWidth`*: as resolved by the core.
 * - `width`: `{ size, isAbsolute }`, as a graph's.
 * - `title`*, `xLabel`*, `xLabelHasLatex`*, `yLabel`*, `yLabelHasLatex`*.
 * - `legend`*, `legendPosition`*, `displayValues`*, `markers`*, `layout`*,
 *   `closed`*.
 * - `xMin`*, `xMax`*, `yMin`*, `yMax`*: numbers, or null for none written.
 * - `bins`*: the numbers `bins` was given, or null.
 * - `selectedStyle`*: the chart's own style, and `sliceStyles`*: a pie's
 *   style for each slice, from the first series' style number on.
 * - `shortDescription`.
 * - `showBorder`, `displayMode`, `horizontalAlign`: for the renderer's frame,
 *   not the drawing.
 */
import type { Translator } from "@doenet/i18n";
import type { DiagnosticRecord } from "../../diagnostics/types";
import {
    chartLegendHasItems,
    computeBarChartGeometry,
    computeBoxChartGeometry,
    computeHistogramChartGeometry,
    computePieChartGeometry,
    computePointChartGeometry,
    createBarChartPrefigureXML,
    createBoxChartPrefigureXML,
    createHistogramChartPrefigureXML,
    createPieChartPrefigureXML,
    createPointChartPrefigureXML,
    type ChartGeometry,
} from "../chart";
import { resolveSelectedStyleForTheme } from "../style";
import type { SelectedStyle } from "../types";
import type { BarLayout } from "../chart";
import type { BinClosed } from "../../binning";
import type { CellsFlatDastElement, CellsGraphView } from "./view";
import { viewElement } from "./view";

/** Where a legend sits, as the JS core's `legendPosition` holds it. */
type LegendPosition = Parameters<
    typeof createBarChartPrefigureXML
>[0]["legendPosition"] &
    string;

/** The JS core's `DRAWABLE_TYPES`. */
const DRAWABLE_TYPES = new Set([
    "bar",
    "line",
    "scatter",
    "pie",
    "box",
    "histogram",
]);

/** The JS core's defaults where the view sends none. */
const DEFAULT_ASPECT_RATIO = 1.5;
const DEFAULT_BAR_WIDTH = 0.8;
const DEFAULT_WIDTH_PX = 425;

/** One series of a chart, as the JS core's `seriesData` holds it. */
export interface ChartSeriesInput {
    label: string;
    labelHasLatex: boolean;
    values: number[];
    x: number[] | null;
    styleNumber?: number;
    selectedStyle: SelectedStyle;
    unlabeledName: string;
}

/** What `Chart.js`'s `chartGeometry` and `prefigureXML` read. */
export interface ChartInput {
    type: string | null;
    seriesData: ChartSeriesInput[];
    categories: string[];
    barWidth: number;
    layout: BarLayout;
    closed: BinClosed;
    bins: number[] | null;
    xMinAttr: number | null;
    xMaxAttr: number | null;
    yMinAttr: number | null;
    yMaxAttr: number | null;
    widthPx: number;
    aspectRatio: number;
    xLabel: string;
    xLabelHasLatex: boolean;
    yLabel: string;
    yLabelHasLatex: boolean;
    markers: boolean;
    title: string;
    legend: boolean;
    legendPosition: LegendPosition;
    displayValues: boolean;
    shortDescription: string;
    sliceStyles: SelectedStyle[];
    darkMode: boolean;
    translate: Translator;
}

/** The result, the same shape as `graphToPrefigure`'s. */
export interface ChartPrefigureResult {
    xml: string | null;
    warnings: DiagnosticRecord[];
    /** Always true for a chart: its annotations come from the marks drawn. */
    hasAuthorAnnotations: boolean;
}

/** The view of a chart: a graph's, and the content translator. */
export interface CellsChartOptions {
    /**
     * The content translator for the document's language, which names an
     * unlabeled series and a box's or a bin's annotation. Without one, the
     * message key and its arguments stand in.
     */
    translate?: Translator;
}

function keyTranslator(): Translator {
    const t = ((key: string, args?: Record<string, unknown>) =>
        args ? `${key} ${JSON.stringify(args)}` : key) as Translator;
    return t;
}

/** A number the view sent; `null` (no number) as NaN. */
function num(value: unknown): number {
    return typeof value === "number" ? value : NaN;
}

/** A number attribute the view sent, `null` where none is written. */
function attrNum(value: unknown): number | null {
    return typeof value === "number" ? value : null;
}

function bool(value: unknown, otherwise: boolean): boolean {
    if (typeof value === "boolean") {
        return value;
    }
    if (value === "true") {
        return true;
    }
    if (value === "false") {
        return false;
    }
    return otherwise;
}

function text(value: unknown, otherwise: string): string {
    return typeof value === "string" && value !== "" ? value : otherwise;
}

function style(value: unknown): SelectedStyle {
    return value && typeof value === "object" ? (value as SelectedStyle) : {};
}

/** The converter input of a chart element of the view. */
export function chartInputFromView(
    el: CellsFlatDastElement,
    view: Pick<CellsGraphView, "darkMode">,
    options: CellsChartOptions = {},
): ChartInput {
    const p = el.data.props;
    const translate = options.translate ?? keyTranslator();
    const type = typeof p.chartType === "string" ? p.chartType : null;
    const chartStyle = style(p.selectedStyle);

    // `seriesData`: the `<series>` children, or one unnamed series of the
    // bare values in the chart's own style.
    const series = Array.isArray(p.series) ? p.series : null;
    const seriesData: ChartSeriesInput[] =
        series && series.length > 0
            ? series.map((s: Record<string, unknown>, ind: number) => ({
                  label: typeof s.label === "string" ? s.label : "",
                  labelHasLatex: Boolean(s.labelHasLatex),
                  values: Array.isArray(s.values) ? s.values.map(num) : [],
                  x: Array.isArray(s.x) ? s.x.map(num) : null,
                  styleNumber:
                      typeof s.styleNumber === "number"
                          ? s.styleNumber
                          : undefined,
                  selectedStyle: style(s.selectedStyle),
                  unlabeledName: translate("chart-unlabeled-series", {
                      position: String(ind + 1),
                  }),
              }))
            : [
                  {
                      label: "",
                      labelHasLatex: false,
                      values: Array.isArray(p.values) ? p.values.map(num) : [],
                      x: null,
                      selectedStyle: chartStyle,
                      unlabeledName: translate("chart-unlabeled-series", {
                          position: "1",
                      }),
                  },
              ];

    // `categories`: one per position of the longest series, those written
    // first; none on a box plot or a histogram.
    const written: string[] = Array.isArray(p.categories)
        ? p.categories.map(String)
        : [];
    const numPositions =
        type === "box" || type === "histogram"
            ? 0
            : seriesData.reduce((m, s) => Math.max(m, s.values.length), 0);
    const categories = Array.from(
        { length: numPositions },
        (_, ind) => written[ind] ?? String(ind + 1),
    );

    const width = p.width as { size?: unknown } | undefined;
    const widthPx =
        typeof width?.size === "number" ? width.size : DEFAULT_WIDTH_PX;
    const aspectRatio =
        typeof p.aspectRatio === "number" &&
        Number.isFinite(p.aspectRatio) &&
        p.aspectRatio > 0
            ? p.aspectRatio
            : DEFAULT_ASPECT_RATIO;
    const barWidth =
        typeof p.barWidth === "number" && p.barWidth > 0 && p.barWidth <= 1
            ? p.barWidth
            : DEFAULT_BAR_WIDTH;

    return {
        type: type && DRAWABLE_TYPES.has(type) ? type : null,
        seriesData,
        categories,
        barWidth,
        layout: p.layout === "stacked" ? "stacked" : "grouped",
        closed: p.closed === "right" ? "right" : "left",
        bins: Array.isArray(p.bins) ? p.bins.map(num) : null,
        xMinAttr: attrNum(p.xMin),
        xMaxAttr: attrNum(p.xMax),
        yMinAttr: attrNum(p.yMin),
        yMaxAttr: attrNum(p.yMax),
        widthPx,
        aspectRatio,
        xLabel: typeof p.xLabel === "string" ? p.xLabel : "",
        xLabelHasLatex: Boolean(p.xLabelHasLatex),
        yLabel: typeof p.yLabel === "string" ? p.yLabel : "",
        yLabelHasLatex: Boolean(p.yLabelHasLatex),
        markers: bool(p.markers, true),
        title: typeof p.title === "string" ? p.title : "",
        legend: bool(p.legend, true),
        legendPosition: text(
            p.legendPosition,
            "outsideRight",
        ).toLowerCase() as LegendPosition,
        displayValues: bool(p.displayValues, false),
        shortDescription:
            typeof p.shortDescription === "string" ? p.shortDescription : "",
        sliceStyles: Array.isArray(p.sliceStyles)
            ? p.sliceStyles.map(style)
            : [],
        darkMode: Boolean(view.darkMode),
        translate,
    };
}

/** `Chart.js`'s `chartGeometry`, without its diagnostics. */
export function chartGeometryOf(input: ChartInput): ChartGeometry | null {
    const { type } = input;
    const series = input.seriesData.map(({ label, values }) => ({
        label,
        values,
    }));
    switch (type) {
        case "bar":
            return computeBarChartGeometry({
                series,
                labels: input.categories,
                barWidth: input.barWidth,
                layout: input.layout,
                yMinAttr: input.yMinAttr,
                yMaxAttr: input.yMaxAttr,
            });
        case "pie":
            return computePieChartGeometry({
                series,
                labels: input.categories,
            });
        case "box":
            return computeBoxChartGeometry({
                series,
                yMinAttr: input.yMinAttr,
                yMaxAttr: input.yMaxAttr,
            });
        case "histogram":
            return computeHistogramChartGeometry({
                series,
                bins: input.bins,
                closed: input.closed,
                xMinAttr: input.xMinAttr,
                xMaxAttr: input.xMaxAttr,
                yMinAttr: input.yMinAttr,
                yMaxAttr: input.yMaxAttr,
            });
        case "line":
        case "scatter":
            return computePointChartGeometry({
                series: input.seriesData.map(({ label, values, x }) => ({
                    label,
                    values,
                    x,
                })),
                labels: input.categories,
                xMinAttr: input.xMinAttr,
                xMaxAttr: input.xMaxAttr,
                yMinAttr: input.yMinAttr,
                yMaxAttr: input.yMaxAttr,
            });
        default:
            return null;
    }
}

/** `Chart.js`'s `prefigureXML`, over the geometry. */
export function chartPrefigureFromInput(
    input: ChartInput,
): ChartPrefigureResult {
    const geometry = chartGeometryOf(input);
    if (geometry === null) {
        return { xml: null, warnings: [], hasAuthorAnnotations: true };
    }
    const { darkMode, widthPx, translate: t } = input;
    const heightPx = widthPx / input.aspectRatio;
    const shape = input.type === "line" ? "line" : "scatter";
    const showLegend = input.legend && chartLegendHasItems(geometry, shape);
    const legendPosition = input.legendPosition;

    if (geometry.kind === "pie") {
        const { xml, diagnostics } = createPieChartPrefigureXML({
            geometry,
            sliceStyles: input.sliceStyles.map((s) =>
                resolveSelectedStyleForTheme(s, darkMode),
            ),
            widthPx,
            heightPx,
            title: input.title,
            showLegend,
            legendPosition,
            displayValues: input.displayValues,
            shortDescription: input.shortDescription,
        });
        return { xml, warnings: diagnostics, hasAuthorAnnotations: true };
    }

    const seriesRendering = input.seriesData.map(
        ({ label, labelHasLatex, selectedStyle, unlabeledName }) => ({
            label,
            labelHasLatex,
            unlabeledName,
            selectedStyle: resolveSelectedStyleForTheme(
                selectedStyle,
                darkMode,
            ),
        }),
    );
    const axes = {
        seriesRendering,
        widthPx,
        heightPx,
        xLabel: input.xLabel,
        xLabelHasLatex: input.xLabelHasLatex,
        yLabel: input.yLabel,
        yLabelHasLatex: input.yLabelHasLatex,
        title: input.title,
        shortDescription: input.shortDescription,
        darkMode,
    };
    const legend = {
        showLegend,
        legendPosition,
        displayValues: input.displayValues,
    };

    let result: { xml: string; diagnostics: DiagnosticRecord[] };
    if (geometry.kind === "box") {
        result = createBoxChartPrefigureXML({
            ...axes,
            geometry,
            boxAnnotationText: ({ label, ...summary }) =>
                `${label}: ${t("chart-box-summary", summary)}`,
            outlierAnnotationText: ({ label, value }) =>
                `${label}: ${t("chart-box-outlier", { value })}`,
        });
    } else if (geometry.kind === "histogram") {
        result = createHistogramChartPrefigureXML({
            ...axes,
            ...legend,
            geometry,
            binAnnotationText: (parts) => t("chart-histogram-bin", parts),
        });
    } else if (geometry.kind === "bar") {
        result = createBarChartPrefigureXML({ ...axes, ...legend, geometry });
    } else {
        result = createPointChartPrefigureXML({
            ...axes,
            ...legend,
            geometry,
            shape,
            markers: input.markers,
        });
    }
    return {
        xml: result.xml,
        warnings: result.diagnostics,
        hasAuthorAnnotations: true,
    };
}

/** Converts a `<chart>` of the cells view to PreFigure. */
export function chartToPrefigure(
    view: CellsGraphView,
    chartId: number,
    options: CellsChartOptions = {},
): ChartPrefigureResult {
    const el = viewElement(view, chartId);
    if (el === null || el.name !== "chart") {
        return { xml: null, warnings: [], hasAuthorAnnotations: false };
    }
    return chartPrefigureFromInput(chartInputFromView(el, view, options));
}

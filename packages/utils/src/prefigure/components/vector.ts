import {
    asFiniteNumber,
    clipLineLikeToBounds,
    emptyGroup,
    escapeXml,
    extractFinitePointPair,
    formatNumber,
    formatPoint,
} from "../common";
import {
    getLabelForLine,
    lineLabelLocationValue,
    orientEndpointsForLineLabel,
    THEME_AWARE_LABEL_COLOR_ATTR,
} from "../label";
import { wholePixelThicknessAttributes } from "../style";
import type { ConverterArgs, Point } from "../types";

/**
 * Converts a vector (tail/head endpoints) to a PreFigure `<vector>` element.
 *
 * Label handling note:
 * - We currently emit vector labels as separate `<label>` siblings with an
 *   absolute anchor point.
 * - Anchor location reuses Doenet line-family location semantics
 *   (`lineLabelLocationValue`) for consistency with existing conversion tests.
 * - This intentionally differs from PreFigure's native vector label semantics,
 *   which are head-anchored and offset-driven.
 */
export function convertVectorToPrefigure({
    sv,
    handle,
    styleAttrs,
    diagnostics,
    warningPrefix,
    warningPosition,
}: ConverterArgs): string | null {
    const endpoints = extractFinitePointPair(sv.numericalEndpoints);
    if (!endpoints) {
        return null;
    }
    const [tail, head] = endpoints;
    const tailText = formatPoint(tail);
    if (tailText === null) {
        return null;
    }

    const dx = formatNumber(head[0] - tail[0]);
    const dy = formatNumber(head[1] - tail[1]);
    if (dx === null || dy === null) {
        return null;
    }

    // The label is on the part of the vector in the graph.
    const visible = clipLineLikeToBounds({
        point1: tail,
        point2: head,
        bounds: sv.graphBounds,
        tMin: 0,
        tMax: 1,
    });
    const [ep1, ep2] = orientEndpointsForLineLabel(
        ...(visible ?? ([tail, head] as [Point, Point])),
        sv.graphBounds,
    );
    const labelInfo = getLabelForLine({
        stateValues: sv,
        ep1,
        ep2,
        diagnostics,
        warningPrefix,
        warningPosition,
    });
    const label = labelInfo?.label;

    const attrs = [
        `at="${escapeXml(handle)}"`,
        `tail="${escapeXml(tailText)}"`,
        `v="${escapeXml(`(${dx},${dy})`)}"`,
        ...wholePixelThicknessAttributes(
            styleAttrs,
            sv.selectedStyle?.lineWidth,
        ),
    ];

    // At a line width of 0 the JSXGraph renderer draws neither shaft nor
    // arrowhead, which it sizes by the line width, but still draws the label.
    // PreFigure divides by an arrow's line width, losing the vector and all
    // drawn after it, so the vector is an empty group, keeping its handle for
    // an annotation, and the label is drawn as usual.
    const lineWidth = asFiniteNumber(sv.selectedStyle?.lineWidth);
    const vectorXml =
        lineWidth !== null && lineWidth <= 0
            ? emptyGroup(handle)
            : `<vector ${attrs.join(" ")} />`;

    if (!label) {
        return vectorXml;
    }

    // Keep location policy aligned with line-family Doenet labelPosition mapping.
    const location =
        lineLabelLocationValue(sv?.labelPosition, ep1, ep2, {
            graphBounds: sv.graphBounds,
        }) ?? 0.5;

    const anchor: Point = [
        Number((ep1[0] + (ep2[0] - ep1[0]) * location).toFixed(12)),
        Number((ep1[1] + (ep2[1] - ep1[1]) * location).toFixed(12)),
    ];
    const anchorText = formatPoint(anchor);
    if (anchorText === null) {
        return vectorXml;
    }

    // Above the vector or below it, as `getLabelForLine` finds it fits: a
    // free-standing label is upright, not turned along the vector, so a lean
    // along the line means nothing to it.
    const below = labelInfo.labelAttrs.some((attr) =>
        attr.startsWith('alignment="s'),
    );
    const labelXml = `<label p="${escapeXml(anchorText)}" alignment="${below ? "south" : "north"}" ${THEME_AWARE_LABEL_COLOR_ATTR}>${label}</label>`;

    return `${vectorXml}${labelXml}`;
}

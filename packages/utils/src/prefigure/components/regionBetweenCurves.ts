import {
    asFiniteNumber,
    domainText,
    emptyGroup,
    escapeXml,
    pushWarning,
} from "../common";
import {
    formulaHasNoValue,
    parseFormulaDefinition,
    rewriteExpressionVariable,
} from "../formulaUtils";
import { differsAtWholeNumbers, pythonValues } from "../pythonRaise";
import { regionSections } from "../sections";
import type { ConverterArgs, CurveFunctionDefinition } from "../types";

function isFormulaDefinition(definition: unknown): boolean {
    return (
        (definition as CurveFunctionDefinition | null)?.functionType ===
        "formula"
    );
}

/**
 * Converts a `<regionBetweenCurves>` to a pair of PreFigure `<definition>`
 * elements plus an `<area-between-curves>` element.
 *
 * Only formula-typed child functions are supported. Other function types
 * (piecewise, interpolated, bezier, etc.) and the `flipFunctions` attribute
 * are not yet supported and produce a warning. Where a function has no value
 * in between, there is an area for each part where both have one.
 */
export function convertRegionBetweenCurvesToPrefigure({
    sv,
    handle,
    styleAttrs,
    diagnostics,
    warningPrefix,
    warningPosition,
}: ConverterArgs): string | null {
    if (!sv.haveFunctions) {
        return null;
    }

    if (!Array.isArray(sv.boundaryValues) || sv.boundaryValues.length !== 2) {
        return null;
    }
    const bv0 = asFiniteNumber(sv.boundaryValues[0]);
    const bv1 = asFiniteNumber(sv.boundaryValues[1]);
    if (bv0 === null || bv1 === null) {
        return null;
    }
    const [boundMin, boundMax] = bv0 <= bv1 ? [bv0, bv1] : [bv1, bv0];

    if (sv.flipFunctions) {
        pushWarning({
            diagnostics,
            code: "doenet-w0088",
            args: { subject: warningPrefix },
            position: warningPosition,
        });
        return null;
    }

    const fDefinitions = sv.fDefinitions;
    if (!Array.isArray(fDefinitions) || fDefinitions.length < 2) {
        return null;
    }

    if (
        !isFormulaDefinition(fDefinitions[0]) ||
        !isFormulaDefinition(fDefinitions[1])
    ) {
        pushWarning({
            diagnostics,
            code: "doenet-w0089",
            args: { subject: warningPrefix },
            position: warningPosition,
        });
        return null;
    }

    // No graph fills a region beside a function with no value (#5700).
    if (
        fDefinitions
            .slice(0, 2)
            .some((definition) => formulaHasNoValue(definition, "x"))
    ) {
        return emptyGroup(handle);
    }

    // A formula PreFigure cannot evaluate warns from inside
    // parseFormulaDefinition.
    const formulaWarning = {
        diagnostics,
        subject: warningPrefix,
        position: warningPosition,
    };
    const f1 = parseFormulaDefinition(fDefinitions[0], "x", formulaWarning);
    const f2 = parseFormulaDefinition(fDefinitions[1], "x", formulaWarning);
    if (!f1 || !f2) {
        return null;
    }

    // PreFigure's <area-between-curves> references two named functions, each
    // declared via a sibling <definition>. The names live in the same PreFigure
    // namespace, so suffix them with the descendant handle to avoid collisions.
    const fName1 = `${handle}_f1`;
    const fName2 = `${handle}_f2`;

    const def1Expr = rewriteExpressionVariable({
        expression: f1.expression,
        fromVariable: f1.variableName,
        toVariable: "x",
    });
    const def2Expr = rewriteExpressionVariable({
        expression: f2.expression,
        fromVariable: f2.variableName,
        toVariable: "x",
    });

    const def1 = `<definition>${escapeXml(`${fName1}(x)=${def1Expr}`)}</definition>`;
    const def2 = `<definition>${escapeXml(`${fName2}(x)=${def2Expr}`)}</definition>`;

    // PreFigure stops at a region where a function has no value (#5673), so it
    // is given the parts where both have one.
    const domain = { min: boundMin, max: boundMax };
    const sections = regionSections(
        [
            pythonValues(fDefinitions[0], "x"),
            pythonValues(fDefinitions[1], "x"),
        ],
        domain,
    ) ?? [domain];
    if (sections.length === 0) {
        return emptyGroup(handle);
    }
    const asFloats = fDefinitions
        .slice(0, 2)
        .some((definition) =>
            differsAtWholeNumbers(definition, [boundMin, boundMax]),
        );
    const areas = sections.map((section, i) => {
        const areaAttrs = [
            `at="${escapeXml(sections.length === 1 ? handle : `${handle}_${i}`)}"`,
            `function1="${escapeXml(fName1)}"`,
            `function2="${escapeXml(fName2)}"`,
            `domain="${domainText(section, asFloats)}"`,
            ...styleAttrs,
        ];
        return `<area-between-curves ${areaAttrs.join(" ")} />`;
    });
    const area =
        areas.length === 1
            ? areas[0]
            : `<group at="${escapeXml(handle)}">${areas.join("")}</group>`;
    return `${def1}${def2}${area}`;
}

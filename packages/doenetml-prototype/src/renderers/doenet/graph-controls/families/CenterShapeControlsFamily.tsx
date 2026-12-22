import { useT } from "../../../../i18n";
import React from "react";
import ControlCard from "../primitives/ControlCard";
import ControlsStack from "../primitives/ControlsStack";
import PointControlCoordinator from "../primitives/PointControlCoordinator";
import type { Translator } from "../../../../i18n";
import {
    GraphControlPolygon,
    GraphControlTriangle,
    GraphControlsFamilyProps,
    PointMoveRole,
    normalizeGraphControlsMode,
    normalizePolygonControlsMode,
    normalizeTriangleControlsMode,
    selectGraphControlsByType,
} from "../model";
import { formatCoordinateForControls } from "../mathFormatParse";
import { accessibleLabelText, renderLabelWithLatex } from "../labelWithLatex";

/**
 * A shape whose controls move its center alone: a polygon or a triangle.
 * Its words are `t` calls with literal keys, as the catalogs are checked.
 */
type CenterShapeKind = {
    type: "polygon" | "triangle";
    actionName: string;
    number: (shape: GraphControlPolygon | GraphControlTriangle) => number;
    normalizeMode: (value: unknown) => string;
    cardLabel: (t: Translator, number: number) => string;
    stackLabel: (t: Translator) => string;
};

const POLYGON: CenterShapeKind = {
    type: "polygon",
    actionName: "movePolygonCenter",
    number: (shape) => (shape as GraphControlPolygon).polygonNumber,
    normalizeMode: normalizePolygonControlsMode,
    cardLabel: (t, number) =>
        t("graph-controls-polygon", { number }, `Polygon ${number}`),
    stackLabel: (t) =>
        t("graph-controls-polygons", undefined, "Polygon controls"),
};

const TRIANGLE: CenterShapeKind = {
    type: "triangle",
    actionName: "moveTriangleCenter",
    number: (shape) => (shape as GraphControlTriangle).triangleNumber,
    normalizeMode: normalizeTriangleControlsMode,
    cardLabel: (t, number) =>
        t("graph-controls-triangle", { number }, `Triangle ${number}`),
    stackLabel: (t) =>
        t("graph-controls-triangles", undefined, "Triangle controls"),
};

function CenterShapeControlsFamily({
    kind,
    id,
    SVs,
    callAction,
    isGraphControlExpanded,
    toggleGraphControlExpanded,
}: GraphControlsFamilyProps & { kind: CenterShapeKind }) {
    const t = useT();
    const graphControlsMode = normalizeGraphControlsMode(SVs.addControls);
    if (graphControlsMode === "none") {
        return null;
    }

    const shapes: (GraphControlPolygon | GraphControlTriangle)[] =
        selectGraphControlsByType(
            SVs.graphicalDescendantsForControls,
            kind.type,
        );
    if (shapes.length === 0) {
        return null;
    }

    async function moveCenter({
        componentIdx,
        pointRole,
        x,
        y,
        transient,
        skippable,
    }: {
        componentIdx: number;
        pointRole: PointMoveRole;
        x: number;
        y: number;
        transient: boolean;
        skippable: boolean;
    }) {
        if (pointRole !== kind.type) {
            return;
        }

        try {
            await callAction({
                action: {
                    actionName: kind.actionName,
                    componentIdx,
                },
                args: {
                    center: [x, y],
                    pointRole: kind.type,
                    transient,
                    skippable,
                },
            });
        } catch (error) {
            console.error(
                `[graph-controls] ${kind.actionName} failed for component ${componentIdx}`,
                error,
            );
        }
    }

    const cards = shapes
        .map((shape) => {
            const mode = kind.normalizeMode(shape.addControls);
            if (mode === "none") {
                return null;
            }

            const fallbackLabel = kind.cardLabel(t, kind.number(shape));
            const labelForAria = accessibleLabelText({
                label: shape.label,
                labelHasLatex: shape.labelHasLatex,
                fallback: fallbackLabel,
            });
            const labelForDisplay = shape.label.trim()
                ? renderLabelWithLatex({
                      label: shape.label,
                      labelHasLatex: shape.labelHasLatex,
                  })
                : fallbackLabel;

            return (
                <ControlCard
                    key={shape.componentIdx}
                    id={`${id}-${kind.type}-${shape.componentIdx}`}
                    headingId={`${id}-${kind.type}-${shape.componentIdx}-heading`}
                    contentId={`${id}-${kind.type}-${shape.componentIdx}-content`}
                    heading={labelForDisplay}
                    disclosureControlLabel={labelForAria}
                    isExpanded={isGraphControlExpanded(shape.componentIdx)}
                    onToggleExpanded={() =>
                        toggleGraphControlExpanded(shape.componentIdx)
                    }
                >
                    <PointControlCoordinator
                        id={id}
                        controlId={`${kind.type}-${shape.componentIdx}-center`}
                        componentIdx={shape.componentIdx}
                        pointRole={kind.type}
                        sectionHeading={t(
                            "graph-controls-center",
                            undefined,
                            "Center",
                        )}
                        sectionHeadingHasDivider={false}
                        labelForAria={t(
                            "graph-controls-center-of",
                            { label: labelForAria },
                            `center of ${labelForAria}`,
                        )}
                        pairAriaLabel={t(
                            "graph-controls-center-coordinates-for",
                            { label: labelForAria },
                            `center coordinates for ${labelForAria}`,
                        )}
                        xSliderAriaLabel={t(
                            "graph-controls-x-coordinate-for",
                            {
                                label: t(
                                    "graph-controls-center-of",
                                    { label: labelForAria },
                                    `center of ${labelForAria}`,
                                ),
                            },
                            `x coordinate for center of ${labelForAria}`,
                        )}
                        ySliderAriaLabel={t(
                            "graph-controls-y-coordinate-for",
                            {
                                label: t(
                                    "graph-controls-center-of",
                                    { label: labelForAria },
                                    `center of ${labelForAria}`,
                                ),
                            },
                            `y coordinate for center of ${labelForAria}`,
                        )}
                        xInputAriaLabel={t(
                            "graph-controls-center-x-input-for",
                            { label: labelForAria },
                            `center x input for ${labelForAria}`,
                        )}
                        yInputAriaLabel={t(
                            "graph-controls-center-y-input-for",
                            { label: labelForAria },
                            `center y input for ${labelForAria}`,
                        )}
                        graphControlsMode={graphControlsMode}
                        pointControlsMode="both"
                        x={shape.center.x}
                        y={shape.center.y}
                        xMin={SVs.xMin}
                        xMax={SVs.xMax}
                        yMin={SVs.yMin}
                        yMax={SVs.yMax}
                        formatCoordinate={(value) =>
                            formatCoordinateForControls(value, shape)
                        }
                        onMovePointLike={moveCenter}
                    />
                </ControlCard>
            );
        })
        .filter((card): card is React.JSX.Element => Boolean(card));

    if (cards.length === 0) {
        return null;
    }

    return (
        <ControlsStack
            id={`${id}-${kind.type}s`}
            ariaLabel={kind.stackLabel(t)}
        >
            {cards}
        </ControlsStack>
    );
}

export const PolygonControlsFamily = React.memo(function PolygonControlsFamily(
    props: GraphControlsFamilyProps,
) {
    return <CenterShapeControlsFamily kind={POLYGON} {...props} />;
});

export const TriangleControlsFamily = React.memo(
    function TriangleControlsFamily(props: GraphControlsFamilyProps) {
        return <CenterShapeControlsFamily kind={TRIANGLE} {...props} />;
    },
);

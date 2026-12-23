import { useT } from "../../../../i18n";
import React from "react";
import ControlCard from "../primitives/ControlCard";
import ControlsStack from "../primitives/ControlsStack";
import PointControlCoordinator from "../primitives/PointControlCoordinator";
import {
    GraphControlsFamilyProps,
    PointMoveRole,
    normalizeGraphControlsMode,
    normalizePolygonControlsMode,
    selectGraphControlsByType,
} from "../model";
import { formatCoordinateForControls } from "../mathFormatParse";
import { accessibleLabelText, renderLabelWithLatex } from "../labelWithLatex";

export default React.memo(function PolygonControlsFamily({
    id,
    SVs,
    callAction,
    isGraphControlExpanded,
    toggleGraphControlExpanded,
}: GraphControlsFamilyProps) {
    const t = useT();
    const graphControlsMode = normalizeGraphControlsMode(SVs.addControls);
    if (graphControlsMode === "none") {
        return null;
    }

    const polygons = selectGraphControlsByType(
        SVs.graphicalDescendantsForControls,
        "polygon",
    );
    if (polygons.length === 0) {
        return null;
    }

    async function movePolygonCenter({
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
        if (pointRole !== "polygon") {
            return;
        }

        try {
            await callAction({
                action: {
                    actionName: "movePolygonCenter",
                    componentIdx,
                },
                args: {
                    center: [x, y],
                    pointRole: "polygon",
                    transient,
                    skippable,
                },
            });
        } catch (error) {
            console.error(
                `[graph-controls] movePolygonCenter failed for component ${componentIdx}`,
                error,
            );
        }
    }

    const cards = polygons
        .map((polygon) => {
            const mode = normalizePolygonControlsMode(polygon.addControls);
            if (mode === "none") {
                return null;
            }

            const fallbackLabel = t(
                "graph-controls-polygon",
                { number: polygon.polygonNumber },
                `Polygon ${polygon.polygonNumber}`,
            );
            const labelForAria = accessibleLabelText({
                label: polygon.label,
                labelHasLatex: polygon.labelHasLatex,
                fallback: fallbackLabel,
            });
            const labelForDisplay = polygon.label.trim()
                ? renderLabelWithLatex({
                      label: polygon.label,
                      labelHasLatex: polygon.labelHasLatex,
                  })
                : fallbackLabel;

            return (
                <ControlCard
                    key={polygon.componentIdx}
                    id={`${id}-polygon-${polygon.componentIdx}`}
                    headingId={`${id}-polygon-${polygon.componentIdx}-heading`}
                    contentId={`${id}-polygon-${polygon.componentIdx}-content`}
                    heading={labelForDisplay}
                    disclosureControlLabel={labelForAria}
                    isExpanded={isGraphControlExpanded(polygon.componentIdx)}
                    onToggleExpanded={() =>
                        toggleGraphControlExpanded(polygon.componentIdx)
                    }
                >
                    <PointControlCoordinator
                        id={id}
                        controlId={`polygon-${polygon.componentIdx}-center`}
                        componentIdx={polygon.componentIdx}
                        pointRole="polygon"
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
                        x={polygon.center.x}
                        y={polygon.center.y}
                        xMin={SVs.xMin}
                        xMax={SVs.xMax}
                        yMin={SVs.yMin}
                        yMax={SVs.yMax}
                        formatCoordinate={(value) =>
                            formatCoordinateForControls(value, polygon)
                        }
                        onMovePointLike={movePolygonCenter}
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
            id={`${id}-polygons`}
            ariaLabel={t(
                "graph-controls-polygons",
                undefined,
                "Polygon controls",
            )}
        >
            {cards}
        </ControlsStack>
    );
});

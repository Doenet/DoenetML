import { useT, type Translator } from "../../../../i18n";
import React from "react";
import ControlCard from "../primitives/ControlCard";
import ControlsStack from "../primitives/ControlsStack";
import PointControlCoordinator from "../primitives/PointControlCoordinator";
import {
    GraphControlsFamilyProps,
    GraphControlLineSegment,
    LineSegmentControlsMode,
    PointMoveRole,
    normalizeGraphControlsMode,
    normalizeLineSegmentControlsMode,
    selectGraphControlsByType,
} from "../model";
import { formatCoordinateForControls } from "../mathFormatParse";
import { accessibleLabelText, renderLabelWithLatex } from "../labelWithLatex";

type LineSegmentSectionConfig = {
    controlIdSuffix: "endpoint1" | "endpoint2";
    pointRole: "endpoint1" | "endpoint2";
    /** Which endpoint, 1 or 2. */
    endpoint: 1 | 2;
    sectionHeading: string;
    sectionHeadingHasDivider: boolean;
};

function getLineSegmentSections(
    mode: LineSegmentControlsMode,
    t: Translator,
): LineSegmentSectionConfig[] {
    if (mode !== "endpoints") {
        return [];
    }

    return [
        {
            controlIdSuffix: "endpoint1",
            pointRole: "endpoint1",
            endpoint: 1,
            sectionHeading: t(
                "graph-controls-endpoint",
                { number: 1 },
                "Endpoint 1",
            ),
            sectionHeadingHasDivider: false,
        },
        {
            controlIdSuffix: "endpoint2",
            pointRole: "endpoint2",
            endpoint: 2,
            sectionHeading: t(
                "graph-controls-endpoint",
                { number: 2 },
                "Endpoint 2",
            ),
            sectionHeadingHasDivider: true,
        },
    ];
}

function getLineSegmentCoordinatesByRole(
    lineSegment: GraphControlLineSegment,
    pointRole: LineSegmentSectionConfig["pointRole"],
) {
    if (pointRole === "endpoint1") {
        return lineSegment.endpoint1;
    }
    return lineSegment.endpoint2;
}

export default React.memo(function LineSegmentControlsFamily({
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

    const lineSegments = selectGraphControlsByType(
        SVs.graphicalDescendantsForControls,
        "lineSegment",
    );
    if (lineSegments.length === 0) {
        return null;
    }

    async function movePointLike({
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
        try {
            await callAction({
                action: {
                    actionName: "moveLineSegmentSinglePoint",
                    componentIdx,
                },
                args: {
                    x,
                    y,
                    pointRole,
                    transient,
                    skippable,
                },
            });
        } catch (error) {
            console.error(
                `[graph-controls] moveLineSegmentSinglePoint failed for component ${componentIdx}`,
                error,
            );
        }
    }

    const cards = lineSegments
        .map((lineSegment) => {
            const mode = normalizeLineSegmentControlsMode(
                lineSegment.addControls,
            );
            const sections = getLineSegmentSections(mode, t);
            if (sections.length === 0) {
                return null;
            }

            const fallbackLabel = t(
                "graph-controls-line-segment",
                { number: lineSegment.lineSegmentNumber },
                `Line segment ${lineSegment.lineSegmentNumber}`,
            );
            const labelForAria = accessibleLabelText({
                label: lineSegment.label,
                labelHasLatex: lineSegment.labelHasLatex,
                fallback: fallbackLabel,
            });
            const labelForDisplay = lineSegment.label.trim()
                ? renderLabelWithLatex({
                      label: lineSegment.label,
                      labelHasLatex: lineSegment.labelHasLatex,
                  })
                : fallbackLabel;

            return (
                <ControlCard
                    key={lineSegment.componentIdx}
                    id={`${id}-lineSegment-${lineSegment.componentIdx}`}
                    headingId={`${id}-lineSegment-${lineSegment.componentIdx}-heading`}
                    contentId={`${id}-lineSegment-${lineSegment.componentIdx}-content`}
                    heading={labelForDisplay}
                    disclosureControlLabel={labelForAria}
                    isExpanded={isGraphControlExpanded(
                        lineSegment.componentIdx,
                    )}
                    onToggleExpanded={() =>
                        toggleGraphControlExpanded(lineSegment.componentIdx)
                    }
                >
                    {sections.map((section) => {
                        const coordinates = getLineSegmentCoordinatesByRole(
                            lineSegment,
                            section.pointRole,
                        );

                        return (
                            <PointControlCoordinator
                                key={`${lineSegment.componentIdx}-${section.controlIdSuffix}`}
                                id={id}
                                controlId={`lineSegment-${lineSegment.componentIdx}-${section.controlIdSuffix}`}
                                componentIdx={lineSegment.componentIdx}
                                pointRole={section.pointRole}
                                sectionHeading={section.sectionHeading}
                                sectionHeadingHasDivider={
                                    section.sectionHeadingHasDivider
                                }
                                labelForAria={t(
                                    "graph-controls-endpoint-for",
                                    {
                                        number: section.endpoint,
                                        label: labelForAria,
                                    },
                                    `endpoint ${section.endpoint} for ${labelForAria}`,
                                )}
                                pairAriaLabel={t(
                                    "graph-controls-endpoint-coordinates-for",
                                    {
                                        number: section.endpoint,
                                        label: labelForAria,
                                    },
                                    `coordinates for endpoint ${section.endpoint} for ${labelForAria}`,
                                )}
                                xSliderAriaLabel={t(
                                    "graph-controls-endpoint-x-coordinate-for",
                                    {
                                        number: section.endpoint,
                                        label: labelForAria,
                                    },
                                    `endpoint ${section.endpoint} x coordinate for ${labelForAria}`,
                                )}
                                ySliderAriaLabel={t(
                                    "graph-controls-endpoint-y-coordinate-for",
                                    {
                                        number: section.endpoint,
                                        label: labelForAria,
                                    },
                                    `endpoint ${section.endpoint} y coordinate for ${labelForAria}`,
                                )}
                                xInputAriaLabel={t(
                                    "graph-controls-endpoint-x-input-for",
                                    {
                                        number: section.endpoint,
                                        label: labelForAria,
                                    },
                                    `endpoint ${section.endpoint} x input for ${labelForAria}`,
                                )}
                                yInputAriaLabel={t(
                                    "graph-controls-endpoint-y-input-for",
                                    {
                                        number: section.endpoint,
                                        label: labelForAria,
                                    },
                                    `endpoint ${section.endpoint} y input for ${labelForAria}`,
                                )}
                                graphControlsMode={graphControlsMode}
                                pointControlsMode="both"
                                x={coordinates.x}
                                y={coordinates.y}
                                xMin={SVs.xMin}
                                xMax={SVs.xMax}
                                yMin={SVs.yMin}
                                yMax={SVs.yMax}
                                formatCoordinate={(value) =>
                                    formatCoordinateForControls(
                                        value,
                                        lineSegment,
                                    )
                                }
                                onMovePointLike={movePointLike}
                            />
                        );
                    })}
                </ControlCard>
            );
        })
        .filter((card): card is React.JSX.Element => Boolean(card));

    if (cards.length === 0) {
        return null;
    }

    return (
        <ControlsStack
            id={`${id}-lineSegments`}
            ariaLabel={t(
                "graph-controls-line-segments",
                undefined,
                "Line segment controls",
            )}
        >
            {cards}
        </ControlsStack>
    );
});

import { useT, type Translator } from "../../../../i18n";
import React from "react";
import ControlCard from "../primitives/ControlCard";
import ControlsStack from "../primitives/ControlsStack";
import PointControlCoordinator from "../primitives/PointControlCoordinator";
import {
    GraphControlsFamilyProps,
    GraphControlVector,
    PointMoveRole,
    normalizeGraphControlsMode,
    selectGraphControlsByType,
    normalizeVectorControlsMode,
} from "../model";
import type { VectorControlsMode } from "../model";
import { formatCoordinateForControls } from "../mathFormatParse";
import { accessibleLabelText, renderLabelWithLatex } from "../labelWithLatex";

type VectorPart = "head" | "tail" | "displacement";

type VectorSectionConfig = {
    controlIdSuffix: string;
    pointRole: PointMoveRole;
    /** The part of the vector it moves, by its name. */
    part: string;
    xAxisLabel: string;
    yAxisLabel: string;
    sectionHeading?: string;
    sectionHeadingHasDivider?: boolean;
};

function vectorPartName(t: Translator, part: VectorPart): string {
    if (part === "head") {
        return t("graph-controls-vector-head", undefined, "head");
    }
    if (part === "tail") {
        return t("graph-controls-vector-tail", undefined, "tail");
    }
    return t("graph-controls-vector-displacement", undefined, "displacement");
}

function vectorSection(
    t: Translator,
    part: VectorPart,
    sectionHeading?: string,
    sectionHeadingHasDivider?: boolean,
): VectorSectionConfig {
    const name = vectorPartName(t, part);
    return {
        controlIdSuffix: part,
        pointRole: part,
        part: name,
        xAxisLabel:
            part === "displacement"
                ? "Δx"
                : t("graph-controls-part-x", { part: name }, `${name} x`),
        yAxisLabel:
            part === "displacement"
                ? "Δy"
                : t("graph-controls-part-y", { part: name }, `${name} y`),
        sectionHeading,
        sectionHeadingHasDivider,
    };
}

function getVectorSections(
    mode: VectorControlsMode,
    t: Translator,
): VectorSectionConfig[] {
    if (mode === "displacement") {
        return [vectorSection(t, "displacement")];
    }

    if (mode === "headonly") {
        return [vectorSection(t, "head")];
    }

    if (mode === "tailonly") {
        return [vectorSection(t, "tail")];
    }

    if (mode === "headandtail") {
        return [
            vectorSection(
                t,
                "head",
                t("graph-controls-head", undefined, "Head"),
                false,
            ),
            vectorSection(
                t,
                "tail",
                t("graph-controls-tail", undefined, "Tail"),
                true,
            ),
        ];
    }

    return [];
}

function getVectorCoordinatesByRole(
    vector: GraphControlVector,
    pointRole: PointMoveRole,
) {
    if (pointRole === "displacement") {
        return vector.displacement;
    }
    if (pointRole === "head") {
        return vector.head;
    }
    return vector.tail;
}

export default React.memo(function VectorControlsFamily({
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

    const vectors = selectGraphControlsByType(
        SVs.graphicalDescendantsForControls,
        "vector",
    );
    if (vectors.length === 0) {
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
                    actionName: "moveVectorSinglePoint",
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
                `[graph-controls] moveVectorSinglePoint failed for component ${componentIdx}`,
                error,
            );
        }
    }

    function formatValue(value: number, vector: GraphControlVector) {
        return formatCoordinateForControls(value, vector);
    }

    const cards = vectors
        .map((vector) => {
            const mode = normalizeVectorControlsMode(vector.addControls);
            if (mode === "none") {
                return null;
            }

            const fallbackLabel = t(
                "graph-controls-vector",
                { number: vector.vectorNumber },
                `Vector ${vector.vectorNumber}`,
            );
            const labelForAria = accessibleLabelText({
                label: vector.label,
                labelHasLatex: vector.labelHasLatex,
                fallback: fallbackLabel,
            });
            const labelForDisplay = vector.label.trim()
                ? renderLabelWithLatex({
                      label: vector.label,
                      labelHasLatex: vector.labelHasLatex,
                  })
                : fallbackLabel;

            const componentIdx = vector.componentIdx;
            const sections = getVectorSections(mode, t);
            if (sections.length === 0) {
                return null;
            }

            return (
                <ControlCard
                    key={`${componentIdx}-${mode}`}
                    id={`${id}-vector-${componentIdx}`}
                    headingId={`${id}-vector-${componentIdx}-heading`}
                    contentId={`${id}-vector-${componentIdx}-content`}
                    heading={labelForDisplay}
                    disclosureControlLabel={labelForAria}
                    isExpanded={isGraphControlExpanded(componentIdx)}
                    onToggleExpanded={() =>
                        toggleGraphControlExpanded(componentIdx)
                    }
                >
                    {sections.map((section) => {
                        const coordinates = getVectorCoordinatesByRole(
                            vector,
                            section.pointRole,
                        );

                        return (
                            <PointControlCoordinator
                                key={`${componentIdx}-${section.controlIdSuffix}`}
                                id={id}
                                controlId={`vector-${componentIdx}-${section.controlIdSuffix}`}
                                componentIdx={componentIdx}
                                pointRole={section.pointRole}
                                sectionHeading={section.sectionHeading}
                                sectionHeadingHasDivider={
                                    section.sectionHeadingHasDivider
                                }
                                labelForAria={t(
                                    "graph-controls-part-for",
                                    { part: section.part, label: labelForAria },
                                    `${section.part} for ${labelForAria}`,
                                )}
                                xAxisLabel={section.xAxisLabel}
                                yAxisLabel={section.yAxisLabel}
                                pairAriaLabel={t(
                                    "graph-controls-part-coordinates-for",
                                    { part: section.part, label: labelForAria },
                                    `coordinates for ${section.part} for ${labelForAria}`,
                                )}
                                xSliderAriaLabel={t(
                                    "graph-controls-part-x-for",
                                    { part: section.part, label: labelForAria },
                                    `${section.part} x for ${labelForAria}`,
                                )}
                                ySliderAriaLabel={t(
                                    "graph-controls-part-y-for",
                                    { part: section.part, label: labelForAria },
                                    `${section.part} y for ${labelForAria}`,
                                )}
                                xInputAriaLabel={t(
                                    "graph-controls-part-x-input-for",
                                    { part: section.part, label: labelForAria },
                                    `${section.part} x for ${labelForAria} input`,
                                )}
                                yInputAriaLabel={t(
                                    "graph-controls-part-y-input-for",
                                    { part: section.part, label: labelForAria },
                                    `${section.part} y for ${labelForAria} input`,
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
                                    formatValue(value, vector)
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
            id={`${id}-vectors`}
            ariaLabel={t(
                "graph-controls-vectors",
                undefined,
                "Vector controls",
            )}
        >
            {cards}
        </ControlsStack>
    );
});

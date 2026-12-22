import { useT } from "../../../../i18n";
import React from "react";
import ControlsStack from "../primitives/ControlsStack";
import ControlCard from "../primitives/ControlCard";
import ScalarControlCoordinator from "../primitives/ScalarControlCoordinator";
import PointControlCoordinator from "../primitives/PointControlCoordinator";
import type { Translator } from "../../../../i18n";
import {
    CircleControlsMode,
    GraphControlCircle,
    GraphControlRegularPolygon,
    GraphControlsFamilyProps,
    PointMoveRole,
    normalizeCircleControlsMode,
    normalizeGraphControlsMode,
    normalizeRegularPolygonControlsMode,
    selectGraphControlsByType,
} from "../model";
import {
    formatCoordinateForControls,
    parseSingleMathNumber,
} from "../mathFormatParse";
import { accessibleLabelText, renderLabelWithLatex } from "../labelWithLatex";

type SectionConfig = {
    kind: "center" | "radius";
    sectionHeadingHasDivider: boolean;
};

function getSections(mode: CircleControlsMode): SectionConfig[] {
    if (mode === "center") {
        return [{ kind: "center", sectionHeadingHasDivider: false }];
    }

    if (mode === "radius") {
        return [{ kind: "radius", sectionHeadingHasDivider: false }];
    }

    if (mode === "centerandradius") {
        return [
            { kind: "center", sectionHeadingHasDivider: false },
            { kind: "radius", sectionHeadingHasDivider: true },
        ];
    }

    return [];
}

type RoundShape = GraphControlCircle | GraphControlRegularPolygon;

/**
 * A shape whose controls move its center and change its radius: a circle
 * or a regular polygon. Its words are `t` calls with literal keys, as the
 * catalogs are checked.
 */
type RoundShapeKind = {
    type: "circle" | "regularPolygon";
    /** The role its center's moves name, and the action they send. */
    centerRole: PointMoveRole;
    moveAction: string;
    number: (shape: RoundShape) => number;
    normalizeMode: (value: unknown) => CircleControlsMode;
    /** How a failed commit of its radius names it. */
    errorName: string;
    cardLabel: (t: Translator, number: number) => string;
    stackLabel: (t: Translator) => string;
};

const CIRCLE: RoundShapeKind = {
    type: "circle",
    centerRole: "center",
    moveAction: "moveCircle",
    number: (shape) => (shape as GraphControlCircle).circleNumber,
    normalizeMode: normalizeCircleControlsMode,
    errorName: "circle",
    cardLabel: (t, number) =>
        t("graph-controls-circle", { number }, `Circle ${number}`),
    stackLabel: (t) =>
        t("graph-controls-circles", undefined, "Circle controls"),
};

const REGULAR_POLYGON: RoundShapeKind = {
    type: "regularPolygon",
    centerRole: "regularPolygon",
    moveAction: "movePolygonCenter",
    number: (shape) =>
        (shape as GraphControlRegularPolygon).regularPolygonNumber,
    normalizeMode: normalizeRegularPolygonControlsMode,
    errorName: "regular polygon",
    cardLabel: (t, number) =>
        t(
            "graph-controls-regular-polygon",
            { number },
            `Regular polygon ${number}`,
        ),
    stackLabel: (t) =>
        t(
            "graph-controls-regular-polygons",
            undefined,
            "Regular polygon controls",
        ),
};

function RoundShapeControlsFamily({
    kind,
    id,
    SVs,
    callAction,
    isGraphControlExpanded,
    toggleGraphControlExpanded,
}: GraphControlsFamilyProps & { kind: RoundShapeKind }) {
    const t = useT();
    const graphControlsMode = normalizeGraphControlsMode(SVs.addControls);
    if (graphControlsMode === "none") {
        return null;
    }

    const shapes: RoundShape[] = selectGraphControlsByType(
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
        if (pointRole !== kind.centerRole) {
            return;
        }

        try {
            await callAction({
                action: {
                    actionName: kind.moveAction,
                    componentIdx,
                },
                args: {
                    center: [x, y],
                    pointRole: kind.centerRole,
                    transient,
                    skippable,
                },
            });
        } catch (error) {
            console.error(
                `[graph-controls] ${kind.moveAction} failed for component ${componentIdx}`,
                error,
            );
        }
    }

    async function changeRadius({
        componentIdx,
        scalarRole,
        value,
        transient,
        skippable,
    }: {
        componentIdx: number;
        scalarRole: string;
        value: number;
        transient: boolean;
        skippable: boolean;
    }) {
        if (scalarRole !== "radius") {
            return;
        }

        const radius = Math.max(0, value);

        try {
            await callAction({
                action: {
                    actionName: "changeRadius",
                    componentIdx,
                },
                args: {
                    radius,
                    transient,
                    skippable,
                },
            });
        } catch (error) {
            console.error(
                `[graph-controls] changeRadius failed for component ${componentIdx}`,
                error,
            );
        }
    }

    const defaultRadiusMax = Math.max(
        1,
        Math.abs(SVs.xMax - SVs.xMin),
        Math.abs(SVs.yMax - SVs.yMin),
    );

    const cards = shapes
        .map((shape) => {
            const mode = kind.normalizeMode(shape.addControls);
            const sections = getSections(mode);
            if (sections.length === 0) {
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

            const radiusMax = Math.max(defaultRadiusMax, shape.radius);
            const radiusStep = radiusMax > 0 ? radiusMax / 100 : 1;

            const headingId = `${id}-${kind.type}-${shape.componentIdx}-heading`;

            return (
                <ControlCard
                    key={shape.componentIdx}
                    id={`${id}-${kind.type}-${shape.componentIdx}`}
                    headingId={headingId}
                    contentId={`${id}-${kind.type}-${shape.componentIdx}-content`}
                    heading={labelForDisplay}
                    disclosureControlLabel={labelForAria}
                    isExpanded={isGraphControlExpanded(shape.componentIdx)}
                    onToggleExpanded={() =>
                        toggleGraphControlExpanded(shape.componentIdx)
                    }
                >
                    {sections.map((section) =>
                        section.kind === "center" ? (
                            <PointControlCoordinator
                                key={`${shape.componentIdx}-center`}
                                id={id}
                                controlId={`${kind.type}-${shape.componentIdx}-center`}
                                componentIdx={shape.componentIdx}
                                pointRole={kind.centerRole}
                                sectionHeading={t(
                                    "graph-controls-center",
                                    undefined,
                                    "Center",
                                )}
                                sectionHeadingHasDivider={
                                    section.sectionHeadingHasDivider
                                }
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
                                    "graph-controls-center-x-coordinate-for",
                                    { label: labelForAria },
                                    `center x coordinate for ${labelForAria}`,
                                )}
                                ySliderAriaLabel={t(
                                    "graph-controls-center-y-coordinate-for",
                                    { label: labelForAria },
                                    `center y coordinate for ${labelForAria}`,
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
                        ) : (
                            <ScalarControlCoordinator
                                key={`${shape.componentIdx}-radius`}
                                id={id}
                                controlId={`${kind.type}-${shape.componentIdx}-radius`}
                                componentIdx={shape.componentIdx}
                                scalarRole="radius"
                                sectionHeading={t(
                                    "graph-controls-radius",
                                    undefined,
                                    "Radius",
                                )}
                                sectionHeadingHasDivider={
                                    section.sectionHeadingHasDivider
                                }
                                label={t(
                                    "graph-controls-radius-label",
                                    undefined,
                                    "radius",
                                )}
                                graphControlsMode={graphControlsMode}
                                value={shape.radius}
                                min={0}
                                max={radiusMax}
                                step={radiusStep}
                                formatValue={(value) =>
                                    formatCoordinateForControls(value, shape)
                                }
                                parseValue={parseSingleMathNumber}
                                controlFamily={kind.type}
                                sliderAriaLabel={t(
                                    "graph-controls-radius-for",
                                    { label: labelForAria },
                                    `radius for ${labelForAria}`,
                                )}
                                inputAriaLabel={t(
                                    "graph-controls-radius-input-for",
                                    { label: labelForAria },
                                    `radius input for ${labelForAria}`,
                                )}
                                commitErrorContext={`[graph-controls] failed to commit ${kind.errorName} ${shape.componentIdx} radius input`}
                                onUpdateScalar={changeRadius}
                            />
                        ),
                    )}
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

export const CircleControlsFamily = React.memo(function CircleControlsFamily(
    props: GraphControlsFamilyProps,
) {
    return <RoundShapeControlsFamily kind={CIRCLE} {...props} />;
});

export const RegularPolygonControlsFamily = React.memo(
    function RegularPolygonControlsFamily(props: GraphControlsFamilyProps) {
        return <RoundShapeControlsFamily kind={REGULAR_POLYGON} {...props} />;
    },
);

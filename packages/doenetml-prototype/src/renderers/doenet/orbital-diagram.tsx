import React from "react";
import { BasicComponent } from "../types";
import { useT, type Translator } from "../../i18n";
import { useElementId } from "../utils";

/**
 * A box's arrows, first to last: each `U` (spin up) or `D` (spin down), up
 * to three, as the current core holds them; the empty string for an empty
 * box.
 */
export type OrbitalBoxCode = string;

/** A row of a diagram: its subshell label and its boxes. */
export type OrbitalRow = { orbitalText: string; boxes: OrbitalBoxCode[] };

type OrbitalDiagramData = {
    props: {
        /** The rows, the first (lowest energy) first. */
        value: OrbitalRow[];
    };
};

const ORBITAL_ARROW_STYLE: React.CSSProperties = {
    fill: "none",
    stroke: "var(--canvasText)",
    strokeWidth: "2",
};

/** Each arrow's polyline, by its place in the box and its direction, as the
 * current viewer draws them. */
const ARROW_POINTS: Record<string, string>[] = [
    { U: "6,14 12,6 18,14 12,6 12,35", D: "6,26 12,34 18,26 12,34 12,5" },
    { U: "22,14 28,6 34,14 28,6 28,35", D: "22,26 28,34 34,26 28,34 28,5" },
    { U: "38,14 44,6 50,14 44,6 44,35", D: "38,26 44,34 50,26 44,34 44,5" },
];
const ARROW_ID_PREFIX = ["first", "second", "third"];

/** A row's style, as the current viewer's (`OrbitalRow`), its border lit
 * when it is selected. */
export function orbitalRowStyle(selected = false): React.CSSProperties {
    return {
        width: "800px",
        height: "44px",
        display: "flex",
        backgroundColor: "var(--revealButtonSurface)",
        marginTop: "2px",
        marginBottom: "2px",
        padding: "2px",
        border: selected
            ? "var(--mainBlue) solid 2px"
            : "var(--canvas) solid 2px",
    };
}

/**
 * A box and its arrows, as the current viewer's `OrbitalBox` draws it: an
 * svg (`orbitalbox<name><row>-<box>`) of a rounded box, wider for a third
 * arrow, lit when selected.
 */
export function OrbitalSvgBox({
    boxNum,
    arrows = "",
    rowNumber,
    name,
    isSelected = false,
    onClick,
}: {
    boxNum: number;
    arrows?: OrbitalBoxCode;
    rowNumber: number;
    name: string;
    isSelected?: boolean;
    onClick?: (e: React.MouseEvent) => void;
}) {
    const marks = arrows.split("").slice(0, 3);
    const boxWidth = marks[2] ? 56 : 40;
    const boxId = `orbitalbox${name}${rowNumber}-${boxNum}`;
    return (
        <svg
            id={boxId}
            tabIndex={-1}
            onClick={onClick}
            width={boxWidth}
            height="40"
            style={{ margin: "2px" }}
        >
            <rect
                x="0"
                y="0"
                rx="4"
                ry="4"
                width={boxWidth}
                height="40"
                style={{
                    fill: "var(--canvas)",
                    stroke: isSelected
                        ? "var(--mainBlue)"
                        : "var(--canvasText)",
                    strokeWidth: isSelected ? "6px" : "2px",
                    fillOpacity: "1",
                    strokeOpacity: "1",
                }}
            />
            {marks.map((mark, place) =>
                ARROW_POINTS[place][mark] ? (
                    <polyline
                        key={`orbitalbox${ARROW_ID_PREFIX[place]}${mark}${boxNum}`}
                        // The box's id first: `DoenetViewer`'s
                        // `firstUp<n>` alone repeats in each row and in
                        // each diagram on the page.
                        id={`${boxId}-${ARROW_ID_PREFIX[place]}${mark === "U" ? "Up" : "Down"}`}
                        points={ARROW_POINTS[place][mark]}
                        style={ORBITAL_ARROW_STYLE}
                    />
                ) : null,
            )}
        </svg>
    );
}

/**
 * An `<orbitalDiagram>`, as the current viewer's `orbitalDiagram` draws
 * it: its rows the top (last) one first, each its subshell label and its
 * boxes. The diagram is notation, drawn left to right in every language.
 *
 * Sample code
 * -----------
 * ```xml
 <atom name="oxygen" symbol="O" />
 <p>The orbital diagram for oxygen is $oxygen.orbitalDiagram</p>
 * ```
 */
export const OrbitalDiagram: BasicComponent<OrbitalDiagramData> = ({
    node,
    htmlId,
}) => {
    const value = node.data.props.value;
    const name = useElementId(htmlId);
    if (!Array.isArray(value)) return null;
    const rows = [...value].reverse();
    return (
        <div
            id={htmlId}
            dir="ltr"
            style={{ width: "fit-content", maxWidth: "100%" }}
        >
            {rows.map((row, i) => {
                const rowNumber = rows.length - i - 1;
                return (
                    <div
                        key={`OrbitalRow${rowNumber}`}
                        id={`OrbitalRow${rowNumber}${name}`}
                        tabIndex={-1}
                        style={orbitalRowStyle()}
                    >
                        <div
                            id={`OrbitalText${rowNumber}${name}`}
                            style={{
                                marginRight: "4px",
                                height: "14px",
                                width: "40px",
                                backgroundColor: "var(--canvas)",
                            }}
                        >
                            {row.orbitalText}
                        </div>
                        {row.boxes.map((arrows, b) => (
                            <OrbitalSvgBox
                                key={`OrbitalBox${rowNumber}-${b}`}
                                boxNum={b}
                                rowNumber={rowNumber}
                                arrows={arrows}
                                name={name}
                            />
                        ))}
                    </div>
                );
            })}
        </div>
    );
};

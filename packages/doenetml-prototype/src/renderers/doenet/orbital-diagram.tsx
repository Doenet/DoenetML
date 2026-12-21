import React from "react";
import { BasicComponent } from "../types";
import "./orbital-diagram.css";
import { useT, type Translator } from "../../i18n";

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

/** How a screen reader hears a box. */
export function describeOrbitalBox(t: Translator, box: OrbitalBoxCode): string {
    const arrows = [...box].filter((a) => a === "U" || a === "D");
    if (arrows.length === 0) return t("orbital-box-empty", undefined, "empty");
    if (arrows.length === 2 && arrows[0] !== arrows[1]) {
        return t("orbital-box-paired", undefined, "2 electrons, paired");
    }
    return arrows
        .map((a) =>
            a === "U"
                ? t("orbital-spin-up", undefined, "spin up")
                : t("orbital-spin-down", undefined, "spin down"),
        )
        .join(", ");
}

function buildAriaLabel(t: Translator, value: OrbitalRow[]): string {
    const groups = value.map(({ orbitalText, boxes }, i) => {
        const described = boxes.length
            ? boxes.map((box) => describeOrbitalBox(t, box)).join("; ")
            : t("orbital-no-boxes", undefined, "no boxes");
        return orbitalText
            ? t(
                  "orbital-subshell-row",
                  { subshell: orbitalText, boxes: described },
                  `${orbitalText} subshell: ${described}`,
              )
            : t(
                  "orbital-numbered-row",
                  { row: i + 1, boxes: described },
                  `row ${i + 1}: ${described}`,
              );
    });
    const rows = groups.join(". ");
    return t(
        "orbital-diagram-description",
        { rows },
        `Orbital diagram: ${rows}`,
    );
}

function Arrow({ dir }: { dir: "up" | "down" }) {
    return (
        <span className="orbital-arrow" aria-hidden="true">
            {dir === "up" ? "↿" : "⇂"}
        </span>
    );
}

/** A box and its arrows, every one it holds (up to three). */
export function OrbitalBox({ box }: { box: OrbitalBoxCode }) {
    return (
        <div
            className={`orbital-box${box.length > 2 ? " wide" : ""}`}
            aria-hidden="true"
        >
            {[...box].map((a, i) =>
                a === "U" || a === "D" ? (
                    <Arrow key={i} dir={a === "U" ? "up" : "down"} />
                ) : null,
            )}
        </div>
    );
}

/**
 * An `<orbitalDiagram>` element.
 *
 * Sample code
 * -----------
 * ```xml
 <atom name="hydrogen" symbol="H" />, <atom name="helium" symbol="He" />,
 <atom name="lithium" symbol="O" />

 <p>At standard temperature and pressure, hydrogen is a $hydrogen.phaseAtSTP.</p>

 <p>The atomic mass of helium is $helium.atomicMass <m>\text{amu}</m>.</p>

 <p>The orbitalDiagram for oxygen is $lithium.orbitalDiagram</p>
 * ```
 */
export const OrbitalDiagram: BasicComponent<OrbitalDiagramData> = ({
    node,
    htmlId,
}) => {
    const t = useT();
    const value = node.data.props.value ?? [];
    const ariaLabel = buildAriaLabel(t, value);
    return (
        <div
            className="orbital-diagram"
            id={htmlId}
            role="img"
            aria-label={ariaLabel}
            tabIndex={0}
        >
            {value.map(({ orbitalText, boxes }, groupIndex) => (
                <div key={groupIndex} className="orbital-group">
                    <div className="orbital-boxes">
                        {boxes.map((box, i) => (
                            <OrbitalBox key={i} box={box} />
                        ))}
                    </div>
                    <div className="orbital-label" aria-hidden="true">
                        {orbitalText}
                    </div>
                </div>
            ))}
        </div>
    );
};

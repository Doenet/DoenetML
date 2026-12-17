import React from "react";
import { BasicComponent } from "../types";
import { useCore } from "./_core";
import {
    type OrbitalDiagram,
    type OrbitalDiagramEdit,
    orbitalDiagramEdit,
} from "@doenet/doenetml-core";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import { OrbitalBox, OrbitalRow, describeOrbitalBox } from "./orbital-diagram";
import "./orbital-diagram.css";

type OrbitalDiagramInputData = {
    props: InputLabelProps & {
        /** The rows as they are drawn, the top (last) one first. */
        rows: OrbitalRow[];
        /** The selected row, its place from the bottom row, from 1; 0 for
         * none. */
        selectedRowIndex: number;
        /** The selected box in the selected row, from 1; 0 for none. */
        selectedBoxIndex: number;
    };
};

/** The buttons, each the edit of its name, on the selected row (else the
 * top one) and the selected box (else the last one), as the current
 * viewer's. */
const CONTROLS: [edit: OrbitalDiagramEdit["kind"], label: string][] = [
    ["addRow", "Add Row"],
    ["removeRow", "Remove Row"],
    ["addBox", "Add Box"],
    ["removeBox", "Remove Box"],
    ["addUpArrow", "Add Up Arrow"],
    ["addDownArrow", "Add Down Arrow"],
    ["removeArrow", "Remove Arrow"],
];

/**
 * OrbitalDiagramInput: an orbital diagram a student builds. Its rows are
 * drawn the top one first, each a field naming its subshell and its boxes;
 * a click selects a row or a box, which the buttons above act on. Focus
 * leaving the input clears the selection.
 */
export const OrbitalDiagramInput: BasicComponent<OrbitalDiagramInputData> = ({
    node,
    htmlId,
}) => {
    const core = useCore();
    const {
        label,
        labelHasLatex,
        shortDescription,
        rows = [],
        selectedRowIndex,
        selectedBoxIndex,
    } = node.data.props;
    const id = node.data.id;
    // Its value is its rows the bottom one first; they are drawn the top
    // one first.
    const state: OrbitalDiagram = {
        rows: [...rows].reverse(),
        selectedRowIndex,
        selectedBoxIndex,
    };
    /** Ask for the diagram `next`, and the selection it has where that
     * changed (ADR 0120's table: the whole value). */
    const ask = (next: OrbitalDiagram) => {
        core.request([
            { component: id, prop: "value", value: next.rows },
            ...(next.selectedRowIndex !== selectedRowIndex
                ? [
                      {
                          component: id,
                          prop: "selectedRowIndex",
                          value: next.selectedRowIndex,
                      },
                  ]
                : []),
            ...(next.selectedBoxIndex !== selectedBoxIndex
                ? [
                      {
                          component: id,
                          prop: "selectedBoxIndex",
                          value: next.selectedBoxIndex,
                      },
                  ]
                : []),
        ]);
    };
    const select = (prop: string, index: number) =>
        core.requestProp(id, prop, index);
    const selectRow = (index: number) => {
        if (index !== selectedRowIndex) select("selectedRowIndex", index);
    };

    const labelId = htmlId ? `${htmlId}-label` : undefined;
    const hasLabel = !!label?.trim();
    return (
        <div
            className="orbital-diagram-input"
            id={htmlId}
            role="group"
            aria-labelledby={hasLabel ? labelId : undefined}
            aria-label={hasLabel ? undefined : shortDescription}
            aria-description={hasLabel ? shortDescription : undefined}
            onBlur={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                    if (selectedRowIndex) select("selectedRowIndex", 0);
                    if (selectedBoxIndex) select("selectedBoxIndex", 0);
                }
            }}
        >
            {hasLabel ? (
                <div className="input-label" id={labelId}>
                    {processLabelWithMath(label, labelHasLatex)}
                </div>
            ) : null}
            <div className="orbital-controls">
                {CONTROLS.map(([edit, text]) => (
                    <button
                        key={edit}
                        type="button"
                        className="orbital-control"
                        onClick={() =>
                            ask(
                                orbitalDiagramEdit(state, {
                                    kind: edit,
                                } as OrbitalDiagramEdit),
                            )
                        }
                    >
                        {text}
                    </button>
                ))}
            </div>
            {rows.map((row, i) => {
                // Its place from the bottom row, from 1.
                const index = rows.length - i;
                return (
                    <InputRow
                        key={index}
                        row={row}
                        index={index}
                        selected={selectedRowIndex === index}
                        selectedBox={
                            selectedRowIndex === index ? selectedBoxIndex : 0
                        }
                        select={() => selectRow(index)}
                        selectBox={(box) => {
                            selectRow(index);
                            select("selectedBoxIndex", box);
                        }}
                        rename={(newValue) =>
                            ask(
                                orbitalDiagramEdit(
                                    { ...state, selectedRowIndex: index },
                                    { kind: "updateRowText", text: newValue },
                                ),
                            )
                        }
                    />
                );
            })}
        </div>
    );
};

function InputRow({
    row,
    index,
    selected,
    selectedBox,
    select,
    selectBox,
    rename,
}: {
    row: OrbitalRow;
    index: number;
    selected: boolean;
    selectedBox: number;
    select: () => void;
    selectBox: (box: number) => void;
    rename: (text: string) => void;
}) {
    // What the student types shows at once; the core's label follows.
    const [text, setText] = React.useState(row.orbitalText);
    React.useEffect(() => setText(row.orbitalText), [row.orbitalText]);
    return (
        <div
            className={`orbital-input-row${selected ? " selected" : ""}`}
            onClick={select}
        >
            <input
                type="text"
                size={4}
                value={text}
                aria-label={`Label for row ${index}`}
                onFocus={select}
                onChange={(e) => {
                    setText(e.target.value);
                    rename(e.target.value);
                }}
            />
            {row.boxes.map((box, b) => (
                <button
                    key={b}
                    type="button"
                    className={`orbital-input-box${
                        selectedBox === b + 1 ? " selected" : ""
                    }`}
                    aria-label={`Row ${index}, box ${b + 1}: ${describeOrbitalBox(box)}`}
                    aria-pressed={selectedBox === b + 1}
                    onClick={(e) => {
                        e.stopPropagation();
                        selectBox(b + 1);
                    }}
                >
                    <OrbitalBox box={box} />
                </button>
            ))}
        </div>
    );
}

import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import { OrbitalBox, OrbitalRow, describeOrbitalBox } from "./orbital-diagram";
import "./orbital-diagram.css";
import { useT, type Translator } from "../../i18n";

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

/** The buttons, each the action of its name, on the selected row (else the
 * top one) and the selected box (else the last one), as the current
 * viewer's. */
const CONTROLS: [action: string, label: (t: Translator) => string][] = [
    ["addRow", (t) => t("orbital-add-row", undefined, "Add Row")],
    ["removeRow", (t) => t("orbital-remove-row", undefined, "Remove Row")],
    ["addBox", (t) => t("orbital-add-box", undefined, "Add Box")],
    ["removeBox", (t) => t("orbital-remove-box", undefined, "Remove Box")],
    ["addUpArrow", (t) => t("orbital-add-up-arrow", undefined, "Add Up Arrow")],
    [
        "addDownArrow",
        (t) => t("orbital-add-down-arrow", undefined, "Add Down Arrow"),
    ],
    [
        "removeArrow",
        (t) => t("orbital-remove-arrow", undefined, "Remove Arrow"),
    ],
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
    const t = useT();
    const dispatch = useAppDispatch();
    const {
        label,
        labelHasLatex,
        shortDescription,
        rows = [],
        selectedRowIndex,
        selectedBoxIndex,
    } = node.data.props;
    const act = (actionName: string, args: Record<string, unknown> = {}) => {
        const action: Action = {
            component: "orbitalDiagramInput",
            componentIdx: node.data.id,
            actionName,
            args,
        };
        dispatch(coreActions.dispatchAction(action));
    };
    const selectRow = (index: number) => {
        if (index !== selectedRowIndex) act("selectRow", { index });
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
                    if (selectedRowIndex) act("selectRow", { index: 0 });
                    if (selectedBoxIndex) act("selectBox", { index: 0 });
                }
            }}
        >
            {hasLabel ? (
                <div className="input-label" id={labelId}>
                    {processLabelWithMath(label, labelHasLatex)}
                </div>
            ) : null}
            <div className="orbital-controls">
                {CONTROLS.map(([action, text]) => (
                    <button
                        key={action}
                        type="button"
                        className="orbital-control"
                        onClick={() => act(action)}
                    >
                        {text(t)}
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
                            act("selectBox", { index: box });
                        }}
                        rename={(newValue) => {
                            selectRow(index);
                            act("updateRowText", { newValue });
                        }}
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
    const t = useT();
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
                aria-label={t(
                    "orbital-row-label",
                    { row: index },
                    `Label for row ${index}`,
                )}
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
                    aria-label={t(
                        "orbital-box-label",
                        {
                            row: index,
                            box: b + 1,
                            contents: describeOrbitalBox(t, box),
                        },
                        `Row ${index}, box ${b + 1}: ${describeOrbitalBox(t, box)}`,
                    )}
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

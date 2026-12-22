import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { Button as UiButton } from "@doenet/ui-components";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import {
    OrbitalSvgBox,
    orbitalRowStyle,
    type OrbitalRow,
} from "./orbital-diagram";
import { useT, type Translator } from "../../i18n";
import { useElementId } from "../utils";

type OrbitalDiagramInputData = {
    props: InputLabelProps & {
        /** The rows as they are drawn, the top (last) one first. */
        rows: OrbitalRow[];
        /** The selected row, its place from the bottom row, from 1; 0 for
         * none. */
        selectedRowIndex: number;
        /** The selected box in the selected row, from 1; 0 for none. */
        selectedBoxIndex: number;
        /** A fixed input has no buttons and takes no changes. */
        fixed?: boolean;
    };
};

/** The buttons, each the action of its name, on the selected row (else the
 * top one) and the selected box (else the last one), with the current
 * viewer's ids (`orbital<name><id>`) and words. */
const CONTROLS: [
    action: string,
    idName: string,
    label: (t: Translator) => string,
][] = [
    ["addRow", "addrow", (t) => t("orbital-add-row", undefined, "Add Row")],
    [
        "removeRow",
        "removerow",
        (t) => t("orbital-remove-row", undefined, "Remove Row"),
    ],
    ["addBox", "addbox", (t) => t("orbital-add-box", undefined, "Add Box")],
    [
        "removeBox",
        "removebox",
        (t) => t("orbital-remove-box", undefined, "Remove Box"),
    ],
    [
        "addUpArrow",
        "adduparrow",
        (t) => t("orbital-add-up-arrow", undefined, "Add Up Arrow"),
    ],
    [
        "addDownArrow",
        "adddownarrow",
        (t) => t("orbital-add-down-arrow", undefined, "Add Down Arrow"),
    ],
    [
        "removeArrow",
        "removearrow",
        (t) => t("orbital-remove-arrow", undefined, "Remove Arrow"),
    ],
];

/**
 * OrbitalDiagramInput: an orbital diagram a student builds, as the current
 * viewer's `orbitalDiagramInput`, with its markup and ids. Its label sits
 * above it; the buttons come first, then the rows, the top one first, each
 * a field naming its subshell and its boxes. A click selects a row or a
 * box, which the buttons act on; focus leaving for anything but the
 * buttons, the row or its boxes clears the selection. The diagram is
 * notation, drawn left to right in every language.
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
        rows = [],
        selectedRowIndex,
        selectedBoxIndex,
        fixed = false,
    } = node.data.props;
    const id = useElementId(htmlId);
    // `fixed` as it is now, for the callbacks of rows drawn before.
    const fixedRef = React.useRef(fixed);
    fixedRef.current = fixed;

    const act = (actionName: string, args?: Record<string, unknown>) => {
        const action: Action = {
            component: "orbitalDiagramInput",
            componentIdx: node.data.id,
            actionName,
            args: args ?? {},
        };
        dispatch(coreActions.dispatchAction(action));
    };
    // As the current viewer: a row and a box by their place from 0, the
    // core's from 1; -1 for none.
    const setSelectedRow = (index: number) => {
        if (!fixedRef.current) act("selectRow", { index: index + 1 });
    };
    const setSelectedBox = (index: number, rowNumber?: number) => {
        if (fixedRef.current) return;
        if (rowNumber !== undefined) {
            act("selectRow", { index: rowNumber + 1 });
        }
        act("selectBox", { index: index + 1 });
    };
    const updateRowText = (newValue: string) => {
        if (!fixedRef.current) act("updateRowText", { newValue });
    };

    const selectedRow0 = selectedRowIndex - 1;
    const selectedBox0 = selectedBoxIndex - 1;
    const deselect = (e: React.FocusEvent) => {
        const relatedId = (e.relatedTarget as HTMLElement | null)?.id;
        if (CONTROLS.some(([, name]) => relatedId === `orbital${name}${id}`)) {
            return;
        }
        if (
            relatedId !== `OrbitalText${selectedRow0}${id}` &&
            relatedId !== `OrbitalRow${selectedRow0}${id}` &&
            relatedId?.substring(0, 10 + id.length) !== `orbitalbox${id}`
        ) {
            setSelectedRow(-1);
        }
        setSelectedBox(-1);
    };

    const controls = fixed ? null : (
        <div>
            {CONTROLS.map(([action, name, text]) => (
                <div
                    key={action}
                    style={{ display: "inline-block", marginRight: "4px" }}
                >
                    <UiButton
                        id={`orbital${name}${id}`}
                        onBlur={
                            action === "removeRow"
                                ? undefined
                                : (e: React.FocusEvent) => deselect(e)
                        }
                        onClick={() => act(action)}
                        value={text(t)}
                    />
                </div>
            ))}
        </div>
    );

    const hasLabel = !!label;
    return (
        <>
            {hasLabel ? (
                <div id={`${id}-label`}>
                    {processLabelWithMath(label, labelHasLatex)}
                </div>
            ) : null}
            <div
                id={id}
                {...(hasLabel
                    ? { role: "group", "aria-labelledby": `${id}-label` }
                    : {})}
                dir="ltr"
                style={{ width: "fit-content", maxWidth: "100%" }}
            >
                {controls}
                {rows.map((row, i) => {
                    const rowNumber = rows.length - i - 1;
                    return (
                        <InputRow
                            key={`OrbitalRow${rowNumber}`}
                            row={row}
                            rowNumber={rowNumber}
                            selectedRow={selectedRow0}
                            selectedBox={selectedBox0}
                            setSelectedRow={setSelectedRow}
                            setSelectedBox={setSelectedBox}
                            updateRowText={updateRowText}
                            deselect={deselect}
                            name={id}
                        />
                    );
                })}
            </div>
        </>
    );
};

function InputRow({
    row,
    rowNumber,
    selectedRow,
    selectedBox,
    setSelectedRow,
    setSelectedBox,
    updateRowText,
    deselect,
    name,
}: {
    row: OrbitalRow;
    rowNumber: number;
    selectedRow: number;
    selectedBox: number;
    setSelectedRow: (index: number) => void;
    setSelectedBox: (index: number, rowNumber?: number) => void;
    updateRowText: (newValue: string) => void;
    deselect: (e: React.FocusEvent) => void;
    name: string;
}) {
    const rowStyle = orbitalRowStyle(selectedRow === rowNumber);
    // What the student types shows at once; the core's label follows.
    const t = useT();
    const [text, setText] = React.useState(row.orbitalText);
    React.useEffect(() => setText(row.orbitalText), [row.orbitalText]);
    const label = rowNumber + 1;
    return (
        <div
            id={`OrbitalRow${rowNumber}${name}`}
            tabIndex={-1}
            onClick={() => {
                if (selectedRow !== rowNumber) setSelectedRow(rowNumber);
            }}
            onBlur={deselect}
            style={rowStyle}
        >
            <input
                id={`OrbitalText${rowNumber}${name}`}
                style={{ marginRight: "4px", height: "14px" }}
                type="text"
                size={4}
                value={text}
                onChange={(e) => {
                    setText(e.target.value);
                    updateRowText(e.target.value);
                }}
                aria-label={t(
                    "orbital-row-label",
                    { row: label },
                    `Label for row ${label}`,
                )}
            />
            {row.boxes.map((arrows, b) => (
                <OrbitalSvgBox
                    key={`OrbitalBox${rowNumber}-${b}`}
                    boxNum={b}
                    rowNumber={rowNumber}
                    arrows={arrows}
                    isSelected={selectedRow === rowNumber && selectedBox === b}
                    onClick={(e) => {
                        setSelectedBox(b, rowNumber);
                        e.stopPropagation();
                    }}
                    name={name}
                />
            ))}
        </div>
    );
}

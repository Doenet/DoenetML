import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { Button as UiButton } from "@doenet/ui-components";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import type { OrbitalRow } from "./orbital-diagram";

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
const CONTROLS: [action: string, idName: string, label: string][] = [
    ["addRow", "addrow", "Add Row"],
    ["removeRow", "removerow", "Remove Row"],
    ["addBox", "addbox", "Add Box"],
    ["removeBox", "removebox", "Remove Box"],
    ["addUpArrow", "adduparrow", "Add Up Arrow"],
    ["addDownArrow", "adddownarrow", "Add Down Arrow"],
    ["removeArrow", "removearrow", "Remove Arrow"],
];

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
    const dispatch = useAppDispatch();
    const {
        label,
        labelHasLatex,
        rows = [],
        selectedRowIndex,
        selectedBoxIndex,
        fixed = false,
    } = node.data.props;
    const id = htmlId ?? `doenet-id-${node.data.id}`;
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
                        value={text}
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
    const rowStyle: React.CSSProperties = {
        width: "800px",
        height: "44px",
        display: "flex",
        backgroundColor: "var(--revealButtonSurface)",
        marginTop: "2px",
        marginBottom: "2px",
        padding: "2px",
        border:
            selectedRow === rowNumber
                ? "var(--mainBlue) solid 2px"
                : "var(--canvas) solid 2px",
    };
    // What the student types shows at once; the core's label follows.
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
                aria-label={`Label for row ${label}`}
            />
            {row.boxes.map((arrows, b) => (
                <InputBox
                    key={`OrbitalBox${rowNumber}-${b}`}
                    boxNum={b}
                    rowNumber={rowNumber}
                    arrows={arrows}
                    isSelected={selectedRow === rowNumber && selectedBox === b}
                    setSelectedBox={setSelectedBox}
                    name={name}
                />
            ))}
        </div>
    );
}

function InputBox({
    boxNum,
    arrows = "",
    setSelectedBox,
    isSelected,
    rowNumber,
    name,
}: {
    boxNum: number;
    arrows?: string;
    setSelectedBox: (index: number, rowNumber?: number) => void;
    isSelected: boolean;
    rowNumber: number;
    name: string;
}) {
    const marks = arrows.split("").slice(0, 3);
    const boxWidth = marks[2] ? 56 : 40;
    return (
        <svg
            id={`orbitalbox${name}${rowNumber}-${boxNum}`}
            tabIndex={-1}
            onClick={(e) => {
                setSelectedBox(boxNum, rowNumber);
                e.stopPropagation();
            }}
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
                        id={`${ARROW_ID_PREFIX[place]}${mark === "U" ? "Up" : "Down"}${boxNum}`}
                        points={ARROW_POINTS[place][mark]}
                        style={ORBITAL_ARROW_STYLE}
                    />
                ) : null,
            )}
        </svg>
    );
}

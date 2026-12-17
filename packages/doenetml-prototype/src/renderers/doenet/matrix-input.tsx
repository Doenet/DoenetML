import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useCore } from "./_core";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import { useInputCreditClass } from "./_input-credit";
import "./matrix-input.css";

type MatrixInputData = {
    props: InputLabelProps & {
        numRows: number;
        numColumns: number;
        /** Whether the student may add and remove rows and columns. */
        showSizeControls: boolean;
    };
};

/**
 * MatrixInput: its rows of boxes, each box a math input of its own, as a
 * grid in brackets beside its label; with `showSizeControls`, buttons that
 * add and remove a row or a column (`updateNumRows`, `updateNumColumns`).
 */
export const MatrixInput: BasicComponentWithPassthroughChildren<
    MatrixInputData
> = ({ node, children, htmlId }) => {
    const core = useCore();
    const {
        label,
        labelHasLatex,
        labelPosition,
        shortDescription,
        numRows,
        numColumns,
        showSizeControls,
        creditAchieved,
    } = node.data.props;
    const creditClass = useInputCreditClass(creditAchieved);
    const labelId = htmlId ? `${htmlId}-label` : undefined;
    const hasLabel = !!label?.trim();
    const labelElement = hasLabel ? (
        <span className="input-label" id={labelId}>
            {processLabelWithMath(label, labelHasLatex)}
        </span>
    ) : null;

    const resize = (prop: "numRows" | "numColumns", n: number) => {
        core.requestProp(node.data.id, prop, n);
    };
    const sizeControl = (
        name: string,
        n: number,
        prop: "numRows" | "numColumns",
    ) => (
        <span className="matrix-size-control">
            <button
                type="button"
                className="matrix-size-button"
                aria-label={`Remove a ${name}`}
                disabled={!(n > 1)}
                onClick={() => resize(prop, n - 1)}
            >
                −
            </button>
            <span>
                {Number.isFinite(n) ? n : ""} {name}s
            </span>
            <button
                type="button"
                className="matrix-size-button"
                aria-label={`Add a ${name}`}
                onClick={() => resize(prop, n + 1)}
            >
                +
            </button>
        </span>
    );

    const grid = (
        <span
            className="matrix-input-grid"
            role="group"
            aria-labelledby={hasLabel ? labelId : undefined}
            aria-label={hasLabel ? undefined : shortDescription}
            aria-description={hasLabel ? shortDescription : undefined}
        >
            {children}
        </span>
    );
    return (
        <span
            className={`matrix-input${creditClass ? ` ${creditClass}` : ""}`}
            id={htmlId}
        >
            {labelPosition === "end" ? null : labelElement}
            {grid}
            {labelPosition === "end" ? labelElement : null}
            {showSizeControls ? (
                <span className="matrix-size-controls">
                    {sizeControl("row", numRows, "numRows")}
                    {sizeControl("column", numColumns, "numColumns")}
                </span>
            ) : null}
        </span>
    );
};

import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { ActionButton, ActionButtonGroup } from "@doenet/ui-components";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { elementsArraySelector } from "../../state/redux-slices/dast";
import { Element } from "../element";
import { InputLabelProps, processLabelWithMath } from "./_labeled-input";
import { useDescription } from "./_description";
import { useElementHtmlId } from "./ref";
import "@doenet/ui-components/style.css";
import "../../../../doenetml/src/Viewer/renderers/matrixInput.css";
import { useT } from "../../i18n";

type MatrixInputData = {
    props: InputLabelProps & {
        numRows: number;
        numColumns: number;
        /** Whether the student may add and remove rows and columns. */
        showSizeControls: boolean;
        disabled?: boolean;
        descriptionElementId?: number;
    };
};

/**
 * MatrixInput, in `DoenetViewer`'s markup (its `matrixInput.tsx`): an inline
 * `div#<id>-container` holding the label (`span#<id>-label`) before or after
 * a row of the matrix (`div.matrix-input#<id>`, a table of a `td.matrixCell`
 * per box, each box a math input of its own), then, with
 * `showSizeControls`, button groups that remove and add a row or a column
 * (`updateNumRows`, `updateNumColumns`), and its description.
 */
export const MatrixInput: BasicComponentWithPassthroughChildren<
    MatrixInputData
> = ({ node, htmlId, ancestors }) => {
    const t = useT();
    const dispatch = useAppDispatch();
    const elements = useAppSelector(elementsArraySelector);
    const {
        label,
        labelHasLatex,
        labelPosition,
        labelElementId,
        shortDescription,
        externalLabelElementId,
        numRows,
        numColumns,
        showSizeControls,
        disabled,
    } = node.data.props;
    const { descriptionId, description } = useDescription(
        node.data.props,
        htmlId,
        ancestors,
    );
    const labelId = `${htmlId}-label`;
    // A `<label for>` written apart from it, as the element it is drawn as,
    // names its table, as in `DoenetViewer` (#2927).
    const externalLabelHtmlId = useElementHtmlId(externalLabelElementId);
    const hasLabel = labelElementId != null || !!label?.trim();
    const end = labelPosition === "end";
    const labelComponent = hasLabel ? (
        <span
            id={labelId}
            style={{
                marginInlineEnd: end ? undefined : "5px",
                marginInlineStart: end ? "5px" : undefined,
            }}
        >
            {labelElementId != null ? (
                <Element id={labelElementId} ancestors={ancestors} />
            ) : (
                <span>{processLabelWithMath(label, labelHasLatex)}</span>
            )}
        </span>
    ) : null;

    // The core sends a span per row, each holding its boxes.
    const rows = node.children.flatMap((child) => {
        if (typeof child !== "object") return [];
        const row = elements[child.id] as any;
        if (row?.type !== "element") return [];
        return [
            (row.children as any[]).filter(
                (box) => typeof box === "object",
            ) as { id: number; annotation?: any }[],
        ];
    });
    const matrixInputs = rows.map((boxes, rowInd) => (
        <tr key={rowInd}>
            {boxes.map((box, colInd) => (
                <td
                    key={colInd}
                    className="matrixCell"
                    id={`${htmlId}_component_${rowInd}_${colInd}`}
                >
                    <Element
                        id={box.id}
                        ancestors={ancestors}
                        annotation={box.annotation}
                    />
                </td>
            ))}
        </tr>
    ));

    const resize = (
        actionName: "updateNumRows" | "updateNumColumns",
        args: Record<string, number>,
    ) => {
        const action: Action = {
            component: "matrixInput",
            componentIdx: node.data.id,
            actionName,
            args,
        };
        dispatch(coreActions.dispatchAction(action));
    };
    const sizeControls = (
        name: "row" | "column",
        n: number,
        actionName: "updateNumRows" | "updateNumColumns",
        arg: string,
    ) => (
        <span style={{ margin: "0px 4px 4px 0px" }}>
            <ActionButtonGroup>
                <ActionButton
                    id={`${htmlId}_${name}Decrement`}
                    value={name === "row" ? "r-" : "c-"}
                    onClick={() => resize(actionName, { [arg]: n - 1 })}
                    disabled={!(n > 1) || disabled}
                    ariaLabel={
                        name === "row"
                            ? t("matrix-remove-row", undefined, "Remove row")
                            : t(
                                  "matrix-remove-column",
                                  undefined,
                                  "Remove column",
                              )
                    }
                ></ActionButton>
                <ActionButton
                    id={`${htmlId}_${name}Increment`}
                    value={name === "row" ? "r+" : "c+"}
                    onClick={() => resize(actionName, { [arg]: n + 1 })}
                    disabled={disabled}
                    ariaLabel={
                        name === "row"
                            ? t("matrix-add-row", undefined, "Add row")
                            : t("matrix-add-column", undefined, "Add column")
                    }
                ></ActionButton>
            </ActionButtonGroup>
        </span>
    );

    const shortDescriptionText = shortDescription?.trim() || undefined;
    // As `DoenetViewer`'s: its own label, then the `<label for>`.
    const labelledBy =
        [hasLabel ? labelId : null, externalLabelHtmlId]
            .filter(Boolean)
            .join(" ") || undefined;
    const matrixInputRow = (
        <span
            style={{
                display: "inline-flex",
                alignItems: "flex-start",
                verticalAlign: "baseline",
            }}
        >
            {/* As `DoenetViewer`'s: a matrix is notation, its columns left
                to right in every language. */}
            <div className="matrix-input" id={htmlId} dir="ltr">
                <table
                    aria-labelledby={labelledBy}
                    aria-label={labelledBy ? undefined : shortDescriptionText}
                    aria-description={
                        labelledBy ? shortDescriptionText : undefined
                    }
                    aria-details={descriptionId}
                >
                    <tbody>{matrixInputs}</tbody>
                </table>
            </div>
            <div style={{ marginInlineEnd: "4px" }}></div>
            {showSizeControls
                ? sizeControls("row", numRows, "updateNumRows", "numRows")
                : null}
            {showSizeControls
                ? sizeControls(
                      "column",
                      numColumns,
                      "updateNumColumns",
                      "numColumns",
                  )
                : null}
            {description}
        </span>
    );

    return (
        <div
            style={{ display: "inline", margin: "0 4px" }}
            id={`${htmlId}-container`}
        >
            {end ? (
                <>
                    {matrixInputRow}
                    {labelComponent}
                </>
            ) : (
                <>
                    {labelComponent}
                    {matrixInputRow}
                </>
            )}
        </div>
    );
};

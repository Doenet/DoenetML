import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { InputLabelProps, ownLabel } from "./_labeled-input";
import {
    creditSuffix,
    useDelegatedCheckWork,
    useInputCreditClass,
} from "./_input-credit";
import { useElementHtmlId } from "./ref";
import { useT } from "../../i18n";
import { suffixedId } from "../utils";
// `DoenetViewer`'s own stylesheets for the fraction and its boxes, so the
// two can't drift.
import "../../../../doenetml/src/Viewer/renderers/fractionInput.css";
import "../../../../doenetml/src/Viewer/renderers/mathInput.css";

type FractionInputData = { props: InputLabelProps };

/**
 * FractionInput: its two math inputs, the numerator's over the
 * denominator's, beside its label, in `DoenetViewer`'s markup
 * (`fractionInput.tsx`): `div#<id>-container`, inline, holding the label
 * and a row of the fraction and the check-work button its answer gives it.
 * Each box is a math input of its own, which sends what is typed in it.
 */
export const FractionInput: BasicComponentWithPassthroughChildren<
    FractionInputData
> = ({ node, children, htmlId }) => {
    const { label, labelPosition } = node.data.props;
    const checkWork = useDelegatedCheckWork(htmlId);
    const t = useT();
    // Its short description, then what its credit adds once checked, as
    // `DoenetViewer`'s; none at all is no attribute.
    const suffix = creditSuffix(
        useInputCreditClass(node.data.props.creditAchieved),
        t,
    );
    const own = node.data.props.shortDescription?.trim();
    const shortDescription =
        [own, suffix].filter(Boolean).join(" ") || undefined;
    // Its own label, then a `<label for>` written apart from it.
    const externalLabelHtmlId = useElementHtmlId(
        node.data.props.externalLabelElementId,
    );
    const boxes = React.Children.toArray(children);
    const labelId = suffixedId(htmlId, "-label");
    const hasLabel = !!label?.trim();
    const end = labelPosition === "end";
    const labelledBy = [hasLabel ? labelId : null, externalLabelHtmlId]
        .filter(Boolean)
        .join(" ");
    // In the span `DoenetViewer`'s `<label>` component draws.
    const labelElement = hasLabel ? (
        <span
            id={labelId}
            style={{
                marginInlineEnd: end ? undefined : "5px",
                marginInlineStart: end ? "5px" : undefined,
            }}
        >
            {ownLabel(node.data.props)}
        </span>
    ) : null;
    const row = (
        <span
            style={{
                display: "inline-flex",
                alignItems: "center",
                verticalAlign: "middle",
            }}
        >
            <div className="fraction-input" id={htmlId}>
                <table
                    aria-labelledby={labelledBy || undefined}
                    aria-label={labelledBy ? undefined : shortDescription}
                    aria-description={labelledBy ? shortDescription : undefined}
                >
                    <tbody>
                        <tr>
                            <td className="fractionNumerator">{boxes[0]}</td>
                        </tr>
                        <tr>
                            <td className="fractionVinculum"></td>
                        </tr>
                        <tr>
                            <td className="fractionDenominator">{boxes[1]}</td>
                        </tr>
                    </tbody>
                </table>
            </div>
            <div style={{ marginInlineEnd: "4px" }}></div>
            {checkWork}
        </span>
    );
    return (
        <div
            style={{ display: "inline", margin: "0 4px" }}
            id={suffixedId(htmlId, "-container")}
        >
            {end ? (
                <>
                    {row}
                    {labelElement}
                </>
            ) : (
                <>
                    {labelElement}
                    {row}
                </>
            )}
        </div>
    );
};

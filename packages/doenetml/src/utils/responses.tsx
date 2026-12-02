import React from "react";
import me from "math-expressions";
import { DynamicMath } from "../Viewer/renderers/utils/DynamicMath";

const MATH_TYPES = ["math", "point", "matrix", "vector"];

/** One value of `componentType`, as a React element. */
function formatValue(
    value: unknown,
    componentType: string,
    key: number,
): React.JSX.Element {
    if (MATH_TYPES.includes(componentType)) {
        const expr = me
            .fromAst(value as any)
            .round_numbers_to_precision_plus_decimals(6, 2);
        return (
            <DynamicMath
                key={key}
                latex={
                    //@ts-ignore
                    "\\(" + expr.toLatex() + "\\)"
                }
            />
        );
    }
    return <span key={key}>{String(value)}</span>;
}

/**
 * Format responses from submitted events into react elements
 * with MathJax rendering mathematical quantities. A response of a list
 * type (`mathList`) is its entries, with commas. With `responseSources`,
 * each response is shown after the path of its source, when it has one
 * (the name an author reaches it by, `$a.submittedResponses.mi`).
 */
export function formatResponse(
    response: unknown[],
    componentTypes: string[],
    responseSources?: (string | null)[],
): React.JSX.Element {
    return (
        <>
            {response.map((v, i) => {
                const componentType = componentTypes[i];
                const entryType = componentType?.endsWith("List")
                    ? componentType.slice(0, -"List".length)
                    : undefined;
                const source = responseSources?.[i];
                return (
                    <div style={{ whiteSpace: "pre-line" }} key={i}>
                        {source ? `${source}: ` : null}
                        {entryType !== undefined && Array.isArray(v)
                            ? v.map((entry, j) => (
                                  <React.Fragment key={j}>
                                      {j > 0 ? ", " : null}
                                      {formatValue(entry, entryType, j)}
                                  </React.Fragment>
                              ))
                            : formatValue(v, componentType, 0)}
                    </div>
                );
            })}
        </>
    );
}

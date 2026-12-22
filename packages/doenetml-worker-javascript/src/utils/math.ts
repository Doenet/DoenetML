import me from "math-expressions";
import { withBracketsSpelledOneWay } from "./parseMath";
import type { Tree } from "math-expressions";

import {
    subsets,
    vectorOperators,
    roundForDisplay,
    isNumericConstant,
    toNumberOrNaN,
} from "@doenet/utils";

// `isNumericConstant`/`toNumberOrNaN` live in `@doenet/utils` because
// `packages/utils` needs them too and imports cannot run that way: this package
// depends on that one. They are re-exported here so the ~15 call sites in this
// package keep reading from the module where the rest of this family lives.
export { roundForDisplay, isNumericConstant, toNumberOrNaN };

export var appliedFunctionSymbolsDefault = [
    "abs",
    "exp",
    "log",
    "ln",
    "log10",
    "sign",
    "sqrt",
    "cbrt",
    "nthroot",
    "erf",
    "cos",
    "cosh",
    "acos",
    "acosh",
    "arccos",
    "arccosh",
    "cot",
    "coth",
    "acot",
    "acoth",
    "arccot",
    "arccoth",
    "csc",
    "csch",
    "acsc",
    "acsch",
    "arccsc",
    "arccsch",
    "sec",
    "sech",
    "asec",
    "asech",
    "arcsec",
    "arcsech",
    "sin",
    "sinh",
    "asin",
    "asinh",
    "arcsin",
    "arcsinh",
    "tan",
    "tanh",
    "atan",
    "atan2",
    "atanh",
    "arctan",
    "arctanh",
    "arg",
    "min",
    "max",
    "mean",
    "median",
    "floor",
    "ceil",
    "round",
    "sum",
    "prod",
    "variance",
    "std",
    "count",
    "mod",
    "re",
    "im",
    "det",
    "trace",
    "nPr",
    "nCr",
];

export var appliedFunctionSymbolsDefaultLatex = [
    "abs",
    "exp",
    "log",
    "ln",
    "log10",
    "sign",
    "sqrt",
    "erf",
    "cos",
    "cosh",
    "acos",
    "acosh",
    "arccos",
    "arccosh",
    "cot",
    "coth",
    "acot",
    "acoth",
    "arccot",
    "arccoth",
    "csc",
    "csch",
    "acsc",
    "acsch",
    "arccsc",
    "arccsch",
    "sec",
    "sech",
    "asec",
    "asech",
    "arcsec",
    "arcsech",
    "sin",
    "sinh",
    "asin",
    "asinh",
    "arcsin",
    "arcsinh",
    "tan",
    "tanh",
    "atan",
    "atan2",
    "atanh",
    "arctan",
    "arctanh",
    "arg",
    "min",
    "max",
    "mean",
    "median",
    "floor",
    "ceil",
    "round",
    "sum",
    "prod",
    "variance",
    "std",
    "count",
    "mod",
    "Re",
    "Im",
    "det",
    "trace",
    "nPr",
    "nCr",
];

let allowedLatexSymbols = [
    "alpha",
    "beta",
    "gamma",
    "Gamma",
    "delta",
    "Delta",
    "epsilon",
    "zeta",
    "eta",
    "theta",
    "Theta",
    "iota",
    "kappa",
    "lambda",
    "Lambda",
    "mu",
    "nu",
    "xi",
    "Xi",
    "pi",
    "Pi",
    "rho",
    "sigma",
    "Sigma",
    "tau",
    "Tau",
    "upsilon",
    "Upsilon",
    "phi",
    "Phi",
    "chi",
    "psi",
    "Psi",
    "omega",
    "Omega",
    "partial",
    "varnothing",
    "emptyset",
    "angle",
    "circ",
    "$",
    "%",
];

export var textToAst = new me.converters.textToAstObj({
    appliedFunctionSymbols: appliedFunctionSymbolsDefault,
});

export function textToMathFactory({
    functionSymbols,
    appliedFunctionSymbols = appliedFunctionSymbolsDefault,
    splitSymbols = true,
    parseScientificNotation = false,
}: {
    functionSymbols?: string[];
    appliedFunctionSymbols?: string[];
    splitSymbols?: boolean;
    parseScientificNotation?: boolean;
} = {}) {
    // Parses straight to an Expression rather than via `textToAstObj` +
    // `fromAst`. The AST is JSON, so every number in it is an f64: the trip
    // through it turned an exact user-typed decimal into the nearest float,
    // and `35203423.02352343201` came back as `35203423.023523435`. The parser
    // itself holds the decimal exactly, and skipping the round-trip is what
    // lets it reach the display path intact.
    return (x: string) =>
        withEmptySetsWritten(
            me.fromText(x, {
                appliedFunctionSymbols,
                functionSymbols,
                splitSymbols,
                parseScientificNotation,
            }),
            x,
        );
}

export var latexToAst = new me.converters.latexToAstObj({
    appliedFunctionSymbols: appliedFunctionSymbolsDefaultLatex,
    allowedLatexSymbols,
});

export function latexToMathFactory({
    functionSymbols,
    appliedFunctionSymbols = appliedFunctionSymbolsDefaultLatex,
    splitSymbols = true,
    parseScientificNotation = false,
}: {
    functionSymbols?: string[];
    appliedFunctionSymbols?: string[];
    splitSymbols?: boolean;
    parseScientificNotation?: boolean;
} = {}) {
    // Parses straight to an Expression, for the reason given on
    // `textToMathFactory`: the AST is JSON and would float every decimal.
    const opts = {
        appliedFunctionSymbols,
        functionSymbols,
        allowedLatexSymbols,
        parseScientificNotation,
    };
    const wrap = splitSymbols
        ? wrapWordIncludingNumberWithVar
        : wrapWordWithVar;
    return (x: string) =>
        withEmptySetsWritten(
            me.fromLatex(wrap(x, parseScientificNotation), opts),
            x,
        );
}

/**
 * `expression` with each set written with nothing in it, `{}` (`\{\}` in
 * LaTeX), the empty set, as `{$l}` of an empty list is (LISTS-2.9). The parser
 * reads it as a set holding a blank, `{＿}`. The same `expression` when it
 * has none. Replaced in place (`substitute_component`), not rebuilt from the
 * tree, which would lose the decimals of the rest as written
 * (`{35203423.02352343201, {}}`).
 *
 * `text` is what was parsed: with no `{` it writes no set, and the tree,
 * which costs a good part of a parse to read, is not read.
 */
function withEmptySetsWritten(expression: any, text: string) {
    if (!text.includes("{")) {
        return expression;
    }
    const tree = expression.tree;
    if (isEmptySetWritten(tree)) {
        return me.fromAst(["set"]);
    }
    let result = expression;
    for (const path of emptySetsWrittenPaths(tree)) {
        result = result.substitute_component(path, ["set"]);
        if (result === undefined) {
            // the set is in an interval (`[{}, 2)`, `[(1, {}), 2)`) or is a
            // term of a chain of relations (`{} < x < 2`), which have no
            // component paths: rebuilt from the tree
            return me.fromAst(treeWithEmptySetsWritten(tree));
        }
    }
    return result;
}

/** `tree` with each set written with nothing in it the empty set. */
function treeWithEmptySetsWritten(tree: any): any {
    if (isEmptySetWritten(tree)) {
        return ["set"];
    }
    return Array.isArray(tree)
        ? [tree[0], ...tree.slice(1).map(treeWithEmptySetsWritten)]
        : tree;
}

function isEmptySetWritten(tree: any) {
    return (
        Array.isArray(tree) &&
        tree[0] === "set" &&
        tree.length === 2 &&
        tree[1] === BLANK
    );
}

/**
 * The paths (indices of operands, from 0) to the sets written with nothing
 * in them among the operands of `tree`, as `substitute_component` takes them.
 */
function emptySetsWrittenPaths(tree: any): number[][] {
    if (!Array.isArray(tree)) {
        return [];
    }
    return tree
        .slice(1)
        .flatMap((operand: any, ind: number) =>
            isEmptySetWritten(operand)
                ? [[ind]]
                : emptySetsWrittenPaths(operand).map((path) => [ind, ...path]),
        );
}

export function findFiniteNumericalValue(value: any) {
    // return undefined if value is undefined
    // returns null if value has a non-numerical value (including Infinity)
    // otherwise, returns numerical value

    if (value === undefined) {
        return undefined;
    }

    if (Number.isFinite(value)) {
        return value;
    }

    if (value.evaluate_to_constant !== undefined) {
        value = value.evaluate_to_constant();
        if (Number.isFinite(value)) {
            return value;
        }
    }

    // couldn't find numerical value
    return null;
}

/**
 * `expr.evaluate_to_constant()` as a plain number, with everything that is not
 * one reported as `NaN`.
 *
 * `evaluate_to_constant()` returns `number | Complex`. The `number` arm already
 * spells "no numeric value" as `NaN`, so this is a pass-through for it; what it
 * converts is the `Complex` arm, which is a value but not one a real-valued
 * state variable can hold, and which arrives prototype-stripped on the main
 * thread anyway.
 *
 * The engine briefly answered `null` instead of `NaN` for an expression it
 * could not evaluate at all, and this function was written for that: `null`
 * slips past `Number.isNaN` and then coerces to `0`, so a blank input read as
 * zero. That is fixed at the source (math-expressions#84). Keeping this at the
 * boundary is still worth it for the complex arm and because a state variable
 * has exactly one way to say "not a number".
 *
 * Code that needs to tell "cannot be evaluated" from "evaluates to NaN" apart
 * should ask `expr.variables()`, which is where that information now lives.
 */
export function evaluateToNumber(expr: {
    evaluate_to_constant: () => unknown;
}): number {
    return toNumberOrNaN(expr.evaluate_to_constant());
}

export function returnNVariables(n: number, variablesSpecified: any[]) {
    // console.log(`return N variables`, n, variablesSpecified)

    if (!Number.isInteger(n) || n < 1) {
        return [];
    }

    let nVariablesSpecified = variablesSpecified.length;

    if (nVariablesSpecified === 0) {
        if (n === 1) {
            return [me.fromAst("x")];
        } else if (n === 2) {
            return [me.fromAst("x"), me.fromAst("y")];
        } else if (n === 3) {
            return [me.fromAst("x"), me.fromAst("y"), me.fromAst("z")];
        } else {
            let variables = [];
            for (let i = 1; i <= n; i++) {
                variables.push(me.fromAst(textToAst.convert(`x_${i}`)));
            }
            return variables;
        }
    }

    if (
        new Set(variablesSpecified.map((x) => x.toString())).size <
        nVariablesSpecified
    ) {
        console.warn("Duplicate variables specified");
    }

    if (n <= nVariablesSpecified) {
        return variablesSpecified.slice(0, n);
    }

    let variablesUsed = [...variablesSpecified.map((x) => x.toString())];
    let variables = [...variablesSpecified];
    for (let i = nVariablesSpecified + 1; i <= n; i++) {
        let preferredVariables;
        if (i == 1) {
            if (n > 3) {
                preferredVariables = ["x_1"];
            } else {
                preferredVariables = ["x"];
            }
        } else if (i == 2) {
            if (n > 3) {
                preferredVariables = ["x_2", "y_2"];
            } else {
                preferredVariables = ["y", "x_2"];
            }
        } else if (i == 3) {
            if (n > 3) {
                preferredVariables = ["x_3", "y_3", "z_3"];
            } else {
                preferredVariables = ["z", "x_3", "z_3"];
            }
        } else {
            preferredVariables = [
                "x",
                "y",
                "z",
                "u",
                "v",
                "w",
                "X",
                "Y",
                "Z",
            ].map((x) => `${x}_${i}`);
        }
        let addedVariable = false;
        for (let v of preferredVariables) {
            if (!variablesUsed.includes(v)) {
                variables.push(me.fromAst(textToAst.convert(v)));
                variablesUsed.push(v);
                addedVariable = true;
                break;
            }
        }
        if (!addedVariable) {
            let v = preferredVariables[0];
            variables.push(me.fromAst(textToAst.convert(v)));
            variablesUsed.push(v);
            console.warn(`Variables added were not unique`);
        }
    }

    return variables;
}

export function normalizeLatexString(
    latexString: string,
    { unionFromU = false } = {},
) {
    let substitutions = [
        ["\u03B1", "\\alpha "], // 'α'
        ["\u03B2", "\\beta "], // 'β'
        ["\u03D0", "\\beta "], // 'ϐ'
        ["\u0393", "\\Gamma "], // 'Γ'
        ["\u03B3", "\\gamma "], // 'γ'
        ["\u0394", "\\Delta "], // 'Δ'
        ["\u03B4", "\\delta "], // 'δ'
        ["\u03B5", "\\epsilon "], // 'ε' should this be varepsilon?
        ["\u03F5", "\\epsilon "], // 'ϵ'
        ["\u03B6", "\\zeta "], // 'ζ'
        ["\u03B7", "\\eta "], // 'η'
        ["\u0398", "\\Theta "], // 'Θ'
        ["\u03F4", "\\Theta "], // 'ϴ'
        ["\u03B8", "\\theta "], // 'θ'
        ["\u1DBF", "\\theta "], // 'ᶿ'
        ["\u03D1", "\\theta "], // 'ϑ'
        ["\u03B9", "\\iota "], // 'ι'
        ["\u03BA", "\\kappa "], // 'κ'
        ["\u039B", "\\Lambda "], // 'Λ'
        ["\u03BB", "\\lambda "], // 'λ'
        ["\u03BC", "\\mu "], // 'μ'
        ["\u00B5", "\\mu "], // 'µ' should this be micro?
        ["\u03BD", "\\nu "], // 'ν'
        ["\u039E", "\\Xi "], // 'Ξ'
        ["\u03BE", "\\xi "], // 'ξ'
        ["\u03A0", "\\Pi "], // 'Π'
        ["\u03C0", "\\pi "], // 'π'
        ["\u03D6", "\\pi "], // 'ϖ' should this be varpi?
        ["\u03C1", "\\rho "], // 'ρ'
        ["\u03F1", "\\rho "], // 'ϱ' should this be varrho?
        ["\u03A3", "\\Sigma "], // 'Σ'
        ["\u03C3", "\\sigma "], // 'σ'
        ["\u03C2", "\\sigma "], // 'ς' should this be varsigma?
        ["\u03C4", "\\tau "], // 'τ'
        ["\u03A5", "\\Upsilon "], // 'Υ'
        ["\u03C5", "\\upsilon "], // 'υ'
        ["\u03A6", "\\Phi "], // 'Φ'
        ["\u03C6", "\\phi "], // 'φ' should this be varphi?
        ["\u03D5", "\\phi "], // 'ϕ'
        ["\u03A8", "\\Psi "], // 'Ψ'
        ["\u03C8", "\\psi "], // 'ψ'
        ["\u03A9", "\\Omega "], // 'Ω'
        ["\u03C9", "\\omega "], // 'ω'
        ["\u2212", "-"], // minus sign
        ["\u22C5", " \\cdot "], // dot operator
        ["\u00B7", " \\cdot "], // middle dot
        ["\u00D7", " \\times "], // times operator
        ["\u222A", " \\cup "], // ∪
        ["\u2229", " \\cap "], // ∩
        ["\u221E", " \\infty "], // ∞
        ["\u2205", " \\emptyset "], // ∅
        ["\u2032", "'"], // ′
        ["\u2061", " "], // function application
        ["\u2062", " "], // invisible times
        ["\\\\text(?=\\{)", "\\operatorname"],
    ];

    for (let sub of substitutions) {
        latexString = latexString.replace(new RegExp(sub[0], "g"), sub[1]);
    }

    let startLdotsMatch = latexString.match(
        /^(\\ )*(\\ldots|\.(\\ )*\.(\\ )*\.)(\\ )*(.*)$/,
    );

    if (startLdotsMatch) {
        let afterLdots = startLdotsMatch[6];
        if (afterLdots[0] !== ",") {
            latexString = "\\ldots," + afterLdots;
        } else {
            latexString = "\\ldots" + afterLdots;
        }
    }

    let endLdotsMatch = latexString.match(
        /^(.*?)(\\ )*(\\ldots|\.(\\ )*\.(\\ )*\.)(\\ )*$/,
    );

    if (endLdotsMatch) {
        let beforeLdots = endLdotsMatch[1];
        if (beforeLdots[beforeLdots.length - 1] !== ",") {
            latexString = beforeLdots + ",\\ldots";
        } else {
            latexString = beforeLdots + "\\ldots";
        }
    }

    // replace [space]or[space]
    // with \or
    latexString = latexString.replace(/(\b|\\ )or(\b|\\ )/g, "$1\\lor$2");
    latexString = latexString.replace(/(\b|\\ )and(\b|\\ )/g, "$1\\land$2");

    if (unionFromU) {
        latexString = latexString.replace(/(\b|\\ )U(\b|\\ )/g, "$1\\cup$2");
    }

    latexString = removeRepeatedSuperSubScripts(latexString);

    return latexString;
}

/**
 * A complex value as a plain `{re, im}` object.
 *
 * `evaluate_to_constant()` hands back a math.js `Complex`, which is right for
 * callers doing math.js arithmetic with it — but a value on its way into a
 * *state variable* is about to be structured-cloned to the main thread, where
 * the prototype does not survive. Storing the class instance promised methods
 * that only exist on one side of that boundary.
 *
 * Anything that is not a complex — a number, `null`, `NaN` — passes through, so
 * this is safe to wrap around a raw `evaluate_to_constant()` result. Apply it
 * at every boundary where such a result becomes a state variable; the two that
 * were missed were `<text>`'s `.number` and `<number>`'s text-child branch,
 * both `public`, and the second the only branch of its own definition without
 * it.
 */
export function plainComplex(value: any) {
    if (
        value &&
        typeof value === "object" &&
        typeof value.re === "number" &&
        typeof value.im === "number"
    ) {
        return { re: value.re, im: value.im };
    }
    return value;
}

/** The long-underscore character an unfilled `<mathInput>` slot holds. */
export const BLANK = "\uFF3F";

/**
 * Does this tree hold an unfilled slot anywhere?
 *
 * Walks the tree rather than asking `variables()`. The legacy library listed
 * the blank among an expression's variables; the Rust engine does not — it is a
 * node of its own kind — so `variables().includes(BLANK)` is a guard that
 * cannot fire, and reads as "no blanks here" for every expression there is.
 * That is a silent failure in both places this is used: a pattern match stops
 * rejecting incomplete input, and an extremum search proceeds to differentiate
 * a formula with a hole in it.
 */
export function treeContainsBlank(tree: unknown): boolean {
    if (Array.isArray(tree)) {
        // From index 1: index 0 is the operator name, and an operator spelled
        // with the blank character is not a blank.
        return tree.slice(1).some(treeContainsBlank);
    }
    return tree === BLANK;
}

export function isValidVariable(expression: {
    tree: any;
    [key: string]: unknown;
}) {
    // to be a valid variable, tree must be either
    // - a string other than long underscore, or
    // - a string with a subscript that is a string or a number
    let tree = expression.tree;
    let validVariable = true;
    if (typeof tree === "string") {
        if (tree === "\uFF3F") {
            // long underscore
            validVariable = false;
        }
    } else if (
        !Array.isArray(tree) ||
        tree[0] !== "_" ||
        typeof tree[1] !== "string" ||
        (typeof tree[2] !== "string" && typeof tree[2] !== "number")
    ) {
        validVariable = false;
    }

    return validVariable;
}

export function mathStateVariableFromNumberStateVariable({
    numberVariableName = "number",
    mathVariableName = "math",
    isPublic = false,
} = {}) {
    let mathDef: any = {
        returnDependencies: () => ({
            number: {
                dependencyType: "stateVariable",
                variableName: numberVariableName,
            },
        }),
        definition: function ({ dependencyValues }: any) {
            return {
                setValue: {
                    [mathVariableName]: numberToMathExpression(
                        dependencyValues.number,
                    ),
                },
            };
        },
        inverseDefinition: function ({ desiredStateVariableValues }: any) {
            let desiredMath = desiredStateVariableValues[mathVariableName];

            let desiredNumber;
            if (desiredMath instanceof me.class) {
                // The number side of this bridge spells "no value" `NaN`,
                // which is what `evaluate_to_constant()` answers. A complex
                // result passes through deliberately: components that accept
                // one test `re`/`im` themselves, which is why this is not
                // `toNumberOrNaN`. The `?? NaN` is belt and braces.
                desiredNumber = desiredMath.evaluate_to_constant() ?? NaN;
            } else if (typeof desiredMath === "number") {
                desiredNumber = desiredMath;
            } else {
                desiredNumber = NaN;
            }

            return {
                success: true,
                instructions: [
                    {
                        setDependency: "number",
                        desiredValue: desiredNumber,
                    },
                ],
            };
        },
    };

    if (isPublic) {
        mathDef.public = true;
        mathDef.shadowingInstructions = { createComponentOfType: "math" };
    }

    return mathDef;
}

export function numberToMathExpression(
    number: number | { re: number; im: number } | null | undefined,
) {
    let mathTree: Tree;
    if (typeof number === "number") {
        mathTree = number;
    } else if (
        number === null ||
        typeof number !== "object" ||
        typeof number.re !== "number" ||
        typeof number.im !== "number"
    ) {
        // No number (`null`, `undefined`), or a value a number entry should
        // not hold, is a blank, never a crash or a `null` shown (VALUES-2.3,
        // #2460).
        mathTree = "\uff3f";
    } else {
        if (number.im === 0) {
            mathTree = number.re;
        } else {
            let imPart: Tree;
            if (number.im === 1) {
                imPart = "i";
            } else if (number.im === -1) {
                imPart = ["-", "i"];
            } else {
                imPart = ["*", number.im, "i"];
            }
            if (number.re === 0) {
                mathTree = imPart;
            } else {
                mathTree = ["+", number.re, imPart];
            }
        }
    }
    return me.fromAst(mathTree);
}

/**
 * Flatten a `list` nested directly inside another container:
 * `["tuple", "a", ["list", "b", "c"]]` becomes `["tuple", "a", "b", "c"]`.
 *
 * Only a nested `list` is flattened, which is why the source of one matters:
 * the parser does not produce it — `(a, (b, c))` reads as a tuple inside a
 * tuple and is left alone — so the `list` arrives from code substitution, where
 * a `<math>` whose value is a list is spliced into a container.
 *
 * Returns the *same* tree object when there is nothing to flatten, so callers
 * can tell a no-op apart from a real change. That matters because the only way
 * to apply the result is `me.fromAst`, and rebuilding an expression from its
 * tree is lossy: the tree is JSON, so an exact user-typed decimal comes back as
 * the nearest f64. Skipping the rebuild in the common case keeps the value
 * exact.
 */
function mergeListsWithOtherContainers(tree: any) {
    if (!Array.isArray(tree)) {
        return tree;
    }

    let operator = tree[0];
    let operands = tree.slice(1);
    let changed = false;

    if ([...vectorOperators, "list", "set"].includes(operator)) {
        // Test for a nested list directly, not by comparing lengths before and
        // after: a one-element nested list splices in one operand for one
        // operand, so `["tuple", "a", ["list", "b"]]` flattens without changing
        // the length and a length comparison would report "nothing happened".
        const isNestedList = (c: any) => Array.isArray(c) && c[0] === "list";
        if (operands.some(isNestedList)) {
            operands = operands.reduce(
                (a: any[], c: any) =>
                    isNestedList(c) ? [...a, ...c.slice(1)] : [...a, c],
                [],
            );
            changed = true;
        }
    }

    operands = operands.map((x) => {
        const merged = mergeListsWithOtherContainers(x);
        if (merged !== x) {
            changed = true;
        }
        return merged;
    });

    return changed ? [operator, ...operands] : tree;
}

/**
 * [`mergeListsWithOtherContainers`] applied to an `Expression`, rebuilding it
 * only if the flattening actually changed something.
 *
 * The rebuild has to go through `me.fromAst`, and a tree is JSON: an exact
 * user-typed decimal comes back as the nearest f64, so `35203423.02352343201`
 * would reach the display as `35203423.023523435`. Almost nothing has a nested
 * list to flatten, so almost nothing should pay that.
 */
export function mergeListsIfNeeded(value: any): any {
    const tree = value.tree;
    const merged = mergeListsWithOtherContainers(tree);
    return merged === tree ? value : me.fromAst(merged);
}

/**
 * Containers that a list written in them gives its items to (LISTS-2.9):
 * `($l)`, `[$l]`, `{$l}`, and a list inside a list.
 */
const LIST_ITEM_CONTAINERS = [
    "tuple",
    "vector",
    "altvector",
    "array",
    "set",
    "list",
];

function isEmptyList(tree: unknown) {
    return Array.isArray(tree) && tree.length === 1 && tree[0] === "list";
}

/**
 * Take out the empty lists (`["list"]`) left in a tree where a list with no
 * entries stood, referenced or written in brackets, as `<math>` gives one
 * (LISTS-2.9, #2711). A list in
 * brackets is its items written there, so an empty one gives none: `{$l}` is
 * `{}`, `($l, 7)` is `7` (brackets around one value only group it), `{$l, 7}`
 * is `{7}`. There is no empty tuple or array, so `($l)` and `[$l]` are a
 * blank, `＿`, as is an empty list anywhere else (`$l + 1`, `f($l)`). An
 * interval keeps its two endpoints.
 *
 * Returns the same `tree` when there is no empty list in it.
 */
export function withoutEmptyLists(tree: any): any {
    const REMOVED = Symbol("removed");

    function remove(tree: any, inContainer: boolean): any {
        if (isEmptyList(tree)) {
            return inContainer ? REMOVED : BLANK;
        }
        if (!Array.isArray(tree)) {
            return tree;
        }
        const [operator, ...operands] = tree;
        if (operator === "interval") {
            // `($l, 7]`: an endpoint that is an empty list is a blank
            return mapOperands(tree, (operand) =>
                Array.isArray(operand) && operand[0] === "tuple"
                    ? mapOperands(operand, (x) => remove(x, false))
                    : remove(operand, false),
            );
        }
        if (!LIST_ITEM_CONTAINERS.includes(operator)) {
            return mapOperands(tree, (operand) => remove(operand, false));
        }
        const kept = operands
            .map((operand) => remove(operand, true))
            .filter((operand) => operand !== REMOVED);
        if (kept.length === operands.length) {
            return kept.every((operand, ind) =>
                Object.is(operand, operands[ind]),
            )
                ? tree
                : [operator, ...kept];
        }
        if (operator === "set") {
            return [operator, ...kept];
        }
        if (kept.length === 1) {
            return kept[0];
        }
        if (kept.length === 0) {
            // a list of empty lists is empty too
            return operator === "list" ? remove(["list"], inContainer) : BLANK;
        }
        return [operator, ...kept];
    }

    return remove(tree, false);
}

/**
 * The inverse of `withoutEmptyLists` for a value written into a `<math>`:
 * `desired` has the shape the math shows, with its empty lists taken out,
 * and the result has the shape of `template` (the math's
 * `expressionWithCodes`), with a blank where each empty list stood (at the
 * codes in `emptyCodes`). So an input bound to `<math>($l, x)</math>` of an
 * empty `l`, which shows `x`, can be typed to `y`: it asks for `(＿, y)`,
 * which the math's template `($l, x)` takes, as before `($l, x)` was `x`
 * (INTERACTION-1.1). `null` when brackets an empty list was taken out of are given
 * another number of items than they show (`(c, d, e)` for `($l, $m)` that
 * shows `(a, b)`): the write is refused, and the input snaps back.
 */
export function withEmptyListsRestored(
    template: any,
    emptyCodes: Set<string>,
    desired: any,
): any {
    function isRemoved(tree: any): boolean {
        return (
            (typeof tree === "string" && emptyCodes.has(tree)) ||
            (Array.isArray(tree) &&
                tree[0] === "list" &&
                tree.slice(1).every(isRemoved))
        );
    }
    function hasEmptyCode(tree: any): boolean {
        return Array.isArray(tree)
            ? tree.slice(1).some(hasEmptyCode)
            : typeof tree === "string" && emptyCodes.has(tree);
    }
    /** `desired` with the shape of `template` kept operand by operand. */
    function sameShape(template: any[], desired: any): any {
        if (
            !Array.isArray(desired) ||
            desired[0] !== template[0] ||
            desired.length !== template.length
        ) {
            return desired;
        }
        return [
            desired[0],
            ...template
                .slice(1)
                .map((operand, ind) => restore(operand, desired[ind + 1])),
        ];
    }
    function restore(template: any, desired: any): any {
        if (!Array.isArray(template) || !hasEmptyCode(template)) {
            return desired;
        }
        const [operator, ...operands] = template;
        if (!LIST_ITEM_CONTAINERS.includes(operator)) {
            // an interval, a sum, a function: the empty list was a blank
            // in its place, so the shape is the template's
            return sameShape(template, desired);
        }
        const keptInds = operands
            .map((operand, ind) => (isRemoved(operand) ? null : ind))
            .filter((ind): ind is number => ind !== null);
        if (keptInds.length === operands.length) {
            return sameShape(template, desired);
        }
        const withBlanks = (keptValues: any[]) => [
            operator,
            ...operands.map((operand, ind) => {
                const keptInd = keptInds.indexOf(ind);
                return keptInd === -1
                    ? BLANK
                    : restore(operand, keptValues[keptInd]);
            }),
        ];
        if (operator !== "set" && keptInds.length === 1) {
            // shown as the one item left: `($l, x)` is `x`
            return withBlanks([desired]);
        }
        if (keptInds.length === 0) {
            // shown as a blank (or `{}`): only blanks can be written back
            return withBlanks([]);
        }
        if (
            !Array.isArray(desired) ||
            desired[0] !== operator ||
            desired.length !== keptInds.length + 1
        ) {
            throw NOT_SHOWN_SHAPE;
        }
        return withBlanks(desired.slice(1));
    }
    try {
        return restore(template, desired);
    } catch (e) {
        if (e === NOT_SHOWN_SHAPE) {
            return null;
        }
        throw e;
    }
}

const NOT_SHOWN_SHAPE = Symbol("not the shape shown");

/**
 * Whether the composites among `parent`'s children must make something
 * there (`compositesMustHaveAReplacement`), and of what type. A parent made
 * as a shadow (in an iteration of a `<repeat>`, a `<group>`, a case of a
 * `<conditionalContent>`) inherits no such parameter (`ComponentBuilder`),
 * yet a `<math>` or `<boolean>` there reads its children as it does
 * anywhere (LISTS-2.9: `<repeat><math>($l, 7)</math></repeat>` of an empty `l` is
 * `7`), as a copy among its children makes what it makes anywhere
 * (`Copy.js`). So a class whose composites stand in as maths says so itself.
 */
export function compositesParametersOf(parent: any): {
    mustHaveAReplacement: boolean;
    defaultReplacementType: string | undefined;
} {
    const parentClass = parent?.constructor;
    if (
        parentClass?.descendantCompositesMustHaveAReplacement === true &&
        parentClass.descendantCompositesDefaultReplacementType === "math"
    ) {
        return { mustHaveAReplacement: true, defaultReplacementType: "math" };
    }
    return {
        mustHaveAReplacement: Boolean(
            parent?.sharedParameters?.compositesMustHaveAReplacement,
        ),
        defaultReplacementType:
            parent?.sharedParameters?.compositesDefaultReplacementType,
    };
}

/**
 * Whether `list`, a child of a `<math>` or other parent, is a reference
 * written there (`$l`): the replacement of a `_copy` that is a child of the
 * same parent. A list written in a math that is itself copied
 * (`<math><sequence/> + 1</math>` in a `<p>` that `$p` copies) is the
 * replacement of a `_copy` too, the one that copies the `<p>`, yet is written
 * in the math, and is read as the original is.
 */
export function listIsReferenced(list: any): boolean {
    const copy = list.replacementOf;
    return copy?.componentType === "_copy" && copy.parentIdx === list.parentIdx;
}

/**
 * Whether `child`, a list written directly among the children of `parent`
 * (`<math>{<sequence length="$n"/>}</math>`, not a reference), stands
 * between brackets or commas: the text just before it ends with `(`, `[`,
 * `{`, `⟨` or `,`, and the text just after it starts with `)`, `]`, `}`,
 * `⟩` or `,` (LaTeX's `\left`, `\right`, `\{`, `\}`, `\langle` and
 * `\rangle` read as the brackets, `withBracketsSpelledOneWay`).
 * A list in brackets is its items written there (LISTS-2.9), so when it has none
 * it stands in as one empty list there, as a referenced list does. Anywhere
 * else, beside another child with no comma between
 * (`(<math>5</math><sequence/><math>1</math>, 4)`), it gives nothing.
 * The content of a math made of a coordinate that a point or vector has
 * written in brackets (`writtenInBrackets`: `<point>(<sequence/>, 7)</point>`)
 * stands between those brackets or commas, so the start and end of its
 * children count as them.
 * Only for a parent whose composites stand in as maths
 * (`compositesDefaultReplacementType` `"math"`): a `<math>`, which reads
 * such a child as no items, and a `<boolean>`, where it is a blank.
 */
export function listIsWrittenInBrackets(parent: any, child: any): boolean {
    const { mustHaveAReplacement, defaultReplacementType } =
        compositesParametersOf(parent);
    if (!mustHaveAReplacement || defaultReplacementType !== "math") {
        return false;
    }
    const children: any[] = parent.activeChildren ?? [];
    const ind = children.findIndex(
        (other) =>
            typeof other === "object" &&
            other?.componentIdx === child.componentIdx,
    );
    if (ind === -1) {
        return false;
    }
    const edgeIsBracket = Boolean(parent.doenetAttributes?.writtenInBrackets);
    const before = textBeside(children.slice(0, ind).reverse(), "end");
    const after = textBeside(children.slice(ind + 1), "start");
    return (
        before !== null &&
        (before === "" ? edgeIsBracket : "([{⟨,".includes(before)) &&
        after !== null &&
        (after === "" ? edgeIsBracket : ")]}⟩,".includes(after))
    );
}

/**
 * The first character of the text in `children` from their `side` toward
 * the list, white space dropped and brackets spelled one way; `null` if a
 * component comes first, `""` if there is no more text.
 */
function textBeside(children: any[], side: "start" | "end"): string | null {
    for (const other of children) {
        if (typeof other !== "string") {
            return null;
        }
        const text = withBracketsSpelledOneWay(other).trim();
        if (text !== "") {
            return side === "end" ? text[text.length - 1] : text[0];
        }
    }
    return "";
}

/** `tree` with `f` applied to each operand, the same `tree` if none changed. */
function mapOperands(tree: any[], f: (operand: any) => any) {
    const operands = tree.slice(1).map(f);
    return operands.every((operand, ind) => Object.is(operand, tree[ind + 1]))
        ? tree
        : [tree[0], ...operands];
}

function wrapWordWithVar(string: string, parseScientificNotation: boolean) {
    // wrap words that aren't already in a \operatorname with a \operatorname

    let newString = "";

    let regex = /\\operatorname\s*{[^{}]*}/;
    let match = string.match(regex);
    while (match && match.index !== undefined) {
        let beginMatch = match.index;
        let endMatch = beginMatch + match[0].length;
        newString += wrapWordWithVarSub(
            string.substring(0, beginMatch),
            parseScientificNotation,
        );
        newString += string.substring(beginMatch, endMatch);
        string = string.substring(endMatch);
        match = string.match(regex);
    }
    newString += wrapWordWithVarSub(string, parseScientificNotation);

    return newString;
}

function wrapWordWithVarSub(string: string, parseScientificNotation: boolean) {
    let newString = "";

    const regex = /([^a-zA-Z0-9]?)([a-zA-Z][a-zA-Z0-9]+)([^a-zA-Z0-9]?)/;

    let regexSN;

    if (parseScientificNotation) {
        const sci_notat_exp_regex =
            "(E[+\\-]?[0-9]+\\s*($|(?=\\,|&|\\||\\\\\\||\\)|\\}|\\\\}|\\]|\\\\\\\\|\\\\end)))";
        regexSN = new RegExp(
            "([0-9]+(\\.[0-9]*)?" +
                sci_notat_exp_regex +
                ")|(\\.[0-9]+" +
                sci_notat_exp_regex +
                ")",
        );
    }

    let match = string.match(regex);
    while (match && match.index !== undefined) {
        let beginMatch = match.index;
        let endMatch = beginMatch + match[0].length - match[3].length;
        if (regexSN) {
            let matchSN = string.match(regexSN);
            if (
                matchSN &&
                matchSN.index !== undefined &&
                matchSN.index < endMatch &&
                matchSN.index + matchSN[0].length > beginMatch
            ) {
                // skip because is part of scientific notation
                newString += string.substring(0, endMatch);
                string = string.substring(endMatch);
                match = string.match(regex);
                continue;
            }
        }
        if (match[1] === "\\") {
            // start with backslash, so skip
            newString += string.substring(0, endMatch);
            string = string.substring(endMatch);
        } else {
            let beginWord = beginMatch + match[1].length;
            newString += string.substring(0, beginWord);
            newString += `\\operatorname{${match[2]}}`;
            string = string.substring(endMatch);
        }

        match = string.match(regex);
    }

    newString += string;

    return newString;
}

function wrapWordIncludingNumberWithVar(
    string: string,
    parseScientificNotation: boolean,
) {
    let newString = "";

    let regex = /\\operatorname\s*{[^{}]*}/;
    let match = string.match(regex);
    while (match && match.index !== undefined) {
        let beginMatch = match.index;
        let endMatch = beginMatch + match[0].length;
        newString += wrapWordIncludingNumberWithVarSub(
            string.substring(0, beginMatch),
            parseScientificNotation,
        );
        newString += string.substring(beginMatch, endMatch);
        string = string.substring(endMatch);
        match = string.match(regex);
    }
    newString += wrapWordIncludingNumberWithVarSub(
        string,
        parseScientificNotation,
    );

    return newString;
}

function wrapWordIncludingNumberWithVarSub(
    string: string,
    parseScientificNotation: boolean,
) {
    let newString = "";

    const regex =
        /([^a-zA-Z0-9\s]?\s*)([a-zA-Z][a-zA-Z0-9]*[0-9][a-zA-Z0-9]*)([^a-zA-Z0-9]?)/;

    let regexSN;

    if (parseScientificNotation) {
        const sci_notat_exp_regex =
            "(E[+\\-]?[0-9]+\\s*($|(?=\\,|&|\\||\\\\\\||\\)|\\}|\\\\}|\\]|\\\\\\\\|\\\\end)))";
        regexSN = new RegExp(
            "([0-9]+(\\.[0-9]*)?" +
                sci_notat_exp_regex +
                ")|(\\.[0-9]+" +
                sci_notat_exp_regex +
                ")",
        );
    }

    let match = string.match(regex);
    while (match && match.index !== undefined) {
        let beginMatch = match.index;
        let endMatch = beginMatch + match[0].length - match[3].length;
        if (regexSN) {
            let matchSN = string.match(regexSN);
            if (
                matchSN &&
                matchSN.index !== undefined &&
                matchSN.index < endMatch &&
                matchSN.index + matchSN[0].length > beginMatch
            ) {
                // skip because is part of scientific notation
                newString += string.substring(0, endMatch);
                string = string.substring(endMatch);
                match = string.match(regex);
                continue;
            }
        }
        if (match[1] === "\\" || match[1][0] === "^" || match[1][0] === "_") {
            // start with backslash or with a ^ or _ and optional space
            // so skip
            newString += string.substring(0, endMatch);
            string = string.substring(endMatch);
        } else {
            let beginWord = beginMatch + match[1].length;
            newString += string.substring(0, beginWord);
            newString += `\\operatorname{${match[2]}}`;
            string = string.substring(endMatch);
        }

        match = string.match(regex);
    }

    newString += string;

    return newString;
}

export function stripLatex(latex: string) {
    return latex.replace(/\\,/g, "").replace(/\\operatorname{([^{}]*)}/g, "$1");
}

export function superSubscriptsToUnicode(text: string) {
    let charToSubscriptUnicode = {
        0: "\u2080",
        1: "\u2081",
        2: "\u2082",
        3: "\u2083",
        4: "\u2084",
        5: "\u2085",
        6: "\u2086",
        7: "\u2087",
        8: "\u2088",
        9: "\u2089",
        "+": "\u208A",
        "-": "\u208B",
        " ": "",
    };

    let charToSuperscriptUnicode = {
        0: "\u2070",
        1: "\u00B9",
        2: "\u00B2",
        3: "\u00B3",
        4: "\u2074",
        5: "\u2075",
        6: "\u2076",
        7: "\u2077",
        8: "\u2078",
        9: "\u2079",
        "+": "\u207A",
        "-": "\u207B",
        " ": "",
    };

    function replaceSubscripts(match: string, p1: string) {
        let newVal = "";

        for (let char of p1) {
            // @ts-ignore
            newVal += charToSubscriptUnicode[char];
        }

        return newVal;
    }

    function replaceSuperscripts(match: string, p1: string) {
        let newVal = "";

        for (let char of p1) {
            // @ts-ignore
            newVal += charToSuperscriptUnicode[char];
        }

        return newVal;
    }

    text = text.replace(/_(\d+)(?!\.)/g, replaceSubscripts);
    text = text.replace(/_\(([\d +-]+)\)/g, replaceSubscripts);
    text = text.replace(/\^(\d+)(?!\.)/g, replaceSuperscripts);
    text = text.replace(/\^\(([\d +-]+)\)/g, replaceSuperscripts);

    return text;
}

export function unicodeToSuperSubscripts(text: string) {
    let subscriptUnicodeToChar = {
        "\u2080": "0",
        "\u2081": "1",
        "\u2082": "2",
        "\u2083": "3",
        "\u2084": "4",
        "\u2085": "5",
        "\u2086": "6",
        "\u2087": "7",
        "\u2088": "8",
        "\u2089": "9",
        "\u208A": "+",
        "\u208B": "-",
    };

    let superscriptUnicodeToChar = {
        "\u2070": "0",
        "\u00B9": "1",
        "\u00B2": "2",
        "\u00B3": "3",
        "\u2074": "4",
        "\u2075": "5",
        "\u2076": "6",
        "\u2077": "7",
        "\u2078": "8",
        "\u2079": "9",
        "\u207A": "+",
        "\u207B": "-",
    };

    function replaceSubscripts(match: string, p1: string) {
        let newVal = "";

        for (let char of p1) {
            // @ts-ignore
            newVal += subscriptUnicodeToChar[char];
        }

        return "_(" + newVal + ")";
    }

    function replaceSuperscripts(match: string, p1: string) {
        let newVal = "";

        for (let char of p1) {
            // @ts-ignore
            newVal += superscriptUnicodeToChar[char];
        }

        return "^(" + newVal + ")";
    }

    text = text.replace(
        /([\u2080\u2081\u2082\u2083\u2084\u2085\u2086\u2087\u2088\u2089\u208A\u208B]+)/g,
        replaceSubscripts,
    );
    text = text.replace(
        /([\u2070\u00B9\u00B2\u00B3\u2074\u2075\u2076\u2077\u2078\u2079\u207A\u207B]+)/g,
        replaceSuperscripts,
    );

    return text;
}

export function removeFunctionsMathExpressionClass(value: any) {
    if (value instanceof me.class) {
        value = value.tree;
    } else if (typeof value === "function") {
        value = undefined;
    } else if (Array.isArray(value)) {
        value = value.map((x) => removeFunctionsMathExpressionClass(x));
    } else if (
        typeof value === "object" &&
        value !== null &&
        !subsets.isSubset(value)
    ) {
        let valueCopy: any = {};
        for (let key in value) {
            valueCopy[key] = removeFunctionsMathExpressionClass(value[key]);
        }
        value = valueCopy;
    }
    return value;
}

/**
 * Marks a vector component that an inverse definition is deliberately leaving
 * alone, so that `preprocessMathInverseDefinition` can fill it back in from the
 * workspace or the current value.
 *
 * This used to be a hole in the AST array (`["vector", , 9]`), detected with
 * `tree.includes()`. That only worked because the old JavaScript engine stored
 * the AST array by reference; the Rust engine round-trips `.tree` through JSON,
 * where a hole becomes `null` and `from_ast` rejects it outright ("unexpected
 * value null"), aborting the whole update. A symbol survives the round trip
 * unchanged.
 *
 * Deliberately *not* `＿` (U+FF3F), which already means a blank the student
 * typed and must keep flowing through untouched.
 *
 * The name is prefixed with **U+E000**, the first Private Use Area code point,
 * so it cannot collide with anything a document can write: a `<math>` with
 * `splitSymbols="false"` and a variable literally named `unspecifiedComponent`
 * keeps its own meaning. Nothing renders the prefix, and the marker never
 * leaves the inverse-definition round trip in any case — but the collision is
 * cheap to rule out and expensive to debug.
 *
 * Note that the prefix is **invisible in most editors and in `git diff`**: the
 * literal below reads as a bare identifier unless you look at the bytes
 * (`ee 80 80`). Compare against this constant, never against the string
 * `"unspecifiedComponent"` typed out again.
 */
export const UNSPECIFIED_COMPONENT = "unspecifiedComponent";

/** Whether an AST node marks a component no inverse instruction has set. */
function isUnspecifiedComponent(value: unknown) {
    // `undefined` covers holes in trees that never went through the engine.
    return value === undefined || value === UNSPECIFIED_COMPONENT;
}

/**
 * Whether any operand of `tree` is unspecified. Indexed rather than
 * `.some()`, which skips holes.
 */
function hasUnspecifiedComponent(tree: any[]) {
    for (let ind = 1; ind < tree.length; ind++) {
        if (isUnspecifiedComponent(tree[ind])) {
            return true;
        }
    }
    return false;
}

/**
 * Whether a math expression pulled out of a vector is a component that no
 * inverse instruction set, and so should be skipped rather than assigned.
 *
 * The `undefined` tree is the legacy hole; `UNSPECIFIED_COMPONENT` is the same
 * thing after a round trip through the engine.
 */
export function isUnspecifiedComponentValue(expression: any) {
    return (
        expression == null ||
        expression.tree === undefined ||
        expression.tree === UNSPECIFIED_COMPONENT
    );
}

/**
 * Replace the unset slots of a vector AST being built component-by-component
 * with `UNSPECIFIED_COMPONENT`, so it can be handed to `me.fromAst`.
 *
 * Operates on operands only — index 0 is the operator. **Mutates `tree` in
 * place** and returns it, so the caller must own the array; every call site
 * does, having just built it.
 */
export function markUnspecifiedComponents(tree: any[]) {
    for (let ind = 1; ind < tree.length; ind++) {
        if (tree[ind] === undefined) {
            tree[ind] = UNSPECIFIED_COMPONENT;
        }
    }
    return tree;
}

/**
 * How many coordinates a math expression gives a point or vector: the
 * entries of a tuple or vector, else one.
 */
export function numCoordinatesOf(expression: any) {
    const tree = expression?.tree;
    if (Array.isArray(tree) && vectorOperators.includes(tree[0])) {
        return tree.length - 1;
    }
    return 1;
}

/**
 * The coordinates an edit writes to a point, vector or other graphical
 * object: `expression` itself when it is a tuple or vector, or what it
 * evaluates to when that is one (`$P+(1,1)`, `2(3,4)`, written with no
 * `simplify`), as the object's own coordinates are counted
 * (`coords.expand().simplify()`). Otherwise `expression`, one coordinate.
 * An edit counts and writes the coordinates of what it evaluates to, so
 * vector arithmetic isn't taken as one coordinate (#2775).
 */
export function coordinatesValueOf(expression: any) {
    const tree = expression?.tree;
    if (
        !(expression instanceof me.class) ||
        (Array.isArray(tree) && vectorOperators.includes(tree[0]))
    ) {
        return expression;
    }
    if (
        !Array.isArray(tree) ||
        !JSON.stringify(tree).match(/"(tuple|vector|altvector)"/)
    ) {
        // no tuple inside, so no vector arithmetic
        return expression;
    }
    let evaluated;
    try {
        evaluated = expression.tuples_to_vectors().expand().simplify();
    } catch (_e) {
        return expression;
    }
    const evaluatedTree = evaluated.tree;
    if (
        Array.isArray(evaluatedTree) &&
        vectorOperators.includes(evaluatedTree[0])
    ) {
        return evaluated;
    }
    return expression;
}

/**
 * Whether `expression` adds or subtracts tuples or vectors of different
 * dimensions (`(1,2)+(1,1,1)`, also scaled: `2(1,2)+(1,1,1)`), which have
 * no sum: it doesn't evaluate to a
 * tuple ({@link coordinatesValueOf}), so it counts as one coordinate,
 * though the author wrote tuples. For the message of an edit refused for
 * that (#2809).
 */
export function addsTuplesOfDifferentDimensions(expression: any): boolean {
    const sizeOf = (tree: any): number | null => {
        if (Array.isArray(tree) && vectorOperators.includes(tree[0])) {
            return tree.length - 1;
        }
        if (Array.isArray(tree) && tree[0] === "-" && tree.length === 2) {
            return sizeOf(tree[1]);
        }
        // a tuple scaled by a number (`2$P`, `$P/2`) has its size
        if (Array.isArray(tree) && tree[0] === "*") {
            const sizes = tree
                .slice(1)
                .map(sizeOf)
                .filter((size: number | null) => size !== null);
            return sizes.length === 1 ? sizes[0] : null;
        }
        if (Array.isArray(tree) && tree[0] === "/" && tree.length === 3) {
            return sizeOf(tree[2]) === null ? sizeOf(tree[1]) : null;
        }
        return null;
    };
    const visit = (tree: any): boolean => {
        if (!Array.isArray(tree)) {
            return false;
        }
        if (tree[0] === "+") {
            const sizes = new Set(
                tree
                    .slice(1)
                    .map(sizeOf)
                    .filter((size: number | null) => size !== null),
            );
            if (sizes.size > 1) {
                return true;
            }
        }
        return tree.slice(1).some(visit);
    };
    return visit(expression?.tree);
}

/**
 * Whether an edit sets `desiredValue` as the coordinates of an object of
 * `numDimensions` dimensions without changing its dimension. An object's
 * dimension is not changed from the inverse direction (INTERACTION-1.6):
 * an edit giving a point, vector or other graphical object more or fewer
 * coordinates than it has snaps back, rather than keeping some of them.
 */
export function editKeepsDimension(desiredValue: any, numDimensions: number) {
    return numCoordinatesOf(desiredValue) === numDimensions;
}

/**
 * For each workspace `preprocessMathInverseDefinition` merged a vector into,
 * by its workspace key, the entries of the vector that still hold the value
 * from before the update: filled in from the current value, and not written
 * since. Kept beside the workspace rather than in it, as some inverse
 * definitions read the keys of their workspace.
 */
const carriedEntriesByWorkspace = new WeakMap<
    object,
    Record<string, Set<number>>
>();

/**
 * Preprocess the desired value within the inverse definition of a math state variable
 * to fill in any any vector components.
 *
 * If the workspace already have values from a previous call to
 * `preprocessMathInverseDefinition` with the current state variable,
 * then use the values from the workspace to fill in empty components.
 * Otherwise, use values from the current value of the state variable
 * to fill in empty components.
 *
 * If the desired value is a list, then recurse on the list components,
 * keeping track of the list indices used in order to find the current value
 * of the given list component.
 *
 * Returns, besides the filled-in `desiredValue` and the entries it was asked
 * to leave alone (`vectorComponentsNotAffected`), which of those entries hold
 * the value from before the update (`entriesCarried`): filled in from the
 * current value, rather than from a value written earlier in the update.
 * `$P.x` of `<math name="P">(0, 1)</math>` writes all of `P`, its `y`
 * carried; a drag can write another `y` to `P` through `$P` in the same
 * update, and only that one is the drag's (#2781 decision 5).
 */
export async function preprocessMathInverseDefinition({
    desiredValue,
    stateValues,
    variableName = "value",
    arrayKey,
    workspace,
    listIndex = [],
}: any) {
    if (desiredValue.tree[0] === "list") {
        let newAst: [string, ...Tree[]] = ["list"];
        for (let [ind, entry] of desiredValue.tree.slice(1).entries()) {
            let newEntryResult = await preprocessMathInverseDefinition({
                desiredValue: me.fromAst(entry),
                stateValues,
                variableName,
                arrayKey,
                workspace,
                listIndex: [...listIndex, ind],
            });
            newAst.push(newEntryResult.desiredValue.tree);
        }
        return { desiredValue: me.fromAst(newAst) };
    }

    if (
        !vectorOperators.includes(desiredValue.tree[0]) ||
        !hasUnspecifiedComponent(desiredValue.tree)
    ) {
        return { desiredValue };
    }

    // have a desiredValue that is a vector that is missing some entries

    let valueAst;

    let workspaceKey = variableName + "Ast";
    if (arrayKey !== undefined) {
        workspaceKey += `_${arrayKey}`;
    }
    if (listIndex.length > 0) {
        workspaceKey += `_list_` + listIndex.join("_");
    }

    // The entries of the value being built that hold the value from before
    // the update, not one written in it (see `entriesCarried` below).
    let carried: Set<number>;

    if (workspace[workspaceKey]) {
        // if have value from workspace
        // we will merge components from desired value into workspace value
        valueAst = workspace[workspaceKey].slice(0, desiredValue.tree.length);
        carried = new Set(
            carriedEntriesByWorkspace.get(workspace)?.[workspaceKey] ?? [],
        );
    } else {
        carried = new Set(
            desiredValue.tree.slice(1).map((_: any, ind: number) => ind + 1),
        );
        let currentValue = await stateValues[variableName];

        if (currentValue) {
            currentValue = currentValue.expand().simplify();

            if (arrayKey !== undefined && currentValue[arrayKey]) {
                // TODO: generalize to multi-dimensional arrays?
                currentValue = currentValue[arrayKey];
            }

            if (listIndex.length > 0) {
                for (let ind of listIndex) {
                    if (
                        currentValue.tree[0] === "list" &&
                        currentValue.tree[ind + 1]
                    ) {
                        currentValue = me.fromAst(currentValue.tree[ind + 1]);
                    }
                }
            }

            if (vectorOperators.includes(currentValue.tree[0])) {
                // if we have a currentValue that is a vector
                // we will merge components from desired value into current value
                valueAst = currentValue.tree.slice(0, desiredValue.tree.length);
            }
        }
    }

    if (valueAst) {
        // have a vector that we'll merge desiredValue into

        let vectorComponentsNotAffected = [];
        let foundNotAffected = false;
        for (let [ind, value] of desiredValue.tree.entries()) {
            if (ind > 0 && isUnspecifiedComponent(value)) {
                foundNotAffected = true;
                vectorComponentsNotAffected.push(ind);
            } else {
                valueAst[ind] = value;
                carried.delete(ind);
            }
        }
        desiredValue = me.fromAst(valueAst);
        workspace[workspaceKey] = valueAst;
        let carriedEntries = carriedEntriesByWorkspace.get(workspace);
        if (!carriedEntries) {
            carriedEntries = {};
            carriedEntriesByWorkspace.set(workspace, carriedEntries);
        }
        carriedEntries[workspaceKey] = carried;

        if (foundNotAffected) {
            return {
                desiredValue,
                vectorComponentsNotAffected,
                entriesCarried: vectorComponentsNotAffected.filter((ind) =>
                    carried.has(ind),
                ),
            };
        } else {
            return { desiredValue };
        }
    } else {
        // don't have a vector to merge desiredValue into
        // but desiredValue has undefined entries
        // desired expression could have undefined entries
        // fill in with \uff3f
        let desiredOperands = [];
        for (let val of desiredValue.tree.slice(1)) {
            if (isUnspecifiedComponent(val)) {
                desiredOperands.push("\uff3f");
            } else {
                desiredOperands.push(val);
            }
        }

        desiredValue = me.fromAst([desiredValue.tree[0], ...desiredOperands]);

        return { desiredValue };
    }
}

/**
 * Attempt to create a text representation of a latex expression by creating a math expression from that latex
 * and converting the math expression to a string.
 * If unsuccessful, just return the original latex.
 */
export function latexToText(latex: string) {
    let expression;
    try {
        expression = me.fromAst(latexToAst.convert(latex));
    } catch (e) {
        // The LaTeX is not something math-expressions can read. Hand it back
        // as it is: a reader gets more from the raw LaTeX than from nothing.
        // The fallback is silent, so a systematic failure of this kind looks
        // to an author like `text` simply returning LaTeX; if a whole class of
        // expressions lands here, the fix belongs where the LaTeX is produced.
        return latex;
    }

    return superSubscriptsToUnicode(expression.toString());
}

/**
 * Attempt to create a latex representation of a text expression by creating a math expression from that text
 * and converting the math expression to a latex.
 * If unsuccessful, just return the original text.
 */
export function textToLatex(text: string) {
    let expression;
    try {
        expression = me.fromAst(textToAst.convert(text));
    } catch (e) {
        // just return text if can't parse with math-expressions
        return text;
    }

    return expression.toLatex();
}

/**
 * Collapse repeated exponents or subscripts in a LaTeX string.
 *
 * Examples:
 * - x^{^{2}} -> x^{2}
 * - x_{_{5}} -> x_{5}
 * - x^{^{\frac{8}{3}}} -> x^{\frac{8}{3}}
 * - x^{^{^{2}}} -> x^{2} (handles multiple levels)
 *
 * Handles nested braces inside the inner script.
 */
function removeRepeatedSuperSubScripts(latex: string) {
    let newLatex = latex;

    const isWhitespace = (char: string) => /\s/.test(char);

    const findMatchingBrace = (text: string, openIndex: number) => {
        if (text[openIndex] !== "{") {
            return -1;
        }
        let depth = 0;
        for (let i = openIndex; i < text.length; i++) {
            if (text[i] === "{") {
                depth++;
            } else if (text[i] === "}") {
                depth--;
                if (depth === 0) {
                    return i;
                }
            }
        }
        return -1;
    };

    const removeRepScript = (scriptChar: "^" | "_") => {
        let changed = true;
        while (changed) {
            changed = false;
            let i = 0;
            while (i < newLatex.length) {
                if (newLatex[i] !== scriptChar) {
                    i++;
                    continue;
                }

                let j = i + 1;
                while (j < newLatex.length && isWhitespace(newLatex[j])) {
                    j++;
                }

                if (newLatex[j] !== "{") {
                    i++;
                    continue;
                }

                let outerOpen = j;
                let outerClose = findMatchingBrace(newLatex, outerOpen);
                if (outerClose === -1) {
                    i++;
                    continue;
                }

                let k = outerOpen + 1;
                while (k < outerClose && isWhitespace(newLatex[k])) {
                    k++;
                }

                if (newLatex[k] !== scriptChar) {
                    i = outerClose + 1;
                    continue;
                }

                let l = k + 1;
                while (l < outerClose && isWhitespace(newLatex[l])) {
                    l++;
                }

                if (newLatex[l] !== "{") {
                    i = outerClose + 1;
                    continue;
                }

                let innerOpen = l;
                let innerClose = findMatchingBrace(newLatex, innerOpen);
                if (innerClose === -1 || innerClose > outerClose) {
                    i = outerClose + 1;
                    continue;
                }

                let trailing = innerClose + 1;
                while (
                    trailing < outerClose &&
                    isWhitespace(newLatex[trailing])
                ) {
                    trailing++;
                }

                if (trailing !== outerClose) {
                    i = outerClose + 1;
                    continue;
                }

                let innerScript = newLatex.substring(innerOpen + 1, innerClose);
                newLatex =
                    newLatex.substring(0, i) +
                    `${scriptChar}{${innerScript}}` +
                    newLatex.substring(outerClose + 1);
                changed = true;
                i = i + 1 + innerScript.length + 2;
            }
        }
    };

    removeRepScript("^");
    removeRepScript("_");

    return newLatex;
}

/**
 * Remove the alignment markers from an aligned display. A marker is layout,
 * not part of the expression its row states, and the math parser cannot read
 * it. Both spellings go: a bare `&`, and `\amp` (one of Doenet's MathJax
 * macros) as a whole control sequence, so a longer name that starts the same
 * way is left alone.
 *
 * What is left alone is decided by scanning the string once, so a backslash
 * is only ever read as the escape for what follows it: `\&` is an ampersand
 * the author asked to print and stays, and the `\` of a `\\` row break is
 * spent on that break, so `\\&` opens the next row with a marker that goes
 * and `\\amp` is a row break followed by the letters `amp`.
 */
export function stripAlignmentMarkers(latex: string) {
    // The alternation is ordered so that a row break and an escaped ampersand
    // are matched whole, ahead of the markers; those two are put back, and
    // what is left of a match — a bare `&` or an `\amp` — is dropped.
    return latex.replace(/\\\\|\\&|\\amp(?![a-zA-Z])|&/g, (match) =>
        match === "\\\\" || match === "\\&" ? match : "",
    );
}

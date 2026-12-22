import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { DEFAULT_MATH_INPUT_FUNCTION_NAMES } from "@doenet/utils";
import {
    EditableMathField,
    type MathField,
} from "@doenet/ui-components/mathquill";
import "@doenet/ui-components/mathquill.css";
import me from "math-expressions";
import { BasicComponent } from "../types";
import { AnswerSubmitContext } from "./_input-credit";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { InputLabelProps, LabeledInput, ariaProps } from "./_labeled-input";
import { suffixedId } from "../utils";

type MathInputData = {
    props: {
        /** The expression the core holds, as text. */
        text: string;
        /** The expression the core holds, as LaTeX: what the field shows. */
        latex?: string;
    } & InputLabelProps;
};

/** The words MathQuill turns into their symbols as they are typed, as in
 * `DoenetViewer`. */
const AUTO_COMMANDS =
    "alpha beta gamma delta epsilon zeta eta mu nu xi omega rho sigma tau phi chi psi omega iota kappa lambda Gamma Delta Xi Omega Sigma Phi Psi Omega Lambda sqrt pi Pi theta Theta integral infinity forall exists";

/** The function names MathQuill sets upright. The cells core does not send
 * an input's own names yet (#2996), so every input has the default ones. */
const AUTO_OPERATOR_NAMES = DEFAULT_MATH_INPUT_FUNCTION_NAMES.join(" ");

/**
 * What was typed, as text the cells core parses: LaTeX parsed by
 * math-expressions and written as text. MathQuill's own text form keeps
 * LaTeX commands (`\alpha`), which the core's text parser refuses. LaTeX
 * that does not parse is sent as it is, and the core then keeps its value.
 *
 * A stopgap until the core parses an input's LaTeX itself with the input's
 * options (#3359); then the field sends what was typed.
 */
export function latexToText(latex: string): string {
    if (latex.trim() === "") {
        return "";
    }
    try {
        return me.fromLatex(latex).toString();
    } catch {
        return latex;
    }
}

/**
 * MathInput renders a MathQuill field for an expression. What is typed is
 * sent when the student commits it (on Enter or blur), and the field then
 * shows the expression the core holds.
 *
 * MathQuill edits LaTeX, but the cells core parses only text until a math
 * input takes LaTeX (#3359), so the field sends text (`latexToText`).
 */
export const MathInput: BasicComponent<MathInputData> = ({ node, htmlId }) => {
    const dispatch = useAppDispatch();
    const { text, latex, ...labelProps } = node.data.props;
    const fromCore = latex ?? text ?? "";
    const mathField = React.useRef<MathField | null>(null);
    // Read when Enter is pressed: MathQuill keeps the handlers it was
    // made with.
    const submit = React.useContext(AnswerSubmitContext);
    const submitRef = React.useRef(submit);
    submitRef.current = submit;
    // What the field held when the core's value last reached it, so a
    // commit that changed nothing sends nothing.
    const shown = React.useRef(fromCore);
    shown.current = fromCore;

    const commit = React.useCallback(() => {
        const field = mathField.current;
        if (!field || field.latex() === shown.current) {
            return;
        }
        const entered = field.latex();
        const action: Action = {
            component: "mathInput",
            componentIdx: node.data.id,
            actionName: "updateValue",
            args: { text: latexToText(entered) },
        };
        // An entry the core refuses (a math input bound to a slider, given
        // what the slider can't take, #3972) leaves the core's value as it
        // was, so nothing redraws the field: once the core has answered,
        // the field still holding the entry shows the core's value again.
        Promise.resolve(dispatch(coreActions.dispatchAction(action))).then(() =>
            setTimeout(() => {
                const now = mathField.current;
                if (
                    now &&
                    now.latex() === entered &&
                    entered !== shown.current
                ) {
                    now.latex(shown.current);
                }
            }, 0),
        );
    }, [dispatch, node.data.id]);

    if (text === undefined) {
        return null;
    }
    const aria = ariaProps(labelProps);
    // MathQuill's textarea is named by `aria-labelledby`, which
    // `EditableMathField` merges from these ids and its own mathspeak span's,
    // as in `DoenetViewer` (#2927): the label beside the field, else a
    // visually hidden copy of the short description. A label written apart
    // names it through `aria-label` until the core sends that label's id.
    const inputId = suffixedId(htmlId, "_input");
    const hasLabel = !!labelProps.label?.trim();
    const labelId = hasLabel ? suffixedId(htmlId, "-input-label") : undefined;
    const shortDescription = labelProps.shortDescription?.trim();
    const shortDescriptionId =
        !hasLabel && !labelProps.externalLabel?.trim() && shortDescription
            ? suffixedId(htmlId, "-short-description")
            : undefined;
    return (
        <LabeledInput
            className="math-input"
            htmlId={htmlId}
            labelProps={labelProps}
            server={text}
            labelFor={{ controlId: inputId, labelId }}
        >
            {shortDescriptionId && (
                <span id={shortDescriptionId} className="visually-hidden">
                    {shortDescription}
                </span>
            )}
            <EditableMathField
                latex={fromCore}
                config={{
                    autoCommands: AUTO_COMMANDS,
                    autoOperatorNames: AUTO_OPERATOR_NAMES,
                    handlers: {
                        enter: () => {
                            commit();
                            // Enter submits the answer it sits in.
                            submitRef.current?.();
                        },
                    },
                    substituteTextarea: () => {
                        const textarea = document.createElement("textarea");
                        // Its field, as `DoenetViewer` names it.
                        if (inputId) textarea.id = inputId;
                        // MathQuill sets these on the textarea it would make
                        // itself; phone keyboards would otherwise capitalize
                        // and autocorrect mathematics.
                        textarea.setAttribute("autocapitalize", "off");
                        textarea.setAttribute("autocomplete", "off");
                        textarea.setAttribute("autocorrect", "off");
                        textarea.spellcheck = false;
                        if (aria["aria-label"] && !shortDescriptionId) {
                            textarea.setAttribute(
                                "aria-label",
                                aria["aria-label"],
                            );
                        }
                        return textarea;
                    },
                }}
                aria-description={aria["aria-description"]}
                aria-details={undefined}
                labelIds={labelId ? [labelId] : undefined}
                shortDescriptionId={shortDescriptionId}
                onChange={undefined}
                mathquillDidMount={(field: MathField) => {
                    mathField.current = field;
                }}
                onBlur={commit}
            />
        </LabeledInput>
    );
};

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
import {
    AnswerSubmitContext,
    useInputValidationState,
    withValidationState,
} from "./_input-credit";
import { useT } from "../../i18n";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import {
    InputLabelProps,
    LabeledInput,
    ariaProps,
    inputLabelId,
} from "./_labeled-input";
import { useDescription } from "./_description";
// `DoenetViewer`'s own stylesheet for the field, so the two can't drift.
import "../../../../doenetml/src/Viewer/renderers/mathInput.css";
import { suffixedId, useElementId } from "../utils";
import { useElementHtmlId } from "./ref";
import {
    applyKeys,
    useSuppressSystemKeyboard,
    useVirtualKeyboard,
    useVirtualKeyboardFocus,
} from "../../viewer/virtual-keyboard";
import * as Ariakit from "@ariakit/react";
import {
    useInMathSlot,
    usePlacementDescription,
    useMathSlotEditing,
} from "./_math-slots";
import {
    MathInputPreviewPopover,
    useMathInputPreview,
    type MathInputPreviewState,
} from "./_math-input-preview";

/** The field's wrapper: the preview's anchor when it has one, else the
 * plain div `DoenetViewer` draws. */
function PreviewAnchor({
    preview,
    children,
    ...rest
}: React.PropsWithChildren<
    {
        preview: MathInputPreviewState | null;
    } & React.HTMLAttributes<HTMLDivElement>
>) {
    if (!preview) {
        return <div {...rest}>{children}</div>;
    }
    return (
        <Ariakit.PopoverAnchor store={preview.previewPopover} {...rest}>
            {children}
        </Ariakit.PopoverAnchor>
    );
}

type MathInputData = {
    props: {
        /** False for a fraction input's box: its fraction input says the
         * credit, and the box's description stays its part. */
        includeValidationStateInShortDescription?: boolean;
        /** The expression the core holds, as text. */
        text: string;
        /** The LaTeX last typed into it, as the field sent it; after an
         * entry, the core's LaTeX for the expression. */
        rawRendererValue?: string;
        /** The expression the core holds, as LaTeX: what the field shows. */
        latex?: string;
        /** Whether the field takes no entry (#3305). */
        disabled?: boolean;
        /** Its least width in px; `DoenetViewer`'s default is 50. */
        minWidth?: number;
        /** Whether a preview of the parsed expression shows beside the
         * field; the cells core does not send it yet (#2928). */
        showPreview?: boolean;
        /** The expression being typed, parsed, as LaTeX. */
        immediateValueLatex?: string;
        /** Why what is typed could not be parsed, for the preview; the
         * cells core does not send it yet (#2928). */
        errorMessageRawRenderer?: string | null;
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
 * sent when the student commits it (on Enter or blur). As in `DoenetViewer`,
 * the field keeps what was typed; it shows the core's expression when that
 * changes from elsewhere, or when the core refuses the entry.
 *
 * MathQuill edits LaTeX, but the cells core parses only text until a math
 * input takes LaTeX (#3359), so the field sends text (`latexToText`).
 *
 * The Doenet virtual keyboard types into the field while it has focus, as in
 * `DoenetViewer` (`../../viewer/virtual-keyboard`): moving focus into the
 * tray keeps the edit open, and on a touch device the device's own keyboard
 * stays down unless the reader closed the tray.
 */
export const MathInput: BasicComponent<MathInputData> = ({ node, htmlId }) => {
    const dispatch = useAppDispatch();
    const {
        text,
        latex,
        disabled = false,
        minWidth = 50,
        ...labelProps
    } = node.data.props;
    const fromCore = latex ?? text ?? "";
    const { descriptionId, description } = useDescription(
        node.data.props,
        htmlId,
    );
    const mathField = React.useRef<MathField | null>(null);
    const keyboard = useVirtualKeyboard();
    const suppressSystemKeyboard = useSuppressSystemKeyboard();
    // MathQuill's textarea, made once: its disabled state follows the
    // core's, as `DoenetViewer`'s.
    const textareaRef = React.useRef<HTMLTextAreaElement | null>(null);
    const disabledRef = React.useRef(disabled);
    disabledRef.current = disabled;
    React.useEffect(() => {
        if (textareaRef.current) {
            textareaRef.current.disabled = disabled;
        }
    }, [disabled]);
    // Read when Enter is pressed: MathQuill keeps the handlers it was
    // made with.
    const submit = React.useContext(AnswerSubmitContext);
    const submitRef = React.useRef(submit);
    submitRef.current = submit;
    // What the field shows, as `DoenetViewer`'s: what the student typed,
    // kept after they enter it, and the core's value only when that changes
    // from elsewhere (a bound source, a reset, a load). Rewriting the field
    // with the core's LaTeX for the student's own entry loses what they
    // typed, and brings the core's blanks (＿) into MathQuill as characters,
    // which the next entry would send back (`x * 2 x` grew a blank a round).
    const [fieldLatex, setFieldLatex] = React.useState(fromCore);
    // The LaTeX the field and the core last agreed on, so a commit that
    // changed nothing sends nothing.
    const agreed = React.useRef(fromCore);
    // While an entry is with the core: what was entered.
    const awaiting = React.useRef<{ entered: string } | null>(null);
    const lastFromCore = React.useRef(fromCore);
    // The LaTeX the core last had from the field, typed or entered, so a
    // change the field didn't type (the core's own value set into it) is
    // not sent back as a keystroke.
    const typedKnown = React.useRef(fromCore);
    // What the field has sent as typed since its last entry was answered.
    // The core's view follows the typing (its LaTeX is the expression being
    // typed), and its `rawRendererValue` is then what was sent: such a
    // change is the field's own typing coming back, not a value to show.
    const sentTyped = React.useRef(new Set<string>());
    const rawFromCore = node.data.props.rawRendererValue ?? "";
    const echoed = sentTyped.current.has(rawFromCore);
    // The core's raw value as of the latest render, which tells, once the
    // core has answered an entry, whether it took it (below).
    const lastRawFromCore = React.useRef(rawFromCore);
    lastRawFromCore.current = rawFromCore;
    React.useLayoutEffect(() => {
        if (fromCore === lastFromCore.current) return;
        lastFromCore.current = fromCore;
        if (echoed) return;
        if (awaiting.current) {
            // The core's answer to the student's entry: the field keeps it.
            awaiting.current = null;
            return;
        }
        agreed.current = fromCore;
        typedKnown.current = fromCore;
        sentTyped.current.clear();
        setFieldLatex(fromCore);
    }, [fromCore, echoed]);

    // A keystroke, as `DoenetViewer`'s: the LaTeX as typed goes to the
    // core (`updateRawValue`, #3359), which parses it as the input's
    // immediate value, so what depends on it (an answer's Check Work
    // button, a preview, `$mi.immediateValue`) follows the typing.
    const sendTyped = React.useCallback(
        (typed: string) => {
            if (typed === typedKnown.current) return;
            typedKnown.current = typed;
            sentTyped.current.add(typed);
            dispatch(
                coreActions.dispatchAction({
                    component: "mathInput",
                    componentIdx: node.data.id,
                    actionName: "updateRawValue",
                    args: { rawRendererValue: typed },
                }),
            );
        },
        [dispatch, node.data.id],
    );

    const commit = React.useCallback(() => {
        const field = mathField.current;
        if (!field || field.latex() === agreed.current) {
            return;
        }
        const entered = field.latex();
        agreed.current = entered;
        typedKnown.current = entered;
        setFieldLatex(entered);
        awaiting.current = { entered };
        const rawAtEntry = lastRawFromCore.current;
        const action: Action = {
            component: "mathInput",
            componentIdx: node.data.id,
            actionName: "updateValue",
            args: { text: latexToText(entered) },
        };
        // An entry the core refuses (a math input bound to a slider, given
        // what the slider can't take, #3972) leaves the core's value as it
        // was: once the core has answered, the field still holding the
        // entry shows the core's value again. An entry it takes, the core
        // writes back as its own LaTeX (its `rawRendererValue` becomes its
        // `latex`), and the field keeps what was typed; its `latex` may
        // not have changed at all, having followed the typing.
        Promise.resolve(dispatch(coreActions.dispatchAction(action))).then(() =>
            setTimeout(() => {
                const pending = awaiting.current;
                if (!pending || pending.entered !== entered) return;
                awaiting.current = null;
                // The core has answered the typing before it too.
                sentTyped.current.clear();
                const core = lastFromCore.current;
                const raw = lastRawFromCore.current;
                if (raw !== rawAtEntry && raw === core) {
                    // Taken: the field keeps the entry.
                    return;
                }
                agreed.current = core;
                typedKnown.current = core;
                setFieldLatex(core);
                const now = mathField.current;
                if (now && now.latex() === entered && entered !== core) {
                    now.latex(core);
                }
            }, 0),
        );
    }, [dispatch, node.data.id]);

    const pressEnter = React.useCallback(() => {
        commit();
        // Enter submits the answer it sits in.
        submitRef.current?.();
    }, [commit]);
    const pressEnterRef = React.useRef(pressEnter);
    pressEnterRef.current = pressEnter;

    // The keyboard's keys, typed into the field while it holds them.
    React.useEffect(
        () =>
            keyboard.subscribe((keys) => {
                const field = mathField.current;
                if (field) {
                    applyKeys(
                        keyboard,
                        field,
                        keys,
                        () => pressEnterRef.current(),
                        textareaRef.current,
                    );
                }
            }),
        [keyboard],
    );

    // `inputmode="none"` keeps the device's keyboard down while focus, the
    // caret and a physical keyboard still work (#1692).
    React.useEffect(() => {
        if (textareaRef.current) {
            textareaRef.current.inputMode = suppressSystemKeyboard
                ? "none"
                : "text";
        }
    }, [suppressSystemKeyboard]);
    const suppressRef = React.useRef(suppressSystemKeyboard);
    suppressRef.current = suppressSystemKeyboard;

    const getElement = React.useCallback(
        () => mathField.current?.el() ?? null,
        [],
    );
    // In an expression's slot (an `<m>` with this input in it), as
    // `DoenetViewer`'s: the expression is typeset in step while the field is
    // being edited, and told the field's new size as it is typed into.
    const inMathSlot = useInMathSlot();
    const slotEditing = useMathSlotEditing();

    // The edit ends where the virtual keyboard says it does: a blur that
    // hands focus to its tray doesn't end it, so the expression keeps up
    // while the student types on the tray, as `DoenetViewer`'s.
    const endEditing = React.useCallback(() => {
        slotEditing.setEditing(false);
        commit();
    }, [slotEditing, commit]);
    const focusHandlers = useVirtualKeyboardFocus(getElement, endEditing);

    // The preview of the parsed expression (`showPreview`), as
    // `DoenetViewer`'s: it follows what the field holds while focused.
    const [focused, setFocused] = React.useState(false);
    const [typedLatex, setTypedLatex] = React.useState(fromCore);
    const showPreview = Boolean(node.data.props.showPreview);
    // The preview's id: the htmlId, else this instance's own, which no
    // other instance on the page repeats.
    const previewId = useElementId(htmlId);
    const preview = useMathInputPreview({
        id: previewId,
        showPreview,
        rawRendererValue: typedLatex,
        immediateValueLatex: node.data.props.immediateValueLatex ?? fromCore,
        errorMessageRawRenderer:
            node.data.props.errorMessageRawRenderer ?? null,
        focused,
        // Beside the field is where the rest of the expression is, once the
        // field is in one, as `DoenetViewer`'s.
        placement: inMathSlot ? "top" : "right",
        onEscapeFromPreview: () => textareaRef.current?.focus(),
    });

    const state = useInputValidationState(labelProps.creditAchieved);
    const t = useT();
    // A `<label for>` written apart from it, as the element it is drawn
    // as: MathQuill's textarea names it after its own label, as
    // `DoenetViewer`'s (#2927).
    const externalLabelHtmlId = useElementHtmlId(
        labelProps.externalLabelElementId,
    );
    if (text === undefined) {
        return null;
    }
    const aria = ariaProps(labelProps);
    // What names its textarea, before MathQuill's own math description:
    // its own label, then a `<label for>` written apart from it.
    const labelIds = [
        labelProps.label?.trim() ? inputLabelId(htmlId) : undefined,
        externalLabelHtmlId ?? undefined,
    ].filter((id): id is string => !!id);
    // As `DoenetViewer`'s: an input with neither a label nor a `<label for>`
    // written apart is labelled by a visually hidden copy of its short
    // description, which its textarea's `aria-labelledby` names (#2927).
    // With no label, no `<label for>` and no short description of its own,
    // an input is described by where it is drawn, as `DoenetViewer`'s core
    // describes it: by the expression it is a gap in ("x = blank + 3"). (A
    // matrix input's boxes get "row r, column c" from the core.)
    const slotDescription = usePlacementDescription();
    // With the credit its answer shows appended, as `DoenetViewer`'s
    // ("What is x? (Correct)").
    const shortDescription = withValidationState(
        labelProps.shortDescription?.trim() ||
            (!labelProps.label?.trim() && !labelProps.externalLabel?.trim()
                ? slotDescription
                : undefined),
        node.data.props.includeValidationStateInShortDescription === false
            ? undefined
            : state,
        t,
    );
    const shortDescriptionId =
        !labelProps.label?.trim() &&
        !labelProps.externalLabel?.trim() &&
        shortDescription
            ? suffixedId(htmlId, "-short-description")
            : undefined;
    // The field's box, as `DoenetViewer`'s `mathInputStyle`, its border
    // colored by the credit its answer shows.
    const creditColor =
        state === "correct"
            ? "var(--mainGreen)"
            : state === "incorrect"
              ? "var(--mainRed)"
              : state === "partialcorrect"
                ? "var(--mainOrange)"
                : "var(--canvasText)";
    const fieldStyle: React.CSSProperties = {
        borderColor: creditColor,
        borderStyle: "solid",
        borderWidth: "2px",
        margin: "0px",
        boxShadow: "none",
        outlineOffset: "2px",
        outlineColor: creditColor,
        outlineWidth: "2px",
        backgroundColor: "var(--canvas)",
        minWidth: `${minWidth > 0 ? minWidth : 0}px`,
        // Disabled, as `DoenetViewer`'s: border and background one muted
        // color, and the field takes no pointer.
        ...(disabled
            ? {
                  borderColor: "var(--revealButtonSurface)",
                  backgroundColor: "var(--revealButtonSurface)",
                  pointerEvents: "none",
              }
            : {}),
    };
    return (
        <LabeledInput
            className="math-input"
            bare
            htmlId={htmlId}
            labelProps={labelProps}
            server={text}
            trailing={description}
        >
            {shortDescriptionId && (
                <span id={shortDescriptionId} className="visually-hidden">
                    {shortDescription}
                </span>
            )}
            <PreviewAnchor
                preview={showPreview ? preview : null}
                className="mathInputWrapper"
                style={{
                    cursor: disabled ? "not-allowed" : "allowed",
                    display: "block",
                }}
            >
                <EditableMathField
                    style={fieldStyle}
                    latex={fieldLatex}
                    config={{
                        autoCommands: AUTO_COMMANDS,
                        autoOperatorNames: AUTO_OPERATOR_NAMES,
                        handlers: {
                            enter: () => pressEnterRef.current(),
                        },
                        substituteTextarea: () => {
                            const textarea = document.createElement("textarea");
                            textareaRef.current = textarea;
                            textarea.disabled = disabledRef.current;
                            textarea.inputMode = suppressRef.current
                                ? "none"
                                : "text";
                            // Its field, as `DoenetViewer` names it.
                            const id = suffixedId(htmlId, "_input");
                            if (id) textarea.id = id;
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
                    aria-description={
                        // Labelled, it is described by its short description
                        // and the credit it shows, as `DoenetViewer`'s.
                        labelProps.label?.trim() ||
                        labelProps.externalLabel?.trim()
                            ? shortDescription
                            : aria["aria-description"]
                    }
                    aria-details={
                        [
                            descriptionId,
                            preview.isPreviewOpen
                                ? preview.previewId
                                : undefined,
                        ]
                            .filter(Boolean)
                            .join(" ") || undefined
                    }
                    labelIds={labelIds.length > 0 ? labelIds : undefined}
                    shortDescriptionId={shortDescriptionId}
                    onChange={(field: MathField) => {
                        // The field has already been redrawn at its new size.
                        slotEditing.resized();
                        if (showPreview) setTypedLatex(field.latex());
                        sendTyped(field.latex());
                    }}
                    mathquillDidMount={(field: MathField) => {
                        mathField.current = field;
                    }}
                    onFocus={(e: React.FocusEvent<HTMLElement>) => {
                        setFocused(true);
                        slotEditing.setEditing(true);
                        focusHandlers.onFocus(e);
                    }}
                    onBlur={(e: React.FocusEvent<HTMLElement>) => {
                        setFocused(false);
                        // Tabbing into the preview keeps it open.
                        const next = e.relatedTarget;
                        if (
                            next instanceof Node &&
                            preview.previewRef.current?.contains(next)
                        ) {
                            preview.setInteractingWithPreview(true);
                        }
                        focusHandlers.onBlur(e);
                    }}
                />
            </PreviewAnchor>
            <MathInputPreviewPopover
                preview={preview}
                showPreview={showPreview}
            />
        </LabeledInput>
    );
};

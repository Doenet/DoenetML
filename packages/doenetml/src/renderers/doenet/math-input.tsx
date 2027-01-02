import React from "react";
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
import { useContentT, useT } from "../../i18n";
import {
    InputLabelProps,
    LabeledInput,
    ariaProps,
    inputLabelId,
} from "./_labeled-input";
import { useDescription } from "./_description";
// `DoenetViewer`'s own stylesheet for the field, so the two can't drift.
import "@doenet/doenetml-editor/styles/renderers/mathInput.css";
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
    useShortDescriptionOrPlacement,
    useMathSlotEditing,
} from "./_math-slots";
import {
    MathInputPreviewPopover,
    useMathInputPreview,
    type MathInputPreviewState,
} from "./_math-input-preview";
import { useCoreAction } from "./_core-action";
import { asText } from "./_view-values";
import { OnBoardContext } from "./on-board";
import { movesOnly, useHeldFocus } from "./_held-focus";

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
        /** In pixels, or a multiple of the font size (`10em`). */
        minWidth?: number | string;
        /** Whether a preview of the parsed expression shows beside the
         * field; the cells core does not send it yet (#2928). */
        showPreview?: boolean;
        /** The expression being typed, parsed, as LaTeX. */
        immediateValueLatex?: string;
        /** Why what is typed could not be parsed, for the preview; the
         * cells core does not send it yet (#2928). */
        errorMessageRawRenderer?: string | null;
        /** The names it sets upright as functions, where the author
         * changed them. */
        effectiveFunctionNames?: string[];
    } & InputLabelProps;
};

/** The words MathQuill turns into their symbols as they are typed, as in
 * `DoenetViewer`. */
const AUTO_COMMANDS =
    "alpha beta gamma delta epsilon zeta eta mu nu xi omega rho sigma tau phi chi psi omega iota kappa lambda Gamma Delta Xi Omega Sigma Phi Psi Omega Lambda sqrt pi Pi theta Theta integral infinity forall exists";

/**
 * The names the field sets upright as functions, as `DoenetViewer`'s: the
 * input's own (`effectiveFunctionNames`, from `additionalFunctionNames`,
 * `removedFunctionNames` and `resetFunctionNames`), else the default ones.
 * MathQuill refuses an empty list, so none is a name no one can type (a
 * dash ends a run of letters), as `DoenetViewer` writes it.
 */
function autoOperatorNames(names: string[] | undefined): string {
    const list = names ?? DEFAULT_MATH_INPUT_FUNCTION_NAMES;
    return list.length > 0 ? list.join(" ") : "a-";
}

/**
 * What was typed, as text the cells core parses: LaTeX parsed by
 * math-expressions and written as text. MathQuill's own text form keeps
 * LaTeX commands (`\alpha`), which the core's text parser refuses. LaTeX
 * that does not parse is sent as it is, and the core then keeps its value.
 *
 * The field no longer enters text: the core parses an input's LaTeX
 * itself (#3359), and an entry is sent as typed (CORE-REQUESTS row 65).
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
 * MathQuill edits LaTeX, and the field sends it as typed, keystroke by
 * keystroke and on its entry; the cells core parses it with the input's
 * options (#3359), as `DoenetViewer`'s core does.
 *
 * The Doenet virtual keyboard types into the field while it has focus, as in
 * `DoenetViewer` (`../../viewer/virtual-keyboard`): moving focus into the
 * tray keeps the edit open, and on a touch device the device's own keyboard
 * stays down unless the reader closed the tray.
 */
export const MathInput: BasicComponent<MathInputData> = ({ node, htmlId }) => {
    const send = useCoreAction("mathInput", node.data.id);
    const {
        text,
        latex,
        disabled = false,
        minWidth = 50,
        ...labelProps
    } = node.data.props;
    const fromCore = latex ?? text ?? "";
    // What the core's view says the field holds, as `DoenetViewer`'s field
    // shows it: its `rawRendererValue`, the LaTeX as typed into it or into
    // any input sharing its state (`<mathInput extend="$mi"/>`), and the
    // value's LaTeX when the value changes from elsewhere; else the
    // value's LaTeX.
    const shownFromCore = node.data.props.rawRendererValue ?? fromCore;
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
    // Locked while it has the focus, it keeps it until the focus moves on
    // (#2577): its textarea then takes no key that would edit.
    const {
        held,
        nativelyDisabled,
        onFocus: holdFocus,
        onBlur: releaseFocus,
    } = useHeldFocus(disabled);
    const disabledRef = React.useRef(disabled);
    disabledRef.current = disabled;
    // Before the page is drawn, which is when a browser takes the focus.
    React.useLayoutEffect(() => {
        const textarea = textareaRef.current;
        if (!textarea) return;
        textarea.disabled = nativelyDisabled;
        textarea.readOnly = held;
        if (held) textarea.setAttribute("aria-disabled", "true");
        else textarea.removeAttribute("aria-disabled");
    }, [nativelyDisabled, held]);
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
    // It mounts with what the core's view says the field holds
    // (`rawRendererValue`): the entry as typed, which the core saves, so a
    // reload shows the field as the student typed it (CORE-REQUESTS row
    // 92, mathInput.box); else the value's LaTeX.
    const [mountedLatex] = React.useState(() => shownFromCore);
    const [fieldLatex, setFieldLatex] = React.useState(mountedLatex);
    // The LaTeX the field and the core last agreed on, so a commit that
    // changed nothing sends nothing.
    const agreed = React.useRef(mountedLatex);
    // While an entry is with the core: what was entered.
    const awaiting = React.useRef<{ entered: string } | null>(null);
    // The entry the core last answered (a new object each answer).
    const [answered, setAnswered] = React.useState<{
        entered: string;
    } | null>(null);
    const lastFromCore = React.useRef(shownFromCore);
    // The LaTeX the core last had from the field, typed or entered, so a
    // change the field didn't type (the core's own value set into it) is
    // not sent back as a keystroke.
    const typedKnown = React.useRef(mountedLatex);
    // Set while the field is being given the core's LaTeX (on mount, from
    // elsewhere, or as the core's answer), until the field has drawn it:
    // MathQuill writes it back in its own form (`x + 1` as `x+1`), and that
    // change is the core's value, not typing, so it is what the field and
    // the core agree on and isn't sent. A blur then commits nothing, as
    // `DoenetViewer`'s core ignores an entry that changes nothing (row 145).
    const showingCore = React.useRef(true);
    const fieldLatexNow = React.useRef(fieldLatex);
    fieldLatexNow.current = fieldLatex;
    // Gives the field the core's LaTeX. Marked only when the field's value
    // changes: one the same draws nothing, so nothing would clear the mark.
    const showCore = (core: string) => {
        if (fieldLatexNow.current !== core) showingCore.current = true;
        setFieldLatex(core);
    };
    // What the field has sent as typed since its last entry was answered.
    // The core's view follows the typing (its LaTeX is the expression being
    // typed), and its `rawRendererValue` is then what was sent: such a
    // change is the field's own typing coming back, not a value to show.
    const sentTyped = React.useRef(new Set<string>());
    const rawFromCore = node.data.props.rawRendererValue ?? "";
    const echoed = sentTyped.current.has(rawFromCore);
    React.useLayoutEffect(() => {
        if (shownFromCore === lastFromCore.current) return;
        lastFromCore.current = shownFromCore;
        if (echoed) return;
        // While an entry is with the core, its answer decides (below).
        if (awaiting.current) return;
        agreed.current = shownFromCore;
        typedKnown.current = shownFromCore;
        sentTyped.current.clear();
        showCore(shownFromCore);
        // `showCore` reads only refs and a state setter.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [shownFromCore, echoed]);
    // The field has drawn what it was given by now: its own effects, which
    // set MathQuill's LaTeX, run before this one.
    React.useEffect(() => {
        showingCore.current = false;
    }, [fieldLatex]);

    // A keystroke, as `DoenetViewer`'s: the LaTeX as typed goes to the
    // core (`updateRawValue`, #3359), which parses it as the input's
    // immediate value, so what depends on it (an answer's Check Work
    // button, a preview, `$mi.immediateValue`) follows the typing.
    const sendTyped = React.useCallback(
        (typed: string) => {
            if (typed === typedKnown.current) return;
            typedKnown.current = typed;
            sentTyped.current.add(typed);
            send("updateRawValue", { rawRendererValue: typed });
        },
        [send],
    );

    const commit = React.useCallback(() => {
        const field = mathField.current;
        if (!field || field.latex() === agreed.current) {
            return;
        }
        const entered = field.latex();
        // The entry goes to the core as the LaTeX typed (if the keystrokes
        // haven't sent it already), which the core reads with the JS rules
        // (`x2x` one symbol, as `DoenetViewer`; CORE-REQUESTS row 65), then
        // is entered: an `updateValue` with no text enters what was typed.
        sendTyped(entered);
        agreed.current = entered;
        typedKnown.current = entered;
        setFieldLatex(entered);
        awaiting.current = { entered };
        // An entry the core takes, its view keeps as typed (its
        // `rawRendererValue` is the entry, mathInput.box), and the field
        // keeps it. One it refuses (a math input bound to a slider, given
        // what the slider can't take, #3972) or changes (a number rounded)
        // leaves its own value's LaTeX there: once the core has answered,
        // the field shows the core's value.
        send("updateValue", {}).then(() => setAnswered({ entered }));
    }, [send, sendTyped]);

    // The core's answer to an entry, decided on the render after the
    // action settled, so the core's view of it is in the props: taken, the
    // field keeps the entry; refused or changed, it shows the core's value.
    React.useLayoutEffect(() => {
        const pending = awaiting.current;
        if (!answered || !pending || pending.entered !== answered.entered) {
            return;
        }
        const entered = pending.entered;
        awaiting.current = null;
        // The core has answered the typing before it too.
        sentTyped.current.clear();
        if (rawFromCore === entered) {
            // Taken: the field keeps the entry.
            return;
        }
        agreed.current = shownFromCore;
        typedKnown.current = shownFromCore;
        const now = mathField.current;
        if (now && now.latex() === entered && entered !== shownFromCore) {
            showingCore.current = true;
            now.latex(shownFromCore);
            showingCore.current = false;
        }
        showCore(shownFromCore);
        // Only an answer, not the props it reads, runs this.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [answered]);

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
                if (field && !disabledRef.current) {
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
        send("focusChanged", { focused: false });
    }, [slotEditing, commit, send]);
    const focusHandlers = useVirtualKeyboardFocus(getElement, endEditing);

    // The preview of the parsed expression (`showPreview`), as
    // `DoenetViewer`'s: it follows what the field holds while focused.
    const [focused, setFocused] = React.useState(false);
    const [typedLatex, setTypedLatex] = React.useState(mountedLatex);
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
    // Read by the field's textarea, made once.
    const dismissPreviewRef = React.useRef(preview.dismissPreview);
    dismissPreviewRef.current = preview.dismissPreview;

    const state = useInputValidationState(
        labelProps.creditAchieved,
        labelProps.answerJustSubmitted,
    );
    const t = useT();
    // A verdict is the document's word, as `DoenetViewer`'s (`tContent`).
    const tContent = useContentT();
    // A `<label for>` written apart from it, as the element it is drawn
    // as: MathQuill's textarea names it after its own label, as
    // `DoenetViewer`'s (#2927).
    const externalLabelHtmlId = useElementHtmlId(
        labelProps.externalLabelElementId,
    );
    // Whether it is drawn in a graph (its grip, below).
    const onBoard = React.useContext(OnBoardContext);
    if (text === undefined) {
        return null;
    }
    const aria = ariaProps(labelProps);
    // What names its textarea, before MathQuill's own math description:
    // its own label, then a `<label for>` written apart from it.
    const labelIds = [
        asText(labelProps.label)?.trim() ? inputLabelId(htmlId) : undefined,
        externalLabelHtmlId ?? undefined,
    ].filter((id): id is string => !!id);
    // As `DoenetViewer`'s: an input with neither a label nor a `<label for>`
    // written apart is labelled by a visually hidden copy of its short
    // description, which its textarea's `aria-labelledby` names (#2927).
    // With no label, no `<label for>` and no short description of its own,
    // an input is described by where it is drawn, as `DoenetViewer`'s core
    // describes it: by the expression it is a gap in ("x = blank + 3"). (A
    // matrix input's boxes get "row r, column c" from the core.)
    const ownOrPlacement = useShortDescriptionOrPlacement(labelProps);
    // With the credit its answer shows appended, as `DoenetViewer`'s
    // ("What is x? (Correct)").
    const shortDescription = withValidationState(
        ownOrPlacement,
        node.data.props.includeValidationStateInShortDescription === false
            ? undefined
            : state,
        tContent,
    );
    const shortDescriptionId =
        !asText(labelProps.label)?.trim() &&
        !asText(labelProps.externalLabel)?.trim() &&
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
        // The ring a reader finds the focused field by: MathQuill's own is the
        // shadow taken off above.
        ...(focused ? { outlineStyle: "solid" } : {}),
        backgroundColor: "var(--canvas)",
        minWidth:
            typeof minWidth === "string"
                ? minWidth
                : `${minWidth > 0 ? minWidth : 0}px`,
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
    // At its anchor in a graph, a draggable input with no label shows a
    // grip to take hold of beside its field, as `DoenetViewer`'s (a label
    // is the grab region where there is one).
    const placed = node.data.props as {
        numericalAnchor?: unknown;
        draggable?: boolean;
    };
    const grip =
        onBoard &&
        Array.isArray(placed.numericalAnchor) &&
        placed.draggable !== false &&
        !asText(labelProps.label)?.trim();
    const field = (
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
                    autoOperatorNames: autoOperatorNames(
                        node.data.props.effectiveFunctionNames,
                    ),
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
                        // Escape in the field closes its preview until
                        // the next edit, as `DoenetViewer`'s; focus
                        // stays in the field.
                        textarea.addEventListener("keydown", (e) => {
                            if (e.key === "Escape") {
                                dismissPreviewRef.current();
                            }
                        });
                        // Held, it edits nothing. These run before
                        // MathQuill's own, which come after on the same
                        // element.
                        for (const type of ["keydown", "cut", "paste"]) {
                            textarea.addEventListener(type, (e) => {
                                if (
                                    !disabledRef.current ||
                                    (e instanceof KeyboardEvent && movesOnly(e))
                                ) {
                                    return;
                                }
                                e.preventDefault();
                                e.stopImmediatePropagation();
                            });
                        }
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
                    asText(labelProps.label)?.trim() ||
                    asText(labelProps.externalLabel)?.trim()
                        ? shortDescription
                        : aria["aria-description"]
                }
                aria-details={
                    [
                        descriptionId,
                        preview.isPreviewOpen ? preview.previewId : undefined,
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
                    if (showingCore.current) {
                        agreed.current = field.latex();
                        typedKnown.current = field.latex();
                        return;
                    }
                    sendTyped(field.latex());
                }}
                mathquillDidMount={(field: MathField) => {
                    mathField.current = field;
                }}
                onFocus={(e: React.FocusEvent<HTMLElement>) => {
                    setFocused(true);
                    holdFocus();
                    slotEditing.setEditing(true);
                    send("focusChanged", { focused: true });
                    focusHandlers.onFocus(e);
                }}
                onBlur={(e: React.FocusEvent<HTMLElement>) => {
                    setFocused(false);
                    releaseFocus();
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
    );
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
            {grip ? (
                <span className="mathInputGraphWrapper">
                    <div
                        className="mathInputGraphHandle mathInputGraphGrip mathInputGraphDraggable"
                        aria-hidden="true"
                    >
                        ⠿
                    </div>
                    {field}
                </span>
            ) : (
                field
            )}
            <MathInputPreviewPopover
                preview={preview}
                showPreview={showPreview}
            />
        </LabeledInput>
    );
};

import React from "react";
import { BasicComponent } from "../types";
import {
    AnswerSubmitContext,
    useInputValidationState,
    withValidationState,
} from "./_input-credit";
import { useContentT, useT } from "../../i18n";
import { useDescription } from "./_description";
import {
    controlAriaProps,
    InputLabelProps,
    LabeledInput,
} from "./_labeled-input";
// `DoenetViewer`'s own stylesheet for the field, so the two can't drift.
import "@doenet/doenetml-editor/styles/renderers/textInput.css";
import { suffixedId } from "../utils";
import { useTypedText } from "./_typed-text";
import { OnBoardContext } from "./on-board";
import {
    useMathSlotEditing,
    useShortDescriptionOrPlacement,
} from "./_math-slots";
import { useCoreAction } from "./_core-action";
import { sizeToCss, type Size } from "./_size";
import { asText } from "./_view-values";
import { useHeldFocus } from "./_held-focus";

type TextInputData = {
    props: {
        immediateValue: string;
        /**
         * Whether to use a textarea instead of an input.
         */
        expanded: boolean;
        disabled?: boolean;
        /** False where its answer doesn't show or color its correctness:
         * then it wears no correctness class. */
        colorCorrectness?: boolean;
        /** Its width and an expanded one's height: pixels, or a percentage
         * (`isAbsolute` false). Absent, `DoenetViewer`'s defaults. */
        width?: Size;
        height?: Size;
    } & InputLabelProps;
};

/** A text field. Every keystroke is sent; Enter and blur commit it. */
export const TextInput: BasicComponent<TextInputData> = ({ node, htmlId }) => {
    const id = node.data.id;
    const send = useCoreAction("textInput", id);
    const {
        immediateValue: value,
        expanded: expandedProp,
        disabled = false,
        colorCorrectness = true,
        width: widthProp,
        height: heightProp,
        ...ownLabelProps
    } = node.data.props;
    // With no label, no `<label for>` and no short description of its own,
    // it is described by where it is drawn, as `DoenetViewer`'s core
    // describes it (Input.js `describeAsMathBlank`): in an expression, by
    // the expression it is a gap in ("x = blank + 3"), as a mathInput.
    const shortDescription = useShortDescriptionOrPlacement(ownLabelProps);
    const labelProps =
        shortDescription && !asText(ownLabelProps.shortDescription)?.trim()
            ? { ...ownLabelProps, shortDescription }
            : ownLabelProps;
    // On a graph, as JSXGraph draws it: one line, and a relative width,
    // with no column to be a share of, falls back to 100px
    // (`BOARD_INPUT_FALLBACK_WIDTH`).
    const onBoard = React.useContext(OnBoardContext);
    const expanded = expandedProp && !onBoard;
    const width =
        onBoard && widthProp?.isAbsolute !== true
            ? "100px"
            : (sizeToCss(widthProp) ?? (expanded ? "100%" : "100px"));
    const height = sizeToCss(heightProp) ?? "120px";
    // As `DoenetViewer`'s `expandedRelativeWidth`: only a relative width
    // needs the row stretched to the column to measure itself against.
    const stretch = expanded && widthProp?.isAbsolute !== true;
    const state = useInputValidationState(
        labelProps.creditAchieved,
        labelProps.answerJustSubmitted,
    );
    const t = useT();
    // A verdict is the document's word, as `DoenetViewer`'s (`tContent`).
    const tContent = useContentT();
    const { descriptionId, description } = useDescription(
        node.data.props,
        htmlId,
    );

    const sendTyped = React.useCallback(
        // Settles once the core's answer is in the store.
        (text: string) => send("updateImmediateValue", { text }),
        [send],
    );
    const [text, type] = useTypedText(value, sendTyped);
    const submit = React.useContext(AnswerSubmitContext);
    // In an `<m>`, the expression it is a gap in is told it is being
    // edited, and its new size once the field holds what was typed, so the
    // expression re-typesets in step, as `DoenetViewer`'s. No-ops outside.
    const slotEditing = useMathSlotEditing();
    const typedSinceDraw = React.useRef(false);
    React.useLayoutEffect(() => {
        if (typedSinceDraw.current) {
            typedSinceDraw.current = false;
            slotEditing.resized();
        }
    }, [text, slotEditing]);

    const updateValue = () => {
        send("updateValue");
        edited.current = false;
        committed.current = latestText.current;
    };
    // Whether a blur has anything to commit. DoenetViewer's renderer
    // commits on every blur, and its core ignores a commit that changes
    // nothing (`inputUpdateValue`), so an unchanged blur triggers no
    // `triggerWith` (CORE-REQUESTS row 145). Here the renderer skips it: a
    // blur commits only when the field was typed in since it was last
    // committed and its text differs from the text it had then. Until it
    // is typed in, the text it shows counts as committed, so a change the
    // core makes on its own is not committed again.
    const edited = React.useRef(false);
    const {
        held,
        nativelyDisabled,
        onFocus: holdFocus,
        onBlur: releaseFocus,
    } = useHeldFocus(disabled);
    const committed = React.useRef(text);
    const latestText = React.useRef(text);
    React.useLayoutEffect(() => {
        latestText.current = text;
        if (!edited.current) committed.current = text;
    }, [text]);

    // `DoenetViewer`'s classes.
    const className =
        "text-input" +
        (disabled ? " text-input-disabled" : "") +
        // Outside an answer, `DoenetViewer` colors correctness too, so the
        // field is `unvalidated` there; where its answer doesn't, none.
        (colorCorrectness ? ` text-input-${state ?? "unvalidated"}` : "");
    // The field's handlers, read through `handlers` below: stable, so a
    // render that changes nothing the field shows leaves it alone (`Field`).
    const latest = React.useRef<FieldHandlers>(null!);
    latest.current = {
        onChange: (e) => {
            if (disabled) return;
            typedSinceDraw.current = true;
            edited.current = true;
            latestText.current = e.target.value;
            type(e.target.value);
        },
        onFocus: () => {
            holdFocus();
            slotEditing.setEditing(true);
            send("focusChanged", { focused: true });
        },
        onBlur: () => {
            releaseFocus();
            slotEditing.setEditing(false);
            if (edited.current && latestText.current !== committed.current) {
                updateValue();
            } else {
                edited.current = false;
            }
            // After the value is entered, as `DoenetViewer`'s.
            send("focusChanged", { focused: false });
        },
        // As `DoenetViewer`'s, as Enter is pressed: in an expanded input,
        // before its line break is typed, so the value committed is the
        // text up to it.
        onKeyDown: (e) => {
            if (e.key === "Enter" && !disabled) {
                updateValue();
                // Enter submits the answer it sits in; the worker submits
                // nothing where what it holds was submitted already.
                if (!expanded) submit?.();
            }
        },
    };
    const handlers = React.useMemo<FieldHandlers>(
        () => ({
            onChange: (e) => latest.current.onChange(e),
            onFocus: () => latest.current.onFocus(),
            onBlur: () => latest.current.onBlur(),
            onKeyDown: (e) => latest.current.onKeyDown(e),
        }),
        [],
    );
    const style = React.useMemo(
        () =>
            expanded
                ? {
                      margin: "0px 4px 4px 4px",
                      color: "var(--canvasText)",
                      background: "var(--canvas)",
                      boxSizing: "border-box" as const,
                      width,
                      height,
                      maxWidth: "calc(100% - 8px)",
                  }
                : {
                      margin: "0px 4px 4px 4px",
                      color: "var(--canvasText)",
                      background: "var(--canvas)",
                      width,
                      height: "20px",
                  },
        [expanded, width, height],
    );

    return (
        <LabeledInput
            className="text-input"
            bare
            wrapTrailing
            stacked={expanded}
            stretch={stretch}
            htmlId={htmlId}
            labelProps={labelProps}
            server={value}
            trailing={description}
        >
            <Field
                expanded={expanded}
                id={suffixedId(htmlId, "_input")}
                value={text}
                disabled={nativelyDisabled}
                readOnly={held}
                aria-disabled={held ? true : undefined}
                className={className}
                // Its short description with the credit it shows appended,
                // where it colors correctness, as `DoenetViewer`'s
                // ("(Correct)").
                {...controlAriaProps(
                    htmlId,
                    colorCorrectness
                        ? {
                              ...labelProps,
                              shortDescription: withValidationState(
                                  labelProps.shortDescription,
                                  state,
                                  tContent,
                              ),
                          }
                        : labelProps,
                )}
                aria-details={descriptionId}
                style={style}
                {...handlers}
            />
        </LabeledInput>
    );
};

type FieldHandlers = {
    onChange: (
        e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>,
    ) => void;
    onFocus: () => void;
    onBlur: () => void;
    onKeyDown: (e: React.KeyboardEvent) => void;
};

type FieldProps = {
    expanded: boolean;
} & React.InputHTMLAttributes<HTMLInputElement> &
    React.TextareaHTMLAttributes<HTMLTextAreaElement>;

/**
 * The text field, drawn again only when a prop changes. React rewrites an
 * `<input>`'s `name` each time it updates the field's props, so the core's
 * answer to each keystroke, which draws the input again with the text
 * already in the field, otherwise changed the page a frame or two after
 * the keystroke for nothing.
 */
const Field = React.memo(function Field({ expanded, ...props }: FieldProps) {
    return expanded ? <textarea {...props} /> : <input {...props} />;
});

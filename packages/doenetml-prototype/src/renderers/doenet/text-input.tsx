import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import {
    AnswerSubmitContext,
    useInputValidationState,
    withValidationState,
} from "./_input-credit";
import { useT } from "../../i18n";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { useDescription } from "./_description";
import {
    controlAriaProps,
    InputLabelProps,
    LabeledInput,
} from "./_labeled-input";
// `DoenetViewer`'s own stylesheet for the field, so the two can't drift.
import "../../../../doenetml/src/Viewer/renderers/textInput.css";
import { suffixedId } from "../utils";
import { useTypedText } from "./_typed-text";
import { OnBoardContext } from "./on-board";
import { useMathSlotEditing, usePlacementDescription } from "./_math-slots";

/** Validation state for answer submissions */
export type ValidationState =
    "unvalidated" | "correct" | "incorrect" | "partialcorrect";

type TextInputData = {
    props: {
        immediateValue: string;
        /**
         * Whether to use a textarea instead of an input.
         */
        expanded: boolean;
        validationState: ValidationState;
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

type Size = { size: number; isAbsolute: boolean };

/** A size as CSS, as `DoenetViewer`'s `sizeToCSS`. */
function sizeToCSS(size: Size | undefined): string | undefined {
    if (!size || typeof size.size !== "number") return undefined;
    return `${size.size}${size.isAbsolute ? "px" : "%"}`;
}

/** A text field. Every keystroke is sent; Enter and blur commit it. */
export const TextInput: BasicComponent<TextInputData> = ({ node, htmlId }) => {
    const dispatch = useAppDispatch();
    const id = node.data.id;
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
    const placement = usePlacementDescription();
    const labelProps =
        placement &&
        !ownLabelProps.shortDescription?.trim() &&
        !ownLabelProps.label?.trim() &&
        !ownLabelProps.externalLabel?.trim() &&
        ownLabelProps.externalLabelElementId == null
            ? { ...ownLabelProps, shortDescription: placement }
            : ownLabelProps;
    // On a graph, as JSXGraph draws it: one line, and a relative width,
    // with no column to be a share of, falls back to 100px
    // (`BOARD_INPUT_FALLBACK_WIDTH`).
    const onBoard = React.useContext(OnBoardContext);
    const expanded = expandedProp && !onBoard;
    const width =
        onBoard && widthProp?.isAbsolute !== true
            ? "100px"
            : (sizeToCSS(widthProp) ?? (expanded ? "100%" : "100px"));
    const height = sizeToCSS(heightProp) ?? "120px";
    // As `DoenetViewer`'s `expandedRelativeWidth`: only a relative width
    // needs the row stretched to the column to measure itself against.
    const stretch = expanded && widthProp?.isAbsolute !== true;
    const state = useInputValidationState(labelProps.creditAchieved);
    const t = useT();
    const { descriptionId, description } = useDescription(
        node.data.props,
        htmlId,
    );

    const sendTyped = React.useCallback(
        (text: string) => {
            const action: Action = {
                component: "textInput",
                componentIdx: id,
                actionName: "updateImmediateValue",
                args: { text },
            };
            // Settles once the core's answer is in the store.
            return dispatch(coreActions.dispatchAction(action));
        },
        [dispatch, id],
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
        const action: Action = {
            component: "textInput",
            actionName: "updateValue",
            componentIdx: id,
        };
        dispatch(coreActions.dispatchAction(action));
    };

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
            typedSinceDraw.current = true;
            type(e.target.value);
        },
        onFocus: () => slotEditing.setEditing(true),
        onBlur: () => {
            slotEditing.setEditing(false);
            updateValue();
        },
        // As `DoenetViewer`'s, as Enter is pressed: in an expanded input,
        // before its line break is typed, so the value committed is the
        // text up to it.
        onKeyDown: (e) => {
            if (e.key === "Enter") {
                updateValue();
                // Enter submits the answer it sits in, unless it is checked.
                if (!expanded && (state ?? "unvalidated") === "unvalidated") {
                    submit?.();
                }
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
                disabled={disabled}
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
                                  t,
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

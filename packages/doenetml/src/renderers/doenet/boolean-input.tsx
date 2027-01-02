import React from "react";
import { useContentT } from "../../i18n";
import { BasicComponent } from "../types";
// Its toggle button's styles, `ToggleButton`'s, which a host page may not load.
import "@doenet/ui-components/style.css";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { controlAriaProps, InputLabelProps, ownLabel } from "./_labeled-input";
import { useDelegatedCheckWork } from "./_input-credit";
import { useDescription } from "./_description";
// `DoenetViewer`'s own stylesheet for the checkbox, so the two can't drift.
import "@doenet/doenetml-editor/styles/renderers/booleanInput.css";
import { suffixedId } from "../utils";
import { useCoreAction } from "./_core-action";
import { OnBoardContext } from "./on-board";
import { asText } from "./_view-values";

type BooleanInputData = {
    props: {
        asToggleButton: boolean;
        immediateValue: boolean;
        disabled?: boolean;
    } & InputLabelProps;
};

/** A toggle button: `ui-components`' `ToggleButton`, a checkbox in a label
 * drawn as a button, whose `disabled` it does not heed. A disabled one takes
 * nothing the reader enters, and is drawn so (INHERITANCE-1.4). */
function Toggle({
    id,
    checked,
    onToggle,
    disabled,
    ariaLabel,
    children,
}: React.PropsWithChildren<{
    id?: string;
    checked: boolean;
    onToggle: () => void;
    disabled: boolean;
    ariaLabel?: string;
}>) {
    return (
        <label
            className="doenet-toggle-button-label doenet-button action-button"
            style={
                disabled ? { opacity: 0.5, cursor: "not-allowed" } : undefined
            }
        >
            <input
                type="checkbox"
                className="doenet-toggle-button"
                id={id}
                checked={checked}
                disabled={disabled}
                onChange={onToggle}
                onKeyDown={(e) => {
                    // A button is pressed by Enter too.
                    if (e.key === "Enter") {
                        e.preventDefault();
                        onToggle();
                    }
                }}
                aria-label={ariaLabel}
            />
            {children}
        </label>
    );
}

/**
 * BooleanInput component renders a checkbox input for boolean values. 
 * 
 * Sample code
 * -----------
 * ```
   Some stuff <booleanInput><label>Hello there!</label></booleanInput> and more
  <booleanInput asToggleButton><label>Hello there!</label></booleanInput>
  <booleanInput labelPosition="start"><label>Hello there!</label></booleanInput>
  ```
 */
export const BooleanInput: BasicComponent<BooleanInputData> = ({
    node,
    htmlId,
}) => {
    const send = useCoreAction("booleanInput", node.data.id);
    const onServer = useAppSelector(renderingOnServerSelector);
    const tContent = useContentT();
    const checkWork = useDelegatedCheckWork(htmlId);
    const { descriptionId, description } = useDescription(
        node.data.props,
        htmlId,
    );
    const inputRef = React.useRef<HTMLInputElement>(null);
    const onBoard = React.useContext(OnBoardContext);
    const {
        immediateValue: fromCore,
        asToggleButton,
        disabled = false,
        ...labelProps
    } = node.data.props;
    // The value the reader toggled to, until the core has answered: the
    // checkbox is controlled, so showing the core's old value meanwhile
    // would uncheck it for a moment.
    const [pending, setPending] = React.useState<boolean | null>(null);
    const inFlight = React.useRef(0);
    const immediateValue = pending ?? fromCore;

    if (onServer) {
        return (
            <span className="boolean-input" id={htmlId}>
                {immediateValue
                    ? tContent("boolean-true", undefined, "true")
                    : tContent("boolean-false", undefined, "false")}
            </span>
        );
    }

    const toggle = () => {
        setPending(!immediateValue);
        inFlight.current += 1;
        send("updateBoolean", { boolean: !immediateValue })
            .catch((e) => console.warn("Boolean input action failed", e))
            .finally(() => {
                inFlight.current -= 1;
                if (inFlight.current === 0) {
                    setPending(null);
                }
            });
    };
    const onFocus = () => send("focusChanged", { focused: true });
    const onBlur = () => send("focusChanged", { focused: false });
    const inputId = suffixedId(htmlId, "_input");
    // As `DoenetViewer`'s `<label>` component draws it: the label element
    // the view sends, with its markup and the author's ids, else its text
    // in a span.
    const label = ownLabel(labelProps);
    const hasLabel = !!asText(labelProps.label)?.trim();
    const aria = controlAriaProps(htmlId, labelProps);
    const labelId = suffixedId(htmlId, "-label");

    // On a graph's board, a checkbox as `DoenetViewer` draws it there,
    // JSXGraph's: the checkbox itself, then its label.
    if (onBoard && !asToggleButton) {
        return (
            <span id={htmlId} style={{ display: "inline" }}>
                <input
                    ref={inputRef}
                    type="checkbox"
                    id={inputId}
                    checked={immediateValue}
                    disabled={disabled}
                    onChange={toggle}
                    onFocus={onFocus}
                    onBlur={onBlur}
                    aria-label={aria["aria-label"]}
                    aria-description={aria["aria-description"]}
                    aria-labelledby={hasLabel ? labelId : undefined}
                    aria-details={descriptionId}
                />
                <label id={labelId} htmlFor={inputId}>
                    {label}
                </label>
                {checkWork}
                {description}
            </span>
        );
    }

    // `DoenetViewer`'s markup (its `booleanInput.tsx`): a toggle button,
    // or a checkbox drawn by its `span.checkmark`, the real one hidden.
    let input: React.ReactNode;
    if (asToggleButton) {
        input = (
            <Toggle
                id={inputId}
                checked={immediateValue}
                onToggle={toggle}
                disabled={disabled}
                // None for an empty one, as `DoenetViewer`'s.
                ariaLabel={labelProps.shortDescription || undefined}
            >
                {label}
            </Toggle>
        );
    } else {
        input = (
            <span
                className={
                    "boolean-container" +
                    (disabled ? " boolean-container-disabled" : "")
                }
                style={{ display: "inline-block", verticalAlign: "baseline" }}
                onMouseDown={(e) => {
                    if (!(e.target instanceof HTMLInputElement)) {
                        e.preventDefault();
                    }
                }}
                onClick={(e) => {
                    if (disabled || e.target instanceof HTMLInputElement) {
                        return;
                    }
                    inputRef.current?.focus();
                    toggle();
                }}
                id={suffixedId(htmlId, "-container")}
            >
                <input
                    ref={inputRef}
                    type="checkbox"
                    id={inputId}
                    checked={immediateValue}
                    disabled={disabled}
                    onChange={toggle}
                    onFocus={onFocus}
                    onBlur={onBlur}
                    // Invisible and of no size, as `DoenetViewer`'s
                    // (booleanInput.css): the container's click toggles it.
                    aria-label={aria["aria-label"]}
                    aria-description={aria["aria-description"]}
                    aria-labelledby={hasLabel ? labelId : undefined}
                    aria-details={descriptionId}
                />
                <span
                    className={
                        "checkmark" + (disabled ? " checkmark-disabled" : "")
                    }
                    aria-hidden="true"
                ></span>
                <span aria-hidden="true">{"\u200b"}</span>
            </span>
        );
    }

    const start = labelProps.labelPosition === "start";
    const labelStyle: React.CSSProperties = start
        ? { paddingInlineEnd: "6px", marginInlineEnd: "-4px" }
        : !checkWork
          ? { paddingInlineStart: "4px", marginInlineStart: "-2px" }
          : { marginInlineStart: "2px" };
    const labelComponent =
        hasLabel && !asToggleButton ? (
            <label id={labelId} htmlFor={inputId} style={labelStyle}>
                {label}
            </label>
        ) : null;

    return (
        <span id={htmlId} style={{ display: "inline" }}>
            {start ? labelComponent : null}
            {input}
            {checkWork}
            {description}
            {start ? null : labelComponent}
        </span>
    );
};

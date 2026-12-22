import React from "react";
import Select, {
    components,
    type MultiValue,
    type MultiValueRemoveProps,
    type SingleValue,
} from "react-select";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";
import { Element } from "../element";
import { accessibleName, processLabelWithMath } from "./_labeled-input";
import { useDelegatedCheckWork, useInputCreditClass } from "./_input-credit";
// `DoenetViewer`'s own stylesheet for the choices, so the two can't drift.
import "../../../../doenetml/src/Viewer/renderers/choiceInput.css";
import { suffixedId } from "../utils";
import "./choice-input.css";
import { useT, type Translator } from "../../i18n";

type ChoiceInputData = {
    props: {
        shortDescription: string;
        /** The text of a `<label for>` written apart from it (#2927). */
        externalLabel?: string;
        label: string;
        labelHasLatex: boolean;
        /**
         * 1-based indices into the choiceOrder array indicating which choices
         * are currently selected.
         */
        selectedIndices: number[];
        selectMultiple: boolean;
        /**
         * 1-based indices into node.children giving the display order of choices.
         */
        choiceOrder: number[];
        /** Parallel to choiceOrder: whether each choice (in display order) is disabled. */
        choicesDisabled: boolean[];
        /** Parallel to choiceOrder: whether each choice (in display order) is hidden. */
        choicesHidden: boolean[];
        /** The credit it shows once its answer is submitted (ADR 0077). */
        creditAchieved?: number;
        /** A dropdown in a sentence rather than a block of choices. */
        inline?: boolean;
        /** Parallel to choiceOrder: each choice's text, which names its
         * option in the dropdown. */
        choiceTexts?: string[];
        /** What the dropdown shows while no choice is chosen. */
        placeHolder?: string;
        disabled?: boolean;
    };
};

/** An option of the inline dropdown: `label` is the choice's text, which
 * react-select announces and matches typing against (a string, #1613);
 * `content` the choice drawn. */
type Option = {
    value: number;
    label: string;
    content: React.ReactNode;
    isDisabled: boolean;
};

/** A chosen option's remove button, named by the choice's text (#3972):
 * react-select names it from what it draws, here the choice's content, an
 * element, which reads "Remove [object Object]". */
function MultiValueRemove(props: MultiValueRemoveProps<Option, boolean>) {
    const t = useT();
    return (
        <components.MultiValueRemove
            {...props}
            innerProps={{
                ...props.innerProps,
                "aria-label": t(
                    "choice-input-remove-choice",
                    { choice: String(props.data.label) },
                    `Remove ${props.data.label}`,
                ),
            }}
        />
    );
}

/** What a screen reader adds to an inline choice input's name for the
 * credit it shows, as `DoenetViewer`'s. */
const CREDIT_SUFFIX: Record<string, (t: Translator) => string> = {
    "input-credit-correct": (t) =>
        t("validation-correct", undefined, "(Correct)"),
    "input-credit-incorrect": (t) =>
        t("validation-incorrect", undefined, "(Incorrect)"),
    "input-credit-partial": (t) =>
        t("validation-partially-correct", undefined, "(Partially correct)"),
};

type OrderedChoice = {
    id: number;
    displayIdx: number;
    isDisabled: boolean;
    isSelected: boolean;
};

export const ChoiceInput: BasicComponent<ChoiceInputData> = ({
    node,
    htmlId,
    ancestors,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const dispatch = useAppDispatch();
    const componentId = node.data.id;
    const props = node.data.props;
    const creditClass = useInputCreditClass(props.creditAchieved);
    const checkWork = useDelegatedCheckWork(htmlId);

    // choiceOrder[i] is a 1-based index into node.children (original order).
    // Build the visible, ordered list of choices.
    const orderedChoices: OrderedChoice[] = [];
    for (
        let displayIdx = 0;
        displayIdx < props.choiceOrder.length;
        displayIdx++
    ) {
        if (props.choicesHidden[displayIdx]) {
            continue;
        }
        const child = node.children[props.choiceOrder[displayIdx] - 1];
        if (!child || typeof child === "string") {
            continue;
        }
        orderedChoices.push({
            id: child.id,
            displayIdx,
            isDisabled: !!props.disabled || !!props.choicesDisabled[displayIdx],
            // selectedIndices contains 1-based display positions
            isSelected: props.selectedIndices.includes(displayIdx + 1),
        });
    }

    function sendSelected(selectedIndices: number[]) {
        const action: Action = {
            component: "choiceInput",
            componentIdx: componentId,
            actionName: "updateSelectedIndices",
            args: { selectedIndices },
        };
        dispatch(coreActions.dispatchAction(action));
    }

    function handleChange(displayIdx: number, checked: boolean) {
        const oneBasedIdx = displayIdx + 1;
        let newSelectedIndices: number[];

        if (props.selectMultiple) {
            const current = [...props.selectedIndices];
            if (checked) {
                if (!current.includes(oneBasedIdx)) {
                    current.push(oneBasedIdx);
                    current.sort((a, b) => a - b);
                }
                newSelectedIndices = current;
            } else {
                newSelectedIndices = current.filter((i) => i !== oneBasedIdx);
            }
        } else {
            newSelectedIndices = [oneBasedIdx];
        }

        sendSelected(newSelectedIndices);
    }

    const inputType = props.selectMultiple ? "checkbox" : "radio";
    const displayLabel = processLabelWithMath(props.label, props.labelHasLatex);

    if (onServer) {
        const selectedIds = orderedChoices
            .filter((c) => c.isSelected)
            .map((c) => c.id);
        return (
            <span className="choice-input" id={htmlId}>
                {selectedIds.map((id) => (
                    <Element key={id} id={id} ancestors={ancestors} />
                ))}
            </span>
        );
    }

    if (props.inline) {
        return (
            <InlineChoiceInput
                htmlId={htmlId}
                options={orderedChoices.map((choice) => ({
                    value: choice.displayIdx + 1,
                    label: props.choiceTexts?.[choice.displayIdx] ?? "",
                    content: <Element id={choice.id} ancestors={ancestors} />,
                    isDisabled: choice.isDisabled,
                }))}
                selectedIndices={props.selectedIndices}
                selectMultiple={props.selectMultiple}
                placeHolder={props.placeHolder ?? ""}
                disabled={!!props.disabled}
                creditClass={creditClass}
                label={displayLabel}
                shortDescription={props.shortDescription}
                externalLabel={props.externalLabel}
                onSelect={sendSelected}
            />
        );
    }

    // `DoenetViewer`'s markup (its `choiceInput.tsx`): a fieldset holding
    // the label, a list of the choices, each a `label.radio-container` (or
    // `checkbox-container`) around the hidden control and its drawn mark,
    // and the check-work button its answer delegates to it.
    const kind = inputType === "radio" ? "radio" : "checkbox";
    const labelId = suffixedId(htmlId, "-label");
    const named = accessibleName({ ...props, label: "" });
    return (
        <fieldset
            id={htmlId}
            className={creditClass ? `choice-input ${creditClass}` : undefined}
            style={{
                margin: "16px 0px",
                padding: 0,
                border: "none",
                minInlineSize: 0,
            }}
            aria-labelledby={displayLabel ? labelId : undefined}
            aria-label={displayLabel ? undefined : named.name}
            aria-description={
                displayLabel
                    ? props.shortDescription?.trim() || undefined
                    : named.description
            }
        >
            {displayLabel ? (
                <div id={labelId} style={{ paddingInline: "2px" }}>
                    {displayLabel}
                </div>
            ) : null}
            <ul
                style={{
                    listStyleType: "none",
                    // The browser's list indent and flow, as in
                    // `DoenetViewer`, not the document's lists' (ul.css).
                    position: "static",
                    paddingInlineStart: "40px",
                    marginTop: displayLabel ? "10px" : "0px",
                    marginBottom: checkWork ? "10px" : "0px",
                }}
            >
                {orderedChoices.map((choice) => (
                    <li key={choice.id}>
                        <label
                            className={
                                `${kind}-container` +
                                (choice.isDisabled
                                    ? ` ${kind}-container-disabled`
                                    : "")
                            }
                            onClick={keepNestedControlsApart}
                        >
                            <input
                                className="choiceinput-control"
                                type={inputType}
                                id={suffixedId(
                                    htmlId,
                                    `_choice${choice.displayIdx + 1}_input`,
                                )}
                                name={
                                    inputType === "radio"
                                        ? `choice-input-${componentId}`
                                        : undefined
                                }
                                value={choice.displayIdx + 1}
                                checked={choice.isSelected}
                                disabled={choice.isDisabled}
                                onChange={(e) =>
                                    handleChange(
                                        choice.displayIdx,
                                        e.target.checked,
                                    )
                                }
                            />
                            <span
                                className={
                                    `${kind}-checkmark` +
                                    (choice.isDisabled
                                        ? ` ${kind}-checkmark-disabled`
                                        : "")
                                }
                            />
                            <span style={{ marginInlineStart: "2px" }}>
                                <Element id={choice.id} ancestors={ancestors} />
                            </span>
                        </label>
                    </li>
                ))}
            </ul>
            <span style={{ display: "inline-flex", alignItems: "start" }}>
                {checkWork}
            </span>
        </fieldset>
    );
};

/**
 * A click on a control inside a choice (an inline choice input in it, an
 * input, a button) is that control's, not the choice's (#3972): the label
 * would otherwise pass it on to its own radio or checkbox, choosing the
 * outer choice too.
 */
function keepNestedControlsApart(e: React.MouseEvent<HTMLLabelElement>) {
    const own = e.currentTarget.querySelector(":scope > input");
    const target = e.target as Element;
    if (target === own) return;
    const control = target.closest(
        "input, select, textarea, button, [contenteditable], [role=combobox], [role=listbox], [role=option], .choice-input-select, .mathInputWrapper, .boolean-container",
    );
    if (control && control !== own && e.currentTarget.contains(control)) {
        e.preventDefault();
    }
}

/**
 * An inline choice input, as `DoenetViewer`'s: a dropdown sized to its
 * widest choice, its choices drawn in it (math too), its placeholder shown
 * while none is chosen. Its border shows the credit of a just-submitted
 * answer, which a screen reader hears with its name.
 */
function InlineChoiceInput({
    htmlId,
    options,
    selectedIndices,
    selectMultiple,
    placeHolder,
    disabled,
    creditClass,
    label,
    shortDescription,
    externalLabel,
    onSelect,
}: {
    htmlId?: string;
    options: Option[];
    selectedIndices: number[];
    selectMultiple: boolean;
    placeHolder: string;
    disabled: boolean;
    creditClass?: string;
    label: React.ReactNode;
    shortDescription: string;
    externalLabel?: string;
    onSelect: (selectedIndices: number[]) => void;
}) {
    const inputId = suffixedId(htmlId, "_input");
    const labelId = suffixedId(htmlId, "_label");
    const t = useT();
    const suffix = creditClass ? CREDIT_SUFFIX[creditClass]?.(t) : undefined;
    // Its name without a label of its own: a `<label for>` written apart
    // from it, else its short description (#2927), with the credit shown.
    const named = accessibleName({
        label: "",
        shortDescription,
        externalLabel,
    });
    const base = named.name ?? "";
    const description = suffix ? (base ? base + " " : "") + suffix : base;
    // A selected choice now hidden has no option, so drops out.
    const value = selectedIndices
        .map((index) => options.find((option) => option.value === index))
        .filter((option): option is Option => option !== undefined);
    const className = [
        "choice-input-select",
        disabled ? "choice-input-select-disabled" : null,
        creditClass,
    ]
        .filter(Boolean)
        .join(" ");

    return (
        <span className="choice-input choice-input-inline" id={htmlId}>
            {label ? (
                <label id={labelId} htmlFor={inputId} className="input-label">
                    {label}
                </label>
            ) : null}
            <span className="choice-input-sizer">
                {/* Every choice, unseen, so the dropdown is as wide as the
                    widest. */}
                <span className="choice-input-ghost" aria-hidden={true}>
                    {options.map((option) => (
                        <span key={option.value}>{option.content}</span>
                    ))}
                </span>
                <Select<Option, boolean>
                    inputId={inputId}
                    className={className}
                    classNamePrefix="choice-input-select"
                    isMulti={selectMultiple}
                    options={options}
                    value={value}
                    getOptionLabel={(option) => option.label}
                    formatOptionLabel={(option) => option.content}
                    components={{ MultiValueRemove }}
                    placeholder={placeHolder}
                    isDisabled={disabled}
                    isOptionDisabled={(option) => option.isDisabled}
                    menuPlacement="auto"
                    aria-labelledby={label ? labelId : undefined}
                    aria-label={label ? undefined : description || undefined}
                    aria-description={
                        label ? description || undefined : named.description
                    }
                    onChange={(selected) => {
                        const chosen = Array.isArray(selected)
                            ? (selected as MultiValue<Option>)
                            : selected
                              ? [selected as NonNullable<SingleValue<Option>>]
                              : [];
                        onSelect(chosen.map((option) => option.value));
                    }}
                />
            </span>
        </span>
    );
}

import React from "react";
import Select, {
    components,
    type InputProps,
    type MenuProps,
    type MultiValue,
    type MultiValueRemoveProps,
    type OptionProps,
    type SingleValue,
    type StylesConfig,
} from "react-select";
import { BasicComponent } from "../types";
import { useAppSelector } from "../../state/hooks";
import {
    darkModeSelector,
    renderingOnServerSelector,
} from "../../state/redux-slices/global";
import { Element } from "../element";
import {
    accessibleName,
    ownLabel,
    processLabelWithMath,
} from "./_labeled-input";
import {
    useDelegatedCheckWork,
    useInputValidationState,
    withValidationState,
} from "./_input-credit";
// `DoenetViewer`'s own stylesheet for the choices, so the two can't drift.
import "@doenet/doenetml-editor/styles/renderers/choiceInput.css";
import { suffixedId, useElementId } from "../utils";
import { useDescription } from "./_description";
import { useElementHtmlId } from "./ref";
import { ChoiceOptionContext } from "../../utils/choice-option-context";
import { CANVAS_DARK_MODE_COLOR } from "@doenet/utils/style";
import { useContentT, useT, type Translator } from "../../i18n";
import {
    useInMathSlot,
    usePlacementDescription,
    useMathSlotEditing,
} from "./_math-slots";
import { useCoreAction } from "./_core-action";
import { useMathJaxOutOfTabOrder } from "@doenet/doenetml-editor/mathjax-tab-order.js";
import { asArray, asText } from "./_view-values";

type ChoiceInputData = {
    props: {
        shortDescription: string;
        /** Its own `<description>` (`useDescription`, #2927). */
        descriptionElementId?: number;
        /** The text of a `<label for>` written apart from it (#2927). */
        externalLabel?: string;
        /** The `<label for>` written apart from it, as an element. */
        externalLabelElementId?: number;
        label: string;
        labelHasLatex: boolean;
        /** Where its label sits, "start" or "end", as `DoenetViewer`'s. */
        labelPosition?: string;
        /**
         * 1-based indices into the choiceOrder array indicating which choices
         * are currently selected.
         */
        selectedIndices: number[];
        selectMultiple: boolean;
        /**
         * 1-based places of the choices, in display order. The hidden ones
         * are counted, though node.children does not hold them.
         */
        choiceOrder: number[];
        /** Parallel to choiceOrder: whether each choice (in display order) is disabled. */
        choicesDisabled: boolean[];
        /** Parallel to choiceOrder: whether each choice (in display order) is hidden. */
        choicesHidden: boolean[];
        /** The credit it shows once its answer is submitted (ADR 0077). */
        creditAchieved?: number;
        // Sent to one that names its answer with `forAnswer` (#3879).
        answerJustSubmitted?: boolean;
        /** Its answer's `colorCorrectness`: false, its border takes no
         * credit class, as `DoenetViewer`'s doesn't. */
        colorCorrectness?: boolean;
        /** A dropdown in a sentence rather than a block of choices. */
        inline?: boolean;
        /** Parallel to choiceOrder: each choice's text, which names its
         * option in the dropdown. */
        choiceTexts?: string[];
        /** What the dropdown shows while no choice is chosen. */
        placeHolder?: string;
        disabled?: boolean;
        /** Whether it leads a list item, drawn beside the item's number,
         * so without its top margin (the cells view does not send it yet). */
        renderInlineForListItem?: boolean;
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
/** An option of the inline dropdown, as `DoenetViewer`'s: its content out
 * of the pointer's way (MathJax would take the click), and, once selected,
 * in the option's text color for contrast with its dark background. */
function Option(props: OptionProps<Option, boolean>) {
    return (
        <components.Option {...props}>
            <ChoiceOptionContext.Provider value={!!props.isSelected}>
                <div style={{ pointerEvents: "none" }}>{props.children}</div>
            </ChoiceOptionContext.Provider>
        </components.Option>
    );
}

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
    const send = useCoreAction("choiceInput", node.data.id);
    const componentId = node.data.id;
    // Names its radio group: one of its own without an `htmlId`, so two
    // inputs' radios never join one group.
    const groupName = useElementId(htmlId);
    const props = node.data.props;
    const validationState = useInputValidationState(
        props.creditAchieved,
        props.answerJustSubmitted,
    );
    // The outline its credit draws (`_input-credit.css`), once its answer
    // was just submitted.
    const creditClass = CREDIT_CLASS[validationState ?? "unvalidated"];
    const checkWork = useDelegatedCheckWork(htmlId);
    const { descriptionId, description } = useDescription(props, htmlId);

    // Build the visible, ordered list of choices.
    const choiceOrder = asArray<number>(props.choiceOrder);
    const choicesHidden = asArray<boolean>(props.choicesHidden);
    const choicesDisabled = asArray<boolean>(props.choicesDisabled);
    const selectedIndices = asArray<number>(props.selectedIndices);
    const orderedChoices: OrderedChoice[] = [];
    for (let displayIdx = 0; displayIdx < choiceOrder.length; displayIdx++) {
        if (choicesHidden[displayIdx]) {
            continue;
        }
        // A hidden choice keeps its place but is not among the children.
        const place = choiceOrder[displayIdx];
        const hiddenBefore = choiceOrder.filter(
            (p, i) => p < place && choicesHidden[i],
        ).length;
        const child = node.children[place - 1 - hiddenBefore];
        if (!child || typeof child === "string") {
            continue;
        }
        orderedChoices.push({
            id: child.id,
            displayIdx,
            isDisabled: !!props.disabled || !!choicesDisabled[displayIdx],
            // selectedIndices contains 1-based display positions
            isSelected: selectedIndices.includes(displayIdx + 1),
        });
    }

    function sendSelected(selectedIndices: number[]) {
        send("updateSelectedIndices", { selectedIndices });
    }

    function handleChange(displayIdx: number, checked: boolean) {
        const oneBasedIdx = displayIdx + 1;
        let newSelectedIndices: number[];

        if (props.selectMultiple) {
            const current = [...selectedIndices];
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

    const sendFocused = (focused: boolean) => send("focusChanged", { focused });

    const inputType = props.selectMultiple ? "checkbox" : "radio";
    // Its `<label>`, with its markup, as in `DoenetViewer`.
    const displayLabel = ownLabel(props);
    // A `<label for>` written apart from it names it by its id, after its
    // own label, as `DoenetViewer`'s (`externalLabelRendererIds`).
    const externalLabelHtmlId = useElementHtmlId(props.externalLabelElementId);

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
                selectedIndices={selectedIndices}
                selectMultiple={props.selectMultiple}
                placeHolder={props.placeHolder ?? ""}
                disabled={!!props.disabled}
                validationState={validationState ?? "unvalidated"}
                colorCorrectness={props.colorCorrectness !== false}
                label={displayLabel}
                descriptionId={descriptionId}
                descriptionPopover={description}
                shortDescription={props.shortDescription}
                externalLabel={props.externalLabel}
                labelPosition={props.labelPosition}
                externalLabelHtmlId={externalLabelHtmlId}
                onSelect={sendSelected}
                onFocusChanged={sendFocused}
            />
        );
    }

    // `DoenetViewer`'s markup (its `choiceInput.tsx`): a fieldset holding
    // the label, a list of the choices, each a `label.radio-container` (or
    // `checkbox-container`) around the hidden control and its drawn mark,
    // and the check-work button its answer delegates to it.
    const kind = inputType === "radio" ? "radio" : "checkbox";
    const labelId = suffixedId(htmlId, "-label");
    // A group of choices: a `<label for>` is drawn as a span, which names
    // nothing natively, so its text names the fieldset.
    const named = accessibleName({ ...props, label: "" });
    const labelledBy = [displayLabel ? labelId : null, externalLabelHtmlId]
        .filter(Boolean)
        .join(" ");
    return (
        <fieldset
            id={htmlId}
            className={creditClass ? `choice-input ${creditClass}` : undefined}
            style={{
                // As `DoenetViewer`'s: no top margin when it leads a list
                // item, beside the item's number.
                margin: props.renderInlineForListItem
                    ? "0 0 16px 0"
                    : "16px 0px",
                padding: 0,
                border: "none",
                minInlineSize: 0,
            }}
            aria-labelledby={labelledBy || undefined}
            aria-label={labelledBy ? undefined : named.name}
            aria-description={
                labelledBy
                    ? asText(props.shortDescription)?.trim() || undefined
                    : named.description
            }
            aria-details={descriptionId}
            onFocus={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                    sendFocused(true);
                }
            }}
            onBlur={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                    sendFocused(false);
                }
            }}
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
                                // The input's own id names its group, as
                                // `DoenetViewer`'s (a checkbox's too).
                                name={groupName}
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
                {description}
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
        "input, select, textarea, button, [contenteditable], [role=combobox], [role=listbox], [role=option], .custom-select, .mathInputWrapper, .boolean-container",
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
/** The value's padding, as `DoenetViewer`'s inline choice input pads it. */
const VALUE_PADDING = "2px 0px 2px 6px";

/**
 * `MIN_MENU_HEIGHT` is react-select's default `minMenuHeight`: the shortest
 * a menu may be made to fit below the control before it opens above
 * instead. react-select places an open menu again whenever `minMenuHeight`
 * changes, so the inline choice input alternates it with
 * `MIN_MENU_HEIGHT_ALT`, no different in effect, to ask for that, as
 * `DoenetViewer`'s does; see `MenuThatRechecksPlacement`.
 */
const MIN_MENU_HEIGHT = 140;
const MIN_MENU_HEIGHT_ALT = 139.9;

/** Asks the inline choice input to have react-select place its open menu
 * again. */
const RecheckMenuPlacementContext = React.createContext<() => void>(() => {});

/**
 * The inline choice input's menu, as `DoenetViewer`'s. With
 * `menuPlacement="auto"`, react-select decides once, when the menu opens,
 * whether it fits below the control, from its height then. Choices with
 * math grow as they are typeset, so while the menu is open below the
 * control this watches its height and asks, each time it grows, for the
 * placement to be made again (#2298). A menu above the control grows
 * upward and is not watched: placing it again would move it back below.
 */
function MenuThatRechecksPlacement(props: MenuProps<Option, boolean>) {
    const recheckPlacement = React.useContext(RecheckMenuPlacementContext);
    const { innerRef, placement } = props;
    const [menuElement, setMenuElement] = React.useState<HTMLDivElement | null>(
        null,
    );
    // react-select measures the menu through `innerRef`, so it must still
    // be handed the element.
    const setMenuRef = React.useCallback(
        (element: HTMLDivElement | null) => {
            setMenuElement(element);
            if (typeof innerRef === "function") {
                innerRef(element);
            } else if (innerRef) {
                (
                    innerRef as React.MutableRefObject<HTMLDivElement | null>
                ).current = element;
            }
        },
        [innerRef],
    );
    React.useEffect(() => {
        if (
            !menuElement ||
            placement !== "bottom" ||
            typeof ResizeObserver === "undefined"
        ) {
            return;
        }
        let lastHeight = menuElement.getBoundingClientRect().height;
        const observer = new ResizeObserver(() => {
            const height = menuElement.getBoundingClientRect().height;
            if (height > lastHeight) {
                recheckPlacement();
            }
            lastHeight = height;
        });
        observer.observe(menuElement);
        return () => observer.disconnect();
    }, [menuElement, placement, recheckPlacement]);
    return <components.Menu {...props} innerRef={setMenuRef} />;
}

/** `DoenetViewer`'s react-select styles for an inline choice input. Its
 * menu is portaled to `document.body`, out of a viewer that may clip it,
 * as `DoenetViewer`'s is; there the theme's custom properties don't reach,
 * so its colors come from the document's dark mode, as `DoenetViewer`'s
 * do (they mirror `--canvas` and `--canvasText`). In dark mode the menu is
 * a surface *elevated* above the canvas: a lighter color and a border. */
const SELECT_STYLES = (
    disabled: boolean,
    dark: boolean,
): StylesConfig<Option, boolean> => ({
    control: (provided) => ({
        ...provided,
        background: dark ? CANVAS_DARK_MODE_COLOR : "#fff",
        color: dark ? "#fff" : "#000",
        minHeight: "0.8lh",
        pointerEvents: disabled ? "auto" : undefined,
        boxShadow: "none",
        border: "none",
    }),
    singleValue: (provided) => ({
        ...provided,
        color: dark ? "#fff" : "#000",
    }),
    valueContainer: (provided) => ({ ...provided, padding: VALUE_PADDING }),
    input: (provided) => ({
        ...provided,
        margin: "0px",
        color: dark ? "#fff" : "#000",
    }),
    indicatorSeparator: () => ({ display: "none" }),
    indicatorsContainer: (provided) => ({ ...provided, height: "0.8lh" }),
    dropdownIndicator: (provided) => ({ ...provided, padding: "2px" }),
    menu: (provided) => ({
        ...provided,
        backgroundColor: dark ? "#2a2a2a" : "#fff",
        border: dark ? "1px solid #555" : undefined,
    }),
    menuPortal: (provided) => ({
        ...provided,
        fontSize: "80%",
        zIndex: 9999,
    }),
    option: (provided, state) => ({
        ...provided,
        cursor: state.isDisabled ? "not-allowed" : "pointer",
        backgroundColor: state.isSelected
            ? "#0056b3" // a darker blue, for contrast with white
            : state.isFocused
              ? dark
                  ? "#3d3d3d"
                  : "#e9ecef"
              : dark
                ? "#2a2a2a"
                : "#fff",
        color: state.isSelected ? "#fff" : dark ? "#fff" : "#000",
        // As `DoenetViewer`'s: a selected option's content drops its style
        // colors, so its text stays white on the highlight (axe's
        // color-contrast, #2927).
        ...(state.isSelected ? { "& *": { color: "inherit !important" } } : {}),
    }),
});

/** The class a block choice input takes for the credit it shows. */
const CREDIT_CLASS: Record<string, string | undefined> = {
    correct: "input-credit-correct",
    partialcorrect: "input-credit-partial",
    incorrect: "input-credit-incorrect",
};

function InlineChoiceInput({
    htmlId,
    options,
    selectedIndices,
    selectMultiple,
    placeHolder,
    disabled,
    validationState,
    colorCorrectness,
    label,
    descriptionId,
    descriptionPopover,
    shortDescription,
    externalLabel,
    labelPosition,
    externalLabelHtmlId,
    onSelect,
    onFocusChanged,
}: {
    htmlId?: string;
    options: Option[];
    selectedIndices: number[];
    selectMultiple: boolean;
    placeHolder: string;
    disabled: boolean;
    validationState: ReturnType<typeof useInputValidationState> & string;
    colorCorrectness: boolean;
    label: React.ReactNode;
    descriptionId?: string;
    descriptionPopover?: React.ReactNode;
    shortDescription: string;
    externalLabel?: string;
    labelPosition?: string;
    /** The id of a `<label for>` written apart from it. */
    externalLabelHtmlId?: string | null;
    onSelect: (selectedIndices: number[]) => void;
    /** Focus enters the input, or leaves it for elsewhere. */
    onFocusChanged: (focused: boolean) => void;
}) {
    const darkMode = useAppSelector(darkModeSelector);
    // Flipped to have react-select place the open menu again; see
    // `MenuThatRechecksPlacement`. A request made while one is pending is
    // left to that one, which places the menu from its height then.
    const [altMinMenuHeight, setAltMinMenuHeight] = React.useState(false);
    const menuRecheckPending = React.useRef(false);
    const recheckMenuPlacement = React.useCallback(() => {
        if (!menuRecheckPending.current) {
            menuRecheckPending.current = true;
            setAltMinMenuHeight((alt) => !alt);
        }
    }, []);
    React.useLayoutEffect(() => {
        menuRecheckPending.current = false;
    }, [altMinMenuHeight]);
    // Its description named on react-select's input, as `DoenetViewer`'s.
    const selectComponents = React.useMemo(
        () => ({
            MultiValueRemove,
            Option,
            Menu: MenuThatRechecksPlacement,
            Input: (inputProps: InputProps<Option, boolean>) => (
                <components.Input
                    {...inputProps}
                    aria-details={descriptionId}
                />
            ),
        }),
        [descriptionId],
    );
    const inputId = suffixedId(htmlId, "_input");
    // `DoenetViewer`'s id for its label.
    const labelId = suffixedId(htmlId, "-label");
    const labelAtEnd = labelPosition === "end";
    const labelledBy = [label ? labelId : null, externalLabelHtmlId]
        .filter(Boolean)
        .join(" ");
    const t = useT();
    // A verdict is the document's word, as `DoenetViewer`'s (`tContent`).
    const tContent = useContentT();
    // Its name without a label of its own: a `<label for>` written apart
    // from it, else its short description (#2927), with the credit shown.
    // In an expression, one nothing else names is described by its place in
    // it ("x = blank"), as in `DoenetViewer`; undefined outside a slot.
    const placement = usePlacementDescription();
    const named = accessibleName({
        label: "",
        // A `<label for>` drawn as an element names it by its id instead.
        externalLabel: externalLabelHtmlId ? undefined : externalLabel,
        shortDescription:
            shortDescription || (!label && !externalLabel ? placement : ""),
    });
    const description = withValidationState(
        named.name,
        validationState,
        tContent,
    );
    // A selected choice now hidden has no option, so drops out.
    const value = selectedIndices
        .map((index) => options.find((option) => option.value === index))
        .filter((option): option is Option => option !== undefined);
    // `DoenetViewer`'s classes: its credit colors the border (choiceInput.css),
    // where its answer colors correctness.
    const className =
        "custom-select" +
        (disabled ? " custom-select-disabled" : "") +
        (colorCorrectness ? ` custom-select-${validationState}` : "");
    const checkWork = useDelegatedCheckWork(htmlId);
    // Written in an expression, it sits in a math slot, as in
    // `DoenetViewer`: its label is kept out of sight, as a visible label
    // among the symbols would read as part of the math, yet it still names
    // the control. While the reader uses it, the expression is typeset in
    // step with it. Outside a slot these are no-ops.
    const inMathSlot = useInMathSlot();
    const slotEditing = useMathSlotEditing();
    // Out of sight in a slot, its label's math is no tab stop, as in
    // `DoenetViewer` (its `useMathJaxOutOfTabOrder`): a keyboard user would
    // land on nothing they can see. The ref is attached only there.
    const slotLabelRef = React.useRef<HTMLLabelElement>(null);
    useMathJaxOutOfTabOrder(slotLabelRef);

    const labelComponent = label ? (
        <label
            ref={inMathSlot ? slotLabelRef : undefined}
            id={labelId}
            htmlFor={inputId}
            className={inMathSlot ? "visually-hidden" : undefined}
            style={
                inMathSlot
                    ? undefined
                    : labelAtEnd
                      ? { marginInlineStart: "4px" }
                      : { marginInlineEnd: "4px" }
            }
        >
            {label}
        </label>
    ) : null;

    // `DoenetViewer`'s markup: an inline span holding the label and a row of
    // the dropdown and the check-work button. The dropdown sits over every
    // choice, unseen, in one grid cell, so the widest choice sets its width.
    return (
        <span
            style={{ display: "inline" }}
            id={suffixedId(htmlId, "-container")}
            onFocus={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                    slotEditing.setEditing(true);
                    onFocusChanged(true);
                }
            }}
            onBlur={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                    slotEditing.setEditing(false);
                    onFocusChanged(false);
                }
            }}
        >
            {labelAtEnd ? null : labelComponent}
            <span
                style={{
                    display: "inline-flex",
                    alignItems: "flex-start",
                    verticalAlign: "baseline",
                }}
            >
                <div
                    style={{
                        display: "inline-grid",
                        gridTemplateColumns: "1fr",
                        alignItems: "center",
                        verticalAlign: "middle",
                        fontSize: "80%",
                    }}
                >
                    <div
                        style={{
                            gridArea: "1 / 1 / 2 / 2",
                            visibility: "hidden",
                            height: 0,
                            padding: VALUE_PADDING,
                            border: "1px solid transparent",
                            whiteSpace: "nowrap",
                            overflow: "hidden",
                        }}
                    >
                        {options.map((option) => (
                            <div
                                key={option.value}
                                style={{
                                    whiteSpace: "nowrap",
                                    padding: VALUE_PADDING,
                                }}
                            >
                                {option.content}
                                {/* Room for the dropdown's arrow. */}
                                <span
                                    style={{
                                        display: "inline-block",
                                        width: "30px",
                                    }}
                                ></span>
                            </div>
                        ))}
                    </div>
                    <div style={{ gridArea: "1 / 1 / 2 / 2", width: "100%" }}>
                        <RecheckMenuPlacementContext.Provider
                            value={recheckMenuPlacement}
                        >
                            <Select<Option, boolean>
                                id={htmlId}
                                inputId={inputId}
                                className={className}
                                styles={SELECT_STYLES(disabled, darkMode)}
                                isMulti={selectMultiple}
                                options={options}
                                value={value}
                                getOptionLabel={(option) => option.label}
                                formatOptionLabel={(option) => option.content}
                                components={selectComponents}
                                placeholder={placeHolder}
                                isDisabled={disabled}
                                isOptionDisabled={(option) => option.isDisabled}
                                menuPlacement="auto"
                                menuPortalTarget={
                                    typeof document === "undefined"
                                        ? undefined
                                        : document.body
                                }
                                minMenuHeight={
                                    altMinMenuHeight
                                        ? MIN_MENU_HEIGHT_ALT
                                        : MIN_MENU_HEIGHT
                                }
                                aria-labelledby={labelledBy || undefined}
                                aria-label={
                                    labelledBy
                                        ? undefined
                                        : description || undefined
                                }
                                aria-description={
                                    labelledBy
                                        ? description || undefined
                                        : named.description
                                }
                                onChange={(selected) => {
                                    const chosen = Array.isArray(selected)
                                        ? (selected as MultiValue<Option>)
                                        : selected
                                          ? [
                                                selected as NonNullable<
                                                    SingleValue<Option>
                                                >,
                                            ]
                                          : [];
                                    onSelect(
                                        chosen.map((option) => option.value),
                                    );
                                    // A new selection is a new width.
                                    slotEditing.resized();
                                }}
                            />
                        </RecheckMenuPlacementContext.Provider>
                    </div>
                </div>
                {checkWork}
                {descriptionPopover}
            </span>
            {labelAtEnd ? labelComponent : null}
        </span>
    );
}

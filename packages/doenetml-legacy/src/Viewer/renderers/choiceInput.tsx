import React, {
    createContext,
    useCallback,
    useContext,
    useEffect,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
} from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { MathJax } from "better-react-mathjax";
import Select, {
    components,
    MenuProps,
    MultiValue,
    OnChangeValue,
} from "react-select";
import { CANVAS_DARK_MODE_COLOR } from "@doenet/utils/style";
import { DocContext } from "../DocViewer";
import "@doenet/doenetml-editor/styles/renderers/choiceInput.css";
import {
    calculateValidationState,
    createCheckWorkComponent,
    wantsFullCheckWorkButton,
} from "./utils/checkWork";
import { DescriptionPopover } from "./utils/Description";
import { useRenderedLabel } from "./utils/inputLabel";
import { addValidationStateToShortDescription } from "./utils/validationState";
import { getBlockMarginWithOptionalTopSuppression } from "./utils/nonInlineMediaLayout";
import { useSubmitActionWithDelay } from "./utils/useSubmitActionWithDelay";
import { useContentT, useT } from "../../utils/i18n";
import { useInMathSlot, useMathSlotEditing } from "./utils/mathInputSlots";
import { useMathJaxOutOfTabOrder } from "./utils/useMathJaxOutOfTabOrder";
import { NoClickTargetContext } from "./utils/ClickTarget";

// type guard
const isMultiValue = <T,>(
    val: OnChangeValue<T, boolean>,
): val is MultiValue<T> => {
    return Array.isArray(val);
};

/**
 * An option of the inline (react-select) choice input.
 *
 * `label` must be a string, as in react-select's own option shape: react-select
 * interpolates it into the announcements it writes to its aria-live region and
 * matches typeahead input against it, so a React node there is announced as
 * "[object Object]" (#1613). `content` carries the rendered choice — which may
 * contain math, images, or styled text — and is what is actually drawn in the
 * menu and in the displayed value.
 *
 * The `getOptionLabel` and `formatOptionLabel` props of `<Select>` below wire
 * the two to react-select.
 */
type Option = {
    value: number;
    label: string;
    content: React.ReactNode;
    isDisabled: boolean;
};

/**
 * The ChoiceInputInlineContext provides information about two modifications needed in descendants
 * 1. isHidden: indicates that the content is being rendered invisibly to size the select input.
 *    It is used by the math renderer to turn off hideUntilTypeset, which would cause it to
 *    overwrite the invisible rendering and add tab stops to the invisible content.
 * 2. inOption: indicates that the content is being rendered inside a selected
 *    (highlighted) select option. Because a selected option uses a dark
 *    background, it is used to turn off color specifications so that the font
 *    color can be set to white for contrast. (With selectMultiple, more than
 *    one option can be selected at once.) Unselected options and the displayed
 *    value render with their own style colors.
 */
export const ChoiceInputInlineContext = createContext<{
    isHidden: boolean;
    inOption: boolean;
}>({ isHidden: false, inOption: false });

/**
 * `MIN_MENU_HEIGHT` is react-select's default `minMenuHeight`: the shortest a
 * menu may be made to fit below the control before it opens above instead.
 * react-select places an open menu again whenever `minMenuHeight` changes, so
 * the inline choice input alternates it with `MIN_MENU_HEIGHT_ALT`, a value
 * no different in effect, to ask for that; see `MenuThatRechecksPlacement`.
 */
const MIN_MENU_HEIGHT = 140;
const MIN_MENU_HEIGHT_ALT = 139.9;

/**
 * Asks the inline choice input to have react-select place its open menu again.
 */
const RecheckMenuPlacementContext = createContext<() => void>(() => {});

/**
 * The menu of the inline choice input.
 *
 * With `menuPlacement="auto"`, react-select decides once, when the menu opens,
 * whether it fits below the control or must open above it, from the menu's
 * height at that moment. Choices containing math are typeset only after the
 * menu has opened, and grow as they are, so a menu that fit below when it
 * opened can then run past the bottom of the page or frame (#2298).
 *
 * While the menu is open below the control, this watches its height, and each
 * time it grows, asks for the placement to be made again from its new height.
 * The menu then opens above the control instead, or is shortened to scroll
 * within the room below it, as it would have been had it opened at its full
 * height. A shortened menu scrolls rather than growing. A menu above the
 * control grows upward and is not watched: react-select measures the room
 * below from the menu's own top, so placing it again would move it back below.
 */
function MenuThatRechecksPlacement(props: MenuProps<Option, boolean>) {
    const recheckPlacement = useContext(RecheckMenuPlacementContext);
    const { innerRef, placement } = props;
    const [menuElement, setMenuElement] = useState<HTMLDivElement | null>(null);

    // react-select measures the menu through `innerRef`, so it must still be
    // handed the element.
    const setMenuRef = useCallback(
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

    useEffect(() => {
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

interface ChoiceInputSVs {
    [key: string]: any;
    hidden: boolean;
    disabled: boolean;
    inline: boolean;
    label: string;
    labelHasLatex: boolean;
    labelPosition: string;
    justSubmitted: boolean;
    forceFullCheckWorkButton: boolean;
    forceSmallCheckWorkButton: boolean;
    colorCorrectness: boolean;
    choiceChildIndices: any;
    choiceOrder: any;
    choiceTexts: string[];
    choicesDisabled: any;
    choicesHidden: any;
    descriptionChildInd: any;
    externalLabelRendererIds: any;
    immediateValue: any;
    placeHolder: any;
    renderInlineForListItem: boolean;
    selectedIndices: any;
}

export default React.memo(function ChoiceInput(props: UseDoenetRendererProps) {
    let { id, SVs, actions, children, ignoreUpdate, callAction } =
        useDoenetRenderer<ChoiceInputSVs>(props);
    const renderedLabel = useRenderedLabel({ SVs, children });

    const t = useT();

    // Flipped to have react-select place the open menu again; see
    // `MenuThatRechecksPlacement`. The menu can grow more than once before
    // the flip is rendered, so a request made while one is already pending is
    // left to that one, which places the menu from its height at render time.
    const [altMinMenuHeight, setAltMinMenuHeight] = useState(false);
    const menuRecheckPending = useRef(false);
    const recheckMenuPlacement = useCallback(() => {
        if (!menuRecheckPending.current) {
            menuRecheckPending.current = true;
            setAltMinMenuHeight((alt) => !alt);
        }
    }, []);
    useLayoutEffect(() => {
        menuRecheckPending.current = false;
    }, [altMinMenuHeight]);

    // The check-work button and the validation state announced on the input
    // both follow the document's language, not the reader's — see
    // `useContentT`.
    const tContent = useContentT();

    const { darkMode } = useContext(DocContext) || {};

    // Inside an expression there is no room for anything but the control
    // itself: a visible label drawn among the symbols would read as part of
    // the math. The expression names the control instead, through its short
    // description. Read here, with the other hooks, so it is read on every
    // render whether or not the control goes on to draw anything.
    const inMathSlot = useInMathSlot();

    // A label that is itself math is typeset by MathJax, which gives it a tab
    // stop. Inside a slot the label is out of sight, so that stop would land
    // on nothing a keyboard user can see; the ref is attached only there.
    const slotRootRef = useRef<HTMLSpanElement>(null);
    useMathJaxOutOfTabOrder(slotRootRef);

    // A select's width is fixed by its widest choice, so an expression around
    // it never has to make room for it; while the reader has it open the
    // expression is still re-typeset in step with any change in it. Outside a
    // slot this is a no-op.
    const slotEditing = useMathSlotEditing();

    // @ts-ignore
    ChoiceInput.baseStateVariable = "selectedIndices";

    const [rendererSelectedIndices, setRendererSelectedIndices] = useState<
        number[]
    >(SVs.selectedIndices);

    let selectedIndicesWhenSetState = useRef(null);

    if (
        !ignoreUpdate &&
        selectedIndicesWhenSetState.current !== SVs.selectedIndices
    ) {
        // console.log(`setting value to ${SVs.immediateValue}`)
        setRendererSelectedIndices(SVs.selectedIndices);
        selectedIndicesWhenSetState.current = SVs.selectedIndices;
    } else {
        selectedIndicesWhenSetState.current = null;
    }

    const validationState = calculateValidationState(SVs);
    const { isPending, submitActionWithPending } = useSubmitActionWithDelay({
        actionKey: "submitAnswer",
        actions,
        callAction,
        validationState,
        justSubmitted: SVs.justSubmitted,
    });

    function onFocusChanged(focused: boolean) {
        slotEditing.setEditing(focused);
        callAction({
            action: actions.focusChanged,
            args: { focused },
        });
    }

    function onChangeHandlerInline(newValue: OnChangeValue<Option, boolean>) {
        let newSelectedIndices: number[] = [];

        if (isMultiValue(newValue)) {
            newSelectedIndices = newValue.map((v) => Number(v.value));
        } else if (newValue) {
            newSelectedIndices = [Number(newValue.value)];
        }

        finishChangeHandler(newSelectedIndices);
    }

    function onChangeHandler(
        e: React.ChangeEvent<HTMLSelectElement | HTMLInputElement>,
    ) {
        let newSelectedIndices: number[] = [];

        if (SVs.inline) {
            if (e.target.value) {
                newSelectedIndices = Array.from(
                    (e as React.ChangeEvent<HTMLSelectElement>).target
                        .selectedOptions,
                    (option) => Number(option.value),
                );
            }
        } else {
            if (SVs.selectMultiple) {
                newSelectedIndices = [...rendererSelectedIndices];
                let index = Number(e.target.value);
                if ((e as React.ChangeEvent<HTMLInputElement>).target.checked) {
                    if (!newSelectedIndices.includes(index)) {
                        newSelectedIndices.push(index);
                        newSelectedIndices.sort((a, b) => a - b);
                    }
                } else {
                    let i = newSelectedIndices.indexOf(index);
                    if (i !== -1) {
                        newSelectedIndices.splice(i, 1);
                    }
                }
            } else {
                newSelectedIndices = [Number(e.target.value)];
            }
        }

        finishChangeHandler(newSelectedIndices);
    }

    function finishChangeHandler(newSelectedIndices: number[]) {
        if (
            rendererSelectedIndices.length !== newSelectedIndices.length ||
            rendererSelectedIndices.some((v, i) => v != newSelectedIndices[i])
        ) {
            setRendererSelectedIndices(newSelectedIndices);
            selectedIndicesWhenSetState.current = SVs.selectedIndices;

            callAction({
                action: actions.updateSelectedIndices,
                args: {
                    selectedIndices: newSelectedIndices,
                },
                baseVariableValue: newSelectedIndices,
            });
        }
    }

    // The description and the `useMemo` that depends on it are computed above
    // the `SVs.hidden` early return so that every hook runs on every render.
    //
    // Nothing reaches that state today: when `hidden` becomes true the worker
    // drops the component from its parent's rendered children (see
    // `returnActiveChildrenIndicesToRender` in the worker's `ChildMatcher`),
    // so React unmounts the instance instead of re-rendering it past the
    // return. But that is an invariant of the worker, not of this file, and
    // if a hidden instance ever were re-rendered, a hook below the return
    // would change the hook count and React would throw.
    const descriptionChild =
        SVs.descriptionChildInd !== -1 && children[SVs.descriptionChildInd];

    let descriptionId: string | undefined = undefined;
    let description: React.ReactNode | null = null;

    if (descriptionChild) {
        descriptionId = `${id}-description-content`;
        description = (
            <DescriptionPopover>
                <div id={descriptionId}>{descriptionChild}</div>
            </DescriptionPopover>
        );
    }

    const inlineSelectComponents = useMemo(
        () => ({
            // Disable pointer events on option content to keep MathJax from
            // interfering with option selection.
            Option: (props: any) => (
                <components.Option {...props}>
                    {/*
                     * `props.children` is the option's `content`, which
                     * react-select took from `formatOptionLabel`.
                     *
                     * Render it with its style colors, except for selected
                     * options, which are highlighted with a dark background.
                     * There, the text color is left to react-select (white) for
                     * contrast.
                     */}
                    <ChoiceInputInlineContext.Provider
                        value={{
                            isHidden: false,
                            inOption: !!props.isSelected,
                        }}
                    >
                        <div style={{ pointerEvents: "none" }}>
                            {props.children}
                        </div>
                    </ChoiceInputInlineContext.Provider>
                </components.Option>
            ),
            // With `selectMultiple`, each selected choice becomes a chip with a
            // remove button. react-select names that button
            // `Remove ${children}`, where `children` is the rendered choice
            // node — which stringifies to "[object Object]" (#1613). Name it
            // from the choice's text instead, in the reader's language: the
            // name is addressed to whoever is looking at the screen, so it
            // takes `useT` rather than `useContentT`.
            MultiValueRemove: (props: any) => (
                <components.MultiValueRemove
                    {...props}
                    innerProps={{
                        ...props.innerProps,
                        "aria-label": t(
                            "choice-input-remove-choice",
                            { choice: props.data.label },
                            `Remove ${props.data.label}`,
                        ),
                    }}
                />
            ),
            // Add aria-details to the internal input used by react-select.
            Input: (props: any) => (
                <components.Input {...props} aria-details={descriptionId} />
            ),
            Menu: MenuThatRechecksPlacement,
        }),
        [descriptionId, t],
    );

    if (SVs.hidden) {
        return null;
    }

    let disabled = SVs.disabled;

    let label: React.ReactNode = SVs.label;
    const hasLabel =
        typeof SVs.label === "string" ? SVs.label.trim() !== "" : !!SVs.label;
    const labelId = `${id}-label`;
    const inlineInputId = `${id}_input`;
    if (SVs.labelHasLatex) {
        label = (
            <MathJax hideUntilTypeset={"first"} inline dynamic>
                {label}
            </MathJax>
        );
    }
    if (renderedLabel) {
        label = renderedLabel;
    }

    let shortDescription = SVs.shortDescription || undefined;
    const externalLabelRendererIds = SVs.externalLabelRendererIds ?? [];
    const inlineLabelledByIds = [
        hasLabel ? labelId : null,
        ...externalLabelRendererIds,
    ]
        .filter(Boolean)
        .join(" ");

    // An inline choice input is a word-sized dropdown in a sentence; a
    // non-inline one is a block of choices with room beneath it.
    const fullCheckWork = wantsFullCheckWorkButton(SVs, !SVs.inline);

    const checkWorkComponent = createCheckWorkComponent(
        SVs,
        id,
        validationState,
        submitActionWithPending,
        fullCheckWork,
        isPending,
        tContent,
    );

    if (SVs.inline) {
        // since we color correctness for inline choiceInput,
        // modify shortDescription to include correctness state
        if (SVs.colorCorrectness) {
            shortDescription = addValidationStateToShortDescription(
                validationState,
                shortDescription,
                tContent,
            );
        }

        const choiceChildren = SVs.choiceChildIndices.map(
            (ind: number) => children[ind],
        );

        let choiceOptions = (SVs.choiceOrder as number[])
            .map((v) => choiceChildren[v - 1])
            .map(function (child, i) {
                if (SVs.choicesHidden[i]) {
                    return null;
                }
                return {
                    value: i + 1,
                    // `choiceTexts` is in displayed order, like `choicesHidden`
                    // and `choicesDisabled`, so it shares this index.
                    label: SVs.choiceTexts[i],
                    content: child,
                    isDisabled: !!SVs.choicesDisabled[i],
                };
            })
            .filter((opt) => opt !== null) as Option[];

        // `value` is assigned before the hidden choices are filtered out, so it
        // is an index into the full ordered list — which is also what
        // `selectedIndices` holds. Look the option up by that key rather than
        // by position in the filtered array, which a hidden choice shifts.
        function getOptionFromIndex(index: number) {
            return choiceOptions.find((opt) => opt.value === index);
        }

        const valuePadding = "2px 0px 2px 6px";

        let inputClasses = "custom-select";

        if (disabled) {
            inputClasses += " custom-select-disabled";
        }

        if (SVs.colorCorrectness) {
            inputClasses += ` custom-select-${validationState}`;
        }

        const menuPortalTarget =
            typeof document === "undefined" ? undefined : document.body;

        // The dropdown menu is portaled to document.body, which sits outside
        // the `data-theme` wrapper, so its CSS custom properties don't resolve
        // to the dark-mode values. Drive the colors from the doc-level dark mode
        // instead. (These mirror the `--canvas` / `--canvasText` palette.)
        const isDark = darkMode === "dark";
        const surfaceColor = isDark ? CANVAS_DARK_MODE_COLOR : "#fff";
        const onSurfaceColor = isDark ? "#fff" : "#000";
        // The dropdown is a floating surface: in dark mode it must read as
        // *elevated* above the canvas, so use a lighter surface plus a border
        // rather than the same color as the canvas (which would be invisible).
        const menuSurfaceColor = isDark ? "#2a2a2a" : "#fff";
        const focusedOptionColor = isDark ? "#3d3d3d" : "#e9ecef";
        const menuBorder = isDark ? "1px solid #555" : undefined;

        const customStyles = {
            control: (provided: any) => ({
                ...provided,
                background: surfaceColor,
                color: onSurfaceColor,
                minHeight: "0.8lh",
                pointerEvents: disabled ? "auto" : undefined,
                boxShadow: "none",
                border: "none",
            }),

            singleValue: (provided: any) => ({
                ...provided,
                color: onSurfaceColor,
            }),

            valueContainer: (provided: any) => ({
                ...provided,
                padding: valuePadding,
            }),

            input: (provided: any) => ({
                ...provided,
                margin: "0px",
                color: onSurfaceColor,
            }),
            indicatorSeparator: () => ({
                display: "none",
            }),
            indicatorsContainer: (provided: any) => ({
                ...provided,
                height: "0.8lh",
            }),
            dropdownIndicator: (provided: any) => ({
                ...provided,
                padding: "2px",
            }),
            menu: (provided: any) => ({
                ...provided,
                backgroundColor: menuSurfaceColor,
                border: menuBorder,
            }),
            option: (provided: any, state: any) => ({
                ...provided,
                cursor: state.isDisabled ? "not-allowed" : "pointer",
                backgroundColor: state.isSelected
                    ? "#0056b3" // Darker blue for better contrast
                    : state.isFocused
                      ? focusedOptionColor
                      : menuSurfaceColor,
                color: state.isSelected ? "#fff" : onSurfaceColor,
            }),
            menuPortal: (provided: any) => ({
                ...provided,
                fontSize: "80%",
                zIndex: 9999,
            }),
        };

        // The select is wrapped in a grid with an invisible ghost element
        // that has all options rendered. This allows the select to
        // dynamically size to fit the widest option.
        const selectWithDynamicWidth = (
            // 1. Grid wrapper: 'inline-grid' makes it shrink, '1fr' aligns the stack
            <div
                style={{
                    display: "inline-grid",
                    gridTemplateColumns: "1fr",
                    alignItems: "center",
                    verticalAlign: "middle",
                    fontSize: "80%",
                }}
            >
                {/* 2. Ghost Element: Invisible, but dictates the width */}
                <div
                    style={{
                        gridArea: "1 / 1 / 2 / 2", // row 1, col 1
                        visibility: "hidden",
                        height: 0,
                        padding: valuePadding,
                        border: "1px solid transparent",
                        whiteSpace: "nowrap", // Prevent wrapping
                        overflow: "hidden",
                    }}
                >
                    {/* Render all of the labels here so the browser calculates the width */}
                    <ChoiceInputInlineContext.Provider
                        value={{ isHidden: true, inOption: false }}
                    >
                        {choiceOptions.map((opt) => (
                            <div
                                key={opt.value}
                                style={{
                                    whiteSpace: "nowrap", // Force single line
                                    padding: valuePadding,
                                }}
                            >
                                {opt.content}

                                {/* Add buffer space for the Dropdown Arrow. */}
                                <span
                                    style={{
                                        display: "inline-block",
                                        width: "30px",
                                    }}
                                ></span>
                            </div>
                        ))}
                    </ChoiceInputInlineContext.Provider>
                </div>

                {/* 3. The Actual Select */}
                <div
                    style={{
                        gridArea: "1 / 1 / 2 / 2", // also row 1, col 1, so on top of ghost
                        width: "100%",
                    }}
                >
                    <ChoiceInputInlineContext.Provider
                        value={{ isHidden: false, inOption: false }}
                    >
                        <RecheckMenuPlacementContext.Provider
                            value={recheckMenuPlacement}
                        >
                            <Select
                                id={id}
                                inputId={inlineInputId}
                                isMulti={SVs.selectMultiple}
                                styles={customStyles}
                                options={choiceOptions}
                                components={inlineSelectComponents}
                                // `getOptionLabel` restates react-select's default,
                                // so that renaming `Option.label` becomes a type
                                // error here rather than a silently undefined
                                // accessible name.
                                getOptionLabel={(opt) => opt.label}
                                formatOptionLabel={(opt) => opt.content}
                                menuPortalTarget={menuPortalTarget}
                                menuPlacement="auto"
                                minMenuHeight={
                                    altMinMenuHeight
                                        ? MIN_MENU_HEIGHT_ALT
                                        : MIN_MENU_HEIGHT
                                }
                                className={inputClasses}
                                onChange={onChangeHandlerInline}
                                // A selected choice that is now hidden has no
                                // option to show, so it drops out of the value
                                // rather than displacing the others.
                                value={rendererSelectedIndices
                                    .map((ind) => getOptionFromIndex(ind))
                                    .filter((opt) => opt !== undefined)}
                                placeholder={SVs.placeHolder}
                                isDisabled={disabled}
                                isOptionDisabled={(opt) => !!opt.isDisabled}
                                aria-labelledby={
                                    inlineLabelledByIds || undefined
                                }
                                aria-label={
                                    !inlineLabelledByIds
                                        ? shortDescription
                                        : undefined
                                }
                                aria-description={
                                    inlineLabelledByIds
                                        ? shortDescription
                                        : undefined
                                }
                                // Note: aria-details added in CustomInput
                            />
                        </RecheckMenuPlacementContext.Provider>
                    </ChoiceInputInlineContext.Provider>
                </div>
            </div>
        );

        // Inside an expression the label is kept out of sight rather than
        // left out, so `aria-labelledby` names the control from it exactly as
        // it does elsewhere — a label that is itself math is then spoken as
        // MathJax reads it, not as its LaTeX.
        const labelComponent = hasLabel ? (
            <label
                id={labelId}
                htmlFor={inlineInputId}
                className={inMathSlot ? "visually-hidden" : undefined}
                style={
                    inMathSlot
                        ? undefined
                        : {
                              marginInlineEnd:
                                  SVs.labelPosition === "end"
                                      ? undefined
                                      : "4px",
                              marginInlineStart:
                                  SVs.labelPosition === "end"
                                      ? "4px"
                                      : undefined,
                          }
                }
            >
                {label}
            </label>
        ) : null;

        const inputRow = (
            <span
                style={{
                    display: "inline-flex",
                    alignItems: "flex-start",
                    // The input row flows as inline content (see the container
                    // comment). `vertical-align: baseline` aligns it with the
                    // text baseline of its line.
                    verticalAlign: "baseline",
                }}
            >
                {/* Every choice is shown inside the select, so none can be a click target. */}
                <NoClickTargetContext.Provider value={true}>
                    {selectWithDynamicWidth}
                </NoClickTargetContext.Provider>
                {checkWorkComponent}
                {description}
            </span>
        );

        return (
            <span
                ref={inMathSlot ? slotRootRef : undefined}
                // `display: inline` so the label and select flow with the
                // surrounding paragraph text and a wrapping label keeps the
                // select after its end rather than beside its first line
                // (#1245). See mathInput.tsx for the full rationale.
                style={{
                    display: "inline",
                }}
                id={id + "-container"}
                onFocus={(e) => {
                    if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                        onFocusChanged(true);
                    }
                }}
                onBlur={(e) => {
                    if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                        onFocusChanged(false);
                    }
                }}
            >
                {SVs.labelPosition === "end" ? (
                    <>
                        {inputRow}
                        {labelComponent}
                    </>
                ) : (
                    <>
                        {labelComponent}
                        {inputRow}
                    </>
                )}
            </span>
        );
    } else {
        // Non-inline choice input

        // Prevent the wrapping <label> from redirecting focus to the
        // radio/checkbox when the click originates from an interactive input
        // (e.g. a <mathInput> or <textInput>) inside the choice content.
        //
        // React uses root-level event delegation, so a bubble-phase onClick
        // fires after the native event has already passed through the <label>
        // (too late to cancel the label's activation behavior). Using
        // onClickCapture fires in the capture phase — before the native event
        // reaches <label> — so calling preventDefault() here marks the event
        // as cancelled before the label can redirect focus to the radio button.
        // The event still propagates down to the interactive element, which
        // receives focus normally.
        //
        // The selector covers:
        //   - any nested form control except choiceInput radio/checkbox
        //     controls, whose own click behavior should not be cancelled
        //   - <textarea>
        //   - <select> and <button>
        //   - [contenteditable]
        //   - .mathInputWrapper — MathQuill's visual spans are regular <span>
        //     elements; clicking them does not target a native form control, so
        //     the above selectors miss them. MathQuill focuses its internal
        //     textarea programmatically. Detecting the wrapper class is the
        //     reliable way to identify a mathInput click.
        //   - booleanInput containers
        //   - inline choiceInput controls rendered by react-select
        //
        function preventDefaultIfInput(e: React.MouseEvent) {
            const target = e.target as HTMLElement;
            const outerChoiceControl = e.currentTarget.querySelector(
                ":scope > input.choiceinput-control",
            );

            const interactiveTarget = target.closest(
                "input, textarea, select, button, [contenteditable], .mathInputWrapper, .boolean-container, .custom-select",
            );

            if (
                interactiveTarget &&
                interactiveTarget !== outerChoiceControl &&
                !interactiveTarget.classList.contains("choiceinput-control")
            ) {
                e.preventDefault();
            }
        }

        let inputKey = id;
        let listStyle = {
            listStyleType: "none",
            marginTop: hasLabel ? "10px" : "0px",
            marginBottom: checkWorkComponent ? "10px" : "0px",
        };

        const groupLabelledByIds = [
            hasLabel ? labelId : null,
            ...externalLabelRendererIds,
        ]
            .filter(Boolean)
            .join(" ");

        let keyBeginning = inputKey + "_choice";
        let inputType = "radio";
        if (SVs.selectMultiple) {
            inputType = "checkbox";
        }

        const choiceChildren = SVs.choiceChildIndices.map(
            (ind: number) => children[ind],
        );

        let choiceDoenetTags = (SVs.choiceOrder as number[])
            .map((v) => choiceChildren[v - 1])
            .map(function (child, i) {
                if (SVs.choicesHidden[i]) {
                    return null;
                }
                if (inputType == "radio") {
                    // selectMultiple="false"
                    let radioDisabled = disabled || SVs.choicesDisabled[i];
                    let containerClassName = "radio-container";
                    let radioClassName = "radio-checkmark";
                    if (radioDisabled) {
                        containerClassName += " radio-container-disabled";
                        radioClassName += " radio-checkmark-disabled";
                    }

                    return (
                        <li key={i}>
                            <label
                                className={containerClassName}
                                key={inputKey + "_choice" + (i + 1)}
                                onClickCapture={preventDefaultIfInput}
                            >
                                <input
                                    className="choiceinput-control"
                                    type="radio"
                                    id={keyBeginning + (i + 1) + "_input"}
                                    name={inputKey}
                                    value={i + 1}
                                    checked={rendererSelectedIndices.includes(
                                        i + 1,
                                    )}
                                    onChange={onChangeHandler}
                                    disabled={radioDisabled}
                                />
                                <span className={radioClassName} />
                                <span style={{ marginInlineStart: "2px" }}>
                                    <NoClickTargetContext.Provider value={true}>
                                        {child}
                                    </NoClickTargetContext.Provider>
                                </span>
                            </label>
                        </li>
                    );
                } else if (inputType == "checkbox") {
                    // selectMultiple="true"
                    let checkboxDisabled = disabled || SVs.choicesDisabled[i];
                    let containerClassName = "checkbox-container";
                    let checkboxClassName = "checkbox-checkmark";
                    if (checkboxDisabled) {
                        containerClassName += " checkbox-container-disabled";
                        checkboxClassName += " checkbox-checkmark-disabled";
                    }

                    return (
                        <li key={i}>
                            <label
                                className={containerClassName}
                                key={inputKey + "_choice" + (i + 1)}
                                onClickCapture={preventDefaultIfInput}
                            >
                                <input
                                    className="choiceinput-control"
                                    type="checkbox"
                                    id={keyBeginning + (i + 1) + "_input"}
                                    name={inputKey}
                                    value={i + 1}
                                    checked={rendererSelectedIndices.includes(
                                        i + 1,
                                    )}
                                    onChange={onChangeHandler}
                                    disabled={
                                        disabled || SVs.choicesDisabled[i]
                                    }
                                />
                                <span className={checkboxClassName} />
                                <span style={{ marginInlineStart: "2px" }}>
                                    <NoClickTargetContext.Provider value={true}>
                                        {child}
                                    </NoClickTargetContext.Provider>
                                </span>
                            </label>
                        </li>
                    );
                }
            });

        // A <div>, never a native <legend>. A <legend> gets special layout
        // treatment: anywhere this fieldset is what a real <li> draws first, the
        // browser aligns the <li>'s ::marker with the content AFTER the legend
        // (the first choice row) instead of with the legend text, and no CSS on
        // the fieldset undoes it (display: flex and grid were both tried).
        //
        // Unconditional on purpose. This used to fire only when the core told
        // the renderer that this input leads a list item, which meant the quirk
        // came back for every wrapper that does not forward that signal —
        // `<li><p>`, `<li><span>`, `<li><em>` all rendered the marker a full row
        // low. Deciding it here cannot be incomplete that way: an author can
        // nest a `<choiceInput>` in anything, so the only reliable rule is not
        // to depend on where it sits. The signal still decides margin
        // suppression below, where a gap it misses costs spacing rather than a
        // misplaced number.
        //
        // Nothing is lost by dropping the <legend>. Its one job is naming the
        // <fieldset>, which the aria-labelledby below does explicitly and takes
        // precedence over a <legend> anyway; `accessibility/basicTests.cy.js`
        // checks the accessible name resolves. The 2px matches the inline
        // padding every browser's UA stylesheet gives a <legend>, so the label
        // text lands exactly where the <legend> put it.
        const nonInlineLabelComponent = hasLabel ? (
            <div id={labelId} style={{ paddingInline: "2px" }}>
                {label}
            </div>
        ) : null;

        return (
            <fieldset
                id={inputKey}
                style={{
                    margin: getBlockMarginWithOptionalTopSuppression({
                        suppressTopMargin:
                            SVs.renderInlineForListItem && !SVs.inline,
                        top: 16,
                        bottom: 16,
                    }),
                    padding: 0,
                    border: "none",
                    minInlineSize: 0,
                }}
                aria-labelledby={groupLabelledByIds || undefined}
                aria-label={!groupLabelledByIds ? shortDescription : undefined}
                aria-description={
                    groupLabelledByIds ? shortDescription : undefined
                }
                aria-details={descriptionId}
                onFocus={(e) => {
                    if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                        onFocusChanged(true);
                    }
                }}
                onBlur={(e) => {
                    if (!e.currentTarget.contains(e.relatedTarget as Node)) {
                        onFocusChanged(false);
                    }
                }}
            >
                {nonInlineLabelComponent}
                <ul style={listStyle}>{choiceDoenetTags}</ul>
                <span style={{ display: "inline-flex", alignItems: "start" }}>
                    {checkWorkComponent}
                    {description}
                </span>
            </fieldset>
        );
    }
});

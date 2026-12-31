import React, { useContext, useEffect, useRef, useState } from "react";
import JXG from "jsxgraph";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { ToggleButton } from "@doenet/ui-components";
import "@doenet/doenetml-editor/styles/renderers/booleanInput.css";
import { MathJax } from "better-react-mathjax";
import { BoardContext } from "./graph";
import me from "math-expressions";
import { toNumberOrNaN } from "@doenet/utils";
import {
    getPositionFromAnchorByCoordinate,
    POINTER_DRAG_THRESHOLD,
} from "./utils/graph";
import { JXGEvent, JXGObject } from "./jsxgraph-distrib/types";
import {
    calculateValidationState,
    createCheckWorkComponent,
} from "./utils/checkWork";
import { DescriptionPopover } from "./utils/Description";
import { useRenderedLabel } from "./utils/inputLabel";
import { useSubmitActionWithDelay } from "./utils/useSubmitActionWithDelay";
import { useContentT } from "../../utils/i18n";

interface BooleanInputSVs {
    [key: string]: any;
    hidden: boolean;
    disabled: boolean;
    value: boolean;
    asToggleButton: boolean;
    label: string;
    labelHasLatex: boolean;
    labelPosition?: string;
    fixed: boolean;
    fixLocation: boolean;
    draggable: boolean;
    anchor: any;
    positionFromAnchor: any;
    forceFullCheckWorkButton: boolean;
    justSubmitted: boolean;
    shortDescription?: string;
}

export default React.memo(function BooleanInput(props: UseDoenetRendererProps) {
    let { id, SVs, children, actions, ignoreUpdate, callAction } =
        useDoenetRenderer<BooleanInputSVs>(props);
    const renderedLabel = useRenderedLabel({
        SVs,
        children,
        inheritTextColor: SVs.asToggleButton,
    });

    // The check-work button follows the document's language, not the
    // reader's — see `useContentT`.
    const tContent = useContentT();

    // @ts-ignore
    BooleanInput.baseStateVariable = "value";
    // @ts-ignore
    BooleanInput.ignoreActionsWithoutCore = (actionName) =>
        actionName === "moveInput";

    const [rendererValue, setRendererValue] = useState(SVs.value);

    // add ref, because event handler called from jsxgraph doesn't get new value
    let rendererValueRef = useRef<boolean | null>(null);
    rendererValueRef.current = rendererValue;

    let valueWhenSetState = useRef<boolean | null>(null);

    let inputJXG = useRef<JXGObject | null>(null);
    let anchorPointJXG = useRef<JXGObject | null>(null);
    let anchorRel = useRef<[string, string] | null>(null);

    const board = useContext(BoardContext);

    let pointerAtDown = useRef<[number, number] | null>(null);
    let pointAtDown = useRef<[number, number, number] | null>(null);
    let dragged = useRef(false);

    let calculatedX = useRef<number | null>(null);
    let calculatedY = useRef<number | null>(null);

    let lastPositionFromCore = useRef<[number, number] | null>(null);
    let previousPositionFromAnchor = useRef(null);

    let fixed = useRef(false);
    let fixLocation = useRef(false);
    let inputRef = useRef<HTMLInputElement>(null);

    fixed.current = SVs.fixed;
    fixLocation.current = !SVs.draggable || SVs.fixLocation || SVs.fixed;

    useEffect(() => {
        //On unmount
        return () => {
            if (inputJXG.current !== null) {
                deleteInputJXG();
            }
        };
    }, []);

    if (!ignoreUpdate && valueWhenSetState.current !== SVs.value) {
        // console.log(`setting value to ${SVs.value}`)
        setRendererValue(SVs.value);
        valueWhenSetState.current = SVs.value;
    } else {
        valueWhenSetState.current = null;
    }

    function onChangeHandler() {
        let newValue = !rendererValueRef.current;

        setRendererValue(newValue);
        valueWhenSetState.current = SVs.value;

        callAction({
            action: actions.updateBoolean,
            args: {
                boolean: newValue,
            },
            baseVariableValue: newValue,
        });
    }

    function onFocusChanged(focused: boolean) {
        callAction({
            action: actions.focusChanged,
            args: { focused },
        });
    }

    function createInputJXG() {
        if (board === null) {
            return null;
        }

        let jsxInputAttributes: Record<string, any> = {
            visible: !SVs.hidden,
            fixed: fixed.current,
            disabled: SVs.disabled,
            checked: rendererValue,
            useMathJax: SVs.labelHasLatex,
            strokeColor: "var(--canvasText)",
            highlightStrokeColor: "var(--canvasText)",
            highlight: !fixLocation.current,
            parse: false,
        };

        let newAnchorPointJXG: JXGObject;

        try {
            let anchor = me.fromAst(SVs.anchor);
            let anchorCoords = [
                anchor.get_component(0).evaluate_to_constant(),
                anchor.get_component(1).evaluate_to_constant(),
            ];

            if (!Number.isFinite(anchorCoords[0])) {
                anchorCoords[0] = 0;
                jsxInputAttributes["visible"] = false;
            }
            if (!Number.isFinite(anchorCoords[1])) {
                anchorCoords[1] = 0;
                jsxInputAttributes["visible"] = false;
            }

            newAnchorPointJXG = board.create("point", anchorCoords, {
                visible: false,
            });
        } catch (e) {
            jsxInputAttributes["visible"] = false;
            newAnchorPointJXG = board.create("point", [0, 0], {
                visible: false,
            });
            return;
        }

        jsxInputAttributes.anchor = newAnchorPointJXG;

        let { anchorx, anchory } = getPositionFromAnchorByCoordinate(
            SVs.positionFromAnchor,
        );
        jsxInputAttributes.anchorx = anchorx;
        jsxInputAttributes.anchory = anchory;
        anchorRel.current = [anchorx, anchory];

        let newInputJXG = board.create(
            "checkbox",
            [0, 0, SVs.label],
            jsxInputAttributes,
        );
        newInputJXG.rendNodeCheckbox.addEventListener(
            "change",
            onChangeHandler,
        );

        newInputJXG.isDraggable = !fixLocation.current;

        newInputJXG.on("down", function (e: JXGEvent) {
            (document.activeElement as HTMLElement | null)?.blur();

            pointerAtDown.current = [e.x, e.y];
            pointAtDown.current = [
                ...(newAnchorPointJXG.coords.scrCoords as [
                    number,
                    number,
                    number,
                ]),
            ];
            dragged.current = false;
        });

        newInputJXG.on("hit", function (e: JXGEvent) {
            dragged.current = false;
        });

        newInputJXG.on("up", function (e: JXGEvent) {
            if (dragged.current) {
                callAction({
                    action: actions.moveInput,
                    args: {
                        x: calculatedX.current,
                        y: calculatedY.current,
                    },
                });
                dragged.current = false;
            }
        });

        newInputJXG.on("keyfocusout", function (e: JXGEvent) {
            if (dragged.current) {
                callAction({
                    action: actions.moveInput,
                    args: {
                        x: calculatedX.current,
                        y: calculatedY.current,
                    },
                });
                dragged.current = false;
            }
        });

        newInputJXG.on("drag", function (e: JXGEvent) {
            let viaPointer = e.type === "pointermove";

            //Protect against very small unintended drags
            if (
                !viaPointer ||
                Math.abs(e.x - pointerAtDown.current![0]) >
                    POINTER_DRAG_THRESHOLD ||
                Math.abs(e.y - pointerAtDown.current![1]) >
                    POINTER_DRAG_THRESHOLD
            ) {
                dragged.current = true;
            }

            let [xMin, yMax, xMax, yMin] = board.getBoundingBox();
            let width = newInputJXG.size[0] / board.unitX;
            let height = newInputJXG.size[1] / board.unitY;

            let anchorx = anchorRel.current![0];
            let anchory = anchorRel.current![1];

            let offsetx = 0;
            if (anchorx === "middle") {
                offsetx = -width / 2;
            } else if (anchorx === "right") {
                offsetx = -width;
            }
            let offsety = 0;
            if (anchory === "middle") {
                offsety = -height / 2;
            } else if (anchory === "top") {
                offsety = -height;
            }

            let xminAdjusted = xMin + 0.04 * (xMax - xMin) - offsetx - width;
            let xmaxAdjusted = xMax - 0.04 * (xMax - xMin) - offsetx;
            let yminAdjusted = yMin + 0.04 * (yMax - yMin) - offsety - height;
            let ymaxAdjusted = yMax - 0.04 * (yMax - yMin) - offsety;

            if (viaPointer && pointAtDown.current && pointerAtDown.current) {
                // the reason we calculate point position with this algorithm,
                // rather than using .X() and .Y() directly
                // is that attributes .X() and .Y() are affected by the
                // .setCoordinates function called in update().
                // Due to this dependence, the location of .X() and .Y()
                // can be affected by constraints of objects that the points depends on,
                // leading to a different location on up than on drag
                // (as dragging uses the mouse location)
                // TODO: find an example where need this this additional complexity
                var o = board.origin.scrCoords;

                calculatedX.current =
                    (pointAtDown.current[1] +
                        e.x -
                        pointerAtDown.current[0] -
                        o[1]) /
                    board.unitX;

                calculatedY.current =
                    (o[2] -
                        (pointAtDown.current[2] +
                            e.y -
                            pointerAtDown.current[1])) /
                    board.unitY;
            } else {
                calculatedX.current =
                    newAnchorPointJXG.X() +
                    newInputJXG.relativeCoords.usrCoords[1];
                calculatedY.current =
                    newAnchorPointJXG.Y() +
                    newInputJXG.relativeCoords.usrCoords[2];
            }

            calculatedX.current = Math.min(
                xmaxAdjusted,
                Math.max(xminAdjusted, calculatedX.current || 0),
            );
            calculatedY.current = Math.min(
                ymaxAdjusted,
                Math.max(yminAdjusted, calculatedY.current || 0),
            );

            callAction({
                action: actions.moveInput,
                args: {
                    x: calculatedX.current,
                    y: calculatedY.current,
                    transient: true,
                    skippable: true,
                },
            });

            newInputJXG.relativeCoords.setCoordinates(
                JXG.COORDS_BY_USER,
                [0, 0],
            );
            newAnchorPointJXG.coords.setCoordinates(
                JXG.COORDS_BY_USER,
                lastPositionFromCore.current,
            );
        });

        newInputJXG.on("keydown", function (e: JXGEvent) {
            if (e.key === "Enter") {
                if (dragged.current) {
                    callAction({
                        action: actions.moveInput,
                        args: {
                            x: calculatedX.current,
                            y: calculatedY.current,
                        },
                    });
                    dragged.current = false;
                }
            }
        });

        inputJXG.current = newInputJXG;
        anchorPointJXG.current = newAnchorPointJXG;
        previousPositionFromAnchor.current = SVs.positionFromAnchor;

        // Note: no idea why one has to update the label after waiting
        // But, if we don't do that, the label isn't positioned correctly if any anchors are "middle"
        // TODO: can we trigger this on MathJax being finished rather than wait 1 second?
        if (SVs.labelHasLatex) {
            setTimeout(() => {
                if (inputJXG.current) {
                    inputJXG.current.needsUpdate = true;
                    inputJXG.current.setText(SVs.label);
                    inputJXG.current.update();
                    board?.updateRenderer();
                }
            }, 1000);
        }
    }

    function deleteInputJXG() {
        if (!inputJXG.current) {
            return;
        }
        // @ts-ignore
        inputJXG.current.rendNodeCheckbox.removeEventListener(
            "change",
            onChangeHandler,
        );
        inputJXG.current.off("drag");
        inputJXG.current.off("down");
        inputJXG.current.off("hit");
        inputJXG.current.off("up");
        inputJXG.current.off("keyfocusout");
        inputJXG.current.off("keydown");
        board?.removeObject(inputJXG.current);
        inputJXG.current = null;
    }

    if (board) {
        let anchorCoords: [number, number];
        try {
            let anchor = me.fromAst(SVs.anchor);
            anchorCoords = [
                toNumberOrNaN(anchor.get_component(0).evaluate_to_constant()),
                toNumberOrNaN(anchor.get_component(1).evaluate_to_constant()),
            ];
        } catch (e) {
            anchorCoords = [NaN, NaN];
        }

        lastPositionFromCore.current = anchorCoords;

        if (inputJXG.current === null) {
            createInputJXG();
        } else {
            if (!anchorPointJXG.current) {
                return;
            }
            if (inputJXG.current.Value() !== rendererValue) {
                inputJXG.current.setAttribute({ checked: rendererValue });
            }

            inputJXG.current.relativeCoords.setCoordinates(
                JXG.COORDS_BY_USER,
                [0, 0],
            );
            anchorPointJXG.current.coords.setCoordinates(
                JXG.COORDS_BY_USER,
                anchorCoords,
            );

            inputJXG.current.setText(SVs.label);

            let visible = !SVs.hidden;

            if (
                Number.isFinite(anchorCoords[0]) &&
                Number.isFinite(anchorCoords[1])
            ) {
                let actuallyChangedVisibility =
                    inputJXG.current.visProp["visible"] !== visible;
                inputJXG.current.visProp["visible"] = visible;
                inputJXG.current.visPropCalc["visible"] = visible;

                if (actuallyChangedVisibility) {
                    // this function is incredibly slow, so don't run it if not necessary
                    // TODO: figure out how to make label disappear right away so don't need to run this function
                    inputJXG.current.setAttribute({ visible });
                }
            } else {
                inputJXG.current.visProp["visible"] = false;
                inputJXG.current.visPropCalc["visible"] = false;
            }

            if (inputJXG.current.visProp.disabled !== SVs.disabled) {
                inputJXG.current.visProp.disabled = SVs.disabled;
                inputJXG.current.setAttribute({ disabled: SVs.disabled });
            }

            inputJXG.current.visProp.highlight = !fixLocation.current;
            inputJXG.current.visProp.fixed = fixed.current;
            inputJXG.current.isDraggable = !fixLocation.current;

            inputJXG.current.needsUpdate = true;

            if (SVs.positionFromAnchor !== previousPositionFromAnchor.current) {
                let { anchorx, anchory } = getPositionFromAnchorByCoordinate(
                    SVs.positionFromAnchor,
                );
                inputJXG.current.visProp.anchorx = anchorx;
                inputJXG.current.visProp.anchory = anchory;
                anchorRel.current = [anchorx, anchory];
                previousPositionFromAnchor.current = SVs.positionFromAnchor;
                inputJXG.current.fullUpdate();
            } else {
                inputJXG.current.update();
            }

            anchorPointJXG.current.needsUpdate = true;
            anchorPointJXG.current.update();
            board.updateRenderer();
        }

        return <span id={id} />;
    }

    // not in board

    if (SVs.hidden) {
        return null;
    }

    let disabled = SVs.disabled;

    const inputKey = id + "_input";

    const validationState = calculateValidationState(SVs);
    const { isPending, submitActionWithPending } = useSubmitActionWithDelay({
        actionKey: "submitAnswer",
        actions,
        callAction,
        validationState,
        justSubmitted: SVs.justSubmitted,
    });
    const checkWorkComponent = createCheckWorkComponent(
        SVs,
        id,
        validationState,
        submitActionWithPending,
        SVs.forceFullCheckWorkButton,
        isPending,
        tContent,
    );

    let input;
    let label: React.ReactNode = SVs.label;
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
    const hasLabel =
        typeof SVs.label === "string" ? SVs.label.trim() !== "" : !!SVs.label;
    const labelId = `${id}-label`;

    // description will be the one non-null child other than the label
    const descriptionChild = children.find(
        (child, ind) => child && ind !== SVs.labelChildInd,
    );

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

    if (SVs.asToggleButton) {
        input = (
            <ToggleButton
                id={inputKey}
                key={inputKey}
                isSelected={rendererValue}
                onClick={onChangeHandler}
                onFocus={() => onFocusChanged(true)}
                onBlur={() => onFocusChanged(false)}
                value={label as any}
                disabled={disabled}
                ariaLabel={shortDescription}
            />
        );
    } else {
        let containerClass = "boolean-container";
        let checkmarkClass = "checkmark";
        if (disabled) {
            containerClass += " boolean-container-disabled";
            checkmarkClass += " checkmark-disabled";
        }

        const checkboxControl = (
            <span
                className={containerClass}
                // Inline-block so the checkbox flows as inline content beside a
                // (possibly wrapping) label and baseline-aligns with it. As a
                // former flex item it was blockified; this keeps its box model
                // and alignment unchanged now that the container is
                // `display: inline` (#1245).
                style={{ display: "inline-block", verticalAlign: "baseline" }}
                onMouseDown={(e) => {
                    if (e.target instanceof HTMLInputElement) {
                        return;
                    }
                    e.preventDefault();
                }}
                onClick={(e) => {
                    if (disabled || e.target instanceof HTMLInputElement) {
                        return;
                    }
                    inputRef.current?.focus();
                    onChangeHandler();
                }}
                id={`${id}-container`}
            >
                <input
                    ref={inputRef}
                    type="checkbox"
                    key={inputKey}
                    id={inputKey}
                    checked={rendererValue}
                    onChange={onChangeHandler}
                    disabled={disabled}
                    onFocus={() => onFocusChanged(true)}
                    onBlur={() => onFocusChanged(false)}
                    aria-labelledby={hasLabel ? labelId : undefined}
                    aria-label={!hasLabel ? shortDescription : undefined}
                    aria-description={hasLabel ? shortDescription : undefined}
                    aria-details={descriptionId}
                />
                <span className={checkmarkClass} aria-hidden="true"></span>
                <span aria-hidden="true">&#8203;</span>
            </span>
        );

        input = checkboxControl;
    }

    // The label's spacing from the checkbox is padding, so clicking anywhere
    // between the label text and the checkbox toggles it. The negative margin
    // pulls the label's edge onto the checkbox container's margin, leaving the
    // visible gap unchanged (6px at the start, 4px at the end). An end label
    // that follows a check-work button or description keeps a plain margin.
    let labelStyle: React.CSSProperties;
    if (SVs.labelPosition === "start") {
        labelStyle = { paddingInlineEnd: "6px", marginInlineEnd: "-4px" };
    } else if (!checkWorkComponent && !description) {
        labelStyle = { paddingInlineStart: "4px", marginInlineStart: "-2px" };
    } else {
        labelStyle = { marginInlineStart: "2px" };
    }

    const labelComponent =
        hasLabel && !SVs.asToggleButton ? (
            <label id={labelId} htmlFor={inputKey} style={labelStyle}>
                {label}
            </label>
        ) : null;

    return (
        <span
            id={id}
            // `display: inline` so the label and checkbox flow with the
            // surrounding paragraph text and a wrapping label keeps the
            // checkbox after its end rather than beside its first line (#1245).
            // See mathInput.tsx for the full rationale.
            style={{
                display: "inline",
            }}
        >
            {SVs.labelPosition === "start" ? labelComponent : null}
            {input}
            {checkWorkComponent}
            {description}
            {SVs.labelPosition !== "start" ? labelComponent : null}
        </span>
    );
});

import React from "react";
import { BasicComponent } from "../types";
import { ActionButton, ActionButtonGroup } from "@doenet/ui-components";
// Its buttons' own styles, which a host page may not load.
import "@doenet/ui-components/style.css";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { ariaProps, InputLabelProps, ownLabel } from "./_labeled-input";
import { sliderLabels, textSliderLabels } from "./_slider-labels";
import { suffixedId } from "../utils";
import { sizeToCSS } from "../../utils/size-to-css";

/** A size as the core sends it: pixels, a multiple of the font size (`unit`
 * "em"), or a percentage. */
type Size = { size: number; isAbsolute: boolean; unit?: string };
import { useT } from "../../i18n";
import { useCoreAction } from "./_core-action";
import { asText } from "./_view-values";

type SliderData = {
    props: {
        /** Its range and step; null (or not a number) when what was
         * written is blank or isn't a number yet, which the slider reads as
         * not written: from 0, to 10, step 1, as `DoenetViewer`'s. */
        from: number | null;
        to: number | null;
        step: number | null;
        /** NaN (or null) when no value is set; the slider then shows
         * `from`. For a slider of texts, the text it is at. */
        value: number | string | null;
        /** `"text"` for a slider that moves between texts. */
        type?: string;
        /** Where its value is among its items, from 0. */
        index?: number | null;
        /** A slider of items (`<slider><number>1</number>…`): the values
         * it moves between, in order; empty for a slider over a range. */
        items?: unknown[];
        /** Ticks along it, labeled (#3348); drawn when a core doesn't
         * say. */
        showTicks?: boolean;
        /** Previous and next buttons beside it. */
        showControls?: boolean;
        /** Its value beside it; shown when a core doesn't say. */
        showValue?: boolean;
        /** Its value as it is shown beside it: rounded by the author's
         * `displayDigits` and `displayDecimals`. */
        valueForDisplay?: unknown;
        /** Its tick labels turned to read down the track, each taking
         * less of its width, as `DoenetViewer`'s. */
        rotateTickLabels?: boolean;
        /** Whether it takes no change (#3305). */
        disabled?: boolean;
        /** Its authored width: pixels, or a percentage of the column. */
        width?: Size;
    } & InputLabelProps;
};

/** The track's width when the document doesn't give one, as
 * `DoenetViewer`'s slider (300px). */
const DEFAULT_WIDTH = 300;

/** A slider's items when they are all numbers, else null (a slider over
 * a range, or one of texts). */
function numberItems(items: unknown[] | undefined): number[] | null {
    return Array.isArray(items) &&
        items.length > 0 &&
        items.every((v) => typeof v === "number" && Number.isFinite(v))
        ? (items as number[])
        : null;
}

/** Whether `items` strictly ascend. */
function ascending(items: number[]): boolean {
    return items.every((v, i) => i === 0 || v > items[i - 1]);
}

/** The index of the item nearest `v`. */
function nearestIndex(items: number[], v: number): number {
    let best = 0;
    for (let i = 1; i < items.length; i++) {
        if (Math.abs(items[i] - v) < Math.abs(items[best] - v)) best = i;
    }
    return best;
}

/** `v` when it is a finite number, else `fallback`. */
function finiteOr(v: unknown, fallback: number): number {
    return typeof v === "number" && Number.isFinite(v) ? v : fallback;
}

/** A number as the slider writes it: six significant digits. */
function written(v: number) {
    return Number.isInteger(v) ? String(v) : String(Number(v.toPrecision(6)));
}

/**
 * Slider renders a range input over numbers. The core snaps and clamps the
 * values it is sent, so the slider shows whatever value the core then holds.
 * Between a reader's move and the core's answer, the handle stays where the
 * reader put it, as `DoenetViewer`'s does (#3972): the range input is
 * controlled, so showing the core's old value meanwhile would put the
 * handle back.
 *
 * Sample code
 * -----------
 * ```
   <slider from="0" to="10" step="2"><label>Count</label></slider>
  ```
 */
/** The item a key moves a slider of items to, from item `index` of `n`;
 * null for a key that doesn't move it. */
export function itemKeyTarget(
    key: string,
    index: number,
    n: number,
): number | null {
    switch (key) {
        case "ArrowRight":
        case "ArrowUp":
            return Math.min(n - 1, index + 1);
        case "ArrowLeft":
        case "ArrowDown":
            return Math.max(0, index - 1);
        case "PageUp":
            return Math.min(n - 1, index + Math.max(1, Math.round(n / 10)));
        case "PageDown":
            return Math.max(0, index - Math.max(1, Math.round(n / 10)));
        case "Home":
            return 0;
        case "End":
            return n - 1;
        default:
            return null;
    }
}

export const Slider: BasicComponent<SliderData> = ({ node, htmlId }) => {
    const t = useT();
    const sendAction = useCoreAction("slider", node.data.id);
    // The value the reader moved to, until every action they sent is
    // answered; null when none is waiting.
    const [pending, setPending] = React.useState<number | string | null>(null);
    const inFlight = React.useRef(0);
    // Whether the reader holds the handle: while they do, it stays where
    // they put it, and takes the core's value when they let go, as
    // `DoenetViewer`'s ("optimistic handle position", snapped on mouseup).
    const held = React.useRef(false);
    React.useEffect(() => {
        const letGo = () => {
            if (!held.current) {
                return;
            }
            held.current = false;
            if (inFlight.current === 0) {
                setPending(null);
            }
        };
        const events = ["mouseup", "pointerup", "touchend", "touchcancel"];
        for (const e of events) window.addEventListener(e, letGo);
        return () => {
            for (const e of events) window.removeEventListener(e, letGo);
        };
    }, []);
    const {
        from: fromProp,
        to: toProp,
        step: stepProp,
        value,
        type,
        index: coreIndex,
        items,
        showTicks,
        showControls,
        showValue,
        valueForDisplay,
        rotateTickLabels = false,
        disabled = false,
        width: widthProp,
        ...labelProps
    } = node.data.props;
    // The track's box, as `DoenetViewer`'s: the authored width, else its
    // default; the range input fills it, so a percentage measures against
    // the column.
    const width = sizeToCSS(widthProp) ?? `${DEFAULT_WIDTH}px`;
    const onServer = useAppSelector(renderingOnServerSelector);
    const inputRef = React.useRef<HTMLInputElement>(null);
    // The track's width, which decides how many tick labels it holds, as
    // `DoenetViewer` measures it.
    const [inputWidth, setInputWidth] = React.useState(0);
    React.useEffect(() => {
        const measure = () => {
            if (inputRef.current) {
                setInputWidth(inputRef.current.offsetWidth);
            }
        };
        measure();
        window.addEventListener("resize", measure);
        return () => window.removeEventListener("resize", measure);
    }, []);
    // A range or step that isn't a number is read as not written, with
    // `DoenetViewer`'s defaults. The view sends what the author's
    // attribute reads as (`$f` of a blank input is null), so this is the
    // renderer's to decide; it never draws, or throws on, a null.
    const from = finiteOr(fromProp, 0);
    const to = finiteOr(toProp, 10);
    const step = finiteOr(stepProp, 1);
    if (value === undefined) {
        return null;
    }
    // A slider of texts moves over its texts' places, and sends the text.
    const textItems = type === "text" ? (items ?? []).map(String) : null;
    const shown = finiteOr(pending ?? value, from);
    // The core's rounding of its value, as DoenetViewer shows it (#2981);
    // while a move waits on the core, the value the reader moved to.
    const shownText =
        pending === null &&
        (typeof valueForDisplay === "number" ||
            typeof valueForDisplay === "string")
            ? String(valueForDisplay)
            : textItems
              ? String(pending ?? value ?? "")
              : written(shown);
    async function send(v: number | string) {
        inFlight.current += 1;
        try {
            await sendAction("changeValue", { value: v });
        } finally {
            // The core's updates are in the store once the action settles,
            // so the handle can follow the core's value again, unless the
            // reader still holds it.
            inFlight.current -= 1;
            if (inFlight.current === 0 && !held.current) {
                setPending(null);
            }
        }
    }
    function change(v: number | string) {
        setPending(v);
        send(v).catch((e) => console.warn("Slider action failed", e));
    }
    // Ids as `DoenetViewer` names them: `-label`, `-datalist`,
    // `-prevbutton`, `-nextbutton`; the range input keeps the prototype's
    // `_input`, which its tests and the editor address.
    const ticksId = suffixedId(htmlId, "-datalist");
    const inputId = suffixedId(htmlId, "_input");
    // A slider of number items moves between them, as `DoenetViewer`'s:
    // a move sends the item nearest it. Its range input runs over the
    // items' values when they ascend (so a value set on it reads as the
    // value), else over their indices. One over a range runs over the
    // values themselves.
    const itemValues = textItems ? null : numberItems(items);
    // Its items, numbers or texts; null for one over a range.
    const listed: (number | string)[] | null = textItems ?? itemValues;
    const byValue = itemValues != null && ascending(itemValues);
    const numItems = listed
        ? listed.length
        : step > 0 && Number.isFinite(from) && Number.isFinite(to)
          ? Math.floor((to - from) / step + 1e-10) + 1
          : 0;
    const index = textItems
        ? Math.max(
              0,
              pending === null
                  ? finiteOr(coreIndex, textItems.indexOf(String(value)))
                  : textItems.indexOf(String(pending)),
          )
        : itemValues
          ? nearestIndex(itemValues, shown)
          : numItems > 0
            ? Math.round((shown - from) / step)
            : 0;
    const valueOf = (i: number): number | string =>
        listed ? listed[i] : Number((from + i * step).toPrecision(12));
    // Where on the range input item `i` sits, and the item a position on
    // it moves to.
    const positionOf = (i: number) => (listed && !byValue ? i : valueOf(i));
    const moveTo = (position: number) =>
        !listed
            ? position
            : valueOf(
                  itemValues && byValue
                      ? nearestIndex(itemValues, position)
                      : Math.round(position),
              );
    // The labels the track's width holds, as `DoenetViewer` picks them;
    // until the track is measured (or where it can't be, as on a server),
    // at its default width.
    const labels =
        showTicks === false
            ? []
            : textItems
              ? textSliderLabels(
                    textItems,
                    inputWidth || DEFAULT_WIDTH,
                    rotateTickLabels,
                )
              : itemValues
                ? sliderLabels(
                      0,
                      itemValues.length - 1,
                      1,
                      inputWidth || DEFAULT_WIDTH,
                      rotateTickLabels,
                  ).map(({ index: i }) => ({
                      index: i,
                      label: written(itemValues[i]),
                  }))
                : sliderLabels(
                      from,
                      to,
                      step,
                      inputWidth || DEFAULT_WIDTH,
                      rotateTickLabels,
                  );

    // The label: the author's, then ` = value` when the value is shown;
    // the value alone without a label.
    const hasLabel = !!asText(labelProps.label)?.trim();
    // In the `<label>` component's own span, as `DoenetViewer` draws it.
    const label = ownLabel(labelProps);
    const labelText =
        hasLabel && showValue !== false ? (
            <>
                {label}
                {" = " + shownText}
            </>
        ) : hasLabel ? (
            label
        ) : showValue !== false ? (
            shownText
        ) : null;

    if (onServer) {
        return <div id={htmlId}>{labelText ?? shownText}</div>;
    }

    const lastLabelIndex = labels[labels.length - 1]?.index ?? 0;
    const trackWidth = inputWidth || DEFAULT_WIDTH;
    // The share of the track the labels span, divided first: over a huge
    // range (`to="1e308"`) the product overflows to Infinity.
    const dataWidth =
        numItems > 1 ? trackWidth * (lastLabelIndex / (numItems - 1)) : 0;

    return (
        // `DoenetViewer`'s markup: the label above, then the track, pinned
        // left to right (so its numbers read as notation), with its tick
        // labels and its previous and next buttons.
        <div id={htmlId}>
            {labelText != null ? (
                <div id={suffixedId(htmlId, "-label")}>
                    <label htmlFor={inputId}>{labelText}</label>
                </div>
            ) : null}
            <div dir="ltr" style={{ width, maxWidth: "100%" }}>
                <input
                    ref={inputRef}
                    id={inputId}
                    type="range"
                    style={{ width: "100%", margin: 0 }}
                    min={byValue ? positionOf(0) : listed ? 0 : from}
                    max={
                        byValue
                            ? positionOf(numItems - 1)
                            : listed
                              ? Math.max(0, numItems - 1)
                              : to
                    }
                    step={
                        byValue ? "any" : listed ? 1 : step > 0 ? step : "any"
                    }
                    value={byValue ? positionOf(index) : listed ? index : shown}
                    list={ticksId}
                    disabled={disabled}
                    {...ariaProps(labelProps)}
                    // The value as shown: the browser would read out its
                    // own, of 15 digits, which may also round to just under
                    // `min` (from `-2pi`), and is then called invalid.
                    aria-valuetext={shownText}
                    aria-invalid={false}
                    onChange={(e) => change(moveTo(Number(e.target.value)))}
                    onMouseDown={() => (held.current = true)}
                    onPointerDown={() => (held.current = true)}
                    onTouchStart={() => (held.current = true)}
                    onKeyDown={(e) => {
                        // Over its items' values (`step="any"`) the range
                        // input's own arrow keys don't step, so a slider of
                        // items moves to the next or previous item itself, as
                        // `DoenetViewer`'s (whose input runs over indices).
                        if (!byValue || disabled) {
                            return;
                        }
                        const to = itemKeyTarget(e.key, index, numItems);
                        if (to !== null) {
                            e.preventDefault();
                            if (to !== index) {
                                change(valueOf(to));
                            }
                        }
                    }}
                />
                {/* Drawn unless its ticks are hidden, as `DoenetViewer`'s,
                    with no labels too (a range with none to show). */}
                {showTicks !== false ? (
                    <datalist
                        id={ticksId}
                        style={{
                            display: "flex",
                            justifyContent: "space-between",
                            width: dataWidth,
                            // Turned to read down the track, as
                            // `DoenetViewer`'s.
                            ...(rotateTickLabels
                                ? {
                                      flexDirection: "column",
                                      writingMode: "vertical-lr",
                                  }
                                : { flexDirection: "row" }),
                        }}
                    >
                        {labels.map(({ index: i, label: text }) => (
                            <option
                                key={i}
                                value={positionOf(i)}
                                label={text}
                                style={
                                    rotateTickLabels
                                        ? { padding: "0" }
                                        : {
                                              padding: "0",
                                              width: "20px",
                                              textAlign: "center",
                                          }
                                }
                                onClick={() => change(valueOf(i))}
                            ></option>
                        ))}
                    </datalist>
                ) : null}
                {showControls ? (
                    <ActionButtonGroup
                        style={{ marginBottom: "12px", marginTop: "5px" }}
                    >
                        <ActionButton
                            value={t("slider-previous", undefined, "Prev")}
                            id={suffixedId(htmlId, "-prevbutton")}
                            disabled={disabled || index <= 0}
                            onClick={() =>
                                change(valueOf(Math.max(0, index - 1)))
                            }
                        ></ActionButton>
                        <ActionButton
                            value={t("slider-next", undefined, "Next")}
                            id={suffixedId(htmlId, "-nextbutton")}
                            disabled={disabled || index >= numItems - 1}
                            onClick={() =>
                                change(
                                    valueOf(Math.min(numItems - 1, index + 1)),
                                )
                            }
                        ></ActionButton>
                    </ActionButtonGroup>
                ) : null}
            </div>
        </div>
    );
};

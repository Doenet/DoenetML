import React from "react";
import { BasicComponent } from "../types";
import { ActionButton, ActionButtonGroup } from "@doenet/ui-components";
// Its buttons' own styles, which a host page may not load.
import "@doenet/ui-components/style.css";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { ariaProps, InputLabelProps, ownLabel } from "./_labeled-input";
import { sliderLabels } from "./_slider-labels";
import { suffixedId } from "../utils";
import { sizeToCSS } from "../../utils/size-to-css";

/** A size as the core sends it: pixels, or a percentage. */
type Size = { size: number; isAbsolute: boolean };
import { useT } from "../../i18n";
import { useCoreAction } from "./_core-action";

type SliderData = {
    props: {
        /** Its range and step; null (or not a number) when what was
         * written is blank or isn't a number yet, which the slider reads as
         * not written: from 0, to 10, step 1, as `DoenetViewer`'s. */
        from: number | null;
        to: number | null;
        step: number | null;
        /** NaN (or null) when no value is set; the slider then shows
         * `from`. */
        value: number | null;
        /** Ticks along it, labeled (#3348); drawn when a core doesn't
         * say. */
        showTicks?: boolean;
        /** Previous and next buttons beside it. */
        showControls?: boolean;
        /** Its value beside it; shown when a core doesn't say. */
        showValue?: boolean;
        /** Whether it takes no change (#3305). */
        disabled?: boolean;
        /** Its authored width: pixels, or a percentage of the column. */
        width?: Size;
    } & InputLabelProps;
};

/** The track's width when the document doesn't give one, as
 * `DoenetViewer`'s slider (300px). */
const DEFAULT_WIDTH = 300;

/** `v` when it is a finite number, else `fallback`. */
function finiteOr(v: number | null | undefined, fallback: number): number {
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
export const Slider: BasicComponent<SliderData> = ({ node, htmlId }) => {
    const t = useT();
    const sendAction = useCoreAction("slider", node.data.id);
    // The value the reader moved to, until every action they sent is
    // answered; null when none is waiting.
    const [pending, setPending] = React.useState<number | null>(null);
    const inFlight = React.useRef(0);
    const {
        from: fromProp,
        to: toProp,
        step: stepProp,
        value,
        showTicks,
        showControls,
        showValue,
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
    const shown = pending ?? finiteOr(value, from);
    const shownText = written(shown);
    async function send(v: number) {
        inFlight.current += 1;
        try {
            await sendAction("changeValue", { value: v });
        } finally {
            // The core's updates are in the store once the action settles,
            // so the handle can follow the core's value again.
            inFlight.current -= 1;
            if (inFlight.current === 0) {
                setPending(null);
            }
        }
    }
    function change(v: number) {
        setPending(v);
        send(v).catch((e) => console.warn("Slider action failed", e));
    }
    // Ids as `DoenetViewer` names them: `-label`, `-datalist`,
    // `-prevbutton`, `-nextbutton`; the range input keeps the prototype's
    // `_input`, which its tests and the editor address.
    const ticksId = suffixedId(htmlId, "-datalist");
    const inputId = suffixedId(htmlId, "_input");
    const numItems =
        step > 0 && Number.isFinite(from) && Number.isFinite(to)
            ? Math.floor((to - from) / step + 1e-10) + 1
            : 0;
    const index = numItems > 0 ? Math.round((shown - from) / step) : 0;
    const valueOf = (i: number) => Number((from + i * step).toPrecision(12));
    // The labels the track's width holds, as `DoenetViewer` picks them;
    // until the track is measured (or where it can't be, as on a server),
    // at its default width.
    const labels =
        showTicks === false
            ? []
            : sliderLabels(from, to, step, inputWidth || DEFAULT_WIDTH);

    // The label: the author's, then ` = value` when the value is shown;
    // the value alone without a label.
    const hasLabel = !!labelProps.label?.trim();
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
    const dataWidth =
        numItems > 1 ? (trackWidth * lastLabelIndex) / (numItems - 1) : 0;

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
                    min={from}
                    max={to}
                    step={step > 0 ? step : "any"}
                    value={shown}
                    list={labels.length > 0 ? ticksId : undefined}
                    disabled={disabled}
                    {...ariaProps(labelProps)}
                    onChange={(e) => change(Number(e.target.value))}
                />
                {labels.length > 0 ? (
                    <datalist
                        id={ticksId}
                        style={{
                            display: "flex",
                            flexDirection: "row",
                            justifyContent: "space-between",
                            width: dataWidth,
                        }}
                    >
                        {labels.map(({ index: i, label: text }) => (
                            <option
                                key={i}
                                value={valueOf(i)}
                                label={text}
                                style={{
                                    padding: "0",
                                    width: "20px",
                                    textAlign: "center",
                                }}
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

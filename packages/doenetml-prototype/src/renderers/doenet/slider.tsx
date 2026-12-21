import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { ariaProps, InputLabelProps, LabeledInput } from "./_labeled-input";
import "./slider.css";
import { suffixedId } from "../utils";

type SliderData = {
    props: {
        from: number;
        to: number;
        step: number;
        /** NaN when no value is set; the slider then shows `from`. */
        value: number;
        /** Ticks along it, labeled (#3348); drawn when a core doesn't
         * say. */
        showTicks?: boolean;
        /** Previous and next buttons beside it. */
        showControls?: boolean;
        /** Its value beside it; shown when a core doesn't say. */
        showValue?: boolean;
    } & InputLabelProps;
};

/** At most this many tick labels are drawn; a longer run labels every
 * k-th tick, its ends always. */
const MAX_TICK_LABELS = 11;

/** The slider's ticks: every step from `from` to `to`, none when there
 * are no steps or too many to draw. */
export function sliderTicks(from: number, to: number, step: number) {
    if (!(step > 0) || !Number.isFinite(from) || !Number.isFinite(to)) {
        return [];
    }
    const n = Math.floor((to - from) / step + 1e-10);
    if (n < 0 || n > 200) return [];
    return Array.from({ length: n + 1 }, (_, i) =>
        Number((from + i * step).toPrecision(12)),
    );
}

/** Which of `count` ticks are labeled: every one, or every k-th and the
 * last. */
export function labeledTicks(count: number): boolean[] {
    const every = Math.max(1, Math.ceil((count - 1) / (MAX_TICK_LABELS - 1)));
    return Array.from(
        { length: count },
        (_, i) => i % every === 0 || i === count - 1,
    );
}

/** A number as the slider writes it: six significant digits. */
function written(v: number) {
    return Number.isInteger(v) ? String(v) : String(Number(v.toPrecision(6)));
}

/**
 * Slider renders a range input over numbers. The core snaps and clamps the
 * values it is sent, so the slider shows whatever value the core then holds.
 *
 * Sample code
 * -----------
 * ```
   <slider from="0" to="10" step="2"><label>Count</label></slider>
  ```
 */
export const Slider: BasicComponent<SliderData> = ({ node, htmlId }) => {
    const dispatch = useAppDispatch();
    const {
        from,
        to,
        step,
        value,
        showTicks,
        showControls,
        showValue,
        ...labelProps
    } = node.data.props;
    if (value === undefined) {
        return null;
    }
    const shown = Number.isNaN(value) ? from : value;
    const shownText = written(shown);
    const change = (v: number) => {
        const action: Action = {
            component: "slider",
            componentIdx: node.data.id,
            actionName: "changeValue",
            args: { value: v },
        };
        dispatch(coreActions.dispatchAction(action));
    };
    const ticks = showTicks === false ? [] : sliderTicks(from, to, step);
    const labeled = labeledTicks(ticks.length);
    // Ids as `DoenetViewer` names them: `-datalist`, `-prevbutton`,
    // `-nextbutton`.
    const ticksId = suffixedId(htmlId, "-datalist");

    return (
        <LabeledInput
            className="slider"
            htmlId={htmlId}
            labelProps={labelProps}
            server={shownText}
        >
            {showControls ? (
                <button
                    type="button"
                    className="slider-control"
                    id={suffixedId(htmlId, "-prevbutton")}
                    aria-label="Previous"
                    disabled={shown <= from}
                    onClick={() => change(Math.max(from, shown - step))}
                >
                    ‹
                </button>
            ) : null}
            <span className="slider-track">
                <input
                    type="range"
                    id={suffixedId(htmlId, "_input")}
                    min={from}
                    max={to}
                    step={step > 0 ? step : "any"}
                    value={shown}
                    list={ticks.length > 0 ? ticksId : undefined}
                    {...ariaProps(labelProps)}
                    onChange={(e) => change(Number(e.target.value))}
                />
                {ticks.length > 0 ? (
                    // The ticks under the track, as `DoenetViewer` draws
                    // them: a datalist shown as a row of its options, each
                    // labeled (or not, past eleven) and a click sets the
                    // value to it.
                    <datalist id={ticksId} className="slider-ticks">
                        {ticks.map((t, i) => (
                            <option
                                key={t}
                                value={t}
                                label={labeled[i] ? written(t) : ""}
                                className="slider-tick-label"
                                style={{
                                    left: `${
                                        ticks.length === 1
                                            ? 0
                                            : (i / (ticks.length - 1)) * 100
                                    }%`,
                                }}
                                onClick={() => change(t)}
                            >
                                {labeled[i] ? written(t) : ""}
                            </option>
                        ))}
                    </datalist>
                ) : null}
            </span>
            {showControls ? (
                <button
                    type="button"
                    className="slider-control"
                    id={suffixedId(htmlId, "-nextbutton")}
                    aria-label="Next"
                    disabled={shown >= to}
                    onClick={() => change(Math.min(to, shown + step))}
                >
                    ›
                </button>
            ) : null}
            {showValue === false ? null : (
                <span className="slider-value">{shownText}</span>
            )}
        </LabeledInput>
    );
};

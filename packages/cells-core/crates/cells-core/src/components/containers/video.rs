//! `<video>`: a video laid out in the flow of the document (ADR 0078,
//! [`super::media`]).

use super::media::{FULL, Shown, layout_following, sizing_infos};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::Result;
use crate::limits::byte;
use crate::program::VecOp;
use crate::tick::Request;

/// How many watched segments a video keeps, each two cells: a viewer who
/// skips about more than this keeps the longest ones (#3002).
const MAX_SEGMENTS: usize = 16;

/// A video's player states, by the code `stateCode` holds.
const STATES: [&str; 3] = ["initializing", "stopped", "playing"];
const STOPPED: f64 = 1.0;
const PLAYING: f64 = 2.0;

/// A video counts as fully watched when what is left is at most this
/// many seconds, and at most this fraction of it, as the current core's
/// `Video.js` (the player's reported times are never exact).
const FULLY_WATCHED_SECONDS: f64 = 2.0;
const FULLY_WATCHED_FRACTION: f64 = 0.01;

component! {
    /// `<video youtube="..."/>`: a video, its `size` a preset (`full` by
    /// default, else the nearest to `width`), its `width` in pixels,
    /// `horizontalAlign` and `displayMode`. It needs a
    /// `<shortDescription>`.
    ///
    /// What its player reports (#3002, CORE-REQUESTS row 66), as the
    /// current core's `Video.js` keeps it: `state` (initializing, stopped
    /// or playing), `time`, `duration` (missing until the player says),
    /// the segments watched (`segments`, merged as they come, a second's
    /// gap closed), `secondsWatched` and `fractionWatched` (1 when what
    /// is left is within the player's error). Its player's actions write
    /// them; each is saved with the page. Only a segment watched is an act
    /// that something waits on (`triggerWith`), as in the current core.
    tags: ["video"],
    flags: [copyable],
    needs: ShortDescription,
    list_item: Top,
    sequence: [segments] quiet [segments] written [segments],
    props {
        size: by_planner { text, rendered },
        width: by_planner { text },
        // Its player's width over its height: as written, else 16/9, also
        // where that is no number above 0 (video.aspect-ratio).
        aspectRatio: by_planner { rendered },
        horizontalAlign: choice(&["center", "left", "right"]) { rendered },
        displayMode: choice(&["block", "inline"]) { rendered },
        youtube: by_planner { rendered },
        source: by_planner { rendered },
        stateCode: by_planner { written_by_action, read_by_action },
        state: by_planner { text, rendered },
        time: by_planner { written_by_action, read_by_action, rendered },
        duration: by_planner { written_by_action, read_by_action },
        secondsWatched: by_planner { written_by_action, read_by_action },
        fractionWatched: by_planner { written_by_action, read_by_action },
    }
    attributes {
        size: ChoiceOrRef(FULL),
        width: LengthOrRef,
        aspectRatio: Scalar,
        youtube: Text,
        source: Text,
    }
    actions {
        recordVideoReady: ready [Edit],
        recordVideoStarted: started [Edit],
        recordVideoWatched: watched,
        recordVideoPaused: paused [Edit],
        recordVideoCompleted: paused [Edit],
        recordVideoSkipped: skipped [Edit],
        recordVideoSourceChanged: source_changed [Edit],
        playVideo: play [Edit],
        pauseVideo: pause [Edit],
        setTime: set_time [Edit],
    }
    // Its player's reports, saved with the page.
    params { WATCH }
    planner: Plan(plan),
}

/// Its layout settled from its literal attributes, and its source.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let youtube = ctx.intern(attrs.youtube.as_deref().unwrap_or("").trim());
    let source = ctx.intern(attrs.source.as_deref().unwrap_or("").trim());
    let mut wiring = ElemWiring::with_list(ComponentType::Video, 2 * MAX_SEGMENTS);
    sizing_infos(ctx, "full");
    let l = layout_following(ctx, &mut wiring, attrs.size, attrs.width, FULL, Shown::Text)?;
    // What the player reports, each its own cell, saved with the page.
    let given = |id: u32, v: f64| Wire::given(GivenId::ParamAt(param::WATCH, id), v);
    wiring.set_sequence(
        "segments",
        (0..2 * MAX_SEGMENTS)
            .map(|k| given(10 + k as u32, NO_VALUE))
            .collect(),
    );
    // Its state's text, by its code.
    let code = Props::PORTS.stateCode;
    let place = wiring.hidden(Source::computed_k(OpSpec::Add, code, 1.0));
    let mut args = vec![place];
    for text in STATES {
        let id = ctx.intern(text);
        args.push(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))));
    }
    let state = Wire::computed(
        OpSpec::Vec(VecOp::Choose {
            n: byte(STATES.len()),
        }),
        args,
    );
    const UNWRITTEN: f64 = 16.0 / 9.0;
    let ratio = attrs
        .aspectRatio
        .filter(|_| !super::graph::ratio_refused(ctx));
    let aspect_ratio = match ratio {
        Some(ratio) if ctx.written_attr_text("aspectRatio").is_none() => {
            super::graph::ratio_from_a_reader(ctx, &ratio, "video");
            super::graph::positive_or(&mut wiring, ratio, UNWRITTEN).into()
        }
        ratio => Wire::attr(attr::aspectRatio, ratio).unwrap_or(Wire::constant(UNWRITTEN)),
    };
    wiring.set_planned(Planned {
        size: l.size,
        width: l.width,
        aspectRatio: aspect_ratio,
        youtube: Wire::given_text(GivenId::Attr(attr::youtube, 0), youtube),
        source: Wire::given_text(GivenId::Attr(attr::source, 0), source),
        stateCode: given(0, 0.0),
        state,
        time: given(1, 0.0),
        // Not known until the player says: a blank, as the current core
        // shows it (VALUES-1.2).
        duration: given(2, crate::program::MISSING),
        secondsWatched: given(3, 0.0),
        fractionWatched: given(4, 0.0),
    });
    Ok(wiring)
}

/// The segments `view` holds, in order, as `(begin, end)`.
fn segments(view: &ActionView<'_>) -> Vec<(f64, f64)> {
    view.sequence(0)
        .chunks(2)
        .filter(|s| s[0].is_finite() && s[1].is_finite())
        .map(|s| (s[0], s[1]))
        .collect()
}

/// A duration known: positive.
fn known(d: f64) -> bool {
    d > 0.0
}

/// How much of a video of `duration` seconds `seconds` watched is, 1
/// within the player's error, 0 until its duration is known.
fn fraction(seconds: f64, duration: f64) -> f64 {
    if !known(duration) {
        return 0.0;
    }
    let tolerance = FULLY_WATCHED_SECONDS.min(duration * FULLY_WATCHED_FRACTION);
    if duration - seconds <= tolerance {
        return 1.0;
    }
    (seconds / duration).clamp(0.0, 1.0)
}

/// Requests writing segments `segs`, the seconds they hold, and the
/// fraction of `duration` that is.
fn write_watched(view: &ActionView<'_>, segs: &[(f64, f64)], duration: f64) -> Vec<Request> {
    let mut out = Vec::new();
    for k in 0..MAX_SEGMENTS {
        let (b, e) = segs.get(k).copied().unwrap_or((NO_VALUE, NO_VALUE));
        out.push(view.request_sequence(0, 2 * k, b));
        out.push(view.request_sequence(0, 2 * k + 1, e));
    }
    let seconds: f64 = segs.iter().map(|&(b, e)| e - b).sum();
    out.push(view.request(Props::AT.secondsWatched, seconds));
    out.push(view.request(Props::AT.fractionWatched, fraction(seconds, duration)));
    out
}

/// The duration to keep given one the player reports, `reported`: it,
/// when positive or when none is kept; else the one kept (a player can
/// report 0 before the video's metadata loads, #2539).
fn duration_after(view: &ActionView<'_>, reported: f64) -> f64 {
    let kept = view.value(Props::AT.duration);
    if known(reported) || !known(kept) {
        if reported.is_finite() { reported } else { kept }
    } else {
        kept
    }
}

/// Requests for state `code` and the duration the player reports, with
/// the fraction watched of that duration.
fn state_and_duration(view: &ActionView<'_>, code: f64, reported: f64) -> Vec<Request> {
    let duration = duration_after(view, reported);
    let mut out = vec![view.request(Props::AT.stateCode, code)];
    if duration.to_bits() != view.value(Props::AT.duration).to_bits() {
        out.push(view.request(Props::AT.duration, duration));
        let seconds = view.value(Props::AT.secondsWatched);
        out.push(view.request(Props::AT.fractionWatched, fraction(seconds, duration)));
    }
    out
}

/// `recordVideoReady`: `[duration]`, stopped.
fn ready(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    state_and_duration(view, STOPPED, args.first().copied().unwrap_or(NO_VALUE))
}

/// `recordVideoStarted`: `[beginTime, duration]`, playing.
fn started(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    state_and_duration(view, PLAYING, args.get(1).copied().unwrap_or(NO_VALUE))
}

/// `recordVideoPaused` and `recordVideoCompleted`: `[endTime, duration]`
/// (a completion's duration first, as `[duration]`), stopped.
fn paused(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    state_and_duration(view, STOPPED, args.last().copied().unwrap_or(NO_VALUE))
}

/// `recordVideoSkipped`: nothing the video keeps.
fn skipped(_view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    Vec::new()
}

/// `playVideo` and `pauseVideo`: playing, stopped.
fn play(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    vec![view.request(Props::AT.stateCode, PLAYING)]
}

fn pause(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    vec![view.request(Props::AT.stateCode, STOPPED)]
}

/// `setTime`: `[time]`.
fn set_time(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    match args.first() {
        Some(&t) if t >= 0.0 => vec![view.request(Props::AT.time, t)],
        _ => Vec::new(),
    }
}

/// `recordVideoSourceChanged`: the time back at 0, and nothing watched of
/// a duration not known: they described the old video.
fn source_changed(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let mut out = write_watched(view, &[], NO_VALUE);
    out.push(view.request(Props::AT.time, 0.0));
    out.push(view.request(Props::AT.duration, crate::program::MISSING));
    out
}

/// `recordVideoWatched`: `[beginTime, endTime, duration]`, merged into
/// the segments watched as the current core merges it: its start under a
/// second is 0, its end within 2 seconds of the duration is the end, and
/// it joins any segment within a second of it.
fn watched(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let (Some(&begin), Some(&end)) = (args.first(), args.get(1)) else {
        return Vec::new();
    };
    if !(begin.is_finite() && end.is_finite()) || end < begin {
        return Vec::new();
    }
    let duration = duration_after(view, args.get(2).copied().unwrap_or(NO_VALUE));
    let mut begin = if begin < 1.0 { 0.0 } else { begin };
    let mut end = if known(duration) && end > duration - 2.0 {
        duration
    } else {
        end
    };
    let mut segs = Vec::new();
    let mut placed = false;
    let old = segments(view);
    for (i, &(b, e)) in old.iter().enumerate() {
        if end < b - 1.0 {
            segs.push((begin, end));
            segs.extend_from_slice(&old[i..]);
            placed = true;
            break;
        } else if begin > e + 1.0 {
            segs.push((b, e));
            continue;
        }
        begin = begin.min(b);
        end = end.max(e);
    }
    if !placed {
        segs.push((begin, end));
    }
    // Past what it keeps, the shortest go.
    while segs.len() > MAX_SEGMENTS {
        let (k, _) = segs
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1.1 - a.1.0).total_cmp(&(b.1.1 - b.1.0)))
            .expect("segments");
        segs.remove(k);
    }
    let mut out = write_watched(view, &segs, duration);
    if duration.to_bits() != view.value(Props::AT.duration).to_bits() {
        out.push(view.request(Props::AT.duration, duration));
    }
    out
}

#[cfg(test)]
#[path = "video.spec.rs"]
mod spec;

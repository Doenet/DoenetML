//! Lint: the diagnostics that are facts about the DAST alone, found by
//! one walk over its elements before anything is compiled. Today the
//! accessibility rules, by what each type needs ([`Needs`]): a `<graph>`
//! needs a `<shortDescription>` child or `decorative`; an input needs one,
//! or a `<label>` child, a `label` attribute or `labelIsName` with a name
//! (a child that is blank counts for nothing, ADR 0096); and a
//! and what the parser's error nodes say (ADR 0096).
//! Lint reads attributes with [`Dast::attr_peek`], which records no read.

use crate::components::{ComponentType, Needs};
use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::Diagnostic;
use crate::diagnostics::{IGNORED, UNUSED, ignored_beside, texts};
use crate::order::InOrder as _;

mod points_left_out;
mod unmade_circles;

/// The lint's diagnostics for `dast`, in node order.
pub fn lint(dast: &Dast) -> Vec<Diagnostic> {
    // What the parser marked as an error, a warning or an info (ADR 0096),
    // but in another document's source (a `<codeEditor>`'s, ADR 0118),
    // which is that document's to check: the current core reports none
    // there, and draws the editor (CORE-REQUESTS row 84).
    let in_source = source_content_nodes(dast);
    let parsed = dast
        .parse_errors()
        .iter()
        .filter(|e| !in_source.contains(&e.node))
        // Unmatched brackets in a repeat's `for` of maths: an error at the
        // `for`, which planning gives, in place of the parser's warning
        // (DIAGNOSTICS-2.8, #5234).
        .filter(|e| !crate::compile::stages::plan::repeat_for_brackets_warning(e))
        // An attribute written twice, or in another case, on a tag that is
        // no component type: that tag's error is the one diagnostic
        // (#5253, #5344), as the JS core drops the parser's warning there.
        .filter(|e| match e.code.as_deref() {
            Some("doenet-w0197" | "doenet-w0201") => !on_no_component(dast, e),
            _ => true,
        })
        .map(Diagnostic::parse);
    let shown = shown_as_source(dast);
    let labeled = labeled_for(dast);
    let names = Names::default();
    let mut described = described_by_answer(dast, &names);
    described.extend(never_shown(dast));
    described.extend(named_by_equation(dast));
    let mut list: Vec<Diagnostic> = Vec::new();
    let elements = NodeId::below(dast.len())
        .filter(|&n| dast.kind(n) == NodeKind::Element && !shown.contains(&n))
        .filter_map(|n| ComponentType::from_tag(dast.str(n)).map(|t| (n, t)));
    for (n, t) in elements {
        if !described.contains(&n) {
            list.extend(accessibility(dast, &names, n, t, &labeled));
        }
    }
    list.extend(parsed);
    list.extend(misplaced_messages(dast, &shown));
    list.extend(misplaced_graphics(dast, &shown));
    list.extend(stray_labels_and_descriptions(dast, &shown));
    list.extend(math_in_short_descriptions(dast, &shown, &names));
    list.extend(unbalanced_brackets(dast, &shown));
    list.extend(style_numbers(dast, &shown));
    list.extend(empty_values(dast, &shown));
    list.extend(rejected_values(dast, &shown));
    list.extend(unknown_formats(dast, &shown));
    list.extend(modules_own_names(dast, &shown));
    list.extend(ignored_max_num_attempts(dast, &shown));
    list.extend(ignored_aggregate_scores(dast, &shown));
    list.extend(misplaced_award_content(dast, &shown));
    list.extend(points_in_numbers(dast, &shown));
    list.extend(misplaced_tables_and_descriptions(dast, &shown));
    list.extend(stray_styles(dast, &shown));
    list.extend(collects_of_nothing(dast, &shown, &names));
    list.extend(types_in_another_case(dast, &shown));
    list.extend(passed_on_in_another_case(dast, &shown));
    list.extend(unlisted_in_another_case(dast, &shown));
    list.extend(quotes_compared(dast, &shown, &names));
    list.extend(comma_text_entries(dast, &shown));
    list.extend(graph_settings(dast, &shown));
    list.extend(shapes_a_reader_unmakes(dast, &shown, &names));
    list.extend(unmade_circles::unmade_circles(dast, &shown, &names));
    list.extend(points_left_out::points_left_out(dast, &shown, &names));
    list.extend(blank_coordinates(dast, &shown));
    list.extend(radii_from_dragged_points(dast, &shown, &names));
    list.extend(positions_from_anchor(dast, &shown));
    list.extend(annotation_refs_of_text(dast, &shown));
    list.extend(lines_that_never_meet(dast, &shown, &names));
    list.extend(unpaired_legend_labels(dast, &shown, &names));
    list.extend(ignored_attributes(dast, &shown));
    list.extend(postponed_rendering(dast, &shown));
    list.extend(given_answers_of_pretzels(dast, &shown));
    list.extend(stray_children(dast, &shown));
    list.extend(content_after_a_run(dast, &shown));
    list.extend(strays_in_awards(dast, &shown));
    crate::diagnostics::sort(&mut list);
    list
}

/// A point as an attribute of a shape writes it.
struct Place {
    at: [f64; 2],
    /// Whether a reader drags it: a `<point>` named, not coordinates.
    moves: bool,
    /// Whether a grid holds it.
    grid: bool,
    /// That grid's spacing and offset, where it is known.
    lattice: Option<[[f64; 2]; 2]>,
}

impl Place {
    /// Whether a reader can move this one and `other`, at one place at
    /// load, apart, or set them exactly at one place: both held to a grid,
    /// or one, and the other written on it.
    fn may_meet(&self, other: &Place) -> bool {
        let on = |grid: &Place, p: &Place| {
            !p.moves
                && grid.lattice.is_some_and(|[d, o]| {
                    (0..2).all(|k| {
                        let steps = (p.at[k] - o[k]) / d[k];
                        (steps - steps.round()).abs() < 1e-9
                    })
                })
        };
        (self.moves || other.moves)
            && (self.at == other.at
                || self.grid && other.grid
                || self.grid && on(self, other)
                || other.grid && on(other, self))
    }
}

/// The points `text` writes one after another, `(1,1) (2,1)`, each of two
/// numbers; none where it writes anything else.
fn places_written(text: &str) -> Option<Vec<Place>> {
    let mut places = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let (inner, after) = rest.strip_prefix('(')?.split_once(')')?;
        let (x, y) = inner.split_once(',')?;
        let at = [x.trim().parse().ok()?, y.trim().parse().ok()?];
        if at.iter().any(|v: &f64| !v.is_finite()) {
            return None;
        }
        places.push(Place {
            at,
            moves: false,
            grid: false,
            lattice: None,
        });
        rest = after.trim_start_matches(|c: char| c == ',' || c.is_whitespace());
    }
    Some(places)
}

/// The spacing and the offset of `<constrainToGrid>` `c`, where each is
/// left out or a number.
fn grid_lattice(d: &Dast, c: NodeId) -> Option<[[f64; 2]; 2]> {
    let read = |name: &str, default: f64| -> Option<f64> {
        let Some(a) = d.attr_peek(c, name) else {
            return Some(default);
        };
        let [n] = d.attr_children(a) else {
            return None;
        };
        (d.kind(*n) == NodeKind::Text)
            .then(|| d.str(*n).trim().parse::<f64>().ok())?
            .filter(|v| v.is_finite())
    };
    let spacing = [read("dx", 1.0)?, read("dy", 1.0)?];
    let offset = [read("xOffset", 0.0)?, read("yOffset", 0.0)?];
    spacing
        .iter()
        .all(|&v| v > 0.0)
        .then_some([spacing, offset])
}

/// The element reference `m` names, by its name alone (`$A`).
fn named_whole(d: &Dast, names: &Names, m: NodeId) -> Option<NodeId> {
    if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
        return None;
    }
    let &[name] = d.macro_path(m) else {
        return None;
    };
    names.only(d, d.strings.get(name))
}

/// The `<point>` reference `m` names, one a reader drags, as written: its
/// coordinates, and whether a grid holds it.
fn dragged_point(d: &Dast, names: &Names, m: NodeId) -> Option<Place> {
    let p = named_whole(d, names, m)?;
    if d.str(p) != "point" || d.copy_kind(p).is_some() {
        return None;
    }
    let held = [
        "fixed",
        "fixLocation",
        "draggable",
        "extend",
        "copy",
        "coords",
        "x",
        "y",
        "z",
        "xs",
    ];
    if held.iter().any(|a| d.attr_peek(p, a).is_some()) {
        return None;
    }
    let mut text = String::new();
    let (mut grid, mut lattice) = (false, None);
    for &c in d.children(p) {
        match d.kind(c) {
            NodeKind::Text => text.push_str(d.str(c)),
            NodeKind::Element => match d.str(c) {
                "constrainToGrid" => (grid, lattice) = (true, grid_lattice(d, c)),
                "label" | "shortDescription" | "description" => {}
                _ => return None,
            },
            _ => return None,
        }
    }
    let [place] = <[Place; 1]>::try_from(places_written(&text)?).ok()?;
    Some(Place {
        moves: true,
        grid,
        lattice,
        ..place
    })
}

/// An info at the points of a `<line>`, a `<circle>`, an `<angle>` or a
/// `<regularPolygon>` that a
/// reader may drag to where they make none, while they are there the
/// shape blank (DIAGNOSTICS-2.9, #4168, #5455): a line's two points at one place
/// at load, or both held to a grid, which a reader can put at one place;
/// likewise a point of an angle's side and its vertex, and two vertices;
/// or the one it is given at the origin, where its other starts;
/// a circle's three in one line at load, or two or more held to grids,
/// whose places can be in a line with where the third starts (#5887); a
/// circle's two beside a radius
/// it writes as a number, wherever they start, as a reader drags them too
/// far apart with no exact coincidence (circle.degenerate). Each is a `<point>` named by a
/// reference written alone, its coordinates numbers it writes, with no
/// constraint but a grid and nothing that fixes it. Points only free
/// drags could bring there have none: a reader all but never lands them
/// exactly there.
fn shapes_a_reader_unmakes(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
    names: &Names,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) || d.copy_kind(n).is_some() {
            continue;
        }
        let tag = d.str(n);
        // A radius the circle writes as a number, beside two points.
        let radius = (tag == "circle")
            .then(|| d.attr_peek(n, "radius"))
            .flatten()
            .map(|a| {
                let mut text = String::new();
                for &c in d.attr_children(a) {
                    if d.kind(c) != NodeKind::Text {
                        return None;
                    }
                    text.push_str(d.str(c));
                }
                text.trim().parse::<f64>().ok().filter(|r| r.is_finite())
            });
        // What else would place it, or give its measure.
        let (attribute, others): (_, &[&str]) = match tag {
            "line" => ("through", &["equation", "center", "slope", "radius"]),
            "circle" => ("through", &["equation", "center", "slope"]),
            "angle" => ("through", &["betweenLines", "radians", "degrees"]),
            "regularPolygon" => ("vertices", &["center"]),
            _ => continue,
        };
        if others
            .iter()
            .chain(&["extend", "copy"])
            .any(|a| d.attr_peek(n, a).is_some())
            || matches!(radius, Some(None))
            || d.children(n).iter().any(|&c| {
                d.kind(c) != NodeKind::Element
                    && !(d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty())
            })
        {
            continue;
        }
        let Some(a) = d.attr_peek(n, attribute) else {
            continue;
        };
        let mut points = Vec::new();
        let mut written = true;
        for &c in d.attr_children(a) {
            let here = match d.kind(c) {
                NodeKind::Text => places_written(d.str(c)),
                NodeKind::Macro => dragged_point(d, names, c).map(|p| vec![p]),
                _ => None,
            };
            match here {
                Some(here) => points.extend(here),
                None => written = false,
            }
        }
        // A circle's info is where a reader moves each of its points.
        if !written || tag == "circle" && points.iter().any(|p| !p.moves) {
            continue;
        }
        let message = match (tag, &points[..]) {
            ("circle", &[_, _]) if radius.is_some() => {
                "A reader can drag the two points this `<circle>` goes through farther apart than twice its radius, where no circle of that radius goes through them: while they are, the circle is blank"
            }
            ("circle", _) if radius.is_some() => continue,
            ("line", [p, q]) if p.may_meet(q) => {
                "A reader can drag the two points this `<line>` goes through to one place, where they make no line: while they are there, the line is blank"
            }
            ("angle", [p, vertex, q, ..]) if p.may_meet(vertex) || q.may_meet(vertex) => {
                "A reader can move a point on a side of this `<angle>` to its vertex, where that side has no direction: while it is there, the angle has no measure and is not drawn"
            }
            ("regularPolygon", [p, q, ..]) if p.may_meet(q) => {
                "A reader can move the two vertices this `<regularPolygon>` is given to one place, where they make no polygon: while they are there, the polygon is blank"
            }
            ("line", [p]) if p.moves && p.at == [0.0, 0.0] => {
                "A reader can drag the point this `<line>` goes through, and its other point: while the two are at one place, as they start, the line is blank"
            }
            (
                "circle",
                all @ &[
                    Place { at: [x1, y1], .. },
                    Place { at: [x2, y2], .. },
                    Place { at: [x3, y3], .. },
                ],
            ) if all.iter().filter(|p| p.grid).count() > 1
                || (x2 - x1) * (y3 - y1) == (y2 - y1) * (x3 - x1)
                    && [x1, y1] != [x2, y2]
                    && [x1, y1] != [x3, y3]
                    && [x2, y2] != [x3, y3] =>
            {
                "A reader can drag the three points this `<circle>` goes through into one line, where no circle goes through them: while they are in one line, the circle is blank"
            }
            _ => continue,
        };
        let why = if radius.is_some() { "apart" } else { "other" };
        let mut info = Diagnostic::info("cells-reader-unmakes-shape", Some(n), message.to_string());
        info.args = texts(vec![
            ("componentType", tag.to_string()),
            ("why", why.to_string()),
        ]);
        info.attribute = Some(attribute.to_string());
        out.push(info);
    }
    out
}

/// An info at a circle's `radius` that reads a coordinate of a point a
/// reader drags (`radius="$P.x"`, or `$pX` naming a `<math>` or a
/// `<number>` that holds only such a reference): a drag can make it
/// negative, read as not written meanwhile (DIAGNOSTICS-2.9,
/// circle.definition, #5486). A point held by an attribute, an extend or
/// anything written in it besides its coordinates is left out.
fn radii_from_dragged_points(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
    names: &Names,
) -> Vec<Diagnostic> {
    // The one reference nodes `kids` hold beside blank text.
    let only_macro = |kids: &[NodeId]| -> Option<NodeId> {
        let mut found = None;
        for &c in kids {
            match d.kind(c) {
                NodeKind::Text if d.str(c).trim().is_empty() => {}
                NodeKind::Macro if found.is_none() && !d.macro_has_index(c) => found = Some(c),
                _ => return None,
            }
        }
        found
    };
    // Whether reference `m` is `$P.x` or `$P.y` of a point a reader drags.
    let dragged_coordinate = |m: NodeId| -> bool {
        let &[name, coord] = d.macro_path(m) else {
            return false;
        };
        if !matches!(d.strings.get(coord), "x" | "y") {
            return false;
        }
        let Some(p) = names.only(d, d.strings.get(name)) else {
            return false;
        };
        let held = [
            "fixed",
            "fixLocation",
            "draggable",
            "extend",
            "copy",
            "constrainTo",
        ];
        d.str(p) == "point"
            && d.copy_kind(p).is_none()
            && !held.iter().any(|a| d.attr_peek(p, a).is_some())
            && d.children(p).iter().all(|&c| match d.kind(c) {
                NodeKind::Text => true,
                NodeKind::Element => {
                    matches!(d.str(c), "label" | "shortDescription" | "description")
                }
                _ => false,
            })
    };
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element
            || d.str(n) != "circle"
            || shown.contains(&n)
            || d.copy_kind(n).is_some()
        {
            continue;
        }
        let Some(a) = d.attr_peek(n, "radius") else {
            continue;
        };
        let Some(m) = only_macro(d.attr_children(a)) else {
            continue;
        };
        let reads = dragged_coordinate(m)
            || matches!(d.macro_path(m), &[name] if names
                .only(d, d.strings.get(name))
                .filter(|&v| {
                    matches!(d.str(v), "math" | "number")
                        && d.copy_kind(v).is_none()
                        && d.attrs(v).all(|a| matches!(d.attr_name(a), "name" | "hide"))
                })
                .and_then(|v| only_macro(d.children(v)))
                .is_some_and(dragged_coordinate));
        if reads {
            let mut info = Diagnostic::info(
                "cells-radius-from-dragged-point",
                Some(n),
                "`radius` is read from a point a reader can drag. While that makes it negative, it is read as not written.".to_string(),
            );
            info.attribute = Some("radius".to_string());
            out.push(info);
        }
    }
    out
}

/// A warning at each attribute of a shape that writes a point with a
/// blank coordinate, `(,1)` or `( , )` (#5482, VALUES-1.2): that point is
/// blank, as are the measures it gives. One per attribute, naming the
/// first such point. A tuple holding a reference or a tag in an entry is
/// not blank there.
fn blank_coordinates(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    const POINTS: &[(&str, &[&str])] = &[
        ("angle", &["through"]),
        ("circle", &["center", "through"]),
        ("line", &["through"]),
        ("lineSegment", &["endpoints"]),
        ("ray", &["endpoint", "through"]),
        ("polygon", &["vertices"]),
        ("polyline", &["vertices"]),
        ("triangle", &["vertices"]),
        ("rectangle", &["vertices", "center"]),
        ("regularPolygon", &["vertices", "center"]),
    ];
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) || d.copy_kind(n).is_some() {
            continue;
        }
        let Some(&(_, attrs)) = POINTS.iter().find(|(tag, _)| *tag == d.str(n)) else {
            continue;
        };
        for &name in attrs {
            let Some(a) = d.attr_peek(n, name) else {
                continue;
            };
            // The attribute as characters, a reference or a tag one that
            // is no blank.
            let mut chars: Vec<char> = Vec::new();
            for &c in d.attr_children(a) {
                match d.kind(c) {
                    NodeKind::Text => chars.extend(d.str(c).chars()),
                    _ => chars.push('$'),
                }
            }
            let (mut depth, mut start, mut blank) = (0i32, 0usize, None);
            let mut entry_empty = true;
            let mut tuple_blank = false;
            for (i, &ch) in chars.iter().enumerate() {
                match ch {
                    '(' | '[' | '{' => {
                        depth += 1;
                        if depth == 1 && ch == '(' {
                            (start, entry_empty, tuple_blank) = (i, true, false);
                        } else {
                            entry_empty = false;
                        }
                    }
                    ')' | ']' | '}' => {
                        if depth == 1 && ch == ')' {
                            let commas = chars[start..i].contains(&',');
                            if commas && (tuple_blank || entry_empty) && blank.is_none() {
                                blank = Some(chars[start..=i].iter().collect::<String>());
                            }
                        } else {
                            entry_empty = false;
                        }
                        depth -= 1;
                    }
                    ',' if depth == 1 => {
                        tuple_blank |= entry_empty;
                        entry_empty = true;
                    }
                    c if c.is_whitespace() => {}
                    _ => entry_empty = false,
                }
            }
            let Some(point) = blank else { continue };
            let mut w = Diagnostic::warning(
                "cells-blank-coordinate",
                Some(n),
                format!(
                    "`{name}` writes the point `{point}`, which has a blank coordinate, so that point is blank"
                ),
            );
            w.args = texts(vec![("attribute", name.to_string()), ("point", point)]);
            w.attribute = Some(name.to_string());
            out.push(w);
        }
    }
    out
}

/// An info at each list of texts the DoenetML writes, for each entry it
/// fixes that holds a comma outside brackets (`doenet-i0065`, DIAGNOSTICS-2.3, #4653): a
/// list shows its entries separated by commas, so such an entry reads as
/// several where the list is shown. A literal piece never holds one: it is
/// split there. A `<text>` of literal text in a list of texts or one typed by what is written in it (a `<list>`, a
/// `<sort>`, a `<shuffle>`): one info each, at the outermost list, which a
/// list written in another shows as its entries. A list made from another
/// (`extend`) has that one's. One in a `<setup>`, not shown there, has its
/// info where a reference shows it, as a choice input's `choiceTexts` do.
/// None in a list shown without commas. An entry whose
/// text only the run knows (a reference) has none here: diagnostics are
/// the compile stage's.
fn comma_text_entries(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    /// Whether list `n` holds texts; None where `n` is no list.
    fn texts_of(d: &Dast, n: NodeId) -> Option<bool> {
        let typed = |name: &str| {
            d.attr_peek(n, "type").map(|a| {
                d.attr_children(a)
                    .iter()
                    .filter(|&&c| d.kind(c) == NodeKind::Text)
                    .map(|&c| d.str(c))
                    .collect::<String>()
                    .trim()
                    .eq_ignore_ascii_case(name)
            })
        };
        match d.str(n) {
            "textList" => Some(true),
            // An extend with a type of its own is an error, and makes none.
            "list"
                if d.copy_kind(n) == Some(crate::dast::CopyKind::Extend)
                    && d.attr_peek(n, "type").is_some() =>
            {
                Some(false)
            }
            "list" => match d.attr_peek(n, "type") {
                None => Some(true),
                Some(_) => typed("text"),
            },
            "sort" | "shuffle" => Some(true),
            t if t.ends_with("List") => Some(false),
            _ => None,
        }
    }
    fn literal_text(d: &Dast, n: NodeId) -> Option<String> {
        let kids = d.children(n);
        kids.iter()
            .all(|&c| d.kind(c) == NodeKind::Text)
            .then(|| kids.iter().map(|&c| d.str(c)).collect::<String>())
            .map(|s| s.trim().to_string())
    }
    /// Whether `text`, an entry, holds a comma outside brackets: one whose
    /// commas are all inside them reads as one (`(1, 2)`, `f(a, b)`).
    fn reads_as_several(text: &str) -> bool {
        text.contains(',') && crate::components::values::list::split_entries(text).len() > 1
    }
    /// The one element the reference `m`, a name alone, names.
    fn named(d: &Dast, m: NodeId) -> Option<NodeId> {
        let &[name] = d.macro_path(m) else {
            return None;
        };
        let name = d.strings.get(name).trim();
        let mut all = NodeId::below(d.len())
            .filter(|&x| d.kind(x) == NodeKind::Element && d.written_name(x) == Some(name));
        let x = all.next().filter(|_| !d.macro_has_index(m))?;
        all.next().is_none().then_some(x)
    }
    /// The literal `prefill` of the text input the reference `m` names.
    fn prefilled(d: &Dast, m: NodeId) -> Option<String> {
        let x = named(d, m).filter(|&x| d.str(x) == "textInput")?;
        let a = d.attr_peek(x, "prefill")?;
        let kids = d.attr_children(a);
        (kids.iter().all(|&c| d.kind(c) == NodeKind::Text))
            .then(|| kids.iter().map(|&c| d.str(c)).collect::<String>())
            .map(|s| s.trim().to_string())
    }
    fn entries(d: &Dast, n: NodeId, texts: bool, deep: u8, out: &mut Vec<String>) {
        for &c in d.children(n) {
            match d.kind(c) {
                // What a text input starts with (`$ti`), which a reader may
                // change to another text with a comma.
                NodeKind::Macro if texts && prefilled(d, c).is_some_and(|t| t.contains(',')) => {
                    out.extend(prefilled(d, c));
                }
                // The pieces of a text, or a choice input's choices, in a
                // `<list>`.
                NodeKind::Macro
                    if texts
                        && matches!(d.str(n), "list" | "textList")
                        && d.macro_path(c).len() == 2 =>
                {
                    named_entries(d, c, false, deep + 1, out);
                }
                NodeKind::Element if d.str(c) == "text" && texts => {
                    if let Some(text) = literal_text(d, c)
                        && reads_as_several(&text)
                    {
                        out.push(text);
                    }
                }
                NodeKind::Element => {
                    if let Some(inner) = texts_of(d, c)
                        && !without_commas(d, c)
                    {
                        entries(d, c, inner, deep, out);
                    }
                }
                _ => {}
            }
        }
        if let Some(a) = d.attr_peek(n, "extend")
            && let &[m] = d.attr_children(a)
            && texts
        {
            named_entries(d, m, false, deep + 1, out);
        }
    }
    /// The one element written with the name that starts reference `m`.
    fn started_by(d: &Dast, m: NodeId) -> Option<NodeId> {
        let name = d.strings.get(*d.macro_path(m).first()?).trim();
        let mut named = NodeId::below(d.len())
            .filter(|&n| d.kind(n) == NodeKind::Element && d.written_name(n) == Some(name));
        match (named.next(), named.next()) {
            (Some(x), None) => Some(x),
            _ => None,
        }
    }
    /// The text a `<text>` or a `<textInput>` holds at load, where the
    /// DoenetML writes it: its own, or that of the one it reads, extends or
    /// is bound to.
    fn held_text(d: &Dast, n: NodeId, deep: u8) -> Option<String> {
        if !matches!(d.str(n), "text" | "textInput") || deep > 8 {
            return None;
        }
        let of = ["extend", "copy", "copyWithState", "bindValueTo", "prefill"];
        let of = of.iter().find_map(|name| d.attr_peek(n, name));
        let kids = match of {
            Some(a) => d.attr_children(a),
            None => d.children(n),
        };
        match kids {
            &[m] if d.kind(m) == NodeKind::Macro => {
                let alone = d.macro_path(m).len() == 1 && !d.macro_has_index(m);
                held_text(d, alone.then(|| started_by(d, m))??, deep + 1)
            }
            _ => (kids.iter())
                .all(|&c| d.kind(c) == NodeKind::Text)
                .then(|| kids.iter().map(|&c| d.str(c)).collect()),
        }
    }
    /// The entries of the list that reference `m` names, of a choice
    /// input's `choiceTexts`, or of a text's `words` or `characters`; with
    /// `setup`, only of a list in a `<setup>`.
    fn named_entries(d: &Dast, m: NodeId, setup: bool, deep: u8, out: &mut Vec<String>) {
        // A list made from itself ends (its error is another check's).
        if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) || deep > 8 {
            return;
        }
        let word = |i: usize| d.macro_path(m).get(i).map(|&s| d.strings.get(s).trim());
        let elements = || NodeId::below(d.len()).filter(|&n| d.kind(n) == NodeKind::Element);
        let Some(x) = started_by(d, m) else {
            return;
        };
        match word(1) {
            None if let Some(texts) = texts_of(d, x)
                && !without_commas(d, x)
                && (!setup
                    || elements().any(|s| d.str(s) == "setup" && d.children(s).contains(&x))) =>
            {
                entries(d, x, texts, deep, out);
            }
            Some("choiceTexts") if d.macro_path(m).len() == 2 && d.str(x) == "choiceInput" => {
                let choices = d.children(x).iter().copied();
                out.extend(
                    choices
                        .filter(|&c| d.kind(c) == NodeKind::Element && d.str(c) == "choice")
                        .filter_map(|c| literal_text(d, c))
                        .filter(|text| reads_as_several(text)),
                );
            }
            Some(pieces @ ("words" | "characters")) if d.macro_path(m).len() == 2 => {
                let text = held_text(d, x, 0).unwrap_or_default();
                match pieces {
                    "words" => out.extend(
                        (text.split_whitespace())
                            .filter(|word| reads_as_several(word))
                            .map(String::from),
                    ),
                    _ if text.contains(',') => out.push(",".to_string()),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    fn without_commas(d: &Dast, n: NodeId) -> bool {
        ["asList", "displayWithCommas"].iter().any(|name| {
            d.attr_peek(n, name).is_some_and(|a| {
                d.attr_children(a)
                    .iter()
                    .filter(|&&c| d.kind(c) == NodeKind::Text)
                    .map(|&c| d.str(c))
                    .collect::<String>()
                    .trim()
                    .eq_ignore_ascii_case("false")
            })
        })
    }
    /// An info at `at` for each of `found`, once: `tag` the list's, as it
    /// was written, or none.
    fn tell(at: NodeId, tag: Option<&str>, found: Vec<String>, out: &mut Vec<Diagnostic>) {
        let mut seen = crate::fx::HashSet::default();
        for entry in found {
            if !seen.insert(entry.clone()) {
                continue;
            }
            let list = tag.map_or("this list".to_string(), |tag| format!("this `<{tag}>`"));
            let mut i = Diagnostic::info(
                "doenet-i0065",
                Some(at),
                format!(
                    "The entry `{entry}` of {list} holds a comma, and a list shows its entries separated by commas, so where it is shown it reads as more than one entry. It is still one entry, which an index picks whole."
                ),
            );
            i.args.insert("entry", entry.into());
            i.args
                .insert("component", tag.unwrap_or("none").to_string().into());
            out.push(i);
        }
    }
    fn walk(d: &Dast, n: NodeId, shown: &crate::fx::HashSet<NodeId>, out: &mut Vec<Diagnostic>) {
        // A reference in a container shows what it names.
        let shows = ComponentType::from_tag(d.str(n)).is_none_or(|ty| ty.container());
        for &c in d.children(n) {
            if shows && d.kind(c) == NodeKind::Macro {
                let mut found = Vec::new();
                named_entries(d, c, true, 0, &mut found);
                tell(c, None, found, out);
            }
            if d.kind(c) != NodeKind::Element || shown.contains(&c) {
                continue;
            }
            let tag = d.str(c);
            if tag == "setup" {
                continue;
            }
            match texts_of(d, c) {
                Some(texts) => {
                    if !without_commas(d, c) {
                        let mut found = Vec::new();
                        entries(d, c, texts, 0, &mut found);
                        tell(c, Some(&tag_written(d, c)), found, out);
                    }
                }
                None => walk(d, c, shown, out),
            }
        }
    }
    // Cheap first: no list of texts and no text's pieces, nothing to walk.
    if !NodeId::below(d.len()).any(|n| {
        d.kind(n) == NodeKind::Element
            && (texts_of(d, n) == Some(true) || d.str(n) == "choiceInput")
            || d.kind(n) == NodeKind::Macro
                && (d.macro_path(n).get(1)).is_some_and(|&piece| {
                    matches!(d.strings.get(piece).trim(), "words" | "characters")
                })
    }) {
        return Vec::new();
    }
    let parent = parents(d);
    let mut out = Vec::new();
    // From each root element, one no element holds, as a virtual parent.
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element && parent[n.index()] == NodeId::NONE {
            walk(d, n, shown, &mut out);
        }
    }
    // What a copy outside a `<setup>` shows of what is written in one.
    let in_setup = |mut n: NodeId| {
        while n != NodeId::NONE && d.str(n) != "setup" {
            n = parent[n.index()];
        }
        n != NodeId::NONE
    };
    let mut copied = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && let Some(a) = d.attr_peek(n, "copy")
            && let &[m] = d.attr_children(a)
            && d.kind(m) == NodeKind::Macro
            && let Some(x) = named(d, m)
            && texts_of(d, x).is_none()
            && in_setup(x)
            && !in_setup(n)
            && !copied.contains(&x)
        {
            copied.push(x);
            walk(d, x, shown, &mut out);
        }
    }
    out
}

/// A warning at each attribute that takes one number, math or point and
/// is written empty (`doenet-e0072`, DIAGNOSTICS-2.8, #3250): it is read
/// as not written, as loading hid it ([`Dast::emptied`]), or as the value
/// that gives nothing ([`Dast::settled_empty`]).
fn empty_values(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    d.emptied()
        .iter()
        .copied()
        .chain(d.settled_empty())
        .filter(|(n, _)| !shown.contains(n))
        .map(|(n, a)| empty_value(d, n, a))
        .collect()
}

/// The warning at attribute `a` of `n`, empty and read as not written.
fn empty_value(d: &Dast, n: NodeId, a: crate::dast::AttrId) -> Diagnostic {
    let name = d.attr_name(a).to_string();
    let mut w = Diagnostic::warning(
        "doenet-e0072",
        Some(n),
        if d.attr_is_blank(a) {
            format!("the `{name}` attribute is empty, so it is read as not written")
        } else if name.eq_ignore_ascii_case("credit") && d.str(n) == "award" {
            format!(
                "The `{name}` attribute is empty, so the award gives no credit. Write a value, or remove the attribute for full credit."
            )
        } else if name.eq_ignore_ascii_case("condition")
            && matches!(d.str(n), "case" | "conditionalContent")
        {
            format!(
                "The `{name}` attribute is empty, so what has it is never shown. Write a condition."
            )
        } else {
            // A `<number>`, or a `<group>` in any attribute of one value.
            let of = match *d.attr_children(a) {
                [m] => match *d.macro_path(m) {
                    [to] => Names::default()
                        .only(d, d.strings.get(to))
                        .map_or("number", |g| d.str(g)),
                    _ => "number",
                },
                _ => "number",
            };
            format!(
                "the `{name}` attribute reads a `<{of}>` with nothing in it, so it is read as not written"
            )
        },
    );
    w.args.insert("attribute", name.clone().into());
    w.attribute = Some(name);
    w
}

/// What says that attribute `a` of `n`, whose value isn't one of its own
/// as `why` says, is read as not written.
pub(in crate::compile) fn rejected_value(
    d: &Dast,
    n: NodeId,
    a: crate::dast::AttrId,
    why: crate::dast::Rejected,
) -> Diagnostic {
    use crate::dast::Rejected;
    use crate::error::Error;
    let attr = d.attr_name(a).to_string();
    let text = attr_text(d, a).trim().to_string();
    let error = match why {
        Rejected::Blank => return empty_value(d, n, a),
        // The error is the reference's.
        Rejected::NoInputs => {
            let call = d.attr_children(a)[0];
            return Diagnostic::error(
                Some(call),
                &Error::EvaluatesNothing(d.bare_call_written(call)),
            );
        }
        Rejected::TypeMix => unreachable!("told by its own errors (`Dast::mixed`)"),
        Rejected::Number => Error::BadNumber { attr, text },
        Rejected::Negative => Error::BadParameter {
            attr,
            text,
            wanted: crate::error::Wanted::NotNegative,
        },
        Rejected::Letters => Error::BadParameter {
            attr,
            text,
            wanted: crate::error::Wanted::Letters,
        },
        Rejected::Type => Error::BadKeyword {
            attr,
            text,
            allowed: crate::components::values::sequence_parameters::TYPES.into(),
        },
        Rejected::Boolean => Error::BadKeyword {
            attr,
            text,
            allowed: "true, false".into(),
        },
        Rejected::NoValue => {
            let mut e = Diagnostic::warning(
                "doenet-e0072",
                Some(n),
                format!(
                    "The `{attr}` attribute is written with no value, so it is read as not written. Write a value, or remove the attribute."
                ),
            );
            e.kind = crate::DiagnosticKind::Error;
            e.args.insert("attribute", attr.clone().into());
            e.attribute = Some(attr);
            return e;
        }
        Rejected::Mixed => {
            let mut e = Diagnostic::warning(
                "doenet-w0203",
                Some(n),
                format!(
                    "the `{attr}` attribute mixes a number with true and false: write `true` or `false`, or a comparison"
                ),
            );
            e.kind = crate::DiagnosticKind::Error;
            e.attribute = Some(attr);
            return e;
        }
        Rejected::Overspecified => {
            let mut w = Diagnostic::warning(
                crate::diagnostics::IGNORED,
                Some(n),
                format!(
                    "`{attr}` is ignored: the `from`, `to` and `step` written say which values it has"
                ),
            );
            w.args = texts(crate::diagnostics::ignored(&attr, "overspecified"));
            w.attribute = Some(attr);
            return w;
        }
    };
    Diagnostic::error(Some(n), &error)
}

/// An error at each attribute whose written value isn't one of its own,
/// read as not written, as loading took it out ([`Dast::rejected`],
/// DIAGNOSTICS-2.8, #3798).
fn rejected_values(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    d.rejected()
        .iter()
        .filter(|(n, _, why)| *why != crate::dast::Rejected::TypeMix && !shown.contains(n))
        // `$$f()` gives too few arguments, which the evaluation says.
        .filter(|&&(n, a, _)| d.attr_name(a) != "input" || !d.is_from_function_macro(n))
        .map(|&(n, a, why)| rejected_value(d, n, a, why))
        .chain(d.mixed().iter().cloned())
        .collect()
}

/// An error at each `format` written as a literal that isn't one of the
/// choices its element's `format` prop names (a `<math format="new1">`):
/// read as not written, so the content is read as text (DIAGNOSTICS-2.8,
/// #5234).
fn unknown_formats(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        let Some(a) = d.attr_peek(n, "format") else {
            continue;
        };
        let Some(choices) = crate::components::ComponentType::from_tag(d.str(n)).and_then(|ty| {
            (ty.prop_defs().iter())
                .find(|def| def.name == "format")
                .and_then(|def| def.choices)
        }) else {
            continue;
        };
        let &[t] = d.attr_children(a) else { continue };
        if d.kind(t) != NodeKind::Text {
            continue;
        }
        let text = d.str(t).trim().to_string();
        if text.is_empty() || choices.iter().any(|c| c.eq_ignore_ascii_case(&text)) {
            continue;
        }
        let error = crate::error::Error::BadKeyword {
            attr: "format".into(),
            text,
            allowed: choices.join(", "),
        };
        found.push(Diagnostic::error(Some(n), &error));
    }
    found
}

/// Whether a component declared in a `<moduleAttributes>` is named
/// `isResponse`.
pub(crate) fn declares_is_response(d: &Dast) -> bool {
    modules_own_names(d, &crate::fx::HashSet::default())
        .iter()
        .filter_map(|w| w.args.get("name"))
        .any(|name| {
            matches!(name, crate::diagnostics::Arg::Text(n) if n.eq_ignore_ascii_case("isResponse"))
        })
}

/// A warning at each component a `<moduleAttributes>` declares with the
/// name of one of `<module>`'s own attributes (`doenet-w0075`): the
/// module's own wins, whatever writes it (decided on #3250, #4226).
fn modules_own_names(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let elements = |n: NodeId| {
        d.children(n)
            .iter()
            .copied()
            .filter(|&c| d.kind(c) == NodeKind::Element)
    };
    let mut out = Vec::new();
    for module in NodeId::below(d.len()) {
        if d.kind(module) != NodeKind::Element || d.str(module) != "module" {
            continue;
        }
        for n in elements(module)
            .filter(|&c| d.str(c) == "moduleAttributes")
            .flat_map(elements)
            .filter(|n| !shown.contains(n))
        {
            let Some(name) = d.attr_peek(n, "name").map(|a| attr_text(d, a)) else {
                continue;
            };
            let name = name.trim().to_string();
            if !crate::components::containers::module::own_attribute(&name) {
                continue;
            }
            let tag = d.str(n).to_string();
            let mut w = Diagnostic::warning(
                "doenet-w0075",
                Some(n),
                format!(
                    "The component `<{tag} name=\"{name}\">` cannot be used as an attribute for a module because the `<module>` component type already has a \"{name}\" attribute defined."
                ),
            );
            w.args.insert("component", tag.into());
            w.args.insert("name", name.into());
            out.push(w);
        }
    }
    out
}

/// A `maxNumAttempts` the check work around it overrides, a warning at
/// it, as the current core's: one on an `<answer>` inside a container
/// whose `sectionWideCheckWork` is on (`doenet-w0070`), and one on such a
/// container inside another (`doenet-w0081`). The container's own counts
/// (#3678). Only a `sectionWideCheckWork` written on, not one bound to a
/// reference, is read here.
fn ignored_max_num_attempts(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let checks_work = |n: NodeId| {
        d.attr_peek(n, "sectionWideCheckWork").is_some_and(|a| {
            d.attr_children(a)
                .iter()
                .all(|&k| d.kind(k) == NodeKind::Text)
                && matches!(
                    attr_text(d, a).trim().to_ascii_lowercase().as_str(),
                    "" | "true"
                )
        })
    };
    let written: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| {
            d.kind(n) == NodeKind::Element
                && !shown.contains(&n)
                && d.attr_peek(n, "maxNumAttempts").is_some()
        })
        .collect();
    if written.is_empty() {
        return Vec::new();
    }
    let parent = parents(d);
    let mut out = Vec::new();
    for n in written {
        let code = if d.str(n) == "answer" {
            "doenet-w0070"
        } else if checks_work(n) {
            "doenet-w0081"
        } else {
            continue;
        };
        let mut up = parent[n.index()];
        let mut inside = false;
        while up != NodeId::NONE {
            if d.kind(up) == NodeKind::Element && checks_work(up) {
                inside = true;
                break;
            }
            up = parent[up.index()];
        }
        if !inside {
            continue;
        }
        let message = if code == "doenet-w0070" {
            "Setting `maxNumAttempts` on an `<answer>` inside a container with `sectionWideCheckWork` has no effect, as the number of attempts is controlled by the container. Set `maxNumAttempts` on the container instead."
        } else {
            "Setting `maxNumAttempts` on a container with `sectionWideCheckWork` that is inside another container with `sectionWideCheckWork` has no effect, as the number of attempts is controlled by the outer container. Set `maxNumAttempts` on the outer container instead."
        };
        let mut w = Diagnostic::warning(code, Some(n), message.to_string());
        w.attribute = Some("maxNumAttempts".to_string());
        out.push(w);
    }
    out
}

/// `aggregateScores="false"` on a container whose `sectionWideCheckWork`
/// is on does nothing: its check work aggregates its answers' scores. A
/// warning at it (`doenet-w0272`, #4373). Only literals are read.
fn ignored_aggregate_scores(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let literal = |n: NodeId, name: &str| -> Option<String> {
        let a = d.attr_peek(n, name)?;
        d.attr_children(a)
            .iter()
            .all(|&k| d.kind(k) == NodeKind::Text)
            .then(|| attr_text(d, a).trim().to_ascii_lowercase())
    };
    // Only an aggregateScores="false" can be ignored: a document with none
    // (most) pays nothing here, not even the map of names below.
    if !NodeId::below(d.len()).any(|n| {
        d.kind(n) == NodeKind::Element
            && !shown.contains(&n)
            && literal(n, "aggregateScores").as_deref() == Some("false")
    }) {
        return Vec::new();
    }
    // Each name written as a literal, and the elements of it.
    let mut named: crate::fx::HashMap<String, Vec<NodeId>> = Default::default();
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && let Some(a) = d.attr_peek(n, "name")
        {
            named
                .entry(attr_text(d, a).trim().to_string())
                .or_default()
                .push(n);
        }
    }
    // The one element an `extend` or a `copy` of `n` names by a name alone.
    let source = |n: NodeId| -> Option<NodeId> {
        let a = ["extend", "copy"].iter().find_map(|w| d.attr_peek(n, w))?;
        let &[m] = d.attr_children(a) else {
            return None;
        };
        if d.kind(m) != NodeKind::Macro {
            return None;
        }
        let &[name] = d.macro_path(m) else {
            return None;
        };
        match named.get(d.strings.get(name).trim())?[..] {
            [x] => Some(x),
            _ => None,
        }
    };
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        if literal(n, "aggregateScores").as_deref() != Some("false") {
            continue;
        }
        // Written here, or on what it extends or copies, which it is
        // again (REFERENCES-1.9, COPIES-1.9, #5048).
        let mut at = Some(n);
        let mut wide = None;
        for _ in 0..8 {
            let Some(x) = at else { break };
            if d.attr_peek(x, "sectionWideCheckWork").is_some() {
                wide = literal(x, "sectionWideCheckWork");
                break;
            }
            at = source(x);
        }
        if !matches!(wide.as_deref(), Some("" | "true")) {
            continue;
        }
        let mut w = Diagnostic::warning(
            "doenet-w0272",
            Some(n),
            "This `aggregateScores=\"false\"` does nothing: a container with `sectionWideCheckWork` aggregates its answers' scores into one. Remove it, or remove `sectionWideCheckWork` to score the answers separately.".to_string(),
        );
        w.attribute = Some("aggregateScores".to_string());
        out.push(w);
    }
    out
}

/// What a `<graph>` writes that can't all be as written, each a warning,
/// where literals alone say so:
///
/// - bounds that cross, a minimum that isn't less than its maximum, one not
///   written being its default, at the graph, which keeps them (#4079);
/// - an attribute ignored in deference to another (DIAGNOSTICS-2.8, #4080),
///   at it: `width` beside `size`; `fixAxes="false"` beside `fixed`; and,
///   with all four bounds, `identicalAxisScales` and an `aspectRatio`, the
///   maximum of the range too short for the ratio, which is lengthened.
///
/// None of an attribute read from a value, nor of a graph made from
/// another, whose attributes are its source's too.
fn graph_settings(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let literal = |n: NodeId, name: &str| -> Option<String> {
        let a = d.attr_peek(n, name)?;
        d.attr_children(a)
            .iter()
            .all(|&k| d.kind(k) == NodeKind::Text)
            .then(|| attr_text(d, a).trim().to_ascii_lowercase())
    };
    let number = |n: NodeId, name: &str| -> Option<f64> {
        let text = literal(n, name)?;
        let v = match text.split_once('/') {
            Some((a, b)) => a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok()?,
            None => text.parse::<f64>().ok()?,
        };
        v.is_finite().then_some(v)
    };
    let on = |n: NodeId, name: &str| matches!(literal(n, name).as_deref(), Some("" | "true"));
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element
            || d.str(n) != "graph"
            || shown.contains(&n)
            || d.copy_kind(n).is_some()
        {
            continue;
        }
        let mut ignored = |name: &str, message: String, args: Vec<(&'static str, String)>| {
            let mut w = Diagnostic::warning(IGNORED, Some(n), message);
            w.args = texts(args);
            w.attribute = Some(name.to_string());
            out.push(w);
        };
        if d.attr_peek(n, "size").is_some() && d.attr_peek(n, "width").is_some() {
            ignored(
                "width",
                "the `width` attribute is ignored, because `size` gives the graph's width: write one of them"
                    .to_string(),
                ignored_beside("width", "size"),
            );
        }
        if on(n, "fixed") && literal(n, "fixAxes").as_deref() == Some("false") {
            ignored(
                "fixAxes",
                "`fixAxes=\"false\"` is ignored, because the graph is `fixed`, which fixes its axes too"
                    .to_string(),
                ignored_beside("fixAxes", "fixed"),
            );
        }
        // A bound written as a number, or its default where not written;
        // None where a value gives it.
        let bound = |name: &str, default: f64| match d.attr_peek(n, name) {
            None => Some(default),
            Some(_) => number(n, name),
        };
        let (x, y) = (
            bound("xMin", -10.0).zip(bound("xMax", 10.0)),
            bound("yMin", -10.0).zip(bound("yMax", 10.0)),
        );
        if let (Some((x0, x1)), Some((y0, y1))) = (x, y)
            && x0 < x1
            && y0 < y1
            && on(n, "identicalAxisScales")
            && ["xMin", "xMax", "yMin", "yMax"]
                .iter()
                .all(|b| d.attr_peek(n, b).is_some())
            && let Some(ratio) = number(n, "aspectRatio").filter(|&r| r > 0.0)
        {
            let (wide, tall) = (x1 - x0, y1 - y0);
            let far = (wide - ratio * tall).abs() > 1e-10 * wide.max(ratio * tall);
            if far {
                let name = if wide < ratio * tall { "xMax" } else { "yMax" };
                ignored(
                    name,
                    format!(
                        "the `{name}` attribute is ignored: with `identicalAxisScales` and this `aspectRatio`, the range must be longer. Leave out one of the four bounds, or the `aspectRatio`"
                    ),
                    crate::diagnostics::ignored(name, "ratio"),
                );
            }
        }
        let crossed: Vec<&str> = [("xMin` and `xMax", x), ("yMin` and `yMax", y)]
            .into_iter()
            .filter(|(_, range)| range.is_some_and(|(lo, hi)| lo > hi))
            .map(|(names, _)| names)
            .collect();
        if !crossed.is_empty() {
            let axes = match crossed[..] {
                [_, _] => "both",
                [names] if names.starts_with('x') => "x",
                _ => "y",
            };
            // Reversed bounds are kept, the axis drawn reversed: an info
            // (graph.crossed-bounds, #4079). Equal ones box the graph as it
            // is planned (`Error::GraphBoundsEqual`).
            out.push(Diagnostic {
                args: texts(vec![
                    ("axes", axes.to_string()),
                    ("bounds", "reversed".to_string()),
                ]),
                ..Diagnostic::info(
                    "cells-graph-bounds-cross",
                    Some(n),
                    format!(
                        "this `<graph>`'s `{}` are reversed: its minimum is greater than its maximum, so the axis is drawn reversed",
                        crossed.join("`, `")
                    ),
                )
            });
        }
    }
    out
}

/// An error at the `ref` of each `<annotation>` that holds text, which
/// names no component (DIAGNOSTICS-2.8, #5643).
fn annotation_refs_of_text(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    NodeId::below(d.len())
        .filter(|n| d.kind(*n) == NodeKind::Element && d.str(*n) == "annotation")
        .filter(|n| !shown.contains(n))
        .filter_map(|n| {
            let text = attr_text(d, d.attr_peek(n, "ref")?);
            let text = text.trim();
            if text.is_empty() {
                return None;
            }
            let mut w = Diagnostic::warning(
                "cells-bad-attribute-value",
                Some(n),
                format!("`ref` can't be `{text}`: it takes a reference, such as `$P`"),
            );
            w.kind = crate::diagnostics::Kind::Error;
            w.args = crate::diagnostics::texts(vec![
                ("value", text.to_string()),
                ("attribute", "ref".to_string()),
                ("wanted", "reference".to_string()),
            ]);
            w.attribute = Some("ref".to_string());
            Some(w)
        })
        .collect()
}

/// Two lines an `<angle>` is given in `betweenLines` that never meet at
/// one point as they are written, parallel or one line (angle.between-lines,
/// #5472): a warning there, and an info where a reader can turn one, by a
/// `<point>` it goes through (DIAGNOSTICS-2.9).
fn lines_that_never_meet(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
    names: &Names,
) -> Vec<Diagnostic> {
    // The two points a line is written through.
    let line = |m: NodeId| -> Option<[Place; 2]> {
        let l = named_whole(d, names, m)?;
        let others = ["equation", "center", "slope", "radius"];
        if d.str(l) != "line"
            || d.copy_kind(l).is_some()
            || others.iter().any(|a| d.attr_peek(l, a).is_some())
            || (d.children(l).iter())
                .any(|&c| d.kind(c) != NodeKind::Element && !d.str(c).trim().is_empty())
        {
            return None;
        }
        let mut places = Vec::new();
        for &c in d.attr_children(d.attr_peek(l, "through")?) {
            match d.kind(c) {
                NodeKind::Text => places.extend(places_written(d.str(c))?),
                NodeKind::Macro => places.push(dragged_point(d, names, c)?),
                _ => return None,
            }
        }
        // One through one point twice is no line, which says so itself.
        <[Place; 2]>::try_from(places)
            .ok()
            .filter(|[p, q]| p.at != q.at)
    };
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element
            || d.str(n) != "angle"
            || shown.contains(&n)
            || d.copy_kind(n).is_some()
            || ["radians", "degrees"]
                .iter()
                .any(|a| d.attr_peek(n, a).is_some())
        {
            continue;
        }
        let Some(a) = d.attr_peek(n, "betweenLines") else {
            continue;
        };
        let given: Vec<NodeId> = (d.attr_children(a).iter().copied())
            .filter(|&c| d.kind(c) != NodeKind::Text || !d.str(c).trim().is_empty())
            .collect();
        let &[first, second, ..] = &given[..] else {
            continue;
        };
        let (Some(one), Some(other)) = (line(first), line(second)) else {
            continue;
        };
        let along = |[p, q]: &[Place; 2]| [q.at[0] - p.at[0], q.at[1] - p.at[1]];
        let ([a, b], [c, e]) = (along(&one), along(&other));
        let across = a * e - b * c;
        if across * across > 1e-24 * (a * a + b * b) * (c * c + e * e) {
            continue;
        }
        let turns = one.iter().chain(&other).any(|p| p.moves);
        let mut found = if turns {
            Diagnostic::info(
                "cells-angle-lines-may-not-meet",
                Some(n),
                "The two lines of this `<angle>` don't meet at one point. Until a reader moves a point so that they do, the angle has no measure and is not drawn."
                    .to_string(),
            )
        } else {
            Diagnostic::warning(
                "cells-angle-lines-never-meet",
                Some(n),
                "The two lines of this `<angle>` never meet at one point, so it has no measure and is not drawn."
                    .to_string(),
            )
        };
        found.attribute = Some("betweenLines".to_string());
        out.push(found);
    }
    out
}

/// An error at each `positionFromAnchor` written as text that is no
/// position (DIAGNOSTICS-2.8, #4238): it is read as not written, and what
/// it places is centered.
fn positions_from_anchor(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    use crate::components::LINE_LABEL_POSITIONS as POSITIONS;
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element
            || shown.contains(&n)
            || ComponentType::from_tag(d.str(n)).is_none()
        {
            continue;
        }
        let Some(a) = d.attr_peek(n, "positionFromAnchor") else {
            continue;
        };
        if !d
            .attr_children(a)
            .iter()
            .all(|&k| d.kind(k) == NodeKind::Text)
        {
            continue;
        }
        let text = attr_text(d, a).trim().to_string();
        if text.is_empty() || POSITIONS.iter().any(|p| text.eq_ignore_ascii_case(p)) {
            continue;
        }
        out.push(Diagnostic::error(
            Some(n),
            &crate::error::Error::BadKeyword {
                attr: "positionFromAnchor".to_string(),
                text,
                allowed: POSITIONS.join(", "),
            },
        ));
    }
    out
}

/// The tag list `n` was written with, where the host has its source: the
/// parser makes a retired `<textList>` a `<list>`.
pub(in crate::compile) fn tag_written(d: &Dast, n: NodeId) -> String {
    (d.written(n).as_deref())
        .and_then(|source| source.strip_prefix('<'))
        .and_then(|rest| rest.split(|c: char| !c.is_alphanumeric()).next())
        .filter(|tag| crate::components::values::list::retired(tag).is_some())
        .unwrap_or_else(|| d.str(n))
        .to_string()
}

/// Whether attribute `name` of `n` is written as one text, and is `text`,
/// in any case.
fn is_written(d: &Dast, n: NodeId, name: &str, text: &str) -> bool {
    d.attr_peek(n, name).is_some_and(|a| {
        (d.attr_children(a).iter()).all(|&c| d.kind(c) == NodeKind::Text)
            && attr_text(d, a).trim().eq_ignore_ascii_case(text)
    })
}

/// `postponeRendering` on an `<aside>` or a `<proof>`, deprecated, a warning
/// at it (aside.postpone, #5191): it changes nothing a reader can tell.
fn postponed_rendering(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        let tag = d.str(n);
        if matches!(tag, "aside" | "proof")
            && let Some(a) = d.attr_peek(n, "postponeRendering")
        {
            found.push(Diagnostic {
                attribute: Some(d.attr_name(a).to_string()),
                args: crate::diagnostics::texts(vec![
                    ("attribute", "postponeRendering".to_string()),
                    ("component", tag.to_string()),
                ]),
                ..Diagnostic::warning(
                    "doenet-w0110",
                    Some(n),
                    format!(
                        "Attribute `postponeRendering` on `<{tag}>` is deprecated and ignored."
                    ),
                )
            });
        }
    }
    found
}

/// A `<givenAnswer>` written in a pretzel's problem, read as the
/// `<answer>` that belongs there, a deprecation warning at it
/// (pretzel.arrangement, #5984). The parser makes each such `<answer>` a
/// `<givenAnswer>`, so the source says which was written.
fn given_answers_of_pretzels(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let named = |n: NodeId, tag: &str| d.kind(n) == NodeKind::Element && d.str(n) == tag;
    (NodeId::below(d.len()))
        .filter(|&n| named(n, "_pretzelArranger"))
        .flat_map(|n| d.children(n))
        .filter(|&&n| named(n, "problem"))
        .flat_map(|&n| d.children(n))
        .filter(|&&n| named(n, "givenAnswer") && !shown.contains(&n))
        .filter(|&&n| {
            d.written(n).is_some_and(|source| {
                (source.get(..12)).is_some_and(|s| s.eq_ignore_ascii_case("<givenAnswer"))
            })
        })
        .map(|&n| {
            Diagnostic::warning(
                "cells-pretzel-given-answer",
                Some(n),
                "`<givenAnswer>` in a `<problem>` of a `<pretzel>` is deprecated; use `<answer>` instead.".to_string(),
            )
        })
        .collect()
}

/// The warnings at an `<image>`'s `licenseVersion`, `licenseName` and
/// `licenseUrl` that do nothing beside what else is written (image.license,
/// #5875): in `beside` a name or an address a code comes before, in `found`
/// a version no license has and an address with no name.
fn unused_license(
    d: &Dast,
    n: NodeId,
    beside: &mut impl FnMut(NodeId, &str, String, Vec<(&'static str, String)>),
    found: &mut Vec<Diagnostic>,
) {
    use crate::components::containers::image::{license_codes, license_has_versions};
    let literal = |name: &str| {
        let a = d.attr_peek(n, name)?;
        (d.attr_children(a).iter())
            .all(|&c| d.kind(c) == NodeKind::Text)
            .then(|| attr_text(d, a))
    };
    let mut unused = |name: &str, reason: &str, message: &str| {
        found.push(Diagnostic {
            attribute: Some(name.to_string()),
            args: texts(vec![("reason", reason.to_string())]),
            ..Diagnostic::warning(UNUSED, Some(n), message.to_string())
        });
    };
    if d.attr_peek(n, "licenseCodes").is_some() {
        let Some(codes) = literal("licenseCodes") else {
            return;
        };
        let codes = license_codes(&codes);
        if codes.is_empty() {
            return;
        }
        if d.attr_peek(n, "licenseVersion").is_some()
            && !codes.iter().any(|l| license_has_versions(l))
        {
            unused(
                "licenseVersion",
                "licenseVersion",
                "The `licenseVersion` attribute is ignored, because no license in `licenseCodes` is a Creative Commons one, which has versions.",
            );
        }
        for name in ["licenseName", "licenseUrl"] {
            beside(
                n,
                name,
                format!(
                    "The `{name}` attribute is ignored, because `licenseCodes` takes its place."
                ),
                ignored_beside(name, "licenseCodes"),
            );
        }
    } else if d.attr_peek(n, "licenseUrl").is_some() && d.attr_peek(n, "licenseName").is_none() {
        unused(
            "licenseUrl",
            "licenseUrl",
            "The `licenseUrl` attribute is ignored, because it is the address of a license that isn't named. Write its `licenseName` too.",
        );
    }
}

/// An attribute that does nothing as written, by the DoenetML alone, a
/// warning at it (DIAGNOSTICS-2.8): the triggers a `triggerWhen` beside them
/// overrides (#4114); the bounds of a graph in a graph, drawn on the outer
/// one's axes (#4131); `startOpen` on a division that isn't collapsible
/// (#4115); `numDecimals` beside `numDigits` (#4231); `sort` on a selection
/// of maths, which have no order (#3922); and the `credit` of a choice whose
/// answer has an award of its own (#3771).
fn ignored_attributes(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut ignored =
        |n: NodeId, name: &str, message: String, args: Vec<(&'static str, String)>| {
            if let Some(a) = d.attr_peek(n, name) {
                out.push(Diagnostic {
                    attribute: Some(d.attr_name(a).to_string()),
                    args: texts(args),
                    ..Diagnostic::warning(IGNORED, Some(n), message)
                });
            }
        };
    let on = |n: NodeId, name: &str| is_written(d, n, name, "") || is_written(d, n, name, "true");
    let mut in_mode = Vec::new();
    let mut graphs: Vec<NodeId> = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        let tag = d.str(n);
        match tag {
            "updateValue" | "callAction" | "triggerSet"
                if d.attr_peek(n, "triggerWhen").is_some() =>
            {
                for name in [
                    "triggerWith",
                    "triggerWhenObjectsClicked",
                    "triggerWhenObjectsFocused",
                ] {
                    ignored(
                        n,
                        name,
                        format!(
                            "the `{name}` attribute is ignored: with `triggerWhen` written, it alone triggers this `<{tag}>`"
                        ),
                        ignored_beside(name, "triggerWhen"),
                    );
                }
            }
            "graph" => graphs.push(n),
            // A rigid shape keeps its size and its angles whatever is
            // written of those (polygon.rigid, #5843).
            "polygon" | "triangle" | "rectangle" | "polyline" if on(n, "rigid") => {
                let name = match is_written(d, n, "preserveSimilarity", "false") {
                    true => Some("preserveSimilarity"),
                    false => None,
                };
                let dilates = on(n, "allowDilation").then_some("allowDilation");
                for name in name.into_iter().chain(dilates) {
                    ignored(
                        n,
                        name,
                        format!("The `{name}` attribute is ignored, because `rigid` takes its place."),
                        ignored_beside(name, "rigid"),
                    );
                }
            }
            "image" if d.copy_kind(n).is_none() => {
                unused_license(d, n, &mut ignored, &mut in_mode);
            }
            "round" if d.attr_peek(n, "numDigits").is_some() => ignored(
                n,
                "numDecimals",
                "the `numDecimals` attribute is ignored, because `numDigits` says how the value is rounded: write one of them"
                    .to_string(),
                ignored_beside("numDecimals", "numDigits"),
            ),
            "selectFromSequence"
                if is_written(d, n, "type", "math")
                    && !is_written(d, n, "sort", "false")
                    && !is_written(d, n, "sort", "unsorted") =>
            {
                ignored(
                    n,
                    "sort",
                    "the `sort` attribute is ignored: maths have no order to sort them by"
                        .to_string(),
                    crate::diagnostics::ignored("sort", "maths"),
                );
            }
            "answer" if d.copy_kind(n).is_none() => {
                let is = |c: &NodeId, t: &str| d.kind(*c) == NodeKind::Element && d.str(*c) == t;
                // A `type` where a `<parsons>` is all there is to respond
                // with (parsons.correct, #5244).
                let others = ["parsons", "label", "shortDescription"];
                let problem_alone = d.children(n).iter().any(|c| is(c, "parsons"))
                    && (d.children(n).iter())
                        .all(|&c| d.is_space(c) || others.iter().any(|t| is(&c, t)));
                if problem_alone && d.attr_peek(n, "type").is_some() {
                    ignored(
                        n,
                        "type",
                        "the `type` attribute is ignored: this `<answer>` holds only a `<parsons>`, which has no type"
                            .to_string(),
                        crate::diagnostics::ignored("type", "problem"),
                    );
                }
                if !d.children(n).iter().any(|c| is(c, "award")) {
                    continue;
                }
                // Its own choices, and those of the choice inputs in it.
                let own = (d.children(n).iter()).filter(|c| is(c, "choice"));
                let of_inputs = (d.children(n).iter())
                    .filter(|c| is(c, "choiceInput"))
                    .flat_map(|&c| d.children(c).iter().filter(|c| is(c, "choice")));
                for &choice in own.chain(of_inputs) {
                    ignored(
                        choice,
                        "credit",
                        "the `credit` attribute is ignored: this choice's `<answer>` has an `<award>`, which gives the credit"
                            .to_string(),
                        crate::diagnostics::ignored("credit", "award"),
                    );
                }
            }
            _ if d.attr_peek(n, "startOpen").is_some()
                && d.copy_kind(n).is_none()
                && (d.attr_peek(n, "collapsible").is_none()
                    || is_written(d, n, "collapsible", "false"))
                && ComponentType::from_tag(tag).is_some_and(|t| {
                    t.def().list_item == Some(crate::components::ListItemRole::Section)
                        && !t.def().flags.collapsible
                }) =>
            {
                let written = d.attr_peek(n, "collapsible").is_some();
                let default = if written { "" } else { " (the default)" };
                in_mode.push(Diagnostic {
                    attribute: Some("startOpen".to_string()),
                    args: crate::diagnostics::texts(vec![
                        ("attribute", "startOpen".to_string()),
                        ("componentType", tag.to_string()),
                        ("mode", "collapsible".to_string()),
                        ("values", "`true`".to_string()),
                        ("value", "false".to_string()),
                        ("written", written.to_string()),
                    ]),
                    ..Diagnostic::warning(
                        "doenet-w0217",
                        Some(n),
                        format!(
                            "The `startOpen` attribute is ignored: a `<{tag}>` reads it only when `collapsible` is `true`, and here `collapsible` is `false`{default}."
                        ),
                    )
                });
            }
            _ => {}
        }
    }
    if graphs.len() > 1 {
        let parent = parents(d);
        for n in graphs {
            let mut at = parent[n.index()];
            while at != NodeId::NONE
                && d.kind(at) == NodeKind::Element
                && LOOKED_THROUGH.contains(&d.str(at))
            {
                at = parent[at.index()];
            }
            if at == NodeId::NONE || d.kind(at) != NodeKind::Element || d.str(at) != "graph" {
                continue;
            }
            for name in ["xMin", "xMax", "yMin", "yMax", "renderer"] {
                ignored(
                    n,
                    name,
                    format!(
                        "the `{name}` attribute is ignored: a graph in a graph is drawn on the outer graph's axes"
                    ),
                    crate::diagnostics::ignored(name, "graphInGraph"),
                );
            }
        }
    }
    out.extend(in_mode);
    out
}

/// A warning (`doenet-w0107`) at each tag or reference after an answer's
/// run, which is compared with nothing, at each that is no part of an
/// answer, and at the answer for its loose text (ANSWERS-1.3, #5232).
fn content_after_a_run(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for r in d.answer_runs() {
        if r.after.is_empty() && r.stray.is_empty() || shown.contains(&r.answer) {
            continue;
        }
        // Each tag or reference marked itself, loose text at the answer
        // (#5232).
        let mut places: Vec<(NodeId, Vec<String>)> = Vec::new();
        for &k in r.after.iter().chain(&r.stray) {
            let (name, at) = match d.kind(k) {
                NodeKind::Element => (format!("`<{}>`", d.str(k)), k),
                NodeKind::Macro => (format!("`${}`", d.macro_written(k)), k),
                _ => ("string".to_string(), r.answer),
            };
            match places.iter_mut().find(|(a, _)| *a == at) {
                Some((_, names)) if !names.contains(&name) => names.push(name),
                Some(_) => {}
                None => places.push((at, vec![name])),
            }
        }
        for (at, names) in places {
            let children = names.join(", ");
            found.push(Diagnostic {
                args: crate::diagnostics::texts(vec![
                    ("componentType", "answer".to_string()),
                    ("children", children.clone()),
                    ("rowOfTabular", "false".to_string()),
                ]),
                ..Diagnostic::warning(
                    "doenet-w0107",
                    Some(at),
                    format!("Invalid children for `<answer>`: Found invalid children: {children}"),
                )
            });
        }
    }
    found
}

/// A child written where it isn't taken, a warning at the tag that holds it
/// (DIAGNOSTICS-2.1), which says so once: in an `<ol>` or a `<ul>` anything
/// but an item (`doenet-w0107`, #4124); a division in a `<p>` (#4087); what is no
/// block in a `<sideBySide>`, which says to put it in a `<stack>` (#4359);
/// an `<answer>` in an `<m>`, an `<me>` or a row, which draws none (#4413);
/// a rule in a `<p>`, and anything but a `<setup>` in an `<hr>`, which
/// draws none; what is no side by side in an `<sbsGroup>`; a `<title>` in a
/// `<cascade>`, which has no heading (`doenet-w0167`);
/// and a `<styleDefinitions>`, which isn't needed (#4202). A group, a repeat
/// or a case is looked through. Only tags known to be misplaced are told of.
fn stray_children(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    /// What is part of a line of text, or a displayed equation.
    const NO_BLOCK: &[&str] = &[
        "answer",
        "mathInput",
        "textInput",
        "booleanInput",
        "choiceInput",
        "matrixInput",
        "math",
        "number",
        "text",
        "boolean",
        "m",
        "me",
        "men",
        "md",
        "mdn",
    ];
    /// Blocks a list doesn't take beside its items.
    const BLOCKS: &[&str] = &["p", "div", "ol", "ul", "graph", "image", "table", "tabular"];
    let is_division = |t: &str| {
        ComponentType::from_tag(t)
            .is_some_and(|ty| ty.def().list_item == Some(crate::components::ListItemRole::Section))
    };
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        let tag = d.str(n);
        let in_math = matches!(tag, "m" | "me" | "men" | "mrow");
        if tag == "cascade" {
            for &c in d.children(n) {
                if d.kind(c) == NodeKind::Element && d.str(c) == "title" {
                    found.push(Diagnostic::warning(
                        "doenet-w0167",
                        Some(c),
                        "A `<cascade>` has no heading, so this `<title>` is not shown. To give it one, wrap the `<cascade>` in a `<section>` and move the `<title>` to the `<section>`.".to_string(),
                    ));
                }
            }
            continue;
        }
        let only_some = matches!(tag, "ol" | "ul" | "sideBySide" | "hr" | "sbsGroup");
        if !in_math && !only_some && !matches!(tag, "p" | "styleDefinitions") {
            continue;
        }
        if tag == "styleDefinitions" {
            found.push(Diagnostic::warning(
                "cells-style-definitions-not-needed",
                Some(n),
                "`<styleDefinitions>` is not needed. Write its `<styleDefinition>`s without it."
                    .to_string(),
            ));
            continue;
        }
        // Each stray tag is marked itself, once for each (#5232); loose
        // text has no tag, so its warning is at the tag it is in.
        let mut stray: Vec<(String, NodeId)> = Vec::new();
        let mut todo: Vec<NodeId> = d.children(n).iter().rev().copied().collect();
        while let Some(c) = todo.pop() {
            let (name, at) = match d.kind(c) {
                NodeKind::Text if only_some && !d.str(c).trim().is_empty() => {
                    ("string".to_string(), n)
                }
                NodeKind::Macro if tag == "hr" => (format!("`${}`", d.macro_written(c)), c),
                NodeKind::Element if LOOKED_THROUGH.contains(&d.str(c)) => {
                    todo.extend(d.children(c).iter().rev().copied());
                    continue;
                }
                NodeKind::Element => {
                    let t = d.str(c);
                    // A choice input that is no drop-down list has no room
                    // in an expression (m.inputs, #5995).
                    if in_math && t == "choiceInput" && block_choices(d, c) {
                        found.push(Diagnostic {
                            args: crate::diagnostics::texts(vec![
                                ("component", t.to_string()),
                                ("reason", "not-inline".to_string()),
                            ]),
                            ..Diagnostic::warning(
                                "doenet-w0125",
                                Some(c),
                                "This `<choiceInput>` is not shown because it is inside math and is not `inline`. Add `inline` so it becomes a drop-down list, which fits inside an expression.".to_string(),
                            )
                        });
                        continue;
                    }
                    let is_stray = match tag {
                        "hr" => t != "setup" && ComponentType::from_tag(t).is_some(),
                        "sbsGroup" => {
                            NO_BLOCK.contains(&t) || BLOCKS.contains(&t) || is_division(t)
                        }
                        "ol" | "ul" => {
                            NO_BLOCK.contains(&t) || BLOCKS.contains(&t) || is_division(t)
                        }
                        "p" => is_division(t) || matches!(t, "pre" | "hr"),
                        "sideBySide" => NO_BLOCK.contains(&t),
                        _ => t == "answer",
                    };
                    if !is_stray {
                        continue;
                    }
                    (format!("`<{t}>`"), c)
                }
                _ => continue,
            };
            if at != n || !stray.iter().any(|(s, a)| *s == name && *a == n) {
                stray.push((name, at));
            }
        }
        // One diagnostic at each place: the loose text's together.
        let mut places: Vec<(NodeId, Vec<String>)> = Vec::new();
        for (name, at) in stray {
            match places.iter_mut().find(|(a, _)| *a == at) {
                Some((_, names)) => names.push(name),
                None => places.push((at, vec![name])),
            }
        }
        for (at, names) in places {
            let children = names.join(", ");
            found.push(if in_math {
                Diagnostic {
                    args: crate::diagnostics::texts(vec![("componentType", tag.to_string())]),
                    ..Diagnostic::warning(
                        "cells-answer-in-math",
                        Some(at),
                        format!(
                            "an `<answer>` inside `<{tag}>` is not drawn: write an input in the math, and outside it an `<answer>` that the input names with `forAnswer`"
                        ),
                    )
                }
            } else if tag == "sideBySide" {
                Diagnostic {
                    args: crate::diagnostics::texts(vec![("children", children.clone())]),
                    ..Diagnostic::warning(
                        "cells-side-by-side-not-a-block",
                        Some(at),
                        format!(
                            "a `<sideBySide>` holds blocks, each a panel, and {children} is none: put it in a `<stack>`"
                        ),
                    )
                }
            } else {
                Diagnostic {
                    args: crate::diagnostics::texts(vec![
                        ("componentType", tag.to_string()),
                        ("children", children.clone()),
                        ("rowOfTabular", "false".to_string()),
                    ]),
                    ..Diagnostic::warning(
                        "doenet-w0107",
                        Some(at),
                        format!("Invalid children for `<{tag}>`: Found invalid children: {children}"),
                    )
                }
            });
        }
    }
    found
}

/// Whether what is written at `nodes` reads an input, by a bounded chain of
/// references.
fn reads_input(d: &Dast, names: &Names, nodes: &[NodeId], depth: u32) -> bool {
    depth < 8
        && nodes.iter().any(|&n| match d.kind(n) {
            NodeKind::Macro => {
                let &[name] = d.macro_path(n) else {
                    return false;
                };
                names
                    .only(d, d.strings.get(name))
                    .is_some_and(|of| reads_input(d, names, &[of], depth + 1))
            }
            NodeKind::Element => {
                ComponentType::from_tag(d.str(n)).is_some_and(|ty| ty.is_input())
                    || reads_input(d, names, d.children(n), depth + 1)
                    || (d.attrs(n)).any(|a| reads_input(d, names, d.attr_children(a), depth + 1))
            }
            _ => false,
        })
}

/// What a graph draws, for its legend's labels ([`unpaired_legend_labels`]),
/// found from the DoenetML alone.
struct Drawn<'d> {
    d: &'d Dast,
    names: &'d Names,
    /// Each object's element, a referenced one's its own, with its kind of
    /// swatch and its style number: a repeat's or a choice's once, for every
    /// iteration and every pick.
    objects: Vec<(NodeId, u8, StyleKey)>,
    /// Every element walked, with what a reference shown there names.
    met: crate::fx::HashSet<NodeId>,
    /// Whether a repeat a reader counts draws some of its objects, which
    /// are not walked: as many as a reader enters (#3798).
    reader_counted: bool,
}

/// An object's style number: written as a whole number, or None for the
/// one around the graph, which is not looked for.
type StyleKey = Option<u32>;

impl Drawn<'_> {
    /// The style `n` writes: `around` where it writes none, None where the
    /// DoenetML doesn't say which it is (a reference, a 0, no number).
    fn style(&self, n: NodeId, around: StyleKey) -> Option<StyleKey> {
        let Some(a) = self.d.attr_peek(n, "styleNumber") else {
            return Some(around);
        };
        match self.d.attr_children(a) {
            &[t] if self.d.kind(t) == NodeKind::Text => (self.d.str(t).trim().parse().ok())
                .filter(|&v| v > 0)
                .map(Some),
            _ => None,
        }
    }

    /// Whether `n` is a repeat whose count reads an input, by references
    /// written in its count's attributes.
    fn counted_by_reader(&self, n: NodeId) -> bool {
        let counts: &[&str] = match self.d.str(n) {
            "repeatForSequence" => &["from", "to", "length", "step"],
            "repeat" => &["for"],
            _ => return false,
        };
        (counts.iter()).any(|&name| {
            (self.d.attr_peek(n, name))
                .is_some_and(|a| self.reads_input(self.d.attr_children(a), 0))
        })
    }

    fn reads_input(&self, nodes: &[NodeId], depth: u32) -> bool {
        reads_input(self.d, self.names, nodes, depth)
    }

    /// Walk `n`, drawn where the style is `around`. None where the DoenetML
    /// doesn't say what is drawn, or in how many styles.
    fn walk(&mut self, n: NodeId, around: StyleKey, depth: u32) -> Option<()> {
        const DRAWS_NOTHING: &[&str] = &[
            "legend",
            "setup",
            "xLabel",
            "yLabel",
            "label",
            "shortDescription",
            "description",
            "annotations",
            // The parser's, in every graph: what an action may add.
            "_dynamicChildren",
        ];
        const CLOSED: &[&str] = &[
            "circle",
            "polygon",
            "triangle",
            "rectangle",
            "regularPolygon",
            "angle",
        ];
        let d = self.d;
        // A chain of references that comes back to itself is reported as one.
        if depth > 32 {
            return None;
        }
        match d.kind(n) {
            NodeKind::Text => return Some(()),
            NodeKind::Macro => {
                let &[name] = d.macro_path(n) else {
                    return None;
                };
                if d.macro_has_index(n) || d.is_function_macro(n) {
                    return None;
                }
                let of = self.names.only(d, d.strings.get(name))?;
                return self.walk(of, around, depth + 1);
            }
            NodeKind::Element => {}
            _ => return None,
        }
        let tag = d.str(n);
        if DRAWS_NOTHING.contains(&tag) {
            return Some(());
        }
        if d.copy_kind(n).is_some() {
            return None;
        }
        // A repeat whose count what a reader enters decides: its objects,
        // however many, may be none (#3798).
        if self.counted_by_reader(n) {
            self.reader_counted = true;
            return Some(());
        }
        let style = self.style(n, around)?;
        self.met.insert(n);
        let kind = match tag {
            "point" | "equilibriumPoint" | "endpoint" => 1,
            t if CLOSED.contains(&t) => 2,
            _ => 0,
        };
        if tag == "list" {
            // Points written as text, each an object in the list's style.
            let a = d.attr_peek(n, "type")?;
            if attr_text(d, a).trim() != "point" {
                return None;
            }
            self.objects.push((n, 1, style));
        } else if !LOOKED_THROUGH.contains(&tag) {
            if !ComponentType::from_tag(tag)?.is_graphical() {
                return None;
            }
            self.objects.push((n, kind, style));
            return Some(());
        }
        (d.children(n).iter()).try_for_each(|&c| self.walk(c, style, depth + 1))
    }
}

/// A legend's `<label>` with no style left to take, which isn't drawn
/// (`cells-legend-label-unpaired`, legend.unpaired-labels): one past the
/// styles of the graph's objects (#4081), a warning at it, and one whose
/// `forObject` names an object the graph doesn't draw (#4707), an error at
/// its `forObject` (#5234). Only where
/// the DoenetML alone says what the graph draws ([`Drawn`]): a label that
/// may pair once a value changes gets none (ADR 0013).
fn unpaired_legend_labels(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
    names: &Names,
) -> Vec<Diagnostic> {
    let is = |n: NodeId, tag: &str| {
        d.kind(n) == NodeKind::Element && d.str(n) == tag && !shown.contains(&n)
    };
    let legends: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| is(n, "legend") && d.copy_kind(n).is_none())
        .collect();
    if legends.is_empty() {
        return Vec::new();
    }
    let parent = parents(d);
    let within = |n: NodeId, of: NodeId| {
        std::iter::successors(Some(n), |&at| {
            Some(parent[at.index()]).filter(|&p| p != NodeId::NONE)
        })
        .any(|at| at == of)
    };
    /// The labels surely in a legend, in order: its own and its groups'.
    fn labels(d: &Dast, n: NodeId, out: &mut Vec<NodeId>) {
        for &c in d.children(n) {
            if d.kind(c) != NodeKind::Element
                || d.copy_kind(c).is_some()
                || d.attr_peek(c, "hide").is_some()
            {
                continue;
            }
            match d.str(c) {
                "label" => out.push(c),
                "group" => labels(d, c, out),
                _ => {}
            }
        }
    }
    let mut found = Vec::new();
    for legend in legends {
        let mut graph = parent[legend.index()];
        while graph != NodeId::NONE
            && d.kind(graph) == NodeKind::Element
            && LOOKED_THROUGH.contains(&d.str(graph))
        {
            graph = parent[graph.index()];
        }
        if graph == NodeId::NONE || !is(graph, "graph") || d.copy_kind(graph).is_some() {
            continue;
        }
        let mut drawn = Drawn {
            d,
            names,
            objects: Vec::new(),
            met: Default::default(),
            reader_counted: false,
        };
        let Some(around) = drawn.style(graph, None) else {
            continue;
        };
        if (d.children(graph).iter())
            .try_for_each(|&c| drawn.walk(c, around, 0))
            .is_none()
        {
            continue;
        }
        // Closed shapes are paired apart only with `displayClosedSwatches`.
        let closed_apart = d.attr_peek(legend, "displayClosedSwatches").is_some();
        let key = |&(_, kind, style): &(NodeId, u8, StyleKey)| match kind {
            2 if !closed_apart => (0, style),
            _ => (kind, style),
        };
        let mut styles: crate::fx::HashSet<(u8, StyleKey)> =
            drawn.objects.iter().map(key).collect();
        let mut all = Vec::new();
        labels(d, legend, &mut all);
        let unpaired = |at: NodeId, reason: &str, message: &str| Diagnostic {
            args: crate::diagnostics::texts(vec![("reason", reason.to_string())]),
            ..Diagnostic::warning("cells-legend-label-unpaired", Some(at), message.to_string())
        };
        // Those naming their object are paired first, and take its style.
        let mut others = Vec::new();
        for label in all {
            let Some(a) = d.attr_peek(label, "forObject") else {
                others.push(label);
                continue;
            };
            let &[m] = d.attr_children(a) else { continue };
            if d.kind(m) != NodeKind::Macro {
                continue;
            }
            let &[name] = d.macro_path(m) else { continue };
            let Some(target) = names.only(d, d.strings.get(name)) else {
                continue;
            };
            // An index is followed only into what is written as a list.
            if d.macro_has_index(m)
                && !matches!(d.str(target), "list" | "repeat" | "repeatForSequence")
            {
                continue;
            }
            if let Some(object) = drawn.objects.iter().find(|o| o.0 == target) {
                styles.remove(&key(object));
            } else if !within(target, graph) && !drawn.met.iter().any(|&n| within(n, target)) {
                // A `forObject` the label can't use: an error at it
                // (DIAGNOSTICS-2.8, #5234).
                found.push(Diagnostic {
                    kind: crate::diagnostics::Kind::Error,
                    attribute: Some("forObject".to_string()),
                    ..unpaired(
                        label,
                        "forObject",
                        "this `<label>` isn't drawn: the graph its legend is in doesn't draw the object its `forObject` names",
                    )
                });
            }
        }
        // Labels past the objects surely drawn, where a repeat a reader
        // counts draws others: an info at load, there for good, as each
        // may have none to pair with (DIAGNOSTICS-2.2, #3798).
        if drawn.reader_counted {
            for label in others.into_iter().skip(styles.len()) {
                found.push(Diagnostic::info(
                    "cells-legend-label-may-be-unpaired",
                    Some(label),
                    "How many objects this `<label>`'s graph draws is what a reader enters: while there are too few, this `<label>` isn't drawn.".to_string(),
                ));
            }
            continue;
        }
        for label in others.into_iter().skip(styles.len()) {
            found.push(unpaired(
                label,
                "noStyleLeft",
                "this `<label>` isn't drawn: the graph has no style left that no other label of its legend has taken",
            ));
        }
    }
    found
}

/// The brackets in a list written as text that don't balance, so they are
/// ignored (`doenet-i0058`, LISTS-1.6, #4691): an operator's operands and a
/// curve's control vectors, a warning at the tag, or an info where the
/// operands are texts; and variant names, an info at the attribute. A
/// `<list>`'s, a `<select>`'s and a repeat's `for` are told where they are
/// read.
fn unbalanced_brackets(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    use crate::components::values::list::brackets_ignored;
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        let tag = d.str(n);
        let Some(ty) = ComponentType::from_tag(tag) else {
            continue;
        };
        let mut say = |attribute: Option<&str>, texts: bool| {
            let message = format!(
                "The brackets in the list of `<{tag}>` don't all match, so they are ignored: the commas or spaces inside them separate entries like any others. To keep one inside an entry, balance the brackets."
            );
            let mut w = if texts {
                Diagnostic::info("doenet-i0058", Some(n), message)
            } else {
                Diagnostic::warning("doenet-i0058", Some(n), message)
            };
            w.attribute = attribute.map(str::to_string);
            w.args = crate::diagnostics::texts(vec![("componentType", tag.to_string())]);
            found.push(w);
        };
        if tag != "list" && ty.operands_are_text_list() && brackets_ignored(d, d.children(n)) {
            let texts = d.attr_peek(n, "type").is_some_and(|a| {
                matches!(d.attr_children(a), &[t] if d.kind(t) == NodeKind::Text && d.str(t).trim().eq_ignore_ascii_case("text"))
            });
            say(None, texts);
        }
        if tag == "variantControl"
            && let Some(a) = d.attr_peek(n, "variantNames")
            && brackets_ignored(d, d.attr_children(a))
        {
            say(Some("variantNames"), true);
        }
    }
    found
}

/// A `<boolean>` that compares a text with plain text in quotes (`$t =
/// "ab"`), which are compared too: an info at it (`cells-quotes-compared`,
/// boolean.compare-text, #4370). None where the text is written with the
/// same quotes.
fn quotes_compared(d: &Dast, shown: &crate::fx::HashSet<NodeId>, names: &Names) -> Vec<Diagnostic> {
    /// The quote `text` is wholly in, if it is.
    fn quote(text: &str) -> Option<char> {
        let text = text.trim();
        (['"', '\'']).into_iter().find(|&q| {
            text.strip_prefix(q)
                .and_then(|t| t.strip_suffix(q))
                .is_some_and(|inner| !inner.contains(q))
        })
    }
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || d.str(n) != "boolean" || shown.contains(&n) {
            continue;
        }
        let mut kids = d
            .children(n)
            .iter()
            .copied()
            .filter(|&c| d.kind(c) != NodeKind::Text || !d.str(c).trim().is_empty());
        let (Some(a), Some(b), None) = (kids.next(), kids.next(), kids.next()) else {
            continue;
        };
        // The plain text beside the comparison, before or after it.
        let (other, plain) = if d.kind(b) == NodeKind::Text {
            let text = d.str(b).trim();
            (
                a,
                text.strip_prefix("!=").or_else(|| text.strip_prefix('=')),
            )
        } else if d.kind(a) == NodeKind::Text {
            let text = d.str(a).trim();
            (
                b,
                text.strip_suffix("!=").or_else(|| text.strip_suffix('=')),
            )
        } else {
            continue;
        };
        let Some((plain, q)) = plain.and_then(|p| Some((p.trim(), quote(p)?))) else {
            continue;
        };
        let compared = match d.kind(other) {
            NodeKind::Element => Some(other),
            NodeKind::Macro if !d.macro_has_index(other) => match d.macro_path(other) {
                &[name] => names.only(d, d.strings.get(name)),
                _ => None,
            },
            _ => None,
        };
        let Some(text) = compared.filter(|&t| matches!(d.str(t), "text" | "textInput")) else {
            continue;
        };
        let written = match d.children(text) {
            &[c] if d.kind(c) == NodeKind::Text => quote(d.str(c)),
            _ => None,
        };
        if written == Some(q) {
            continue;
        }
        found.push(Diagnostic {
            args: crate::diagnostics::texts(vec![("text", plain.to_string())]),
            ..Diagnostic::info(
                "cells-quotes-compared",
                Some(n),
                format!(
                    "the quotes in `{plain}` are part of the text compared: write it without them to compare with the characters between them"
                ),
            )
        });
    }
    found
}

/// Whether the parser's warning `e` about an attribute is on a tag that is
/// no component type, a `<division>` whose `type` names none among them.
fn on_no_component(d: &Dast, e: &crate::dast::ParseError) -> bool {
    let is_type = |tag: &str| {
        (ComponentType::ALL.iter())
            .any(|k| k.def().tags.iter().any(|t| t.eq_ignore_ascii_case(tag)))
    };
    let Some((_, tag)) = e.args.iter().find(|(k, _)| k == "componentType") else {
        return false;
    };
    if tag != "division" {
        return !is_type(tag);
    }
    // One in another case names the division by its `type`, where that is a
    // type; one written twice is among the division's children.
    e.code.as_deref() == Some("doenet-w0197")
        || NodeId::below(d.len())
            .find(|&n| d.kind(n) == NodeKind::Element && d.children(n).contains(&e.node))
            .is_some_and(|division| {
                let ty = d.attr_peek(division, "type").map(|a| d.attr_children(a));
                match ty {
                    None => true,
                    Some(&[text]) if d.kind(text) == NodeKind::Text => !is_type(d.str(text).trim()),
                    Some(_) => false,
                }
            })
}

/// An attribute the schema doesn't list, which the parser says nothing of
/// (a `<subsetOfRealsInput>`'s `xMin`), written in another case: applied
/// for now, with a warning at it (`doenet-w0197`, NAMES-2.2, #5344).
fn unlisted_in_another_case(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) || d.attrs(n).next().is_none() {
            continue;
        }
        let tag = d.str(n);
        // What one passes on is told by `passed_on_in_another_case`.
        if tag == "collect" {
            continue;
        }
        let Some(ty) = ComponentType::from_tag(tag) else {
            continue;
        };
        // Spelled as the type has it, as nearly all are: told apart with
        // nothing allocated, and the language's table not read.
        let own = |attr: &str| {
            attr == "name"
                || crate::dast::is_extend_attr(attr)
                || crate::components::PRESENTATION_ATTRS.contains(&attr)
                || ty.def().attributes.iter().any(|k| k.name == attr)
                || (ty.prop_defs().iter()).any(|p| {
                    use crate::components::PropFrom;
                    matches!(
                        p.from,
                        PropFrom::Attribute | PropFrom::Hold | PropFrom::Style
                    ) && p.attr.unwrap_or(p.name) == attr
                })
        };
        for a in d.attrs(n) {
            let attr = d.attr_name(a);
            // One beside itself in its own case isn't the one applied.
            if own(attr) || d.attr_peek(n, attr) != Some(a) {
                continue;
            }
            let Some(name) = (crate::components::accepted_attributes(ty).into_iter())
                .map(|(name, _)| name)
                .find(|k| *k != attr && k.eq_ignore_ascii_case(attr))
            else {
                continue;
            };
            if super::link::unread::language_attributes(tag)
                .is_none_or(|listed| listed.iter().any(|k| k.eq_ignore_ascii_case(attr)))
            {
                continue;
            }
            found.push(in_another_case(n, attr, name, tag));
        }
    }
    found
}

/// The warning at attribute `attr` of `n`, a `<tag>`, which is `name` in
/// another case.
fn in_another_case(n: NodeId, attr: &str, name: &str, tag: &str) -> Diagnostic {
    Diagnostic {
        attribute: Some(attr.to_string()),
        args: texts(vec![
            ("attribute", attr.to_string()),
            ("suggestion", name.to_string()),
            ("componentType", tag.to_string()),
        ]),
        ..Diagnostic::warning(
            "doenet-w0197",
            Some(n),
            format!(
                "Attribute names are case-sensitive: write `{name}`, not `{attr}`, on a `<{tag}>`. It is applied for now, but will be an error in a later release."
            ),
        )
    }
}

/// An attribute a `<collect>` passes on to what it gathers, written in
/// another case than the type it names has it: applied for now, with a
/// warning at it (`doenet-w0197`, NAMES-1.1, #5344). The parser tells of a
/// tag's own attributes.
fn passed_on_in_another_case(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || d.str(n) != "collect" || shown.contains(&n) {
            continue;
        }
        let Some(a) = d.attr_peek(n, "componentType") else {
            continue;
        };
        let &[text] = d.attr_children(a) else {
            continue;
        };
        let written = d.str(text).trim();
        let named = (d.kind(text) == NodeKind::Text)
            .then(|| {
                (ComponentType::ALL.iter())
                    .flat_map(|k| k.def().tags.iter().copied())
                    .find(|t| t.eq_ignore_ascii_case(written))
            })
            .flatten();
        let Some(known) = named.and_then(super::link::unread::language_attributes) else {
            continue;
        };
        for a in d.attrs(n) {
            let attr = d.attr_name(a);
            if known.iter().any(|k| k == attr) {
                continue;
            }
            let Some(name) = known.iter().find(|k| k.eq_ignore_ascii_case(attr)) else {
                continue;
            };
            found.push(in_another_case(n, attr, name, "collect"));
        }
    }
    found
}

/// A `type` written in another case than the type it names, applied for
/// now, with a warning at it (`doenet-w0197`, TYPES-2.5, #4567). A
/// `<list>`'s and an `<answer>`'s are told where they are read.
fn types_in_another_case(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    const SEQUENCE_TYPES: &[&str] = &["number", "letters", "math"];
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || shown.contains(&n) {
            continue;
        }
        let tag = d.str(n);
        let sequence = match tag {
            "sequence" | "repeatForSequence" | "selectFromSequence" | "animateFromSequence" => true,
            "sort" | "shuffle" | "repeat" | "updateValue" => false,
            _ => continue,
        };
        let Some(a) = d.attr_peek(n, "type") else {
            continue;
        };
        let &[text] = d.attr_children(a) else {
            continue;
        };
        if d.kind(text) != NodeKind::Text {
            continue;
        }
        let written = d.str(text).trim();
        let same = |t: &&str| t.eq_ignore_ascii_case(written);
        let named = if sequence {
            SEQUENCE_TYPES.iter().copied().find(same)
        } else if ComponentType::from_tag(written).is_some() {
            None
        } else {
            ComponentType::ALL
                .iter()
                .filter(|k| !k.def().flags.internal)
                .flat_map(|k| k.def().tags.iter().copied())
                .find(same)
        };
        let Some(name) = named.filter(|&name| name != written) else {
            continue;
        };
        found.push(Diagnostic {
            attribute: Some("type".to_string()),
            args: crate::diagnostics::texts(vec![
                ("kind", "value".to_string()),
                ("attribute", "type".to_string()),
                ("suggestion", name.to_string()),
                ("value", written.to_string()),
                ("componentType", tag.to_string()),
            ]),
            ..Diagnostic::warning(
                "doenet-w0197",
                Some(n),
                format!(
                    "Names are case-sensitive: write `type=\"{name}\"`, not `type=\"{written}\"`, on a `<{tag}>`. It is applied for now, but will be an error in a later release."
                ),
            )
        });
    }
    found
}

/// A `<styleDefinition>` or a `<stylePalette>` where nothing reads it, a
/// warning (`doenet-w0107`, DIAGNOSTICS-2.1): in anything but the document
/// or a division (`styleDefinition.scope`, `stylePalette.scope`), at the
/// tag that holds it (#4196); in a `<setup>` that is in such a tag, at the
/// definition or the palette (#4197).
fn stray_styles(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let ty = |n: NodeId| {
        (d.kind(n) == NodeKind::Element && !shown.contains(&n))
            .then(|| ComponentType::from_tag(d.str(n)))
            .flatten()
    };
    let is_style = |n: NodeId| {
        ty(n).is_some_and(|t| t.def().flags.style_definition || t.def().flags.style_palette)
    };
    if !NodeId::below(d.len()).any(is_style) {
        return Vec::new();
    }
    let parent = parents(d);
    let mut found: Vec<Diagnostic> = Vec::new();
    for n in NodeId::below(d.len()).filter(|&n| is_style(n)) {
        // Out through what puts it where it is, and the setups.
        let mut in_setup = false;
        let mut at = parent[n.index()];
        while at != NodeId::NONE && d.kind(at) == NodeKind::Element {
            let holds = ty(at).is_some_and(|t| t.def().flags.style_holder);
            if !holds && !LOOKED_THROUGH.contains(&d.str(at)) {
                break;
            }
            in_setup |= holds;
            at = parent[at.index()];
        }
        if at == NodeId::NONE {
            continue;
        }
        // One in a tag the core doesn't know, or in a module, an option or
        // another tag that stands for its content, isn't told here.
        let Some(holder) = ty(at) else { continue };
        if holder.def().flags.style_scope || holder.structure_kind().is_some() {
            continue;
        }
        // At the misplaced tag itself (#5232).
        let _ = in_setup;
        let mark = n;
        if found.iter().any(|f| f.node == Some(mark)) {
            continue;
        }
        let (tag, child) = (d.str(at), format!("`<{}>`", d.str(n)));
        found.push(Diagnostic {
            args: crate::diagnostics::texts(vec![
                ("componentType", tag.to_string()),
                ("children", child.clone()),
                ("rowOfTabular", "false".to_string()),
            ]),
            ..Diagnostic::warning(
                "doenet-w0107",
                Some(mark),
                format!("Invalid children for `<{tag}>`: Found invalid children: {child}"),
            )
        });
    }
    found
}

/// Whether reference `m` (`$cc.S`) names what only cases whose `condition`
/// is written `false` of a conditional hold.
pub(in crate::compile) fn only_in_false_cases(d: &Dast, m: NodeId) -> bool {
    let &[choice, name] = d.macro_path(m) else {
        return false;
    };
    if d.macro_has_index(m) {
        return false;
    }
    let Some(cc) = Names::default().only(d, d.strings.get(choice)) else {
        return false;
    };
    if d.str(cc) != "conditionalContent" || d.copy_kind(cc).is_some() {
        return false;
    }
    fn holds(d: &Dast, n: NodeId, name: &str) -> bool {
        d.children(n).iter().any(|&c| {
            d.kind(c) == NodeKind::Element
                && (d.attr_peek(c, "name").is_some_and(|a| {
                    matches!(d.attr_children(a), &[t] if d.kind(t) == NodeKind::Text && d.str(t).trim() == name)
                }) || holds(d, c, name))
        })
    }
    let name = d.strings.get(name);
    let mut held = false;
    for &case in d.children(cc) {
        if d.kind(case) != NodeKind::Element {
            continue;
        }
        if d.str(case) != "case" || d.copy_kind(case).is_some() {
            return false;
        }
        if holds(d, case, name) {
            let never = d.attr_peek(case, "condition").is_some_and(|a| {
                matches!(d.attr_children(a), &[t] if d.kind(t) == NodeKind::Text && d.str(t).trim().eq_ignore_ascii_case("false"))
            });
            if !never {
                return false;
            }
            held = true;
        }
    }
    held
}

/// A `<collect>` that can gather nothing by the DoenetML alone
/// (`cells-collect-gathers-nothing`, collect.gathers-nothing, #3887): with
/// `maxNumber` written as 0, an error at the attribute, which is read as
/// not written (#5234); a warning from one named component
/// whose content holds none of the type and nothing that could make one,
/// at the collect. Told only of tags that make nothing but what is written
/// in them (`PLAIN`), so that none is warned of wrongly.
fn collects_of_nothing(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
    names: &Names,
) -> Vec<Diagnostic> {
    /// Tags that make no component but those written in them.
    const PLAIN: &[&str] = &[
        "p", "div", "graph", "math", "number", "text", "boolean", "point",
    ];
    /// Maths and numbers, of which a collect of either may gather both
    /// (VALUES-1.8).
    const NUMBERS: &[&str] = &["math", "number"];
    /// Whether `n`'s content holds no `tag`, and only tags of `PLAIN` and
    /// text.
    fn holds_no(d: &Dast, n: NodeId, tag: &str) -> bool {
        let is_one = |of: &str| of == tag || NUMBERS.contains(&of) && NUMBERS.contains(&tag);
        d.children(n).iter().all(|&c| match d.kind(c) {
            NodeKind::Text => true,
            NodeKind::Element => {
                PLAIN.contains(&d.str(c))
                    && !is_one(d.str(c))
                    && d.copy_kind(c).is_none()
                    && holds_no(d, c, tag)
            }
            _ => false,
        })
    }
    let literal = |n: NodeId, name: &str| match d.attr_children(d.attr_peek(n, name)?) {
        &[t] if d.kind(t) == NodeKind::Text => Some(d.str(t).trim()),
        _ => None,
    };
    let mut found = Vec::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element || d.str(n) != "collect" || shown.contains(&n) {
            continue;
        }
        let nothing = |source: Option<(&str, &str)>, message: &str| Diagnostic {
            attribute: source.is_none().then(|| "maxNumber".to_string()),
            args: crate::diagnostics::texts(match source {
                Some((name, tag)) => vec![
                    ("reason", "holdsNone".to_string()),
                    ("reference", format!("${name}")),
                    ("componentType", tag.to_string()),
                ],
                None => vec![("reason", "maxNumber".to_string())],
            }),
            ..Diagnostic::warning(
                "cells-collect-gathers-nothing",
                Some(n),
                message.to_string(),
            )
        };
        // `maxNumber` written as 0 can't be used: an error at it, read as
        // not written (DIAGNOSTICS-2.8, #5234).
        if literal(n, "maxNumber").is_some_and(|t| t.parse() == Ok(0.0)) {
            let mut error = nothing(
                None,
                "this `<collect>`'s `maxNumber` is 0, which would gather nothing: it is read as not written",
            );
            error.kind = crate::diagnostics::Kind::Error;
            found.push(error);
            continue;
        }
        let Some(tag) = literal(n, "componentType") else {
            continue;
        };
        let Some(&[from]) = d.attr_peek(n, "from").map(|a| d.attr_children(a)) else {
            continue;
        };
        if d.kind(from) != NodeKind::Macro || d.macro_has_index(from) {
            continue;
        }
        // What only a case never shown holds (#5295).
        if only_in_false_cases(d, from) {
            let reference = format!("${}", d.macro_written(from));
            let mut never = nothing(
                Some(("", tag)),
                &format!(
                    "this `<collect>` gathers nothing: `{reference}` is only in a case whose `condition` is `false`"
                ),
            );
            never.args = crate::diagnostics::texts(vec![
                ("reason", "neverShown".to_string()),
                ("reference", reference),
                ("componentType", tag.to_string()),
            ]);
            found.push(never);
            continue;
        }
        let Some(tag) = PLAIN.iter().find(|p| p.eq_ignore_ascii_case(tag)) else {
            continue;
        };
        let &[name] = d.macro_path(from) else {
            continue;
        };
        let Some(source) = names.only(d, d.strings.get(name)) else {
            continue;
        };
        if PLAIN.contains(&d.str(source))
            && d.copy_kind(source).is_none()
            && holds_no(d, source, tag)
        {
            found.push(nothing(
                Some((d.strings.get(name), tag)),
                &format!(
                    "this `<collect>` gathers nothing: `${}` holds no `<{tag}>`",
                    d.strings.get(name)
                ),
            ));
        }
    }
    found
}

/// A `<number>` with a point or a vector written in it, or a `<text>` with
/// a block, which it leaves out: a warning (`doenet-w0107`) at each one left
/// out (#5232).
fn points_in_numbers(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let left_out = crate::components::values::math::left_out_of_number;
    NodeId::below(d.len())
        .filter(|n| !shown.contains(n))
        .flat_map(|n| {
            (d.children(n).iter().copied())
                .filter(move |&c| left_out(d, n, c))
                .chain(crate::components::values::text::left_out(d, n))
                .map(move |c| (n, c))
        })
        .map(|(n, c)| {
            let shown_as = match crate::components::values::math::left_out_tag(d, c) {
                // A `<section>` is a division of that type.
                Some("division") if let Some(a) = d.attr_peek(c, "type") => {
                    attr_text(d, a).trim().to_string()
                }
                tag => tag.unwrap_or("").to_string(),
            };
            let (tag, child) = (d.str(n), format!("`<{shown_as}>`"));
            Diagnostic {
                args: crate::diagnostics::texts(vec![
                    ("componentType", tag.to_string()),
                    ("children", child.clone()),
                    ("rowOfTabular", "false".to_string()),
                ]),
                ..Diagnostic::warning(
                    "doenet-w0107",
                    Some(c),
                    format!("Invalid children for `<{tag}>`: Found invalid children: {child}"),
                )
            }
        })
        .collect()
}

/// What an award holds beside its content that is no part of it, left out
/// (`doenet-w0107`), at each; a `<p>` there is told of by
/// [`misplaced_award_content`].
fn strays_in_awards(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    (d.award_strays().iter())
        .flat_map(|a| a.strays.iter().copied())
        .filter(|&k| !shown.contains(&k) && d.str(k) != "p")
        .map(|k| {
            let children = format!("`<{}>`", d.str(k));
            Diagnostic {
                args: crate::diagnostics::texts(vec![
                    ("componentType", "award".to_string()),
                    ("children", children.clone()),
                    ("rowOfTabular", "false".to_string()),
                ]),
                ..Diagnostic::warning(
                    "doenet-w0107",
                    Some(k),
                    format!("Invalid children for `<award>`: Found invalid children: {children}"),
                )
            }
        })
        .collect()
}

/// Content an award holds that it can't (#3667), a warning
/// (`doenet-w0107`), as the current core's invalid children: a `<p>` in an
/// `<award>`, looked through groups, whose content is what it compares;
/// and a `<when>` in a `<p>`, where it is no condition: each at the tag
/// itself (#5232).
fn misplaced_award_content(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let is = |n: NodeId, tag: &str| d.kind(n) == NodeKind::Element && d.str(n) == tag;
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        if shown.contains(&n) {
            continue;
        }
        if is(n, "award") {
            let mut todo: Vec<NodeId> = d.children(n).to_vec();
            while let Some(c) = todo.pop() {
                if is(c, "group") {
                    todo.extend(d.children(c).iter().copied());
                } else if is(c, "p") {
                    out.push(Diagnostic {
                        args: crate::diagnostics::texts(vec![
                            ("componentType", "award".to_string()),
                            ("children", "`<p>`".to_string()),
                            ("rowOfTabular", "false".to_string()),
                        ]),
                        ..Diagnostic::warning(
                            "doenet-w0107",
                            Some(c),
                            "Invalid children for `<award>`: Found invalid children: `<p>`"
                                .to_string(),
                        )
                    });
                }
            }
        } else if is(n, "p") {
            for &c in d.children(n).iter().filter(|&&c| is(c, "when")) {
                out.push(Diagnostic {
                    args: crate::diagnostics::texts(vec![
                        ("componentType", "p".to_string()),
                        ("children", "`<when>`".to_string()),
                        ("rowOfTabular", "false".to_string()),
                    ]),
                    ..Diagnostic::warning(
                        "doenet-w0107",
                        Some(c),
                        "Invalid children for `<p>`: Found invalid children: `<when>`".to_string(),
                    )
                });
            }
        }
    }
    out
}

/// What a `styleNumber` written on a graphical object does, decided at
/// load (INHERITANCE-1.5, ADR 0126 decision 5), as the current core's
/// `graphicalStyleNumberAtLoad`: a literal 0 on a type that draws in a
/// style's colors is an error at the attribute (`doenet-e0108`), and it is
/// drawn in style 1. A text that is no number is an error at the
/// attribute. One on an object drawn as text, which it doesn't color
/// there, is nothing to report (#5961).
fn style_numbers(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let written: Vec<(NodeId, ComponentType, crate::dast::AttrId)> = NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element && !shown.contains(&n))
        .filter_map(|n| {
            let a = d.attr_peek(n, "styleNumber")?;
            Some((n, ComponentType::from_tag(d.str(n))?, a))
        })
        .collect();
    if written.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (n, ty, a) in written {
        let children = d.attr_children(a);
        let literal = children
            .iter()
            .all(|&c| d.kind(c) == NodeKind::Text)
            .then(|| children.iter().map(|&c| d.str(c)).collect::<String>())
            .map(|t| t.trim().to_string());
        // A text that is no number is an error at the attribute, read as
        // not written (DIAGNOSTICS-2.8, #3072).
        if let Some(text) = literal.as_deref()
            && !text.is_empty()
            && !text.parse::<f64>().is_ok_and(f64::is_finite)
        {
            out.push(Diagnostic::error(
                Some(n),
                &crate::error::Error::BadNumber {
                    attr: "styleNumber".into(),
                    text: text.to_string(),
                },
            ));
            continue;
        }
        let tag = d.str(n);
        let zero = literal
            .as_deref()
            .and_then(|t| t.parse::<f64>().ok())
            .is_some_and(|v| v.is_finite() && v.round() == 0.0);
        // A `<styleDefinition>`'s number is the style's own (`doenet-e0107`).
        if !ty.draws_in_style_colors() || !zero || tag == "styleDefinition" {
            continue;
        }
        let mut diag = Diagnostic {
            kind: crate::diagnostics::Kind::Error,
            ..Diagnostic::warning(
                "doenet-e0108",
                Some(n),
                format!(
                    "Style 0 is the page's text, which draws no graphics, so a <{tag}> can't take it. It is drawn in style 1, its default."
                ),
            )
        };
        diag.args = crate::diagnostics::texts(vec![("componentType", tag.to_string())]);
        diag.attribute = Some("styleNumber".to_string());
        out.push(diag);
    }
    out
}

/// A `<shortDescription>` holding math (`<math>`, `<m>`, ...), which
/// assistive technology reads verbatim: an accessibility finding of level
/// 2 at the short description (`doenet-a0005`, DIAGNOSTICS-1.3,
/// CORE-REQUESTS row 82), naming the first math tag in it, written there
/// or named by a reference (`$m`), which shows it (#4247).
fn math_in_short_descriptions(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
    names: &Names,
) -> Vec<Diagnostic> {
    const MATH: &[&str] = &["math", "m", "me", "md", "men", "mdn", "interval"];
    NodeId::below(d.len())
        .filter(|&n| {
            d.kind(n) == NodeKind::Element && d.str(n) == "shortDescription" && !shown.contains(&n)
        })
        .filter_map(|n| {
            let mut stack: Vec<NodeId> = d.children(n).to_vec();
            while let Some(c) = stack.pop() {
                let tag = match d.kind(c) {
                    NodeKind::Element => d.str(c),
                    NodeKind::Macro if !d.macro_has_index(c) => {
                        let &[name] = d.macro_path(c) else {
                            continue;
                        };
                        match names.only(d, d.strings.get(name)).map(|n| d.str(n)) {
                            // What a math input shows there is its math.
                            Some("mathInput") => "math",
                            Some(tag) if MATH.contains(&tag) => tag,
                            _ => continue,
                        }
                    }
                    _ => continue,
                };
                if let Some(&m) = MATH.iter().find(|&&m| m == tag) {
                    return Some(Diagnostic::accessibility(
                        2,
                        "doenet-a0005",
                        n,
                        format!(
                            "Short descriptions should not contain math components such as `<{m}>`. Spell out any math with words."
                        ),
                        Vec::from([("component", m.to_string())]),
                    ));
                }
                if LOOKED_THROUGH.contains(&tag) {
                    stack.extend(d.children(c).iter().copied());
                }
            }
            None
        })
        .collect()
}

/// The tags placement looks through: what they hold is placed where they
/// are (a group, a repeat, a choice and its cases).
const LOOKED_THROUGH: &[&str] = &[
    "group",
    "repeat",
    "repeatForSequence",
    "case",
    "conditionalContent",
    "select",
    "else",
];

/// Whether `<{tag}>` holds blocks or a line of text: a table's part or a
/// description does nothing directly in one.
pub(crate) fn holds_content(tag: &str) -> bool {
    matches!(tag, "p" | "div" | "document")
        || ComponentType::from_tag(tag)
            .is_some_and(|ty| ty.def().list_item == Some(crate::components::ListItemRole::Section))
}

/// Whether a reference to a `<label>` directly in `n` is its label, as one
/// written there is (`<circle>$l</circle>`): in a shape that reads nothing
/// else of its content. One that reads its content, a point, a line or a
/// curve of a formula, reads the reference as that.
pub(in crate::compile) fn label_acts(d: &Dast, n: NodeId) -> bool {
    match d.str(n) {
        "circle"
        | "polygon"
        | "triangle"
        | "rectangle"
        | "regularPolygon"
        | "polyline"
        | "lineSegment"
        | "ray"
        | "parabola"
        | "bestFitLine"
        | "cobwebPolyline"
        | "regionBetweenCurves"
        | "regionBetweenCurveXAxis" => true,
        "curve" | "equilibriumCurve" => d.attr_peek(n, "through").is_some(),
        _ => false,
    }
}

/// Whether a reference to a `<shortDescription>` directly in a `<{tag}>`
/// acts as one written there: it names the component, or, where content
/// is, does nothing (shortDescription.setup, shortDescription.stray).
/// Elsewhere, in a `<text>` or a `<label>`, it is read as its text.
pub(crate) fn short_description_acts(tag: &str) -> bool {
    holds_content(tag)
        || tag == "answer"
        || ComponentType::from_tag(tag).is_some_and(|ty| {
            ty.def().needs.is_some() || crate::components::derived::input_short_description(ty)
        })
}

/// The parent of each node of `d` that has one, `NodeId::NONE` else.
fn parents(d: &Dast) -> Vec<NodeId> {
    let mut parent = vec![NodeId::NONE; d.len()];
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element {
            for &c in d.children(n) {
                parent[c.index()] = n;
            }
        }
    }
    parent
}

/// A `<label>` or a `<description>` written where it does nothing, a
/// warning (#4128): a `<description>` in a `<p>`, a `<div>` or directly
/// in the `<document>`, which take none, at that parent (`doenet-w0107`,
/// DIAGNOSTICS-2.1); a `<label>` in a graph with `for`, which a graph's
/// label ignores, at the label (`doenet-w0021`); and a reference to a
/// `<description>` (`$d`) where one does nothing, at the reference. A
/// group, a repeat or a case is looked through; one in a `<setup>` is
/// referenced, not drawn.
fn stray_labels_and_descriptions(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    let el = |n: NodeId| (d.kind(n) == NodeKind::Element && !shown.contains(&n)).then(|| d.str(n));
    if !NodeId::below(d.len())
        .any(|n| el(n).is_some_and(|t| matches!(t, "label" | "description" | "shortDescription")))
    {
        return Vec::new();
    }
    let parent = parents(d);
    let up = |n: NodeId| Some(parent[n.index()]).filter(|&p| p != NodeId::NONE);
    let within = |n: NodeId, tag: &str| {
        let mut p = up(n);
        while let Some(at) = p {
            if el(at) == Some(tag) {
                return true;
            }
            p = up(at);
        }
        false
    };
    let owner = |n: NodeId| {
        let mut p = up(n)?;
        while el(p).is_some_and(|t| LOOKED_THROUGH.contains(&t)) {
            p = up(p)?;
        }
        Some(p)
    };
    let refs = crate::compile::stages::outline::description_refs(d, "description");
    let short = crate::compile::stages::outline::description_refs(d, "shortDescription");
    let mut found: Vec<Diagnostic> = Vec::new();
    for n in NodeId::below(d.len()) {
        let stray = match (refs.contains(&n), short.contains(&n)) {
            (true, _) => owner(n)
                .and_then(el)
                .filter(|p| matches!(*p, "p" | "div" | "document"))
                .map(|p| (p, "`<description>`")),
            // One directly there: a group's is drawn where it is.
            (_, true) => up(n)
                .and_then(el)
                .filter(|p| holds_content(p))
                .map(|p| (p, "`<shortDescription>`")),
            _ => None,
        };
        // One written inside the description it names reads itself: that
        // cycle's error is all there is (DIAGNOSTICS-2.4, #5134).
        let in_its_own = || {
            let name = d.macro_path(n).first().map(|&s| d.strings.get(s));
            let mut p = up(n);
            while let Some(at) = p {
                if d.kind(at) == NodeKind::Element
                    && matches!(d.str(at), "description" | "shortDescription")
                    && d.attr_peek(at, "name").is_some_and(|a| {
                        matches!(d.attr_children(a), &[c]
                            if d.kind(c) == NodeKind::Text && Some(d.str(c).trim()) == name)
                    })
                {
                    return true;
                }
                p = up(at);
            }
            false
        };
        if let Some((parent_tag, child)) = stray
            && !within(n, "setup")
            && !in_its_own()
        {
            found.push(Diagnostic {
                args: crate::diagnostics::texts(vec![
                    ("componentType", parent_tag.to_string()),
                    ("children", child.to_string()),
                    ("rowOfTabular", "false".to_string()),
                ]),
                ..Diagnostic::warning(
                    "doenet-w0107",
                    Some(n),
                    format!(
                        "Invalid children for `<{parent_tag}>`: Found invalid children: {child}"
                    ),
                )
            });
        }
        let Some(t) = el(n) else { continue };
        if within(n, "setup") {
            continue;
        }
        match t {
            "description" => {
                let Some(o) = owner(n) else { continue };
                let Some(parent_tag) = el(o).filter(|p| matches!(*p, "p" | "div" | "document"))
                else {
                    continue;
                };
                // At the description itself (#5232).
                if !found.iter().any(|f| f.node == Some(n)) {
                    found.push(Diagnostic {
                        args: crate::diagnostics::texts(vec![
                            ("componentType", parent_tag.to_string()),
                            ("children", "`<description>`".to_string()),
                            ("rowOfTabular", "false".to_string()),
                        ]),
                        ..Diagnostic::warning(
                            "doenet-w0107",
                            Some(n),
                            format!(
                                "Invalid children for `<{parent_tag}>`: Found invalid children: `<description>`"
                            ),
                        )
                    });
                }
            }
            // Blocks in a label, which holds a line: a warning at each
            // block (#5232). One that names what the label is of reads itself
            // (NAMES-1.7, #3334).
            t if holds_content(t)
                && let Some(l) = owner(n).filter(|&o| el(o) == Some("label")) =>
            {
                let of = up(l).and_then(|o| written_name(d, o));
                let mut reads_itself = false;
                let mut inside: Vec<NodeId> = d.children(n).to_vec();
                while let Some(m) = inside.pop() {
                    inside.extend(d.children(m));
                    if d.kind(m) == NodeKind::Macro
                        && let &[name] = d.macro_path(m)
                        && of.is_some_and(|of| d.strings.get(name).trim() == of)
                    {
                        let error = crate::error::Error::Cycle(format!("${}", d.macro_display(m)));
                        found.push(Diagnostic::error(Some(m), &error));
                        reads_itself = true;
                    }
                }
                if !reads_itself && !found.iter().any(|f| f.node == Some(n)) {
                    // A `<section>` is a division of that type.
                    let tag = match d.attr_peek(n, "type") {
                        Some(a) if t == "division" => attr_text(d, a).trim().to_string(),
                        _ => t.to_string(),
                    };
                    found.push(Diagnostic {
                        args: crate::diagnostics::texts(vec![
                            ("componentType", "label".to_string()),
                            ("children", format!("`<{tag}>`")),
                            ("rowOfTabular", "false".to_string()),
                        ]),
                        ..Diagnostic::warning(
                            "doenet-w0107",
                            Some(n),
                            format!(
                                "Invalid children for `<label>`: Found invalid children: `<{tag}>`"
                            ),
                        )
                    });
                }
            }
            // One written directly in what takes none (slopeField.not-its-function,
            // pegboard.no-label): one a group puts there has no warning.
            "label"
                if let Some(of) = up(n)
                    .and_then(el)
                    .filter(|t| matches!(*t, "slopeField" | "pegboard")) =>
            {
                found.push(Diagnostic {
                    args: crate::diagnostics::texts(vec![
                        ("componentType", of.to_string()),
                        ("children", "`<label>`".to_string()),
                        ("rowOfTabular", "false".to_string()),
                    ]),
                    ..Diagnostic::warning(
                        "doenet-w0107",
                        Some(n),
                        format!("Invalid children for `<{of}>`: Found invalid children: `<label>`"),
                    )
                });
            }
            "label" if d.attr(n, "for").is_some() && within(n, "graph") => {
                found.push(Diagnostic::warning(
                    "doenet-w0021",
                    Some(n),
                    "The `for` attribute on graphical `<label>` is ignored.".to_string(),
                ));
            }
            _ => {}
        }
    }
    found
}

/// A part of a table, a table or a short description where no parent uses
/// it, a warning (`doenet-w0107`, DIAGNOSTICS-2.1) at the parent, or at
/// the tag where the document is its parent and is not written:
///
/// - what a `<tabular>`, a `<row>` or a `<spreadsheet>` doesn't use, text
///   or a tag (#4024, #4137), and the `<cell>`s of a tabular's `<column>`,
///   at the column (`doenet-w0266`);
/// - a `<cell>` or a `<row>` outside a table, and a `<table>`, a
///   `<tabular>` or a `<spreadsheet>` in a paragraph (#4036), and so a
///   `<chart>`, an `<orbitalDiagram>`, an `<orbitalDiagramInput>` or a
///   `<subsetOfRealsInput>` (#5587);
/// - a `<series>` in anything but a chart (#5090);
/// - a `<shortDescription>` in a paragraph, a `<div>`, a division or the
///   document (#4093);
/// - a `<label>` in a paragraph or a `<div>`, which labels nothing there
///   (`cells-label-labels-nothing`), at the label, drawn as written
///   (#4128). One with `for` or `forObject` says what it labels.
///
/// A group, a repeat, a case or a shuffle is looked through, a tag that is
/// none of the core's has its own error, and what is in a `<setup>` is there to be
/// referenced.
fn misplaced_tables_and_descriptions(
    d: &Dast,
    shown: &crate::fx::HashSet<NodeId>,
) -> Vec<Diagnostic> {
    const WATCHED: &[&str] = &[
        "cell",
        "row",
        "table",
        "tabular",
        "spreadsheet",
        "chart",
        "orbitalDiagram",
        "orbitalDiagramInput",
        "subsetOfRealsInput",
        "series",
        "shortDescription",
        "label",
    ];
    let el = |n: NodeId| (d.kind(n) == NodeKind::Element && !shown.contains(&n)).then(|| d.str(n));
    // An atom's diagram a reference puts in a paragraph (`$n.orbitalDiagram`),
    // a block of its own as one written there is (orbitalDiagram.in-paragraph,
    // #5587): the warning at the reference.
    let diagram_ref = |n: NodeId| {
        d.kind(n) == NodeKind::Macro
            && !d.macro_has_index(n)
            && matches!(d.macro_path(n), &[_, prop] if d.strings.get(prop) == "orbitalDiagram")
    };
    if !NodeId::below(d.len())
        .any(|n| el(n).is_some_and(|t| WATCHED.contains(&t)) || diagram_ref(n))
    {
        return Vec::new();
    }
    let parent = parents(d);
    let up = |n: NodeId| Some(parent[n.index()]).filter(|&p| p != NodeId::NONE);
    let structure = |n: NodeId| {
        el(n).is_some_and(|t| {
            matches!(t, "option" | "shuffle" | "sort") || LOOKED_THROUGH.contains(&t)
        })
    };
    let owner = |n: NodeId| {
        let mut p = up(n)?;
        while structure(p) {
            p = up(p)?;
        }
        Some(p)
    };
    let in_setup = |n: NodeId| {
        let mut p = up(n);
        while let Some(at) = p {
            if el(at) == Some("setup") {
                return true;
            }
            p = up(at);
        }
        false
    };
    let mut found: Vec<Diagnostic> = Vec::new();
    let mut invalid = |at: NodeId, holder: NodeId, children: &[String]| {
        if found.iter().any(|f| f.node == Some(at)) {
            return;
        }
        let tag = match el(holder) {
            Some(tag) if !tag.is_empty() => tag.to_string(),
            _ => "document".to_string(),
        };
        let children = children.join(", ");
        found.push(Diagnostic {
            args: crate::diagnostics::texts(vec![
                ("componentType", tag.clone()),
                ("children", children.clone()),
                ("rowOfTabular", "false".to_string()),
            ]),
            ..Diagnostic::warning(
                "doenet-w0107",
                Some(at),
                format!("Invalid children for `<{tag}>`: Found invalid children: {children}"),
            )
        });
    };
    let names = Names::default();
    for n in NodeId::below(d.len()).filter(|&n| diagram_ref(n)) {
        let &[name, _] = d.macro_path(n) else {
            continue;
        };
        let atom = names
            .only(d, d.strings.get(name))
            .is_some_and(|x| d.str(x) == "atom");
        if atom
            && !in_setup(n)
            && let Some(o) = owner(n)
            && el(o) == Some("p")
        {
            invalid(n, o, &["`<orbitalDiagram>`".to_string()]);
        }
    }
    let mut others = Vec::new();
    for n in NodeId::below(d.len()) {
        let Some(t) = el(n) else { continue };
        let watched = WATCHED.contains(&t) || t == "column";
        if !watched || in_setup(n) {
            continue;
        }
        let o = owner(n);
        let o_tag = o.and_then(el);
        // What it holds and doesn't use.
        let uses: &[&str] = match t {
            "tabular" => &["row", "column"],
            "row" => &["cell"],
            "spreadsheet" => &["cell", "row", "column", "cellBlock"],
            _ => &[],
        };
        if !uses.is_empty() {
            // Each tag it doesn't use is marked itself, its loose text at
            // it (#5232).
            let mut unused: Vec<(NodeId, Vec<String>)> = Vec::new();
            let mut todo: Vec<NodeId> = d.children(n).iter().rev().copied().collect();
            while let Some(c) = todo.pop() {
                let (name, at) = if structure(c) {
                    todo.extend(d.children(c).iter().rev().copied());
                    continue;
                } else if d.kind(c) == NodeKind::Text && !d.str(c).trim().is_empty() {
                    ("string".to_string(), n)
                } else if let Some(k) = el(c)
                    && !uses.contains(&k)
                    // A collect stands for what it gathers.
                    && !matches!(k, "setup" | "collect")
                    && ComponentType::from_tag(k).is_some()
                {
                    (format!("`<{k}>`"), c)
                } else {
                    continue;
                };
                match unused.iter_mut().find(|(a, _)| *a == at) {
                    Some((_, names)) if !names.contains(&name) => names.push(name),
                    Some(_) => {}
                    None => unused.push((at, vec![name])),
                }
            }
            // A matrix's row holds its entries.
            if !(t == "row" && o_tag == Some("matrix")) {
                for (at, names) in &unused {
                    invalid(*at, n, names);
                }
            }
        }
        // Where it is.
        let at_top = o.is_none() || o_tag == Some("document");
        match t {
            // A block of its own, drawn in a `<p>` with a warning at it
            // (chart.diagnostics, #5250; orbitalDiagram.in-paragraph,
            // subsetOfRealsInput's, #5587).
            "table"
            | "tabular"
            | "spreadsheet"
            | "chart"
            | "orbitalDiagram"
            | "orbitalDiagramInput"
            | "subsetOfRealsInput"
                if o_tag == Some("p") =>
            {
                invalid(n, o.unwrap_or(n), &[format!("`<{t}>`")]);
            }
            // At the tag itself at the top level (#4036). One made from
            // another there is named to be read (`$e.text`), as in a setup.
            "cell" | "row" if at_top && d.copy_kind(n).is_none() => {
                invalid(n, o.unwrap_or(Dast::ROOT), &[format!("`<{t}>`")]);
            }
            "cell" | "row" if at_top => {}
            // A part of a chart, which nothing else uses (#5090). One that
            // is a module's attribute is read from there, and a tag that
            // stands for its content, or that the core doesn't know, isn't
            // told of.
            "series"
                if at_top
                    || o_tag.is_some_and(|t| {
                        !matches!(t, "chart" | "moduleAttributes")
                            && ComponentType::from_tag(t)
                                .is_some_and(|ty| ty.structure_kind().is_none())
                    }) =>
            {
                invalid(n, o.unwrap_or(Dast::ROOT), &[format!("`<{t}>`")]);
            }
            "cell" | "row" | "shortDescription" if at_top || o_tag.is_some_and(holds_content) => {
                invalid(n, o.unwrap_or(n), &[format!("`<{t}>`")]);
            }
            _ => {}
        }
        match t {
            // A tabular is built row by row: these place a row or a cell in
            // a spreadsheet, and move nothing here (#4037).
            "row" | "cell"
                if o_tag == Some(if t == "row" { "tabular" } else { "row" })
                    && (t == "row" || o.and_then(owner).and_then(el) == Some("tabular")) =>
            {
                let placing: &[&str] = if t == "row" {
                    &["rowNum"]
                } else {
                    &["rowNum", "colNum"]
                };
                for name in placing {
                    if d.attr_peek(n, name).is_some() {
                        others.push(Diagnostic {
                            attribute: Some((*name).to_string()),
                            args: texts(crate::diagnostics::ignored(name, "tabular")),
                            ..Diagnostic::warning(
                                IGNORED,
                                Some(n),
                                format!(
                                    "the `{name}` attribute is ignored: a `<tabular>` is built row by row, each `<{t}>` where it is written"
                                ),
                            )
                        });
                    }
                }
            }
            "column"
                if o_tag == Some("tabular")
                    && d.children(n).iter().any(|&c| el(c) == Some("cell")) =>
            {
                // At each cell, the tag that isn't drawn (#5232).
                for &c in d.children(n).iter().filter(|&&c| el(c) == Some("cell")) {
                    others.push(Diagnostic::warning(
                        "doenet-w0266",
                        Some(c),
                        COLUMN_CELLS.to_string(),
                    ));
                }
            }
            // Cells a reader can have there, by a condition or a count that
            // reads what they enter: an info at the column, at load
            // (DIAGNOSTICS-2.9, #4024).
            "column"
                if o_tag == Some("tabular") && holds_cells_a_reader_makes(d, &names, n, false) =>
            {
                others.push(Diagnostic::info(
                    "doenet-w0266",
                    Some(n),
                    COLUMN_CELLS.to_string(),
                ));
            }
            "label"
                if matches!(o_tag, Some("p" | "div"))
                    // One among the items of a sort or a shuffle is one of
                    // them, content (LISTS-2.5, #5765).
                    && !up(n).and_then(el).is_some_and(|t| matches!(t, "sort" | "shuffle"))
                    && d.attr_peek(n, "for").is_none()
                    && d.attr_peek(n, "forObject").is_none()
                    // One made from another shows that one's words.
                    && d.copy_kind(n).is_none() =>
            {
                others.push(Diagnostic::warning(
                    "cells-label-labels-nothing",
                    Some(n),
                    "This `<label>` labels nothing, so it is shown as text. Write it inside what it labels, or name that with `for`."
                        .to_string(),
                ));
            }
            _ => {}
        }
    }
    found.extend(others);
    found
}

const COLUMN_CELLS: &str = "The `<cell>`s of a `<column>` in a `<tabular>` are ignored, because a `<tabular>` is built row by row. Put the cells in `<row>`s, and use the `<column>` only for its width, alignment and borders.";

/// Whether `n` holds a `<cell>` in a conditional or a repeat whose condition
/// or count reads an input, as `decided` says what `n` is in does.
fn holds_cells_a_reader_makes(d: &Dast, names: &Names, n: NodeId, decided: bool) -> bool {
    d.children(n).iter().any(|&c| {
        if d.kind(c) != NodeKind::Element {
            return false;
        }
        let tag = d.str(c);
        let now = || decided || (d.attrs(c)).any(|a| reads_input(d, names, d.attr_children(a), 0));
        tag == "cell" && decided
            || LOOKED_THROUGH.contains(&tag) && holds_cells_a_reader_makes(d, names, c, now())
    })
}

/// What is drawn only in a graph, written where it does nothing, a
/// warning (`doenet-w0107`, DIAGNOSTICS-2.1, #4061): a shape or a graph in
/// a paragraph, at the paragraph (a shape at the top level is silent); a
/// polygon's or a polyline's children, at it; text, a paragraph or a
/// division in a graph, at the graph; anything but a `<label>` in a
/// legend, at the legend; a legend, an `<xLabel>` or a `<yLabel>`
/// outside a graph, at it; and a slider in a graph or a paragraph, at it
/// (#4263). A group, a repeat or a case is looked through.
fn misplaced_graphics(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    const SHAPES: &[&str] = &[
        "polygon",
        "polyline",
        "rectangle",
        "circle",
        "triangle",
        "regionHalfPlane",
        // Drawn only in a graph: in a paragraph, a warning at each (#5247).
        "regionBetweenCurves",
        "regionBetweenCurveXAxis",
        "ray",
        "regularPolygon",
        "equilibriumCurve",
        "cobwebPolyline",
    ];
    let el = |n: NodeId| (d.kind(n) == NodeKind::Element && !shown.contains(&n)).then(|| d.str(n));
    // Tags that take no text (#5290).
    const NO_TEXT: [&str; 4] = [
        "selectFromSequence",
        "sequence",
        "selectPrimeNumbers",
        "sampleRandomNumbers",
    ];
    let watched = |t: &str| {
        SHAPES.contains(&t)
            || NO_TEXT.contains(&t)
            || matches!(
                t,
                "graph" | "legend" | "xLabel" | "yLabel" | "slider" | "p" | "figure"
            )
    };
    if !NodeId::below(d.len()).any(|n| el(n).is_some_and(watched)) {
        return Vec::new();
    }
    let parent = parents(d);
    let up = |n: NodeId| Some(parent[n.index()]).filter(|&p| p != NodeId::NONE);
    let structure = |n: NodeId| el(n).is_some_and(|t| LOOKED_THROUGH.contains(&t));
    let owner = |n: NodeId| {
        let mut p = up(n)?;
        while structure(p) {
            p = up(p)?;
        }
        Some(p)
    };
    let within = |n: NodeId, tags: &[&str]| {
        let mut p = up(n);
        while let Some(at) = p {
            if el(at).is_some_and(|t| tags.contains(&t)) {
                return true;
            }
            p = up(at);
        }
        false
    };
    // The children of `n`, looked through the structure.
    fn flat(d: &Dast, n: NodeId, structure: &dyn Fn(NodeId) -> bool, out: &mut Vec<NodeId>) {
        for &c in d.children(n) {
            if structure(c) {
                flat(d, c, structure, out);
            } else {
                out.push(c);
            }
        }
    }
    let text = |c: NodeId| d.kind(c) == NodeKind::Text && !d.str(c).trim().is_empty();
    let mut found = Vec::new();
    let mut extra = Vec::new();
    // With the values of the code's entry: the tag whose children are
    // refused, and those children, as the current core lists them (text
    // as `string`).
    let mut warn = |at: NodeId, message: String, component_type: &str, children: String| {
        if !found.iter().any(|f: &Diagnostic| f.node == Some(at)) {
            found.push(Diagnostic {
                args: crate::diagnostics::texts(vec![
                    ("componentType", component_type.to_string()),
                    ("children", children),
                    ("rowOfTabular", "false".to_string()),
                ]),
                ..Diagnostic::warning("doenet-w0107", Some(at), message)
            });
        }
    };
    let listed = |kids: &[NodeId], refused: &dyn Fn(NodeId) -> bool| -> String {
        let mut names: Vec<String> = Vec::new();
        for &c in kids.iter().filter(|&&c| refused(c)) {
            let name = el(c).map_or_else(|| "string".to_string(), |k| format!("`<{k}>`"));
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names.join(", ")
    };
    let tag_of = |n: Option<NodeId>| n.and_then(el).unwrap_or("document");
    // Where the refused children `kids` of `n` are marked: each tag at
    // itself, and loose text at `n` (#5232).
    let refused_places = |n: NodeId, kids: &[NodeId], refused: &dyn Fn(NodeId) -> bool| {
        let mut at: Vec<NodeId> = Vec::new();
        for &c in kids.iter().filter(|&&c| refused(c)) {
            let place = if el(c).is_some() { c } else { n };
            if !at.contains(&place) {
                at.push(place);
            }
        }
        at
    };
    // The children of `n` marked at `at`: the one tag, or the loose text.
    let places_kids = |at: NodeId, n: NodeId, kids: &[NodeId]| -> Vec<NodeId> {
        if at == n {
            kids.iter().copied().filter(|&c| el(c).is_none()).collect()
        } else {
            vec![at]
        }
    };
    for n in NodeId::below(d.len()) {
        let Some(t) = el(n) else { continue };
        if !watched(t) || within(n, &["setup"]) {
            continue;
        }
        let in_graph = within(n, &["graph"]);
        let o = owner(n);
        // Each misplaced tag is marked itself (#5232).
        if (t == "graph" || (SHAPES.contains(&t) && !in_graph))
            && let Some(o) = o
            && el(o) == Some("p")
        {
            warn(
                n,
                format!(
                    "`<{t}>` is drawn only in a graph or as a block of its own, not inside `<p>`"
                ),
                "p",
                format!("`<{t}>`"),
            );
        }
        // A paragraph or a figure is a block of its own, which a paragraph
        // doesn't hold (DIAGNOSTICS-2.1, #5290).
        // One made by a reference is that reference's to judge.
        let referenced = d.attr_peek(n, "extend").is_some() || d.attr_peek(n, "copy").is_some();
        if matches!(t, "p" | "figure") && !referenced && o.and_then(el) == Some("p") {
            warn(
                n,
                format!(
                    "`<{t}>` is a block of its own, not part of a paragraph: write it outside `<p>`"
                ),
                "p",
                format!("`<{t}>`"),
            );
        }
        // Loose text where no text is taken: a warning at the tag that
        // holds it (DIAGNOSTICS-2.1, #5290).
        if NO_TEXT.contains(&t) && !referenced && d.children(n).iter().any(|&c| text(c)) {
            warn(
                n,
                format!("text inside `<{t}>` does nothing: it takes none"),
                t,
                "string".to_string(),
            );
        }
        match t {
            // Between its first two functions: each one past those is
            // ignored, a warning at it (DIAGNOSTICS-2.1, #5247).
            "regionBetweenCurves" => {
                let mut kids = Vec::new();
                flat(d, n, &structure, &mut kids);
                let presents = |c: NodeId| {
                    el(c).is_some_and(|k| matches!(k, "label" | "shortDescription" | "description"))
                };
                let functions = kids
                    .iter()
                    .copied()
                    .filter(|&c| (el(c).is_some() && !presents(c)) || d.kind(c) == NodeKind::Macro);
                for c in functions.skip(2) {
                    extra.push(Diagnostic::warning(
                        "cells-region-extra-function",
                        Some(c),
                        "A `<regionBetweenCurves>` is between its first two functions, so this one is ignored.".to_string(),
                    ));
                }
            }
            "polygon" | "polyline" => {
                let mut kids = Vec::new();
                flat(d, n, &structure, &mut kids);
                // A label or a description presents it.
                let refused = |c: NodeId| {
                    text(c)
                        || el(c).is_some_and(|k| {
                            !matches!(k, "label" | "shortDescription" | "description")
                        })
                };
                // Each refused tag marked itself, the loose text at what
                // holds it (#5232).
                for at in refused_places(n, &kids, &refused) {
                    warn(
                        at,
                        format!(
                            "what is written inside `<{t}>` does nothing: its vertices are its `vertices` attribute"
                        ),
                        t,
                        listed(&places_kids(at, n, &kids), &refused),
                    );
                }
            }
            "graph" => {
                let mut kids = Vec::new();
                flat(d, n, &structure, &mut kids);
                let refused = |c: NodeId| {
                    text(c)
                        || el(c)
                            .and_then(ComponentType::from_tag)
                            .is_some_and(crate::components::not_drawn_in_a_graph)
                };
                // Each refused tag marked itself, the loose text at what
                // holds it (#5232).
                for at in refused_places(n, &kids, &refused) {
                    warn(
                        at,
                        "text, a paragraph or a division inside `<graph>` is not drawn".to_string(),
                        "graph",
                        listed(&places_kids(at, n, &kids), &refused),
                    );
                }
            }
            "legend" => {
                if o.and_then(el) != Some("graph") {
                    warn(
                        n,
                        "`<legend>` is drawn only directly in a graph".to_string(),
                        tag_of(o),
                        "`<legend>`".to_string(),
                    );
                }
                let mut kids = Vec::new();
                flat(d, n, &structure, &mut kids);
                let refused = |c: NodeId| text(c) || el(c).is_some_and(|k| k != "label");
                // Each refused tag marked itself, the loose text at what
                // holds it (#5232).
                for at in refused_places(n, &kids, &refused) {
                    warn(
                        at,
                        "a legend draws only its `<label>`s: what else is inside `<legend>` is not drawn".to_string(),
                        "legend",
                        listed(&places_kids(at, n, &kids), &refused),
                    );
                }
            }
            // A slider in a graph is not drawn there, and one in a
            // paragraph is drawn in it, though it is a block of its own
            // (#4263).
            "slider" => match o {
                Some(o) if el(o) == Some("graph") => {
                    warn(
                        n,
                        "`<slider>` inside `<graph>` is not drawn".to_string(),
                        "graph",
                        "`<slider>`".to_string(),
                    );
                }
                Some(o) if el(o) == Some("p") => {
                    warn(
                        n,
                        "`<slider>` is a block of its own, not part of a paragraph: write it outside `<p>`"
                            .to_string(),
                        "p",
                        "`<slider>`".to_string(),
                    );
                }
                _ => {}
            },
            "xLabel" | "yLabel" if !matches!(o.and_then(el), Some("graph" | "chart")) => {
                warn(
                    n,
                    format!("`<{t}>` is drawn only directly in a graph or a chart"),
                    tag_of(o),
                    format!("`<{t}>`"),
                );
            }
            _ => {}
        }
    }
    found.extend(extra);
    found
}

/// A `<cascadeMessage>` written, or referenced, anywhere but directly in
/// a cascade or directly in a step of one, which is not drawn: a warning
/// at the tag it is in, or at the message when it is at the top of the
/// document; and one before a cascade's first step, which no gap comes
/// before (cascadeMessage.placement, DIAGNOSTICS-2.1). A group, a repeat
/// or a case is looked through; one in a `<setup>` gives none.
fn misplaced_messages(d: &Dast, shown: &crate::fx::HashSet<NodeId>) -> Vec<Diagnostic> {
    use crate::fx::HashMap;
    let Some(gate) = ComponentType::ALL.iter().find_map(|t| t.step_gate()) else {
        return Vec::new();
    };
    let tag = gate.message.tag();
    let is_el = |n: NodeId, t: &str| d.kind(n) == NodeKind::Element && d.str(n) == t;
    let messages: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| is_el(n, tag) && !shown.contains(&n))
        .collect();
    if messages.is_empty() {
        return Vec::new();
    }
    let parent = parents(d);
    let up = |n: NodeId| Some(parent[n.index()]).filter(|&p| p != NodeId::NONE);
    let ty = |n: NodeId| {
        (d.kind(n) == NodeKind::Element)
            .then(|| ComponentType::from_tag(d.str(n)))
            .flatten()
    };
    let structure = |n: NodeId| is_el(n, d.str(n)) && LOOKED_THROUGH.contains(&d.str(n));
    // The nearest ancestor that is no structure, looked through.
    let owner = |n: NodeId| {
        let mut p = up(n)?;
        while structure(p) {
            p = up(p)?;
        }
        Some(p)
    };
    let in_setup = |n: NodeId| {
        let mut p = up(n);
        while let Some(at) = p {
            if is_el(at, "setup") {
                return true;
            }
            p = up(at);
        }
        false
    };
    // The names a reference names alone (`$s`), which a step referenced
    // into a cascade, or a message referenced where it is shown, has.
    let mut referenced: HashMap<String, Vec<NodeId>> = HashMap::default();
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Macro
            && let &[name] = d.macro_path(n)
            && !d.macro_has_index(n)
        {
            referenced
                .entry(d.strings.get(name).to_string())
                .or_default()
                .push(n);
        }
    }
    let name_of = |n: NodeId| {
        d.attr_peek(n, "name")
            .map(|a| attr_text(d, a).trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let is_cascade = |n: NodeId| ty(n).is_some_and(|t| t.step_gate().is_some());
    let mut found = Vec::new();
    let mut warn = |at: NodeId, place: &str, message: &str| {
        found.push(Diagnostic {
            args: crate::diagnostics::texts(vec![("place", place.to_string())]),
            ..Diagnostic::warning(
                "cells-misplaced-cascade-message",
                Some(at),
                message.to_string(),
            )
        });
    };
    // Where a message at `n` (written, or a reference to one) is: nothing
    // to say when it serves a cascade, else where to warn.
    let root = |n: NodeId| matches!(d.str(n), "" | "document");
    let mut place = |n: NodeId| {
        let Some(o) = owner(n).filter(|&o| !root(o)) else {
            return warn(
                n,
                "elsewhere",
                "A <cascadeMessage> outside a <cascade> is not drawn: it is shown only directly in a cascade or in a step of one.",
            );
        };
        if is_cascade(o) {
            // Before the cascade's first step no gap comes.
            let mut steps_before = false;
            let mut stack: Vec<NodeId> = d.children(o).iter().rev().copied().collect();
            while let Some(c) = stack.pop() {
                if c == n {
                    break;
                }
                match d.kind(c) {
                    NodeKind::Macro => steps_before = true,
                    NodeKind::Element if structure(c) => {
                        stack.extend(d.children(c).iter().rev().copied());
                    }
                    NodeKind::Element
                        if ty(c).is_none_or(|t| t != gate.message && !gate.skip.contains(&t)) =>
                    {
                        steps_before = true;
                    }
                    _ => {}
                }
                if steps_before {
                    break;
                }
            }
            if !steps_before {
                warn(
                    n,
                    "beforeFirstStep",
                    "A <cascadeMessage> before a cascade's first step is never shown: no gap comes before the first step.",
                );
            }
            return;
        }
        let step = ty(o).is_some_and(|t| gate.headed.contains(&t));
        if step && owner(o).is_some_and(is_cascade) {
            return;
        }
        // A division referenced as a step somewhere: what its message does
        // where it is written is open.
        if step && name_of(o).is_some_and(|name| referenced.contains_key(&name)) {
            return;
        }
        // The message is marked itself, as a reference to one is (#5232).
        warn(
            n,
            "elsewhere",
            "A <cascadeMessage> here is not drawn: it is shown only directly in a cascade or in a step of one.",
        );
    };
    for &m in &messages {
        if in_setup(m) {
            // A reference to it is a message where the reference is.
            if let Some(name) = name_of(m)
                && let Some(refs) = referenced.get(&name)
            {
                for &r in refs {
                    if !in_setup(r) {
                        place(r);
                    }
                }
            }
            continue;
        }
        place(m);
    }
    found
}

/// The elements inside one whose children are source it shows as text
/// (`shows_source`, a `<displayDoenetML>`), which are never made, so no
/// rule about made components reads them.
fn shown_as_source(d: &Dast) -> crate::fx::HashSet<NodeId> {
    fn mark(d: &Dast, n: NodeId, set: &mut crate::fx::HashSet<NodeId>) {
        for &c in d.children(n) {
            if d.kind(c) == NodeKind::Element && set.insert(c) {
                mark(d, c, set);
            }
        }
    }
    let mut set = crate::fx::HashSet::default();
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && ComponentType::from_tag(d.str(n)).is_some_and(|t| t.def().flags.shows_source)
        {
            mark(d, n, &mut set);
        }
    }
    set
}

/// Every node inside an element whose content is another document's
/// source (`source_content`, a `<codeEditor>`'s, ADR 0118) or source to
/// show (`shows_source`, a `<displayDoenetML>`'s, ADR 0119).
pub(crate) fn source_content_nodes(d: &Dast) -> crate::fx::HashSet<NodeId> {
    fn mark(d: &Dast, n: NodeId, set: &mut crate::fx::HashSet<NodeId>) {
        for &c in d.children(n) {
            if set.insert(c) && d.kind(c) == NodeKind::Element {
                mark(d, c, set);
            }
        }
    }
    let mut set = crate::fx::HashSet::default();
    if d.parse_errors().is_empty() {
        return set;
    }
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && !set.contains(&n)
            && ComponentType::from_tag(d.str(n)).is_some_and(|t| {
                let flags = &t.def().flags;
                flags.source_content || flags.shows_source
            })
        {
            mark(d, n, &mut set);
        }
    }
    set
}

/// The names a `<label for="$name">` written apart from its input names:
/// that input is labeled (#2927), as the current core counts it.
fn labeled_for(d: &Dast) -> crate::fx::HashSet<String> {
    // A label placed in a graph is drawn there, at its anchor or its
    // point, and one in a `<setup>` nowhere: neither names an input
    // (DIAGNOSTICS-1.3, #4649).
    let mut elsewhere = crate::fx::HashSet::default();
    let mut stack: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element && matches!(d.str(n), "graph" | "setup"))
        .collect();
    while let Some(n) = stack.pop() {
        for &c in d.children(n) {
            if d.kind(c) == NodeKind::Element && elsewhere.insert(c) {
                stack.push(c);
            }
        }
    }
    NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "label")
        .filter(|n| !elsewhere.contains(n))
        .filter_map(|n| d.attr_peek(n, "for"))
        // The last name of its reference (`$t`, `$sec.t`: `t`), as the
        // input's `name` is written.
        .filter_map(|a| {
            let r = d
                .attr_children(a)
                .iter()
                .copied()
                .find(|&n| d.kind(n) == NodeKind::Macro)?;
            d.macro_path(r)
                .last()
                .map(|&s| d.strings.get(s).to_string())
        })
        .collect()
}

/// The inputs an `<answer>`'s `<shortDescription>` or `<label>` names:
/// each written as the answer's one input, outside answers within it
/// (#4249, #4194), as the view gives it the answer's.
fn described_by_answer(d: &Dast, names: &Names) -> crate::fx::HashSet<NodeId> {
    let mut out = crate::fx::HashSet::default();
    for a in NodeId::below(d.len()) {
        // Its `<shortDescription>`, or its `<label>`, which the view gives
        // that input too (#4194).
        let has = |tag: &str| {
            (d.children(a).iter()).any(|&n| d.kind(n) == NodeKind::Element && d.str(n) == tag)
        };
        if d.kind(a) != NodeKind::Element
            || d.str(a) != "answer"
            || !(has("shortDescription") && named_by_children(d, names, a, false)
                || has("label") && named_by_children(d, names, a, true))
        {
            continue;
        }
        let mut inputs = Vec::new();
        let mut stack = vec![a];
        while let Some(n) = stack.pop() {
            for &c in d.children(n) {
                if d.kind(c) != NodeKind::Element || d.str(c) == "answer" {
                    continue;
                }
                if ComponentType::from_tag(d.str(c)).is_some_and(ComponentType::is_input) {
                    inputs.push(c);
                }
                stack.push(c);
            }
        }
        if let [one] = inputs[..] {
            out.insert(one);
        }
    }
    out
}

/// The elements with a name, in the order of their names, for finding the
/// one a reference names: gathered once for a document, when first asked,
/// so a lookup scans no elements.
#[derive(Default)]
pub(crate) struct Names {
    named: std::cell::OnceCell<Vec<NodeId>>,
    parents: std::cell::OnceCell<Vec<NodeId>>,
}

impl Names {
    /// The one element named `name`; None where none or several are.
    pub(crate) fn only(&self, d: &Dast, name: &str) -> Option<NodeId> {
        match self.all(d, name) {
            &[n] => Some(n),
            _ => None,
        }
    }

    /// The element a `$name` written at `from` names (REFERENCES-1.5): of
    /// those of the name, the one in the nearest element around `from` that
    /// holds any. None where none is, or that one holds several.
    fn seen_from(&self, d: &Dast, name: &str, from: NodeId) -> Option<NodeId> {
        let all = self.all(d, name);
        if all.len() < 2 {
            return all.first().copied();
        }
        let parents = self.parents.get_or_init(|| parents(d));
        let up = |n: NodeId| {
            std::iter::successors(Some(n), |&n| {
                Some(parents[n.index()]).filter(|&p| p != NodeId::NONE)
            })
        };
        up(from).find_map(|around| {
            let mut held = all.iter().filter(|&&n| up(n).any(|p| p == around));
            let first = held.next()?;
            Some(held.next().is_none().then_some(*first))
        })?
    }

    /// The elements named `name`.
    fn all(&self, d: &Dast, name: &str) -> &[NodeId] {
        let named = self.named.get_or_init(|| {
            let mut all: Vec<NodeId> = NodeId::below(d.len())
                .filter(|&n| written_name(d, n).is_some())
                .collect();
            all.order_by_key(|&n| written_name(d, n));
            all
        });
        let from = named.partition_point(|&n| written_name(d, n) < Some(name));
        let to = named.partition_point(|&n| written_name(d, n) <= Some(name));
        &named[from..to]
    }
}

/// The name element `n` writes as one text.
fn written_name(d: &Dast, n: NodeId) -> Option<&str> {
    if d.kind(n) != NodeKind::Element {
        return None;
    }
    match d.attr_children(d.attr_peek(n, "name")?) {
        &[t] if d.kind(t) == NodeKind::Text => Some(d.str(t).trim()),
        _ => None,
    }
}

/// What says whether an `<answer>`'s own input has a name, gathered once
/// for a document, when an answer first asks ([`answer_input`]).
pub(crate) struct AnswerNaming {
    /// The names a `<label for>` written apart from its input names.
    labeled: crate::fx::HashSet<String>,
    /// The elements a reader never meets.
    never_shown: crate::fx::HashSet<NodeId>,
    names: Names,
}

impl AnswerNaming {
    pub(crate) fn of(d: &Dast) -> Self {
        AnswerNaming {
            labeled: labeled_for(d),
            never_shown: never_shown(d),
            names: Names::default(),
        }
    }
}

/// What `find` reads on element `el`, else on the element its `copy` or
/// `extend` names, and on from there (COPIES-1.11, REFERENCES-1.9): followed
/// where the reference is a name one element has, with no index.
fn written_or_made_from<T>(
    d: &Dast,
    names: &Names,
    el: NodeId,
    find: impl Fn(NodeId) -> Option<T>,
) -> Option<T> {
    let mut at = el;
    // Bounded, for a chain that comes back to itself, and so that long
    // chains cost no more than their length.
    for _ in 0..64 {
        if let Some(found) = find(at) {
            return Some(found);
        }
        d.copy_kind(at)?;
        let mut refs = d
            .attr_children(d.attr_peek(at, "extend")?)
            .iter()
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Macro);
        let (Some(m), None) = (refs.next(), refs.next()) else {
            return None;
        };
        if d.macro_has_index(m) {
            return None;
        }
        // A name reached through others is the document's one of it.
        at = match d.macro_path(m) {
            &[name] => names.seen_from(d, d.strings.get(name), at),
            path => names.only(d, d.strings.get(*path.last()?)),
        }?;
    }
    None
}

/// The elements a reader never meets, as the DoenetML alone shows
/// (DIAGNOSTICS-1.3, #4245): in a `<setup>`, with `hide` written as true or
/// inside something so hidden, and in a case whose condition is written
/// `false`.
fn never_shown(d: &Dast) -> crate::fx::HashSet<NodeId> {
    let literal = |n: NodeId, name: &str| -> Option<String> {
        let a = d.attr_peek(n, name)?;
        d.attr_children(a)
            .iter()
            .all(|&k| d.kind(k) == NodeKind::Text)
            .then(|| attr_text(d, a).trim().to_ascii_lowercase())
    };
    let mut out = crate::fx::HashSet::default();
    let mut stack: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element)
        .filter(|&n| {
            d.str(n) == "setup"
                || matches!(literal(n, "hide").as_deref(), Some("" | "true"))
                || (d.str(n) == "case" && literal(n, "condition").as_deref() == Some("false"))
        })
        .collect();
    while let Some(n) = stack.pop() {
        if out.insert(n) {
            stack.extend(
                d.children(n)
                    .iter()
                    .filter(|&&c| d.kind(c) == NodeKind::Element),
            );
        }
    }
    out
}

/// Whether choice input `n` is written as no drop-down list: with no
/// `inline`, or `inline="false"`. One that extends or copies another may be
/// as that one is.
fn block_choices(d: &Dast, n: NodeId) -> bool {
    d.copy_kind(n).is_none()
        && d.attr_peek(n, "extend").is_none()
        && d.attr_peek(n, "inline")
            .is_none_or(|a| attr_text(d, a).trim().eq_ignore_ascii_case("false"))
}

/// The inputs an equation names: each written in an `<m>`, an `<me>`, an
/// `<men>` or a row of an `<md>`, and drawn in it there, a blank of what it
/// says (DIAGNOSTICS-1.3, #4410). One with a shape that can't be drawn in
/// it (a choice input that isn't inline, an expanded text input), or math
/// on a graph, a picture of its expression, names none.
fn named_by_equation(d: &Dast) -> crate::fx::HashSet<NodeId> {
    let element = |n: NodeId| n != NodeId::NONE && d.kind(n) == NodeKind::Element;
    let flag = |n: NodeId, name: &str| {
        d.attr_peek(n, name)
            .is_some_and(|a| !attr_text(d, a).trim().eq_ignore_ascii_case("false"))
    };
    let drawn_in_it = |n: NodeId| match d.str(n) {
        "mathInput" => true,
        "textInput" => !flag(n, "expanded"),
        "choiceInput" => flag(n, "inline"),
        _ => false,
    };
    let inputs: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| element(n) && drawn_in_it(n) && d.attr_peek(n, "extend").is_none())
        .collect();
    if inputs.is_empty() {
        return Default::default();
    }
    let parent = parents(d);
    inputs
        .into_iter()
        .filter(|&n| {
            let math = parent[n.index()];
            if !element(math) || !matches!(d.str(math), "m" | "me" | "men" | "mrow") {
                return false;
            }
            let mut at = math;
            while at != NodeId::NONE {
                if element(at) && d.str(at) == "graph" {
                    return false;
                }
                at = parent[at.index()];
            }
            true
        })
        .collect()
}

/// Whether element `el` is named for a reader by a child it writes: a
/// `<shortDescription>` or a `<label>` (`label`) that is not blank, or
/// `labelIsName` with a name the author wrote.
fn named_by_children(d: &Dast, names: &Names, el: NodeId, label: bool) -> bool {
    // A child of the tag that is not blank: the last one, which is the one
    // the current core reads, with something other than whitespace in it.
    // A copy or an extend with none of its own has its source's.
    let has_child = |tag: &str| {
        written_or_made_from(d, names, el, |el| {
            d.children(el).iter().rev().copied().find(|&n| {
                d.kind(n) == NodeKind::Element && d.str(n) == tag
                    || tag == "shortDescription" && names_a(d, names, n, tag)
            })
        })
        .is_some_and(|n| !describes_nothing(d, names, n))
    };
    // `labelIsName` labels it with a name the author wrote (the
    // normalizer's own start with `_`), unless it is written false.
    let named = || {
        d.attr_peek(el, "labelIsName")
            .is_some_and(|a| !attr_text(d, a).trim().eq_ignore_ascii_case("false"))
            && d.attr_peek(el, "name").is_some_and(|a| {
                let name = attr_text(d, a);
                !name.trim().is_empty() && !name.trim().starts_with('_')
            })
    };
    has_child("shortDescription") || (label && (has_child("label") || named()))
}

/// Whether `n` is a reference, `$sd`, to the one element of that name, a
/// `<{tag}>`.
fn names_a(d: &Dast, names: &Names, n: NodeId, tag: &str) -> bool {
    d.kind(n) == NodeKind::Macro
        && !d.macro_has_index(n)
        && matches!(d.macro_path(n), &[name] if names
            .seen_from(d, d.strings.get(name), n)
            .is_some_and(|k| d.str(k) == tag))
}

/// Whether the description at `n`, or that it references or extends with
/// no content of its own, is blank ([`blank`]).
fn describes_nothing(d: &Dast, names: &Names, n: NodeId) -> bool {
    let written = match d.kind(n) {
        NodeKind::Macro => d
            .macro_path(n)
            .last()
            .and_then(|&name| names.seen_from(d, d.strings.get(name), n)),
        _ => Some(n),
    };
    let written = written
        .and_then(|n| written_or_made_from(d, names, n, |k| (!blank(d, names, k)).then_some(())));
    written.is_none()
}

/// The accessibility finding for the input an `<answer>` at `el` makes
/// for itself, which no name reaches: reported at the answer
/// (DIAGNOSTICS-1.3), unless a reader never meets it, or its short
/// description, its label, `labelIsName` or a `<label for>` written apart
/// names the input.
pub(in crate::compile) fn answer_input(
    d: &Dast,
    el: NodeId,
    naming: &AnswerNaming,
) -> Option<Diagnostic> {
    if naming.never_shown.contains(&el) {
        return None;
    }
    let (names, labeled) = (&naming.names, &naming.labeled);
    if named_by_children(d, names, el, true)
        || d.attr_peek(el, "name")
            .is_some_and(|a| labeled.contains(attr_text(d, a).trim()))
    {
        return None;
    }
    Some(Diagnostic::accessibility(
        1,
        "doenet-a0004",
        el,
        "For accessibility, an `<answer>` creating an input must have a short description or a label.".into(),
        Vec::new(),
    ))
}

fn accessibility(
    d: &Dast,
    names: &Names,
    el: NodeId,
    component_type: ComponentType,
    labeled: &crate::fx::HashSet<String>,
) -> Option<Diagnostic> {
    component_type.def().needs?;
    let described = named_by_children(d, names, el, false);
    // `decorative`, unless it is written false.
    let decorative = written_or_made_from(d, names, el, |n| d.attr_peek(n, "decorative"))
        .is_some_and(|a| !attr_text(d, a).trim().eq_ignore_ascii_case("false"));
    let (code, message) = match component_type.def().needs {
        Some(Needs::Description) if !described && !decorative => (
            "doenet-a0001",
            "For accessibility, `<{tag}>` must either have a short description or be specified as decorative.",
        ),
        Some(Needs::ShortDescription) if !described => (
            "doenet-a0002",
            "For accessibility, `<{tag}>` must have a short description.",
        ),
        Some(Needs::Label)
            if !named_by_children(d, names, el, true)
                && d.attr_peek(el, "label").is_none_or(|a| {
                    attr_text(d, a).trim().is_empty()
                        && d.attr_children(a)
                            .iter()
                            .all(|&n| d.kind(n) == NodeKind::Text)
                })
                && !d
                    .attr_peek(el, "name")
                    .is_some_and(|a| labeled.contains(attr_text(d, a).trim())) =>
        {
            (
                "doenet-a0003",
                "For accessibility, `<{tag}>` must have a short description or a label.",
            )
        }
        _ => return None,
    };
    let tag = component_type.tag();
    let args = vec![("component", tag.to_string())];
    Some(Diagnostic::accessibility(
        1,
        code,
        el,
        message.replace("{tag}", tag),
        args,
    ))
}

/// Whether element `n` holds nothing but whitespace: no text other than
/// whitespace, every element in it blank in turn (the `<m>   </m>` of a
/// `<label>`), and every reference one whose value is blank at load
/// ([`blank_at_load`]). Another reference is not blank, whatever it
/// names; the current core reads the text it makes when it runs.
fn blank(d: &Dast, names: &Names, n: NodeId) -> bool {
    d.children(n).iter().all(|&c| match d.kind(c) {
        NodeKind::Text => d.str(c).trim().is_empty(),
        NodeKind::Element => blank(d, names, c),
        NodeKind::Macro => blank_at_load(d, names, c),
        NodeKind::Other => true,
    })
}

/// Whether reference `m` is blank at load as the DoenetML writes it: one
/// name, no index and no prop, naming the one element of that name, an
/// input of text or math with no `prefill` (or a blank one)
/// (DIAGNOSTICS-1.3, #4246).
fn blank_at_load(d: &Dast, names: &Names, m: NodeId) -> bool {
    let &[name] = d.macro_path(m) else {
        return false;
    };
    if d.macro_has_index(m) {
        return false;
    }
    let Some(k) = names.seen_from(d, d.strings.get(name), m) else {
        return false;
    };
    matches!(d.str(k), "textInput" | "mathInput")
        && d.attr_peek(k, "prefill").is_none_or(|a| {
            attr_text(d, a).trim().is_empty()
                && d.attr_children(a)
                    .iter()
                    .all(|&n| d.kind(n) == NodeKind::Text)
        })
        && d.attr_peek(k, "bindValueTo").is_none()
        && d.attr_peek(k, "extend").is_none()
        && d.attr_peek(k, "copy").is_none()
}

/// The literal text of attribute `a`: its text children, joined.
fn attr_text(d: &Dast, a: crate::dast::AttrId) -> String {
    d.attr_children(a)
        .iter()
        .filter(|&&n| d.kind(n) == NodeKind::Text)
        .map(|&n| d.str(n))
        .collect()
}

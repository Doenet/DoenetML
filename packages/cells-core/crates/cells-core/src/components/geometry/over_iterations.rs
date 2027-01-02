//! A `<polyline>` or `<polygon>` whose `vertices` name a structural
//! sequence of points (ADR 0075): a repeat whose iterations each hold one
//! point (`vertices="$r"`), or another such shape (`extend="$g1.pg"`, a
//! clone in a copied container). A `<list type="point">` that extends one
//! (`extend="$rp.vertices"` of a `<regularPolygon>`, ADR 0091) is one too. Outlining settles it once names resolve
//! (`settle_over_iterations`), and it is a repeat-like type (ADR 0041,
//! step 4): its count, `numVertices`, aliases the source's count, a
//! structural cell, and its item per iteration is a point aliasing the
//! point of that iteration of the source, so a drag of a vertex writes
//! the point it is. The machinery plans it (`plan_over_iterations`).

use crate::compile::api::*;
use crate::components::define::*;

/// A vertex, as the machinery wires it (`plan_over_iterations`), which
/// reaches the source this function is not given: never wired here.
fn vertex(_: &mut ItemCtx<'_>) -> crate::components::prop::point::Planned {
    crate::components::prop::point::Planned {
        x: Wire::absent(),
        y: Wire::absent(),
        hide: Wire::constant(1.0),
        // Unconstrained and draggable (ADR 0080, ADR 0070).
        constraintUsed: Wire::constant(0.0),
        draggable: Wire::constant(1.0),
        // A point of two coordinates (#2989).
        z: Wire::missing(),
        numDimensions: Wire::constant(2.0),
        x4: Wire::missing(),
        open: Wire::constant(0.0),
    }
}

/// The table the two share: the count and the drag flags.
macro_rules! over_iterations {
    (
        $(#[$doc:meta])*
        $module:ident: $tag:literal,
        props { $($props:tt)* }
        alternate_names { $($names:tt)* }
        presentation { $($presentation:tt)* }
        actions { $($actions:tt)* }
    ) => {
        pub(crate) mod $module {
            use super::*;

            component! {
                $(#[$doc])*
                tags: [$tag],
                flags: [internal, copyable, located],
                renders: InGraph,
                structure: Repeat { count: numVertices },
                // A point per iteration, aliasing the source's; the
                // machinery wires it.
                item: Point(vertex),
                items_named { names: [vertices], one: vertex }
                props {
                    // How many vertices: the source's count.
                    numVertices: by_planner { rendered },
                    // Whether a whole drag, and a vertex's, may move it
                    // (ADR 0070): the source's, where it has them.
                    draggable: by_planner { rendered, boolean },
                    verticesDraggable: by_planner { rendered, boolean },
                    // The mean of its vertices: a change to it moves them.
                    cx: aggregate(PointsMean { y: false }, Iterations),
                    cy: aggregate(PointsMean { y: true }, Iterations),
                    // Its vertices read whole (`$pl.vertices`), a list of
                    // points; an index names the vertex itself (#4852).
                    vertices: aggregate(Values { first: None }, Iterations) { derived },
                    $($props)*
                    // How a drag may move it, as `rigid` decides them over
                    // what is written.
                    preserveSimilarity: by_planner { boolean },
                    allowDilation: by_planner { boolean },
                    // Attributes read back as the current core shows them
                    // (ADR 0124).
                    rigid: echo("false"),
                    allowRotation: echo("true"),
                    allowTranslation: echo("true"),
                    labelIsName: echo("false"),
                    applyStyleToLabel: echo("false"),
                    maskLabel: echo("false"),
                    showCoordsWhenDragging: echo("true"),
                    // Whether its reflect action may reflect it (ADR 0107).
                    allowReflection: by_planner { boolean, read_by_action },
                    // Shown or not, a display setting (ADR 0071, #2982).
                    hide: display,
                    // Its label as text (INHERITANCE-1.9, `plan_label`).
                    label: display { text },
                }
                combined_props {
                    center: [cx, cy],
                }
                alternate_names {
                    centerX1: cx,
                    centerX2: cy,
                    $($names)*
                }
                // Its style overrides, as those of one of points written out.
                presentation { $($presentation)* }
                actions { $($actions)* }
                children: None,
                machinery: OverIterations,
            }

            /// The position of `numVertices`.
            pub(crate) const NUM_VERTICES: usize = Props::AT.numVertices;
            /// The position of `draggable`.
            pub(crate) const DRAGGABLE: usize = Props::AT.draggable;
            /// The position of `verticesDraggable`.
            pub(crate) const VERTICES_DRAGGABLE: usize = Props::AT.verticesDraggable;
        }
    };
}

over_iterations! {
    /// A `<polyline>` through the points of a repeat's iterations.
    polyline: "polyline",
    props {
        // The sum of its edges' lengths.
        length: aggregate(PointsMeasure { closed: false, area: false }, Iterations),
    }
    alternate_names {}
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel, showCoordsWhenDragging, rotationHandleVertices }
    actions {
        polylineClicked: crate::components::geometry::point::nothing [Click],
        polylineFocused: crate::components::geometry::point::nothing [Focus],
        reflectPolyline: crate::components::geometry::polygon::reflect [Act, allowReflection],
    }
}

over_iterations! {
    /// A `<polygon>` through the points of a repeat's iterations.
    polygon: "polygon",
    props {
        perimeter: aggregate(PointsMeasure { closed: true, area: false }, Iterations),
        area: aggregate(PointsMeasure { closed: true, area: true }, Iterations),
        addControls: echo_choice(&["center", "none", "true=center", "false=none"]),
        filled: echo("false"),
        controlOrder: echo("0"),
    }
    alternate_names {
        // A side for each vertex, as a fixed polygon's.
        numSides: numVertices,
    }
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder, rotationHandleVertices }
    actions {
        polygonClicked: crate::components::geometry::point::nothing [Click],
        polygonFocused: crate::components::geometry::point::nothing [Focus],
        reflectPolygon: crate::components::geometry::polygon::reflect [Act, allowReflection],
        reflectPolyline: crate::components::geometry::polygon::reflect [Act, allowReflection],
    }
}

// The two are planned alike, by position.
const _: () = assert!(
    polyline::NUM_VERTICES == polygon::NUM_VERTICES
        && polyline::DRAGGABLE == polygon::DRAGGABLE
        && polyline::VERTICES_DRAGGABLE == polygon::VERTICES_DRAGGABLE,
    "the two shapes over iterations share a table"
);

/// A list of the points of a repeat's iterations (ADR 0091): a `<list
/// type="point">` that extends a repeat-like element holding a point per
/// iteration (`extend="$rp.vertices"`), its points that element's, which
/// a drag of one writes.
pub(crate) mod point_list {
    use super::*;

    component! {
        /// A list of points of a repeat's iterations.
        tags: ["pointList"],
        flags: [internal, copyable, located],
        structure: Repeat { count: numPoints },
        // A point per iteration, aliasing the source's; the machinery
        // wires it.
        item: Point(vertex),
        items_named { names: [points], one: point }
        props {
            // How many points: the source's count.
            numPoints: by_planner { rendered },
            // Its points' values, as a list of points: what a reference
            // reads it as, in a condition too (LISTS-2.5, #5629).
            values: aggregate(Values { first: None }, Iterations) { unnamed, derived },
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
            // How its entries are shown (ADR 0071), as a point list's.
            displayDigits: display { unnamed },
            displayDecimals: display { unnamed },
            displaySmallAsZero: display { unnamed },
            padZeros: display { unnamed },
            avoidScientificNotation: display { unnamed },
            displayBlanks: display { unnamed },
        }
        alternate_names {
            numComponents: numPoints,
            numValues: numPoints,
            numItems: numPoints,
        }
        // Whether a renderer shows the entries separated by commas.
        presentation { asList }
        children: None,
        machinery: OverIterations,
    }
}

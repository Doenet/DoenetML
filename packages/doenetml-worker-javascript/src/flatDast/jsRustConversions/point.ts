/**
 * Conversion from javascript to rust for the point component
 */
export function pointJsToRust(props: Record<string, any>) {
    // a point of no coordinates (a blank, as `<point>$b</point>` of a
    // boolean is, VALUES-1.4), whose entry in a list gives none, has an
    // `x` that is not a number
    const numericalXs = props.numericalXs ?? [];

    props.x = {
        math_object: (numericalXs[0] ?? NaN).toString(),
    };

    if (numericalXs.length >= 2) {
        props.y = {
            math_object: numericalXs[1].toString(),
        };
    }
    if (numericalXs.length >= 3) {
        props.z = {
            math_object: numericalXs[2].toString(),
        };
    }
    props.coordsLatex = props.latex;
}

import React from "react";
import { BasicComponent } from "../types";
import { MathPropsInText } from "@doenet/doenetml-worker";
import { latexOf, mathContentWithBlanks } from "./utils/math-blanks";

type MathData = { props: MathPropsInText };

export const Math: BasicComponent<MathData> = ({ node }) => {
    const latexString = latexOf(node.data.props);
    return <m>{mathContentWithBlanks(latexString)}</m>;
};

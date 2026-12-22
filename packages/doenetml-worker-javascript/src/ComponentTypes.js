import * as Aliases from "./components/Aliases";
import * as MMeMen from "./components/MMeMen";
import * as MdMdnMrow from "./components/MdMdnMrow";
import * as BooleanOperators from "./components/BooleanOperators";
import * as BooleanOperatorsOfMath from "./components/BooleanOperatorsOfMath";
import * as MathOperators from "./components/MathOperators";
import * as MathListOperators from "./components/MathListOperators";
import * as ListIndexOperators from "./components/ListIndexOperators";
import * as CountOperators from "./components/CountOperators";
import Chart from "./components/Chart";
import Series from "./components/Series";
import * as FunctionOperators from "./components/FunctionOperators";
import * as TextOperatorsOfMath from "./components/TextOperatorsOfMath";
import * as Extrema from "./components/Extrema";
import * as ParagraphMarkup from "./components/ParagraphMarkup";
import * as SingleCharacterComponents from "./components/SingleCharacterComponents";
import * as Sectioning from "./components/Sectioning";
import * as Lists from "./components/Lists";
import * as DynamicalSystems from "./components/dynamicalSystems";
import * as Chemistry from "./components/chemistry";
import * as FeedbackDefinitions from "./components/FeedbackDefinitions";
import * as StyleDefinitions from "./components/StyleDefinitions";
import * as StylePalette from "./components/StylePalette";
import * as ComponentWithSelectableType from "./components/abstract/ComponentWithSelectableType";
import * as SelectionParameter from "./components/abstract/SelectionParameter";
import * as SideBySide from "./components/SideBySide";
import * as Indexing from "./components/Indexing";
import * as Divisions from "./components/Divisions";
import * as Verbatim from "./components/Verbatim";
import * as Paginator from "./components/Paginator";
import * as MatrixInput from "./components/MatrixInput";
import * as FractionInput from "./components/FractionInput";
import * as Solution from "./components/Solution";

import Document from "./components/Document";
import Text from "./components/Text";
import TextList from "./components/TextList";
import MathList from "./components/MathList";
import List from "./components/List";
import TupleList from "./components/TupleList";
import NumberList from "./components/NumberList";
import P from "./components/P";
import BooleanComponent from "./components/Boolean";
import BooleanList from "./components/BooleanList";
import MathComponent from "./components/Math";
import Collect from "./components/Collect";
import CollectList from "./components/CollectList";
import Ref from "./components/Ref";
import Point from "./components/Point";
import Coords from "./components/Coords";
import Line from "./components/Line";
import LineSegment from "./components/LineSegment";
import Ray from "./components/Ray";
import Polyline from "./components/Polyline";
import Polygon from "./components/Polygon";
import Triangle from "./components/Triangle";
import Rectangle from "./components/Rectangle";
import RegularPolygon from "./components/RegularPolygon";
import Circle from "./components/Circle";
import Parabola from "./components/Parabola";
import Curve from "./components/Curve";
import BezierControls from "./components/BezierControls";
import ControlVectors from "./components/ControlVectors";
import PointList from "./components/PointList";
import IntervalList from "./components/IntervalList";
import LineListComponent from "./components/abstract/LineListComponent";
import VectorList from "./components/VectorList";
import AngleListComponent from "./components/abstract/AngleListComponent";
import Vector from "./components/Vector";
import Angle from "./components/Angle";
import Answer from "./components/Answer";
import Award from "./components/Award";
import When from "./components/When";
import MathInput from "./components/MathInput";
import MathListInput from "./components/MathListInput";
import TextInput from "./components/TextInput";
import BooleanInput from "./components/BooleanInput";
import ChoiceInput from "./components/ChoiceInput";
import Choice from "./components/Choice";
import NumberComponent from "./components/Number";
import Integer from "./components/Integer";
import Graph from "./components/Graph";
import Annotations from "./components/Annotations";
import Annotation from "./components/Annotation";
import Function from "./components/Function";
import PiecewiseFunction from "./components/PiecewiseFunction";
import Interval from "./components/Interval";
import Option from "./components/Option";
import Sequence from "./components/Sequence";
import Repeat from "./components/Repeat";
import RepeatForSequence from "./components/RepeatForSequence";
import { RepeatValues, RepeatIndices } from "./components/RepeatIterationLists";
import RepeatValueList from "./components/RepeatValueList";
import RepeatPointList from "./components/RepeatPointList";
import Slider from "./components/Slider";
import Markers from "./components/Markers";
import Pegboard from "./components/Pegboard";
import ConstrainToGrid from "./components/ConstrainToGrid";
import ConstrainToGraph from "./components/ConstrainToGraph";
import AttractToGrid from "./components/AttractToGrid";
import ConstrainTo from "./components/ConstrainTo";
import AttractTo from "./components/AttractTo";
import ConstraintUnion from "./components/ConstraintUnion";
import AttractToConstraint from "./components/AttractToConstraint";
import ConstrainToInterior from "./components/ConstrainToInterior";
// import AttractSegmentTo from "./components/AttractSegmentTo";
import Intersection from "./components/Intersection";
import ConstrainToAngles from "./components/ConstrainToAngles";
import AttractToAngles from "./components/AttractToAngles";
import ConditionalContent from "./components/ConditionalContent";
import AsList from "./components/AsList";
import DiscreteGraph from "./components/DiscreteGraph";
import * as Parsons from "./components/Parsons";
import Spreadsheet from "./components/Spreadsheet";
import DiscreteSimulationResultList from "./components/DiscreteSimulationResultList";
import DiscreteSimulationResultPolyline from "./components/DiscreteSimulationResultPolyline";
import Cell from "./components/Cell";
import Row from "./components/Row";
import Column from "./components/Column";
import CellBlock from "./components/CellBlock";
import Tabular from "./components/Tabular";
import Table from "./components/Table";
import Figure from "./components/Figure";
import TextListFromString from "./components/TextListFromString";
import VariantControl from "./components/VariantControl";
import SelectFromSequence from "./components/SelectFromSequence";
import Select from "./components/Select";
import Group from "./components/Group";
import AnimateFromSequence from "./components/AnimateFromSequence";
import Evaluate from "./components/Evaluate";
import SelectRandomNumbers from "./components/SelectRandomNumbers";
import SampleRandomNumbers from "./components/SampleRandomNumbers";
import SampleMultivariateRandomNumber from "./components/SampleMultivariateRandomNumber";
import SelectPrimeNumbers from "./components/SelectPrimeNumbers";
import SamplePrimeNumbers from "./components/SamplePrimeNumbers";
import Substitute from "./components/Substitute";
import PeriodicSet from "./components/PeriodicSet";
import Image from "./components/Image";
import Video from "./components/Video";
import Embed from "./components/Embed";
import Hint from "./components/Hint";
import IntComma from "./components/IntComma";
import Pluralize from "./components/Pluralize";
import Feedback from "./components/Feedback";
import ConsiderAsResponses from "./components/ConsiderAsResponses";
import Case from "./components/Case";
import Lorem from "./components/Lorem";
import UpdateValue from "./components/UpdateValue";
import CallAction from "./components/CallAction";
import TriggerSet from "./components/TriggerSet";
import FunctionIterates from "./components/FunctionIterates";
import Module from "./components/Module";
import ModuleAttributes from "./components/ModuleAttributes";
import Setup from "./components/Setup";
import Footnote from "./components/Footnote";
import Caption from "./components/Caption";
import Endpoint from "./components/Endpoint";
import Sort from "./components/Sort";
import SortList from "./components/SortList";
import Shuffle from "./components/Shuffle";
import ShuffleList from "./components/ShuffleList";
import SortIndices from "./components/SortIndices";
import SolveEquations from "./components/SolveEquations";
import PostponeRenderContainer from "./components/PostponeRenderContainer";
import SubsetOfRealsInput from "./components/SubsetOfRealsInput";
import SubsetOfReals from "./components/SubsetOfReals";
import Split from "./components/Split";
import BestFitLine from "./components/BestFitLine";
import RegionBetweenCurveXAxis from "./components/RegionBetweenCurveXAxis";
import RegionBetweenCurves from "./components/RegionBetweenCurves";
import SlopeField from "./components/SlopeField";
import VectorField from "./components/VectorField";
import RegionHalfPlane from "./components/RegionHalfPlane";
import CodeEditor from "./components/CodeEditor";
import HasSameFactoring from "./components/HasSameFactoring";
import DataFrame from "./components/DataFrame";
import SummaryStatistics from "./components/SummaryStatistics";
import Legend from "./components/Legend";
import Label from "./components/Label";
import MatchesPattern from "./components/MatchesPattern";
import IsBlank from "./components/IsBlank";
import Matrix from "./components/Matrix";
import EigenDecomposition from "./components/linearAlgebra/EigenDecomposition";
import Latex from "./components/Latex";
import BlockQuote from "./components/BlockQuote";
import Description from "./components/Description";
// import VertexConstraints from "./components/VertexConstraints";
// import EdgeConstraints from "./components/EdgeConstraints";
import StickyGroup from "./components/StickyGroup";
import Pretzel from "./components/Pretzel";
import PretzelArranger from "./components/PretzelArranger";
import Matching from "./components/Matching";
import MatchingItem from "./components/MatchingItem";
import Premise from "./components/Premise";
import Response from "./components/Response";
import Match from "./components/Match";
import CardSort from "./components/CardSort";
import Card from "./components/Card";
import Pile from "./components/Pile";
import Cascade from "./components/Cascade";
import Page from "./components/Page";
import DynamicChildren from "./components/DynamicChildren";
import ShortDescription from "./components/ShortDescription";

//Extended
import * as ComponentSize from "./components/abstract/ComponentSize";
import * as SectioningComponent from "./components/abstract/SectioningComponent";
import BaseComponent from "./components/abstract/BaseComponent";
import Copy from "./components/abstract/Copy";
import ValueRef from "./components/abstract/ValueRef";
import InlineComponent from "./components/abstract/InlineComponent";
import BlockComponent from "./components/abstract/BlockComponent";
import BlockScoredComponent from "./components/abstract/BlockScoredComponent";
import GraphicalComponent from "./components/abstract/GraphicalComponent";
import ConstraintComponent from "./components/abstract/ConstraintComponent";
import SegmentConstraintComponent from "./components/abstract/SegmentConstraintComponent";
import Input from "./components/abstract/Input";
import CompositeComponent from "./components/abstract/CompositeComponent";
import BooleanBaseOperator from "./components/abstract/BooleanBaseOperator";
import BooleanBaseOperatorOfMath from "./components/abstract/BooleanBaseOperatorOfMath";
import MathBaseOperator from "./components/abstract/MathBaseOperator";
import MathBaseOperatorOneInput from "./components/abstract/MathBaseOperatorOneInput";
import FunctionBaseOperator from "./components/abstract/FunctionBaseOperator";
import InlineRenderInlineChildren from "./components/abstract/InlineRenderInlineChildren";
import TextOrInline from "./components/abstract/TextOrInline";
import SingleCharacterInline from "./components/abstract/SingleCharacterInline";
import VariableNameList from "./components/abstract/VariableNameList";
import VariableName from "./components/abstract/VariableName";
import ListOfNumberLists from "./components/abstract/ListOfNumberLists";
import DirectionComponent from "./components/abstract/DirectionComponent";
import ErrorComponent from "./components/abstract/Error";
import Missing from "./components/abstract/Missing";
import Comment from "./components/abstract/Comment";

const componentTypeArray = [
    ...Object.values(Aliases),
    ...Object.values(MMeMen),
    ...Object.values(MdMdnMrow),
    ...Object.values(BooleanOperators),
    ...Object.values(BooleanOperatorsOfMath),
    ...Object.values(MathOperators),
    ...Object.values(MathListOperators),
    ...Object.values(ListIndexOperators),
    ...Object.values(CountOperators),
    Chart,
    Series,
    ...Object.values(FunctionOperators),
    ...Object.values(TextOperatorsOfMath),
    ...Object.values(Extrema),
    ...Object.values(ParagraphMarkup),
    ...Object.values(SingleCharacterComponents),
    ...Object.values(Sectioning),
    ...Object.values(Lists),
    ...Object.values(DynamicalSystems),
    ...Object.values(Chemistry),
    ...Object.values(FeedbackDefinitions),
    ...Object.values(StyleDefinitions),
    ...Object.values(StylePalette),
    ...Object.values(SideBySide),
    ...Object.values(ComponentWithSelectableType),
    ...Object.values(SelectionParameter),
    ...Object.values(Indexing),
    ...Object.values(Divisions),
    ...Object.values(Verbatim),
    ...Object.values(Paginator),
    ...Object.values(MatrixInput),
    ...Object.values(FractionInput),
    ...Object.values(Solution),
    Document,
    Text,
    TextList,
    P,
    BooleanComponent,
    BooleanList,
    MathComponent,
    MathList,
    List,
    TupleList,
    NumberList,
    Copy,
    ValueRef,
    Collect,
    CollectList,
    Ref,
    Point,
    Coords,
    Line,
    LineSegment,
    Ray,
    Polyline,
    Polygon,
    Triangle,
    Rectangle,
    RegularPolygon,
    Circle,
    Parabola,
    Curve,
    BezierControls,
    ControlVectors,
    Vector,
    Angle,
    Answer,
    Award,
    When,
    MathInput,
    MathListInput,
    TextInput,
    BooleanInput,
    ChoiceInput,
    Choice,
    NumberComponent,
    Integer,
    Graph,
    Annotations,
    Annotation,
    Function,
    PiecewiseFunction,
    Interval,
    Option,
    Sequence,
    Slider,
    Spreadsheet,
    DiscreteSimulationResultList,
    DiscreteSimulationResultPolyline,
    Cell,
    Row,
    Column,
    CellBlock,
    Tabular,
    Table,
    Figure,
    Markers,
    Repeat,
    RepeatForSequence,
    RepeatValues,
    RepeatValueList,
    RepeatPointList,
    RepeatIndices,
    Pegboard,
    ConstrainToGrid,
    ConstrainToGraph,
    AttractToGrid,
    ConstrainTo,
    AttractTo,
    ConstraintUnion,
    AttractToConstraint,
    ConstrainToInterior,
    // AttractSegmentTo,
    Intersection,
    ConstrainToAngles,
    AttractToAngles,
    ConditionalContent,
    AsList,
    DiscreteGraph,
    ...Object.values(Parsons),
    VariantControl,
    TextListFromString,
    SelectFromSequence,
    Select,
    Group,
    AnimateFromSequence,
    Evaluate,
    SelectRandomNumbers,
    SampleRandomNumbers,
    SampleMultivariateRandomNumber,
    SelectPrimeNumbers,
    SamplePrimeNumbers,
    Substitute,
    PeriodicSet,
    Image,
    Video,
    Embed,
    Hint,
    IntComma,
    Pluralize,
    Feedback,
    ConsiderAsResponses,
    Case,
    Lorem,
    UpdateValue,
    CallAction,
    TriggerSet,
    FunctionIterates,
    Module,
    ModuleAttributes,
    Setup,
    Footnote,
    Caption,
    Endpoint,
    Sort,
    SortList,
    SortIndices,
    Shuffle,
    ShuffleList,
    SolveEquations,
    PostponeRenderContainer,
    SubsetOfRealsInput,
    SubsetOfReals,
    Split,
    BestFitLine,
    RegionBetweenCurveXAxis,
    RegionBetweenCurves,
    SlopeField,
    VectorField,
    RegionHalfPlane,
    CodeEditor,
    HasSameFactoring,
    DataFrame,
    SummaryStatistics,
    Legend,
    Label,
    MatchesPattern,
    IsBlank,
    Matrix,
    EigenDecomposition,
    Latex,
    BlockQuote,
    Description,
    // VertexConstraints,
    // EdgeConstraints,
    StickyGroup,
    Pretzel,
    PretzelArranger,
    Matching,
    MatchingItem,
    Premise,
    Response,
    Match,
    CardSort,
    Card,
    Pile,
    Cascade,
    Page,
    DynamicChildren,
    ShortDescription,

    BaseComponent,
    InlineComponent,
    BlockComponent,
    BlockScoredComponent,
    GraphicalComponent,
    ConstraintComponent,
    SegmentConstraintComponent,
    Input,
    CompositeComponent,
    PointList,
    IntervalList,
    LineListComponent,
    VectorList,
    AngleListComponent,
    BooleanBaseOperator,
    BooleanBaseOperatorOfMath,
    MathBaseOperator,
    MathBaseOperatorOneInput,
    FunctionBaseOperator,
    ...Object.values(ComponentSize),
    ...Object.values(SectioningComponent),
    InlineRenderInlineChildren,
    TextOrInline,
    SingleCharacterInline,
    VariableNameList,
    VariableName,
    ListOfNumberLists,
    DirectionComponent,
    ErrorComponent,
    Missing,
    Comment,
];

export function allComponentClasses() {
    const componentClasses = {};
    const lowerCaseComponentTypes = new Set();
    for (let ct of componentTypeArray) {
        let newComponentType = ct.componentType;
        if (newComponentType === undefined) {
            throw Error(
                "Cannot create component as componentType is undefined for class " +
                    ct,
            );
        }
        let lowerCaseType = newComponentType.toLowerCase();
        if (lowerCaseComponentTypes.has(lowerCaseType)) {
            throw Error(
                "component type " +
                    newComponentType +
                    " defined in two classes",
            );
        }
        componentClasses[newComponentType] = ct;
        lowerCaseComponentTypes.add(lowerCaseType);
    }
    return componentClasses;
}

export function componentTypesCreatingVariants() {
    const componentClasses = {};
    const lowerCaseComponentTypes = new Set();
    for (let ct of componentTypeArray) {
        if (ct.createsVariants) {
            let newComponentType = ct.componentType;
            if (newComponentType === undefined) {
                throw Error(
                    "Cannot create component as componentType is undefined for class " +
                        ct,
                );
            }
            let lowerCaseType = newComponentType.toLowerCase();
            if (lowerCaseComponentTypes.has(lowerCaseType)) {
                throw Error(
                    "component type " +
                        newComponentType +
                        " defined in two classes",
                );
            }
            componentClasses[newComponentType] = ct;
            lowerCaseComponentTypes.add(lowerCaseType);
        }
    }
    return componentClasses;
}

# Errors and warnings surfaced to the reader or author. Produced by the worker
# but addressed to whoever is looking at the screen, so these are selected by
# `uiLocale`, not `documentLocale`.
#
# Message ids are lower-kebab-case Fluent identifiers, optionally with a
# single `.attribute` suffix (`invalid-attribute-value`).
#
# Reached by stable diagnostic code rather than by a literal `t("key")` call:
# `DIAGNOSTIC_CODES` in `src/diagnostics.ts` maps `doenet-w0001` to the id
# below, and `lint:i18n` treats that registry as the call site. Adding a
# message here without registering a code for it fails the lint as an orphan.
#
# Translators: `through`, `endpoint`, `midpointOffset`, `numDimensions` and the
# like are DoenetML attribute names. They are part of the language, not prose,
# and must be left in English exactly as written.

## `<lineSegment>`

# $attributes is a list of attribute names; $attributesCount is its length.
line-segment-attributes-ignored-with-endpoints =
    { $attributesCount ->
        [one] { $attributes } is ignored when two endpoints are specified
       *[other] { $attributes } are ignored when two endpoints are specified
    }

# $attributes is a list of attribute names; $attributesCount is its length.
line-segment-attributes-ignored-with-endpoint-and-midpoint =
    { $attributesCount ->
        [one] { $attributes } is ignored when an endpoint and a midpoint are both specified
       *[other] { $attributes } are ignored when an endpoint and a midpoint are both specified
    }

line-segment-midpoint-offset-without-midpoint = midpointOffset has no effect without a midpoint

## `<line>`

line-points-undetermined-dimensions = Line through points of undetermined dimensions.

line-points-too-few-dimensions = Line must be through points of at least two dimensions.

# $variables is a bare enumeration of variable names, not an "and" list.
line-points-depend-on-variables = Line is through points that depend on variables: { $variables }.

line-equation-invalid-format = Invalid format for equation of line in variables { $variable1 } and { $variable2 }.

## `<ray>`

# Overspecified: the attribute named second in the message decides the value
# the ignored one would have given (DIAGNOSTICS-2.3: it names the attributes as
# written). Attribute and tag names stay in English.
ray-overprescribed-through = The `through` attribute is ignored: a `<ray>` written with `endpoint` and `direction` goes in that direction.

# Two of what gives a `<ray>` its value have different numbers of
# coordinates, so it has none, as for a `<vector>` (#2778). $first and
# $second are the attributes, as written (`endpoint`, `through` or
# `direction`), and $firstCount and $secondCount how many coordinates each
# has. Attribute and tag names stay in English.
ray-dimension-mismatch = `{ $first }` gives this `<ray>` { $firstCount ->
        [one] 1 coordinate
       *[other] { $firstCount } coordinates
    }, and its `{ $second }` has { $secondCount }, so the ray has no value. Give them the same number of coordinates.

## `<vector>`

# Overspecified (DIAGNOSTICS-2.3: it names the attributes as written). Attribute and
# tag names stay in English.
vector-overprescribed-head = The `head` attribute is ignored: a `<vector>` written with `tail` and `displacement` ends where they put it.

# Two of what gives a `<vector>` its value have different numbers of
# coordinates, so it has none (#2737). $first names the one that gives the
# displacement, as written: attribute names in backticks (`x` and `y`;
# `displacement`; `xs`; `tail`), or `content`, for the vector's content.
# $second is the attribute it disagrees with, `head` or `tail`. $firstCount
# and $secondCount are how many coordinates each has. $firstNames is how
# many attributes $first names (2 for `x` and `y`), for the verb. $add,
# unless `none`, is the coordinate attributes to write beside $first so
# that it has as many as $second (`y` beside `x`). $remove, unless `none`,
# is $first again when it is coordinate attributes and $second has one
# coordinate, which no coordinate attribute written beside them can match
# (`x` gives 2, with `y` 0): the fix is to give $second $firstCount
# coordinates or remove them. Tag and attribute names stay in English.
vector-dimension-mismatch = { $first ->
        [content] The content of this `<vector>` gives it { $firstCount ->
            [one] 1 coordinate
           *[other] { $firstCount } coordinates
        }
       *[other] { $first } { $firstNames ->
            [one] gives
           *[other] give
        } this `<vector>` { $firstCount ->
            [one] 1 coordinate
           *[other] { $firstCount } coordinates
        }
    }, and its `{ $second }` has { $secondCount }, so the vector has no value. { $remove ->
        [none] { $add ->
            [none] Give them the same number of coordinates.
           *[other] Write { $add } too, so that both have { $secondCount }.
        }
       *[other] Give its `{ $second }` { $firstCount } coordinates, or remove { $remove }.
    }

## Attracting and constraining

# $component is the DoenetML tag of the child that was named, e.g. "polygon".
attract-to-without-nearest-point = Cannot attract to a `<{ $component }>` as it doesn't have a nearestPoint state variable.

constrain-to-without-nearest-point = Cannot constrain to a `<{ $component }>` as it doesn't have a nearestPoint state variable.

constrain-to-interior-without-nearest-point = Cannot constrain to interior of a `<{ $component }>` as it doesn't have a nearestPoint state variable.

# Angles of a `<constrainToAngles>` or `<attractToAngles>` ($componentType)
# with no numerical value, which are dropped. $dropped is an "and" list of
# them, each in backticks (DoenetML, so in English): as written for $reason
# `text`, when they are pieces of the text the angles are written as, split
# by commas, or by spaces when there is no comma (`3 pi / 4` is 3, `pi`,
# `/` and 4); as their math value for $reason `value`, when they are values,
# such as a referenced math `t`. `3pi/4`, `45deg` and `pi/4` are DoenetML and
# stay as they are.
angle-not-a-number = { $droppedCount ->
        [one] { $dropped } is not a number, so the `<{ $componentType }>` ignores it.
       *[other] { $dropped } are not numbers, so the `<{ $componentType }>` ignores them.
    } { $reason ->
        [text] Angles written as text are separated by commas, or by spaces when there is no comma, so write one angle without spaces, such as `3pi/4` or `45deg`, separate angles with commas, or write an angle as an `<angle>` or a `<math>`.
       *[value] An angle is a number of radians, such as `pi/4`, or an `<angle>`.
    }

## `<choiceInput>`

# Translators: `labelPosition` is an attribute name and stays in English.
choice-input-label-position-ignored = labelPosition is ignored for non-inline choiceInput

## Ordering children by index
##
## These name the component in prose rather than as a tag, matching how the
## messages have always read. The component names stay in English; the nouns
## around them are prose and should be translated.

choice-input-indices-count-mismatch = Ignoring indices specified for choiceInput as number of indices doesn't match number of choice children.

pretzel-indices-count-mismatch = Ignoring indices specified for problem as number of indices doesn't match number of problem children.

shuffle-indices-count-mismatch = Ignoring indices specified for shuffle as number of indices doesn't match number of components.

# $component is `choiceInput`, `pretzel` or `shuffle` — a DoenetML component
# name, so it stays in English.
indices-ignored-out-of-range = Ignoring indices specified for { $component } as some indices out of range.

pretzel-indices-repeated = Ignoring indices specified for pretzel as some indices are repeated.

pretzel-circuit-first-index = Ignoring indices specified for pretzel in circuit mode as the first index must be 1.

## `<shuffle>` and `<sort>`

# $component is `shuffle` or `sort`. These two components accept the same
# children and fail the same ways, so they share their messages.
string-children-need-type = For `<{ $component }>` to work with string children, a `type` attribute must be specified.

# $type is what the author wrote; math, text, number and boolean are attribute
# values and stay in English.
invalid-type-defaulting-to-math = Invalid type { $type } for { $component } component. Must be one of math, text, number, or boolean. Defaulting to math.

# Raised when `type` names something that is not one of the four readings. The
# value is dropped rather than replaced by a guess, so the children are read as
# though no type had been written. $type is what the author wrote.
invalid-type-ignored =
    Invalid type { $type } for { $component } component. Must be one of math, text, number, or boolean. Ignoring it and reading the values as though no type had been given.

# $value is the string child that could not be used.
string-not-valid-component-to-arrange = String "{ $value }" is not a valid component to { $component }. Ignoring.

## Types and variables

invalid-type-defaulting-to-number = Invalid type { $type }, setting type to number.

invalid-variable-value = Invalid value of a variable: `{ $value }`

# A function's `variables` (or `variable`) read from an input, `variables="$v"`:
# a reader could enter other variables than its formula's, or another number of
# them, at load or later. An info at load, whatever is entered then. $attribute
# is the attribute as written and $reference the input's reference, both
# DoenetML, which stay in English.
function-variables-from-input = `{ $attribute }` is read from `{ $reference }`, which a reader enters: if they enter other variables than the formula's, or another number of them, what the function gives changes, or is a blank

## Variants

# $index is what the author wrote, reproduced verbatim rather than as a number:
# it reached this message precisely because it was not one.
variant-index-must-be-number = Variant index { $index } must be a number

variant-index-must-be-integer = Variant index { $index } must be an integer

# Translators: `variantsToInclude` and `variantsToExclude` ($attribute) are
# attribute names and stay in English. $names lists the names written in
# $attribute that are not variants, each already in backticks; $namesCount is
# how many there are. $component is the tag whose variants they are
# (`document`, `problem`, `section`, …). $numVariants is how many variants it
# has, and $variants lists their names, each already in backticks, shortened
# with `…` when there are many. $outcome is `allVariants` when
# `variantsToInclude` names no variant at all, so every variant is included,
# and `ignored` otherwise.
variant-name-unknown = `{ $attribute }` names { $names }, which { $namesCount ->
        [one] is not a variant
       *[other] are not variants
    } of this { $component ->
        [document] document
       *[other] `<{ $component }>`
    }. { $numVariants ->
        [one] Its one variant is named { $variants }.
       *[other] Its { $numVariants } variants are named { $variants }.
    } { $outcome ->
        [allVariants] As `{ $attribute }` names no variant, every variant is included.
       *[ignored] { $namesCount ->
            [one] The name is ignored.
           *[other] The names are ignored.
        }
    }

# Translators: $attribute is an attribute of `<variantControl>`
# (`numVariants`, `variantNames`, `seeds`, …), which stays in English. Each
# reference (`$n`) written in it is ignored, since a document's variants are
# decided before anything in it, so before a reference can be read; what is
# written beside a reference is kept. Reported once for the attribute,
# however many references it holds.
variant-control-reference = `{ $attribute }` of `<variantControl>` holds a reference. A document's variants are decided before anything else in it, so references can't be read there and are ignored. Write the value itself.

# Translators: `variantNames` stays in English. $names lists the names
# written again, each already in backticks, as written the second time;
# $namesCount is how many there are. Names are compared without case, so
# `x` and `X` are the same name.
variant-name-repeated = `variantNames` names { $names } again. Variant names are compared without case, so each must be different. { $namesCount ->
        [one] The name is kept where it is first written, and the repeat is ignored.
       *[other] Each name is kept where it is first written, and the repeats are ignored.
    }

# Translators: `variantsToExclude` and `variantsToInclude` stay in English.
# $component is the tag whose variants they are (`document`, `problem`, …).
# $withInclude is `yes` when `variantsToInclude` is written too.
variants-all-excluded = `variantsToExclude` excludes every variant of this { $component ->
        [document] document
       *[other] `<{ $component }>`
    }{ $withInclude ->
        [yes] {" "}that `variantsToInclude` names
       *[no] {""}
    }, which leaves none. Every variant is included.

# Translators: `numVariants` stays in English. $value is the number written,
# as written. An error: the number is read as if `numVariants` were not
# written.
variant-num-variants-limited = `numVariants` is { $value }, but a document has from 1 to 1000 variants, so it is read as not written.

# Translators: `variantNames` stays in English. $names lists the names that
# are not used, each already in backticks; $count is how many there are.
# $numVariants is how many variants there are, fewer than the names: those
# `numVariants` says, or the combinations of the selections.
variant-names-unused = `variantNames` names more variants than there are, so these names are not used: { $names }. There { $numVariants ->
        [one] is one variant
       *[other] are { $numVariants } variants
    }.

# Translators: `seeds` and `uniqueVariants="false"` stay in English. Where
# the variants are unique, each is one combination of the selections, so
# the seeds written do nothing.
variant-seeds-no-effect = `seeds` has no effect: the variants are unique, each a combination of the selections rather than a draw from a seed. To draw each variant from its seed, write `uniqueVariants="false"`.

# Translators: `seeds` stays in English. $given is how many seeds are written;
# $numVariants is how many variants there are, each needing one.
variant-seeds-too-few = `seeds` lists { $given ->
        [one] one seed
       *[other] { $given } seeds
    }, but there { $numVariants ->
        [one] is one variant
       *[other] are { $numVariants } variants
    }, so none is used. Write a seed for each variant.

# Translators: `<variantControl>`, `extend`, `copy` and `copyWithState` stay
# in English. A document's variants are decided before anything else in it,
# so a `<variantControl>` can't be made from another: the author must write
# its attributes out.
variant-control-made-from = A `<variantControl>` can't be made with `extend`, `copy` or `copyWithState`. A document's variants are decided before any reference in it can be read. Write the attributes on the `<variantControl>` itself.

# Translators: `<variantControl>` stays in English. A reference to a
# `<variantControl>` (`$vc`, `$vc.numVariants`) names nothing: it shows
# nothing, and nothing can be read from it, not even the properties every
# component has (`hidden`). $reference is the reference as written,
# with its `$`. When $isAttribute is `true`, $property is the name after it,
# which is one of the `<variantControl>`'s attributes (`numVariants`); both
# are DoenetML and stay in English.
reference-to-variant-control = `{ $reference }` names nothing to show. A `<variantControl>` only sets how the variants of the document or section it is written in are chosen, before anything in it is made, so it shows nothing and nothing can be read from it{ $isAttribute ->
        [true] : `{ $property }` is one of its attributes, which a reference can't read.
       *[other] .
    }

## `<sideBySide>`

# $component is `sideBySide` or `sbsGroup`.
side-by-side-absolute-widths = `<{ $component }>` is not implemented for absolute measurements. Setting widths to relative.

side-by-side-absolute-margins = `<{ $component }>` is not implemented for absolute measurements. Setting margins to relative.

side-by-side-no-block-child = Invalid `<{ $component }>`: it must have at least one block child.

## `<label>`

# Translators: `for` is an attribute name and stays in English.
label-for-ignored-on-graphical = The `for` attribute on graphical `<label>` is ignored.

label-for-must-resolve-to-one = The `for` attribute on `<label>` must resolve to exactly one component.

label-for-unresolved = The `for` attribute on `<label>` could not be resolved to a component.

label-for-answer-with-authored-inputs = The `for` attribute on `<label>` references an `<answer>` with explicitly authored inputs; reference the input directly.

label-for-answer-without-input = The `for` attribute on `<label>` references an `<answer>` without an input to label.

label-for-must-reference-input-or-answer = The `for` attribute on `<label>` must reference an input or an answer.

## Accessibility

# $component is a DoenetML tag, e.g. "graph" or "image".
accessibility-short-description-or-decorative = For accessibility, `<{ $component }>` must either have a short description or be specified as decorative.

accessibility-video-short-description = For accessibility, `<video>` must have a short description.

accessibility-input-short-description-or-label = For accessibility, `<{ $component }>` must have a short description or a label.

# The companion to the message above, for the input an `<answer>` creates on the
# author's behalf. Two messages rather than one with the subject passed in: the
# subject is a phrase here, not a name, and a phrase handed over as an argument
# would never reach a translator.
accessibility-answer-input-short-description-or-label = For accessibility, an `<answer>` creating an input must have a short description or a label.

accessibility-short-description-contains-math = Short descriptions should not contain math components such as `<{ $component }>`. Spell out any math with words.

# $colorName is an attribute name and stays in English. $ratio and $threshold
# are contrast ratios; $mode says which theme the shortfall was measured in,
# and is `dark` or `light`.
accessibility-section-title-insufficient-contrast =
    { $mode ->
        [dark] { $colorName } has insufficient contrast for the section heading text (dark mode) ({ NUMBER($ratio, minimumFractionDigits: 2, maximumFractionDigits: 2) }:1; requires at least { $threshold }:1).
       *[other] { $colorName } has insufficient contrast for the section heading text ({ NUMBER($ratio, minimumFractionDigits: 2, maximumFractionDigits: 2) }:1; requires at least { $threshold }:1).
    }

## `<circle>`

# $count is the number of through points.
circle-through-points-non-numerical = Haven't implemented `<circle>` through { $count } points in case where the points don't have numerical values.

circle-too-many-through-points = Cannot calculate circle through more than 3 points.

circle-overprescribed-radius-center-points = Cannot calculate circle with specified radius, center and through points.

circle-center-with-multiple-points = Cannot calculate circle with specified center through more than 1 point.

# $distance and $radius arrive as strings, not numbers: $radius is the author's
# own value echoed back for diagnosis, and formatting it as a quantity would
# round a radius of 0.0001 away to 0.
circle-radius-too-small = Cannot calculate circle: given that the distance between the two points is { $distance }, the specified radius { $radius } is too small.

circle-radius-with-many-points = Cannot create circle through more than two points with a specified radius.

circle-invalid-center-or-through-points = Invalid center or through points of circle.

circle-radius-center-with-multiple-points = Cannot calculate radius of circle with specified center through more than 1 point.

circle-change-radius-non-numerical = Cannot change radius of circle with non-numerical through points

circle-radius-with-points-non-numerical = Cannot create circle through more than one point with specified radius when don't have numerical values.

circle-change-center-non-numerical = Haven't implemented changing center of circle through points with non numerical values.

## `<function>`

# Two independent counts in one sentence, so the variants multiply out. A
# select's variants each need their own line, so the inner one spans lines too;
# that is safe because newlines inside a placeable never reach the rendered
# value. Only text continuing onto a further line would.
function-domain-insufficient-dimensions =
    { $intervals ->
        [one] Insufficient dimensions for domain for function. Domain has { $intervals } interval but the function has { $inputs ->
            [one] { $inputs } input
           *[other] { $inputs } inputs
        }.
       *[other] Insufficient dimensions for domain for function. Domain has { $intervals } intervals but the function has { $inputs ->
            [one] { $inputs } input
           *[other] { $inputs } inputs
        }.
    }

function-domain-invalid-format = Invalid format for domain for function.

# A warning, or an info when what decides a count can change: the function's
# inputs or the arguments (DIAGNOSTICS-2.2; LISTS-1.7, #2794 item 1). A function
# given $given arguments takes $count, so its value is a blank. $form is
# `call` for a function call, quoted whole as $reference (`$$f((2, 3))`), and
# `tag` for an `<evaluate>`, given its arguments in `input`. $kind is `tuple`
# when the one argument is a tuple of $count entries, which is one argument
# (`$$f((2, 3))`, or `$$f($P)` of a point or a vector): $separate is the call
# with the entries written as separate arguments (`$$f(2, 3)`,
# `$$f($P.x, $P.y)`), and $list, unless it is `none`, the call with a list of
# them (`$$f($P.xs)`, `$$f($v.xs)`), which also tells authors whose `$$f($P)`
# used to spread. Function calls,
# `input` and `<evaluate>` are DoenetML, which stays in English.
function-argument-count =
    { $form ->
        [call] `{ $reference }` gives the function { $given ->
            [one] { $given } argument
           *[other] { $given } arguments
        }, and it takes { $count }, so it is a blank. { $kind ->
            [tuple] A tuple is one argument. To give its entries as the arguments, write them separately, as in `{ $separate }`{ $list ->
                [none] .
               *[other] , or give a list of them, as in `{ $list }`.
            }
           *[other] { $count ->
                [0] Give it no arguments.
                [one] Give it { $count } argument.
               *[other] Give it { $count } arguments, separated by commas, or a list of { $count } items.
            }
        }
       *[tag] This `<evaluate>` gives the function { $given ->
            [one] { $given } input
           *[other] { $given } inputs
        }, and it takes { $count }, so it is a blank. { $kind ->
            [tuple] A tuple is one input. To give its entries, write them separately in `input`, or give a list of them.
           *[other] { $count ->
                [0] Give `input` no values.
                [one] Give `input` { $count } value.
               *[other] Give `input` { $count } values, or a list of { $count } items.
            }
        }
    }

# `variables` (or `variable`) on a `<derivative>` of a function sets the
# derivative's variables, replacing the function's. $attribute is it as
# written (`variable="a"`), $kept the variables it names and $dropped the
# function's variables it leaves out, each a list of names. $suggest is
# `derivVariable`, suggesting `derivVariable="{ $first }"`, $first the first
# variable written, or `leaveOut`, suggesting leaving out $name, the
# attribute's name. Attribute names and values are DoenetML, which stays in
# English.
derivative-variables-drop-inputs =
    `{ $attribute }` makes this derivative a function of { $kept } alone, dropping { $dropped }. { $suggest ->
        [derivVariable] To differentiate with respect to `{ $first }` and keep { $dropped }, write `derivVariable="{ $first }"` instead.
       *[leaveOut] To keep { $dropped }, leave out `{ $name }`.
    }

# A `<collect>` with no `componentType` collects nothing. $suggestion is a
# tag to collect: the one the components it collects from are, when the
# document says, else an example. `componentType` and the tag are DoenetML,
# which stays in English.
collect-component-type-missing =
    This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="{ $suggestion }"`.

# $type is what was being read off the point. It selects the wording rather
# than being substituted into it: "maximum", "slope" and the rest are English
# nouns, and a noun handed over as an argument would never reach a translator.
# The catch-all reproduces the pre-catalog behavior for a value not listed here.
function-ignoring-non-numerical =
    { $type ->
        [maximum] Ignoring non-numerical maximum of function.
        [minimum] Ignoring non-numerical minimum of function.
        [extremum] Ignoring non-numerical extremum of function.
        [point] Ignoring non-numerical point of function.
        [slope] Ignoring non-numerical slope of function.
       *[other] Ignoring non-numerical { $type } of function.
    }

function-ignoring-empty =
    { $type ->
        [maximum] Ignoring empty maximum of function.
        [minimum] Ignoring empty minimum of function.
        [extremum] Ignoring empty extremum of function.
        [point] Ignoring empty point of function.
       *[other] Ignoring empty { $type } of function.
    }

function-points-too-close = Function contains two points with locations too close together. Can't define function.

function-iterates-input-output-mismatch =
    { $inputs ->
        [one] Function iterates are possible only if the number of inputs of the function is equal to the number of outputs. This function has { $inputs } input and { $outputs ->
            [one] { $outputs } output
           *[other] { $outputs } outputs
        }.
       *[other] Function iterates are possible only if the number of inputs of the function is equal to the number of outputs. This function has { $inputs } inputs and { $outputs ->
            [one] { $outputs } output
           *[other] { $outputs } outputs
        }.
    }

## `<sequence>`

sequence-invalid-length = Invalid length of sequence.  Must be a non-negative integer.

# $type is a sequence type: number, letters, or math.
sequence-invalid-step = Invalid step of sequence.  Must be a number for sequence of type { $type }.

# $attribute is `from` or `to` — an attribute name, so it stays in English.
sequence-invalid-endpoint-number = Invalid "{ $attribute }" of number sequence.  Must be a number.

sequence-invalid-endpoint-letters = Invalid "{ $attribute }" of letters sequence.  Must be a letter combination.

sequence-invalid-endpoint = Invalid "{ $attribute }" of sequence.

select-from-sequence-coprime-not-numbers = coprime ignored since not selecting numbers

select-from-sequence-coprime-with-exclude-combinations = coprime ignored since excludeCombinations specified

## Resolving a `target`
##
## Raised by the components that take a `target` attribute. They resolve it
## through the same code and fail the same two ways, so they share these two
## messages rather than spelling each one out per component: $source is the tag
## of the component that raised it, part of the DoenetML language, so it stays
## in English.

target-not-found = Invalid target for `<{ $source }>`: cannot find target.

# $property is the state variable that was looked for; $component is the tag it
# was looked for on. $suggestion (when $hasSuggestion is `true`) is the
# property in the case the component has it: property names are
# case-sensitive (NAMES-1.1), so `$n.Value` suggests `value`, and an array entry is
# suggested by index (`X1` on a point suggests `xs[1]`).
target-state-variable-not-found = Invalid target for `<{ $source }>`: cannot find a state variable named "{ $property }" on a `<{ $component }>`{ $hasSuggestion ->
        [true] . Did you mean "{ $suggestion }"?
       *[other] .
    }

## `<odeSystem>`

ode-system-variables-match-independent = Variables of `<odeSystem>` must be different than independent variable.

ode-system-duplicate-variable-names = Can't define ODE RHS functions with duplicate dependent variable names.

ode-system-rhs-function-error = Cannot define ODE RHS function.  Error creating mathjs function.

## `<angle>`, `<parabola>`, and `<intersection>`

# $count is how many line children were found.
angle-too-many-lines = Cannot define an angle between { $count } lines

angle-invalid-through-point = Invalid point in through of `<angle>`

parabola-vertex-too-many-points = Haven't implemented parabola with vertex through more than 1 point.

parabola-too-many-points = Haven't implemented parabola through more than 3 points.

intersection-too-many-items = Haven't implemented intersection for more than two items

## Other math components

ionic-compound-not-two-ions = Have not implemented ionic compound for anything other than two ions.

ionic-compound-needs-cation-and-anion = Ionic compound implemented only for one cation and one anion.

# $equation is the equation as the author wrote it.
solve-equations-cannot-evaluate = Cannot solve equation as could not evaluate equation: { $equation }

# Translators: `operandNumber` is an attribute name and stays in English.
math-operators-operand-number-required = Must specify a operandNumber when extracting a math operand.

eigen-decomposition-failed = Could not calculate eigenvalues of matrix

## `<matchesPattern>`

# Translators: `parameters` is an attribute name and stays in English.
# $parameters lists the parameters as the author wrote them;
# $parametersCount is how many there were.
matches-pattern-parameter-not-in-pattern =
    { $parametersCount ->
        [one] `<matchesPattern>`: the parameter { $parameters } does not occur in the pattern, so it will always match a blank.
       *[other] `<matchesPattern>`: the parameters { $parameters } do not occur in the pattern, so they will always match a blank.
    }

## `<graph>`

# Translators: grid is an attribute name and none, medium and dense are its
# values; all four stay in English, as does the example. $grid is the value the
# author wrote, reproduced verbatim — it reached this message precisely because
# it was not one of the forms listed.
graph-grid-invalid = `<graph>`: cannot interpret grid="{ $grid }". It must be none, medium, dense, or two positive numbers separated by a space or a comma, such as grid="1 0.5". No grid is drawn.

## `<slopeField>` and `<vectorField>`

# $component is the field's tag and $alternative the sibling field component's,
# or `none` when the function would not suit it either; both are DoenetML tags
# and stay in English, as do the example expressions. $expected is how many
# outputs the component needs, $found how many the given function has. What a
# field draws a mark from is the function's outputs, so the wrong number of
# them means there is nothing to draw — and the author almost always wanted the
# other component.
field-function-wrong-num-outputs =
    `<{ $component }>` needs a function with { $expected ->
        [one] one output, the slope y' at each point, such as `y - x`
       *[other] two outputs, the vector at each point, such as `(y, -x)`
    }, but the function it was given has { $found ->
        [one] { $found } output
       *[other] { $found } outputs
    }. { $alternative ->
        [none] Nothing is drawn.
       *[other] `<{ $alternative }>` is the component for that function. Nothing is drawn.
    }

# Translators: retired. `function` is an attribute name and stays in English.
# It warned that a field had been given its function both as an attribute and
# inside the component; the attribute no longer exists, so the two can no
# longer disagree. Kept because diagnostic codes are never reused.
field-function-attribute-ignored-with-child = The `function` attribute is ignored because the function is also given inside the component; the one inside is used. Give the function only one of the two ways.

# Translators: `variables` and `function` are a DoenetML attribute and tag and
# stay in English, as does $component, the field's own tag. The attribute names
# the inputs of an expression written directly inside the component; when there
# is no such expression there is nothing for it to name, and $reason says which
# of the two ways that happened.
field-variables-ignored =
    `<{ $component }>`: the `variables` attribute names the variables of an expression written directly inside the component. { $reason ->
        [function-child] The function here is given as a `<function>` child, which names its own variables, so `variables` is ignored.
       *[no-expression] No such expression is given here, so `variables` is ignored.
    }

## PreFigure renderer

# Translators: xLabelPosition, yLabelPosition and their values are attribute
# names and stay in English, as does the renderer's name.
prefigure-x-label-position-unsupported = `<graph>`: xLabelPosition="left" is not supported in prefigure renderer; using right-position behavior.

prefigure-y-label-position-unsupported = `<graph>`: yLabelPosition="bottom" is not supported in prefigure renderer; using top-position behavior.

prefigure-invalid-axis-bounds = `<graph>`: invalid axis bounds for prefigure conversion; using default bbox (-10,-10,10,10).

prefigure-invalid-width = `<graph>`: invalid width for prefigure conversion; using default diagram width 425.

prefigure-invalid-aspect-ratio = `<graph>`: invalid aspectRatio for prefigure conversion; using default aspect ratio 1.

# Translators: the renderer's name, prefigure, stays in English. "grid" here is
# the coordinate grid itself rather than the attribute that asks for one, so it
# is prose and is translated.
prefigure-grid-spacing-too-fine = `<graph>`: the grid spacing is too fine for the axis limits; the grid is omitted in the prefigure renderer.

prefigure-annotations-not-rendered = `<graph>`: annotations will not be rendered when not using the PreFigure renderer.

multiple-annotations-children = Multiple `<annotations>` children found in `<graph>`; all but the last one are ignored.

## Referring to other components
##
## `<updateValue>`'s own "cannot find target" messages are not here: it
## resolves a target the same way `<animateFromSequence>` does and fails the
## same ways, so the two share `target-not-found` and
## `target-state-variable-not-found` above.

copy-unrecognized-component-type = Cannot extend or copy an unrecognized component type: { $type }.

copy-prop-not-found = Could not find prop { $property } on a component of type { $component }

collect-no-source = No source found for collect.

collect-invalid-component-type = Cannot collect components of type `<{ $component }>` as it is an invalid component type{ $hasSuggestion ->
        [true] . Did you mean `componentType="{ $suggestion }"`?
       *[other] .
    }

# $reference is the reference exactly as the author wrote it, `$` and all —
# the `$p.styleDescription[1]` of `<text extend="$p.styleDescription[1]" />`.
# An index only means something applied to an array, and the thing named here
# is not one. The reference is quoted back rather than explained because the
# text in front of the author is the only part of this they can act on: the
# state variable and component index the core knows about are its own business
# and go to the console instead.
reference-index-unavailable = Cannot reference index `{ $reference }`

# An index on a component that makes nothing an index selects: `$sec[2]` on a
# `<section>`, `$n[1]` on a `<number>`. $reference is the reference as the
# author wrote it, with its `$`, and $component the tag name of what it
# reached; both stay as written. An index selects among what a component makes
# (the entries of a list, the iterations of a repeat), never among the children
# of a component, which are reached by name.

reference-index-selects-nothing = `{ $reference }`: an index cannot select anything in this `<{ $component }>`. An index selects among what a component makes, such as the entries of a list or the iterations of a repeat, not among the children of a component. To refer to a child, give it a name and write that name after a `.`.

# An index after a `<group>` that holds several components, or none: `$g[2]`
# on a `<group name="g">` holding two, or `$r[1][2]`, an index after an
# iteration of a repeat that holds two. A group holding one component passes
# the index to it (NAMES-1.3); otherwise the reference names nothing, as an index
# never selects one of a group's children.
# $reference is the reference as the author wrote it, up to and including that
# index, with its `$` (and, when the index ends it, the arguments of a function
# reference: `$$f[2](2)`). $container is what the author wrote the group as:
# `iteration` for an iteration of a repeat, `pick` for what a select picked,
# `case` for what a `<conditionalContent>` shows, and `group` for a `<group>`;
# $component is the tag name of that repeat, select or `<conditionalContent>`,
# and `group` for a `<group>`. $count is how many components the group holds,
# not counting blank text and `<setup>`s (any other text is one).
# $child is `named` when the index is at a child with a name, `unnamed` when it
# is at one with none, and `none` when the group has no child there;
# $suggestion is the reference with that index replaced by `.` and the child's
# name (or `x`, for a child with no name), followed by the arguments when
# $reference has them. Tags, references and attributes stay as written.
# $container is `record` for an index right after an `<answer>`'s
# `currentResponses` or `submittedResponses` (ANSWERS-1.2), a record of its responses
# reached by name ($component is then `answer`, $child `named` when the
# response at that place comes from a named input, else `unnamed`, also when
# the index isn't a number or no response is at that place, and $suggestion
# the record followed by `.` and that name, or `x`).

reference-index-selects-child =
    { $container ->
        [iteration] `{ $reference }` names nothing: this iteration of a `<{ $component }>` holds { $count ->
            [0] no components
            [one] one component
           *[other] { $count } components
        }, and an index passes into an iteration only when it holds one.
        [pick] `{ $reference }` names nothing: what the `<{ $component }>` picked holds { $count ->
            [0] no components
            [one] one component
           *[other] { $count } components
        }, and an index passes into a pick only when it holds one.
        [case] `{ $reference }` names nothing: what the `<{ $component }>` shows holds { $count ->
            [0] no components
            [one] one component
           *[other] { $count } components
        }, and an index passes into it only when it holds one.
        [record] `{ $reference }` names nothing: an `<{ $component }>`'s responses are a record, reached by name, and an index never selects one of them.
       *[group] `{ $reference }` names nothing: the `<group>` holds { $count ->
            [0] no components
            [one] one component
           *[other] { $count } components
        }, and an index passes into a group only when it holds one.
    } { $container ->
        [record] { $child ->
            [named] To refer to a response, write the name of its input after a `.`, such as `{ $suggestion }`.
           *[other] To refer to a response, name its input, such as `name="x"`, and write `{ $suggestion }`.
        }
       *[other] An index never selects a child. { $child ->
            [named] To refer to the child, write `{ $suggestion }`.
            [unnamed] To refer to the child, give it a name, such as `name="x"`, and write `{ $suggestion }`.
           *[none] To refer to a child, give it a name and write that name after a `.`.
        }
    }

# An index on a component whose values are reached through one of its
# properties rather than by indexing the component itself: `$ss[1]` on a
# `<spreadsheet>`, whose cells are `$ss.cells[1][2]`. $reference is the
# reference as the author wrote it, with its `$`; $component the tag name of
# what it reached; $suggestion the same reference with the property put in
# front of the index; $property that property. All stay as written.

reference-index-use-property = `{ $reference }`: an index does not select anything in a `<{ $component }>` itself. Write `{ $suggestion }` to select among its `{ $property }`.

# An index past what a repeat, a select or a collect made: `$s[3]` on a
# `<select>` that picked two options. $reference is the reference as the author
# wrote it, with its `$`, and $component the tag name of the repeat, select or
# collect; both stay as written. $kind is `iteration` for a repeat, `pick` for
# a select (or a `<selectFromSequence>`), and `item` for a component that
# arranges or gathers what it is given (`<shuffle>`, `<sort>`, `<collect>`).
# $count is how many it made, which can be 0.

reference-index-past-instances =
    { $kind ->
        [iteration] { $count ->
            [0] `{ $reference }`: the `<{ $component }>` made no iterations.
            [one] `{ $reference }`: the `<{ $component }>` made only { $count } iteration.
           *[other] `{ $reference }`: the `<{ $component }>` made only { $count } iterations.
        }
        [item] { $count ->
            [0] `{ $reference }`: the `<{ $component }>` has no items.
            [one] `{ $reference }`: the `<{ $component }>` has only { $count } item.
           *[other] `{ $reference }`: the `<{ $component }>` has only { $count } items.
        }
       *[pick] { $count ->
            [0] `{ $reference }`: the `<{ $component }>` made no picks.
            [one] `{ $reference }`: the `<{ $component }>` made only { $count } pick.
           *[other] `{ $reference }`: the `<{ $component }>` made only { $count } picks.
        }
    }

# A reference to a name declared in the branches of a `<conditionalContent>`
# (its `<case>`s and its `<else>`) or of a `<select>` that picks one (its
# `<option>`s) names nothing unless every branch declares the name, with the
# same tag, so that what it names never changes type with the active branch.
# $reference is the reference as the author wrote it, with its `$`, and $name
# the name; both stay as written. $branch is `case`, `else` or `option`, the
# branch that has no $name, and $ordinal which of its kind it is (1 for the
# first case). $container is the name of the `<conditionalContent>` or
# `<select>` when $hasName is "true", and its tag otherwise; DoenetML, so it
# stays in English. $branch is `item` for a name after the `valueName` of a
# `<repeat>` whose `for` holds items of several components (REPEATS-2.1), each
# item being a branch, and $ordinal the item's place in the `for`; or
# `someItem` when that place is not known when the document loads (an item
# after anything in `for` other than a reference to a `<group>`, which may
# give a number of items, or an order, decided as the document runs);
# $container is then the `<repeat>`. An item that is an option or a case
# is named as one, with $container the `<select>` or `<conditionalContent>`.

reference-name-missing-in-branch = `{ $reference }` names nothing: { $branch ->
        [else] the `<else>`
        [option] option { $ordinal }
        [item] item { $ordinal } of the `for`
        [someItem] an item of the `for`
       *[case] case { $ordinal }
    } of { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } has no `{ $name }`. Give it one, or use a name every { $branch ->
        [option] option
        [item] item
        [someItem] item
       *[other] case
    } has.

# As `reference-name-missing-in-branch`, where two branches declare $name with
# different tags, $firstType and $secondType, which stay in English. $branch is
# `case`, `option` or `item`.

reference-name-types-differ-in-branches = `{ $reference }` names nothing: `{ $name }` is a `<{ $firstType }>` in one { $branch ->
        [option] option
        [item] item of the `for`
       *[other] case
    } of { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } and a `<{ $secondType }>` in another. Use the same type, or different names.

# A property or an index after a `<select>` or `<conditionalContent>` whose
# options or cases differ: some hold one component, to which it passes, and
# others several, a container it does not pass into (#2520, LISTS-1.3). Decided at
# load from every option or case. $reference is the reference as written,
# with its `$`. $what is `index` or `property`. $branch is `option` or
# `case`; $ordinals lists the options, or the cases (not the `<else>`), that
# hold several, and $withElse is `true` when the `<else>` does too.
# $container is the container's name when $hasName is `true`, else its tag
# name. $suggestion (when $hasSuggestion is `true`) is the reference with
# `.P` after the container and its first index; when $hasSuggestion is
# `named`, it is the reference with the index replaced by the name the
# component it would select has in every option or case (`$s[1].q` for
# `$s[1][1]`). When $hasSuggestion is `reference`, an option or case holding
# several is a `<group>` made from the reference $source (`$g`), and
# $suggestion names the group `h` and the component `P` in it (`$s.h.P.x`).
# Tags, names and references stay as written.

reference-branches-hold-several = `{ $reference }`: { $what ->
        [index] an index
       *[property] a property
    } after { $branch ->
        [option] a pick of
       *[case] the case shown by
    } { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } passes into it only when it holds one component, and { $branch ->
        [option] { $ordinalsCount ->
            [one] option { $ordinals } holds
           *[other] options { $ordinals } hold
        }
       *[case] { $withElse ->
            [true] { $ordinalsCount ->
                [0] the `<else>` holds
                [one] case { $ordinals } and the `<else>` hold
               *[other] cases { $ordinals } and the `<else>` hold
            }
           *[other] { $ordinalsCount ->
                [one] case { $ordinals } holds
               *[other] cases { $ordinals } hold
            }
        }
    } several. { $hasSuggestion ->
        [named] The component it would select has the same name in each: write `{ $suggestion }`.
        [true] Give the component you mean a name in each, such as `name="P"`, and write `{ $suggestion }`.
        [reference] A name inside `{ $source }` is the copy's own, so write the group as `<group name="h" extend="{ $source }"/>` in each, give the component you mean a name, such as `name="P"`, and write `{ $suggestion }`.
       *[other] Give the component you mean a name in each, and write that name after a `.`.
    }

# A property after a `<select>` or `<conditionalContent>` whose options or
# cases each hold one component, where some of those components have the
# property and others don't (LISTS-2.4, #2452): each that lacks it gives a blank.
# Decided at load from every option or case. $reference is the reference as
# written, with its `$`; $property the property and $lackingType the tag of a
# component that lacks it, both as written. $container is the container's
# name when $hasName is `true`, else its tag name. $branch is `option` or
# `case` (a property after a repeat names nothing, `doenet-w0200`, LISTS-2.3). A
# name in only some options or cases is an error from outside
# (`doenet-e0093`), so the message does not suggest reading one by name.

reference-property-partly-held = `{ $reference }`: a `<{ $lackingType }>` in { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } has no property `{ $property }`, so it gives a blank there. For a value from each, give every { $branch ->
        [option] option
       *[case] case
    } a component that has `{ $property }`.

# A property after a `<group>` that holds several components: `$g.x` on a
# `<group name="g">` holding two points, `$r[1].x` after a repeat whose
# template holds two (`$r.x` names nothing, `doenet-w0200`) (said as "each item holds 2"; authors are not
# told of iterations as groups), `$s.x` after a pick that holds two, or `$cc.x` after
# the case a `<conditionalContent>` shows, holding two (LISTS-1.3). A group holding
# one component stands for it, and the property is that component's; with
# several, the group is only a container, and the reference names nothing
# there. The group's own settings (`$g.hide`) are not this.
# $reference is the reference as the author wrote it, with its `$`.
# $container and $component are as for `reference-index-selects-child`:
# `iteration`, `pick`, `case` or `group`, and the tag name of the repeat,
# select or `<conditionalContent>` (`group` for a `<group>`). $count is how
# many components the group holds, not counting blank text and `<setup>`s.
# $child is `named` when the first child that has the property has a name,
# `reference` when it is a reference written alone (`$Q`), which cannot take
# a name, else `unnamed`; $tag is, for `reference`, that reference written as
# a tag with a name (`<point extend="$Q" name="P"/>`); $suggestion is the
# reference with that child's name (or `P`) put before the property. Tags,
# references and attributes stay as written.
reference-property-after-several =
    { $container ->
        [iteration] `{ $reference }` names nothing: what is written inside the `<{ $component }>` holds { $count } components, so each item holds { $count }, and a property applies to an item only when it is one component.
        [pick] `{ $reference }` names nothing: what the `<{ $component }>` picked holds { $count } components, and a property passes into a pick only when it holds one.
        [case] `{ $reference }` names nothing: what the `<{ $component }>` shows holds { $count } components, and a property passes into it only when it holds one.
       *[group] `{ $reference }` names nothing: the `<group>` holds { $count } components, and a property passes into a group only when it holds one.
    } { $child ->
        [named] To read the property of a child, write `{ $suggestion }`.
        [reference] To read the property of a child, write it as a tag with a name, such as `{ $tag }`, and write `{ $suggestion }`.
       *[unnamed] To read the property of a child, give it a name, such as `name="P"`, and write `{ $suggestion }`.
    }

# A name or a property after a collection (a list, `<sequence>`, `<collect>`,
# `<sort>`, `<shuffle>`, `<repeat>`, a list operator, or a `<select>` or other
# random chooser that picks several): it is the collection's own (`numItems`,
# `hide`, `fixed`, `disabled`, and those the tag declares), never each item's
# (LISTS-2.3), so `$pl.x` and `$r.P` name nothing. $reference is the reference as
# the author wrote it, with its `$`. $name is the name or property after the
# collection, and $component the collection's tag, both as written. $kind is
# `item` when $name is the name of one of the collection's items itself (a
# point a `<collect>` collects, or one a `<repeat>` or a `<select>` of several
# in a `<sort>`, a `<shuffle>` or a list makes each time), `name` when it is the name of a component written in the
# collection's items (anywhere in the document, for a `<collect>`), else
# `property`; or `count` when $name is a count property of the typed lists
# (`numComponents`, `numValues`, `numPoints`, …) after a `<list>`, which counts
# its items only with `numItems`; or `text` when $name is `text` alone, the
# text of the whole collection, which a `<text>` holding it shows. $suggestion
# is the reference with an index put after the collection (`$pl[1].x`), or,
# for `item`, an index in place of the name (`$c.A` → `$c[1]`), or, for
# `count`, `numItems` in place of the name (`$l.numItems`), or, for `text`, a
# `<text>` holding the collection (`<text>$nl</text>`). $kind is `owner` for
# a setting every component has (`hide`, `fixed`, …) after a list a property
# makes (`$P.xs.hide`): it is the setting of $owner, the component's tag whose
# property it is, not the list's (#2794 item 2), and $suggestion is the
# reference without the list (`$P.hide`).
reference-name-after-collection = `{ $reference }` names nothing: { $kind ->
        [count] a `<{ $component }>` counts its items with `numItems`, not `{ $name }`.
        [owner] a list a property makes has no `{ $name }` of its own; `{ $name }` is the `<{ $owner }>`'s.
        [item] `{ $name }` is an item of the `<{ $component }>`, and a name after it does not reach into its items.
        [name] a name after a `<{ $component }>` does not reach into its items.
        [text] a `<{ $component }>` has no property `text` of its own.
       *[property] a `<{ $component }>` has no property `{ $name }` of its own, and a property after it does not reach into its items.
    } { $kind ->
        [count] Write `{ $suggestion }`.
        [owner] Write `{ $suggestion }`.
        [item] To read an item, give its index, such as `{ $suggestion }`.
        [text] For its text, write `{ $suggestion }`.
       *[other] To read it from one item, give its index, such as `{ $suggestion }`.
    }

## `<callAction>`

# $action is the `actionName` the author asked for, part of the DoenetML
# language, so it stays in English. $reference is the `target` as written.
component-action-unavailable = Cannot call { $action } on component `{ $reference }`

# An action (`<callAction>`, `<updateValue>`, $componentType) whose `target`,
# $reference as written, is in content not shown now: a case of a
# `<conditionalContent>` that is not true, or an iteration a repeat no longer
# has. Content that is not shown acts as missing from outside, so the action
# did nothing. The tag and attribute names stay in English.
action-target-not-shown = The `<{ $componentType }>` did nothing: its `target`, `{ $reference }`, is not shown now.

## `<dataFrame>`

# $componentIdx is an internal index, passed as a string so it is not grouped
# like a quantity; the odd spacing before the colon is reproduced from the
# original message.
data-frame-inconsistent-row-lengths = Data has invalid shape.  Rows has inconsistent lengths. Found in componentIdx :{ $componentIdx }

data-frame-duplicate-column-names = Data has duplicate column names.  Found in componentIdx :{ $componentIdx }

data-frame-missing-column-name = Data is missing a column name.  Found in componentIdx :{ $componentIdx }

## `<answer>` and scoring

answer-award-depends-on-own-response = An award for this answer is based on the answer tag's own submitted response, which will lead to unexpected behavior.

# Translators: maxNumAttempts and sectionWideCheckWork are attribute names.
answer-max-num-attempts-in-section-wide-check-work = Setting `maxNumAttempts` on an `<answer>` inside a container with `sectionWideCheckWork` has no effect, as the number of attempts is controlled by the container. Set `maxNumAttempts` on the container instead.

nested-section-wide-check-work-max-num-attempts = Setting `maxNumAttempts` on a container with `sectionWideCheckWork` that is inside another container with `sectionWideCheckWork` has no effect, as the number of attempts is controlled by the outer container. Set `maxNumAttempts` on the outer container instead.

# Raised by a `<title>` written inside a `<cascade>`. A cascade only reveals its
# children step by step; it has no heading of its own, so the title is not
# shown. Translators: cascade, section and title are element names.
cascade-title-not-shown = A `<cascade>` has no heading, so this `<title>` is not shown. To give it one, wrap the `<cascade>` in a `<section>` and move the `<title>` to the `<section>`.

# $attributes is a list of attribute names; $attributesCount is its length.
answer-attributes-need-symbolic-equality =
    { $attributesCount ->
        [one] The { $attributes } attribute will have no effect without symbolicEquality set.
       *[other] The { $attributes } attributes will have no effect without symbolicEquality set.
    }

answer-invalid-type = Invalid type for answer: { $type }

## `<module>`, `<conditionalContent>`, `<slider>`, `<pretzel>`

module-attribute-child-needs-name = Since the component `<{ $component }>` does not have a name, it cannot be used for a module attribute

module-attribute-name-already-defined = The component `<{ $component } name="{ $name }">` cannot be used as an attribute for a module because the `<module>` component type already has a "{ $name }" attribute defined.

module-attribute-refers-to-itself = The `{ $name }` attribute of this `<module>` refers to the module's own `{ $name }`, so its value would depend on itself. The attribute is ignored. To use a component outside the module, give that component a different name.

conditional-content-condition-ignored = Attribute `condition` is ignored on a `<conditionalContent>` component with case or else children.

slider-markers-type-mismatch = Markers type doesn't match slider type.

pretzel-problem-needs-statement-and-answer = Invalid pretzel: each `<problem>` must contain one `<statement>` and one `<answer>`.

pretzel-problem-copy-not-supported = A `<problem>` that copies or extends another problem is not supported in a `<pretzel>` and is ignored. Write the problem out inside the `<pretzel>`.

# Translators: retired. A `<pretzel extend>` given problems or a `mode` is an
# error now, as any extend that would change what its source makes. Kept
# because diagnostic codes are never reused.
pretzel-extend-changes-ignored = A `<pretzel>` that extends another shows the same problems in the same mode, so the problems or `mode` given to it are ignored. To add problems or change the mode, use `copy` instead of `extend`.

pretzel-circuit-first-problem-distractor = Invalid pretzel: in mode="circuit", the first `<problem>` cannot be a distractor.

matching-no-premises = A `<matching>` has no `<premise>` children, so there is nothing for the reader to match.

matching-no-responses = A `<matching>` has no `<response>` children, so there is nothing to match the premises to.

matching-reference-not-response = The `matches` attribute of a `<premise>` refers to something that is not a `<response>` of the same `<matching>`; that reference is ignored.

matching-premise-multiple-matches = A `<premise>` has more than one correct `<response>`, but the `<matching>` does not have `allowMultipleMatches`, so the reader can match it to only one; only its first correct response is kept.

matching-group-multiple-responses = A `<match>` has more than one `<response>`; only the first is the match for its premises, and the rest are distractors.

matching-nested-match = A `<match>` is inside another `<match>`. The premises and response in the inner one go together, apart from the outer one's.

# $component is the tag: matching, or cardSort (whose premises are cards).
matching-all-premises-hidden =
    { $component ->
        [cardSort] Every `<card>` in the `<cardSort>` is hidden, so the reader has nothing to sort and can earn no credit.
       *[other] Every `<premise>` in the `<matching>` is hidden, so the reader has nothing to match and can earn no credit.
    }

cardsort-no-cards = A `<cardSort>` has no `<card>` children, so there is nothing for the reader to sort.

cardsort-no-piles = No `<pile>` in the `<cardSort>` has more than one shown `<card>`, so the only correct sorting puts every card in a pile of its own. Put the cards that belong together in a `<pile>`.

cardsort-empty-pile = A `<pile>` has no `<card>`s in it, so it adds nothing to the answer key.

cardsort-non-card-in-pile = A `<pile>` contains content that is not in a `<card>`. Only cards are sorted, so that content is not shown as part of the problem; put it inside a `<card>`. Cards that a `<repeat>`, `<group>` or reference inside the pile makes do belong to the pile.

cardsort-nested-pile = A `<pile>` is inside another `<pile>`. Its cards make a pile of their own in the answer key, not part of the outer pile.

cardsort-indistinguishable-cards = Two `<card>`s of the `<cardSort>` have the same text but belong in different piles. Students cannot tell these cards apart, so they may lose credit for a sorting they cannot see is wrong. Make each card distinct.

cardsort-response-in-pile = A `<pile>` contains a `<response>`, which a `<cardSort>` does not use. A card sort has only `<card>`s; to match items to responses, use `<matching>`.

## Attribute values

# $values is a list of the values that were rejected, each already in
# backticks; $valuesCount is how many there were.
attribute-invalid-values =
    { $valuesCount ->
        [one] Invalid value { $values } for attribute `{ $attribute }`; ignoring.
       *[other] Invalid values { $values } for attribute `{ $attribute }`; ignoring.
    }

attribute-must-be-references = Invalid value `{ $value }` for attribute `{ $attribute }`. Attribute must be composed of references that begin with a `$`.

# $names is a list of the rejected names, each already in single quotes.
math-input-invalid-function-names = <mathInput>: ignored invalid function name(s) in { $attribute }: { $names }. Each name's display segment must be at least 2 characters (letters or dashes); an optional `|<mathspeak alternative>` suffix may follow.

## Building components from the source

# Raised while the source is being turned into components, by throwing rather
# than by building a record: the thrower is caught, the component becomes an
# `_error`, and the diagnostic is re-raised from it.

# $suggestion (when $hasSuggestion is `true`) is the tag the one written
# differs from only in case: tags are case-sensitive, with `copy` or `extend`
# as without (NAMES-1.1). For a deprecated typed list tag in another case
# (`mathlist`), it is the `<list>` that tag is read as, with its attribute
# (`list type="math"`), or `list` for an extend. Tag names stay in English.
component-type-invalid = Invalid component type: `<{ $componentType }>`{ $hasSuggestion ->
        [true] . Did you mean `<{ $suggestion }>`?
       *[other] {""}
    }

attribute-repeated = Cannot repeat attribute { $attribute }.

# $suggestion (when $hasSuggestion is `true`) is the attribute the one written
# differs from only in case: attribute names are case-sensitive (NAMES-1.1).
# Attribute and tag names stay in English.
attribute-invalid-for-component = Invalid attribute "{ $attribute }" for a component of type `<{ $componentType }>`.{ $hasSuggestion ->
        [true] {" "}Did you mean "{ $suggestion }"?
       *[other] {""}
    }

## Style definition contrast

# $context names the pair being compared, $mode which colour scheme it was
# rendered in. Both are symbolic — the phrase is chosen here so a translator
# can rewrite it, rather than being handed over already in English.
style-definition-insufficient-contrast =
    Style definition { $styleNumber } has insufficient contrast for { $context ->
        [text-on-background] text color against background color
        [high-contrast] high-contrast color against the canvas
        [line] line color against the canvas
        [marker] marker color against the canvas
       *[text-on-canvas] text color against the canvas
    }{ $mode ->
        [dark] { " (dark mode)" }
       *[light] { "" }
    } ({ NUMBER($ratio, minimumFractionDigits: 2, maximumFractionDigits: 2) }:1; requires at least { $threshold }:1).

# $suggestion says whether a concrete replacement colour could be computed.
# The attribute names and colour values in the `available` branch are
# DoenetML source, not prose, and stay as they are in every language.
style-definition-dark-mode-text-background-contrast =
    Although style definition { $styleNumber } has specified colors that provide sufficient contrast for light mode, the dark-mode colors derived from these values have insufficient contrast for the text color against the background color ({ NUMBER($ratio, minimumFractionDigits: 2, maximumFractionDigits: 2) }:1; requires at least { $threshold }:1). { $suggestion ->
        [available] To ensure sufficient contrast in dark mode, either increase the light-mode contrast (e.g., set { $lightAttribute }="{ $lightColor }") or override the dark-mode color (e.g., set { $darkAttribute }="{ $darkColor }").
       *[none] To ensure sufficient contrast in dark mode, increase the light-mode contrast or override the derived colors with textColorDarkMode and/or backgroundColorDarkMode.
    }

style-definition-dark-mode-text-canvas-contrast =
    Although style definition { $styleNumber } has a specified text color that provides sufficient contrast for light mode, the dark-mode text color derived from this value has insufficient contrast against the canvas ({ NUMBER($ratio, minimumFractionDigits: 2, maximumFractionDigits: 2) }:1; requires at least { $threshold }:1). { $suggestion ->
        [available] To ensure sufficient contrast in dark mode, either increase the light-mode contrast (e.g., set textColor="{ $lightColor }") or override the dark-mode color (e.g., set textColorDarkMode="{ $darkColor }").
       *[none] To ensure sufficient contrast in dark mode, increase the light-mode contrast or override the derived color with textColorDarkMode.
    }

section-multiple-style-palettes = A section can select only one <stylePalette>; using the last one.

# A `<styleDefinition styleNumber="0">` (or a negative number), at the
# attribute. Style 0 is the page's text, which an author can't redefine (#2695).
style-definition-style-zero = Style { $styleNumber } can't be redefined: style 0 is the page's text. A <styleDefinition> sets style numbers 1 and up.

# A `styleNumber="0"` written on a graphical object (a `<point>`, a
# `<circle>`, …), at the attribute. Style 0 is the page's text, which defines
# no lines, markers or fills; the object takes its default, style 1 (#2695).
graphical-style-number-zero = Style 0 is the page's text, which draws no graphics, so a <{ $componentType }> can't take it. It is drawn in style 1, its default.

# A `styleNumber` written on a graphical object that is drawn as text outside
# a graph (a point's coordinates, a vector, a line's equation, an angle, a
# function's formula), at the attribute. That text is in its container's text color, as a `<text>` there
# would be; the style number colors it in a graph (#2695). `<text>` and
# `styleNumber` are DoenetML, which stays in English.
graphical-style-number-not-text-color = Outside a graph, this <{ $componentType }> is drawn as text, in the text color around it; its styleNumber colors it only in a graph. To color the text, wrap it in <text styleNumber="{ $styleNumber }">.

## Unique variants

# Explanations of why a component's unique variants could not be worked out.
# $component is the tag that could not be analyzed and stays as written; the
# reason is a separate message per situation, so a host can tell them apart by
# code and a translator sees a whole sentence rather than a fragment.

variant-num-to-select-not-non-negative-integer = cannot determine unique variants of { $component } as numToSelect isn't a non-negative integer.

variant-num-to-select-not-constant-number = Some variants of this document may repeat: Doenet can't count how many different selections this <{ $component }> can make, because of its `numToSelect`. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

variant-with-replacement-not-constant-boolean = Some variants of this document may repeat: Doenet can't count how many different selections this <{ $component }> can make, because of its `withReplacement`. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

variant-select-weight-disables-unique = Some variants of this document may repeat: Doenet can't count how many different selections this <select> can make, because of `selectWeight` or `selectForVariants` on its options. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

# `option` is a DoenetML name and stays in English. `$o` is a reference as an
# author writes it, and stays as written.
variant-select-options-not-written = cannot determine unique variants of select as a reference in it, such as $o, can stand for any number of options.

variant-coprime-undetermined = Some variants of this document may repeat: Doenet can't count how many different selections this <{ $component }> can make, because of its `coprime`. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

# $attribute is an attribute name (`from`, `to`, `step`, `sort`, `length`) and
# stays as written.
variant-attribute-not-constant = Some variants of this document may repeat: Doenet can't count how many different selections this <{ $component }> can make, because of its `{ $attribute }`. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

variant-attribute-not-number = cannot determine unique variants of { $component } as { $attribute } isn't a number.

# $type is the sequence type the component was declared with. $expected names
# what the value had to be, symbolically, because which one applies depends on
# both the type and the attribute.
variant-attribute-wrong-type-for-sequence =
    cannot determine unique variants of { $component } of { $type } type as { $attribute } isn't { $expected ->
        [letters-combination] a combination of letters
        [math-expression] a valid math expression
        [integer] an integer
       *[number] a number
    }.

variant-length-not-integer = cannot determine unique variants of { $component } as length isn't an integer.

variant-sort-not-implemented = have not implemented unique variants of a { $component } with sort

variant-exclude-combinations-not-implemented = Some variants of this document may repeat: Doenet can't count how many different selections this <{ $component }> can make, because of its `excludeCombinations`. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

variant-math-exclude-not-implemented = have not implemented unique variants of a { $component } of type math with exclude

variant-non-constant-exclude-not-implemented = Some variants of this document may repeat: Doenet can't count how many different selections this <{ $component }> can make, because of its `exclude`. To learn more, see https://docs.doenet.org/concepts/variants#unique-variants

## PreFigure conversion

# $subject identifies the component the warning is about, already written as
# `<tag>` or `<tag> (name)`. It is composed in code rather than here because
# Fluent terms cannot take a variable as an argument, so a shared subject
# fragment cannot be parameterized from the catalog. It holds only a tag name,
# a component name and punctuation — never a word — which is why a descendant
# with no type reads `<?>` rather than `<unknown>`.

prefigure-descendant-unsupported = { $subject }: unsupported in graph prefigure renderer; descendant skipped.

prefigure-descendant-invalid-geometry = { $subject }: non-finite or incomplete geometry; descendant skipped.

prefigure-curve-label-omitted = { $subject }: labels are not supported on converted curve elements; label omitted.

prefigure-curve-unsupported-definition-type = { $subject }: unsupported curve function definition type '{ $definitionType }'; descendant skipped.

prefigure-region-flip-functions-unsupported = { $subject }: unsupported flipFunctions attribute on regionBetweenCurves; descendant skipped.

prefigure-region-non-formula-child = { $subject }: only formula-typed child functions are supported on regionBetweenCurves; descendant skipped.

# $feature is the function, operator, or symbol as math-expressions names it
# (for example `sign`, `prime`, or a free parameter `a`), shown verbatim.
prefigure-formula-unsupported = { $subject }: the PreFigure renderer cannot evaluate '{ $feature }' in this formula; formula not drawn.

# $labelKind says which family of object carried the label, since the advice
# is the same but the object is not.
prefigure-label-position-unsupported =
    { $subject }: unsupported labelPosition '{ $labelPosition }' for { $labelKind ->
        [line-family] line-family label
       *[point] point label
    }; default PreFigure alignment used.

# Translators: PreFigure, `markLength`, `normalize` and `lineStyle` stay in
# English. A field's lattice is the grid of points its marks are drawn at.
prefigure-field-non-formula-function = { $subject }: PreFigure can draw a field only from a function given by a formula, not one of type '{ $definitionType }'; descendant skipped.

# $point is the lattice point, already written as "(x, y)".
prefigure-field-function-undefined = { $subject }: the function is undefined at { $point }, a point of the field's lattice, or too large to compute there, and PreFigure may then draw none of the field. Restrict the function's domain to avoid such points.

prefigure-slope-field-mark-length-ignored = { $subject }: PreFigure sizes each slope mark from the lattice spacing, so `markLength` is ignored.

prefigure-vector-field-normalize-unequal-scales = { $subject }: the graph's axes are scaled unequally, so PreFigure draws `normalize`d arrows at lengths that vary with their direction.

prefigure-field-line-style-ignored = { $subject }: PreFigure draws a field's marks as solid lines; `lineStyle` '{ $lineStyle }' is ignored.

prefigure-field-line-opacity-ignored = { $subject }: PreFigure draws a field's marks opaque; `lineOpacity` { $lineOpacity } is ignored.

prefigure-fill-style-unsupported = { $subject }: fill style '{ $fillStyle }' is unsupported by PreFigure; falling back to a solid fill.

prefigure-line-style-unknown = { $subject }: unknown line style '{ $lineStyle }' omitted from PreFigure output.

prefigure-marker-style-mapped-to-diamond = { $subject }: marker style '{ $markerStyle }' mapped to PreFigure style 'diamond'.

prefigure-marker-style-unsupported = { $subject }: marker style '{ $markerStyle }' is unsupported by PreFigure; default style used.

## PreFigure annotations

annotation-ref-unresolvable = `<annotation>`: invalid `ref`; cannot resolve target. Annotation omitted.

annotation-ref-multiple-targets = `<annotation>`: `ref` resolved to multiple targets; using the first target.

annotation-ref-outside-graph = `<annotation>`: invalid `ref`; target is outside the containing graph. Annotation omitted.

annotation-ref-unsupported-target = `<annotation>`: invalid `ref`; target is not a supported graphical object in prefigure conversion. Annotation omitted.

annotation-text-missing = `<annotation>`: missing or empty `text`; emitting empty text.

## Composites and references

# $componentType is the type the composite was asked to create, when it is
# known; `none` when the composite did not say.
composite-circular-dependency =
    { $componentType ->
        [none] Circular dependency detected.
       *[other] Circular dependency detected involving `<{ $componentType }>` component.
    }

# $reference is the reference as the author wrote it, already carrying its `$`.
# $suggestion (when $hasSuggestion is `true`) is the reference with its
# property in the case the component has it: property names are
# case-sensitive (NAMES-1.1), so `$P.X` names nothing and suggests `$P.x`. An array
# entry is suggested by index (NAMES-1.3): `$P.X1` suggests `$P.xs[1]`, and
# `$poly.Vertex2` suggests `$poly.vertices[2]`.
reference-no-referent = No referent found for reference: `{ $reference }`{ $hasSuggestion ->
        [true] . Did you mean `{ $suggestion }`?
       *[other] {""}
    }

reference-multiple-referents = Multiple referents found for reference: `{ $reference }`

# Raised when what was written between a reference's index brackets did not come
# out as a whole number — usually because that component reported an error of its
# own, which is the diagnostic the author should act on. This one says why the
# reference then found nothing, so the two read together rather than the reference
# failing silently.
reference-index-not-a-number = The index of `{ $reference }` did not work out to a number, so the reference found nothing.

# An `extend` of a composite or a list whose content is written rather than
# made (an authored `<mathList>`) shows the same content as the component it
# extends, so an attribute that would set that content, and children written
# inside it, are not used. $attribute and $componentType are an attribute name
# and an element name, part of the DoenetML language, so they stay in English,
# as does `extend`.
extend-attribute-ignored = The `{ $attribute }` attribute is ignored: a `<{ $componentType }>` with `extend` shows the same content as the component it extends.

extend-children-ignored = Children written inside a `<{ $componentType }>` with `extend` are ignored: it shows the same content as the component it extends.

# Children written inside a tag with `copy` (or `copyWithState`) that a
# $componentType doesn't use beside what it copies: a curve's functions
# beside its `through` points, or its `<bezierControls>` without them. $componentType is DoenetML and stays in English, as does
# `copy`.
copy-children-ignored = A child written inside a `<{ $componentType }>` with `copy` is ignored: a `<{ $componentType }>` doesn't use it beside the children of what it copies.

# The `target` of an `<updateValue>` is a container of several things, which
# has no one value to change (#2554, LISTS-2.4): a `<group>` holding several
# components ($container is `group`, and $count how many), or a `<repeat>` or
# `<repeatForSequence>`, which makes an item for each iteration ($container is
# `repeat`). $componentType is the action's tag name, $component the
# container's, and $reference the target as the author wrote it, with its `$`.
# Tag names and references stay as written.
action-target-not-one-value = { $container ->
        [repeat] The `<{ $componentType }>` does nothing: its `target`, `{ $reference }`, is a `<{ $component }>`, which makes an item for each iteration and has no one value. Name the component to change inside one item, as `{ $reference }[1].x` for a component named `x`.
       *[group] The `<{ $componentType }>` does nothing: its `target`, `{ $reference }`, is a `<group>` of { $count } components, which has no one value. Name the component to change.
    }

# The LaTeX of an `<m>`, `<me>` or `<men>` ($component) is read as math, as a
# `<math>` around it reads it (`<math><m>…</m></math>`, or `$mm.math`), but it
# isn't math that can be read (`\text{hi}`), so the math is a blank (LISTS-2.5).
# $latex is the LaTeX as written. The tags stay in English.
latex-not-read-as-math = The LaTeX of this `<{ $component }>`, `{ $latex }`, can't be read as math, so the math made from it is a blank.

# At a tag of math notation such as `<m>` ($component is its tag) whose LaTeX
# holds text a reader enters, where a `<math>` is made from it.
latex-from-input = If a reader enters text that isn't math in LaTeX, the math made from this `<{ $component }>` is a blank.

# The content of a `<point>` or `<vector>` ($componentType) that its
# attributes override entirely, so it isn't used (VALUES-2.6). A point takes
# each coordinate from `x`, `y` or `z` first, then from `coords` or `xs`, then
# from its content; a vector takes the same order, with `displacement` for
# `coords`. $reason is `coords` when `coords` is written, `displacement` when
# a vector's `displacement` is written, `xs` when `xs` is written, and
# `coordinates` when the attributes $attributes (an "and" list such as
# "`x` and `z`", of $attributesCount attributes) give every coordinate the
# content would: a coordinate none of them gives is past the content's, and 0
# (`<point x="3" z="7">5</point>`, whose content gives one coordinate, is
# `(3, 0, 7)`, #2778). The English is passive so it needn't agree with
# $attributesCount; a language whose verb must agree can select on it. Tag
# and attribute names stay in English.
content-unused-attributes-give-value = { $reason ->
        [coords] `coords` gives every coordinate of this `<{ $componentType }>`, so its content isn't used. Remove the content or `coords`.
        [displacement] `displacement` gives this `<{ $componentType }>` its whole value, so its content isn't used. Remove the content or `displacement`.
        [xs] `xs` gives every coordinate of this `<{ $componentType }>`, so its content isn't used. Remove the content or `xs`.
       *[coordinates] Every coordinate the content of this `<{ $componentType }>` would give is given by { $attributes }, so its content isn't used. Remove the content or { $attributes }.
    }

# A `<math>` child of a `<matrix>` that the matrix doesn't use (#2546). A
# matrix uses one `<math>` child, the last one written. $reason is `several`
# when more than one `<math>` is written, so the earlier ones are ignored, and
# `rows` when a `<math>` is written beside `<row>` or `<column>` children,
# which give the matrix its entries instead. It is `columns` for a `<column>`
# written beside `<row>` children. Tag names stay in English.
matrix-math-child-ignored = { $reason ->
        [rows] A `<math>` written beside the `<row>` or `<column>` children of a `<matrix>` is ignored: the rows or columns give the matrix its entries.
        [columns] A `<column>` written beside the `<row>` children of a `<matrix>` is ignored: the rows give the matrix its entries.
       *[several] A `<matrix>` uses one `<math>` child, the last one written, so the others are ignored. To make one expression from several, write it in one `<math>`.
    }

# Retired (DIAGNOSTICS-2.8, #2675): an attribute the component does not have, written on
# a component with `copy`, `copyWithState` or `extend`, is now the error
# `attribute-invalid-for-component`, as written without one. Kept so the code
# keeps its message.
# $attribute and $componentType are an attribute name and an element name,
# part of the DoenetML language, so they stay in English. $suggestion (when
# $hasSuggestion is `true`) is the attribute the component does have that the
# one written differs from only in case: names are case-sensitive (NAMES-1.1).
copy-attribute-invalid-for-component = The `{ $attribute }` attribute is ignored: a `<{ $componentType }>` has no such attribute.{ $hasSuggestion ->
        [true] {" "}Did you mean `{ $suggestion }`?
       *[other] {""}
    }

# An attribute written in another case than the component's spelling
# (`xmin` for `xMin`). Names are case-sensitive (NAMES-1.1), but for now the
# attribute is still applied, under the component's spelling, with this
# warning; in a later release it will be an error, as a misspelled attribute
# is. $attribute is the name as written, $suggestion the component's spelling,
# and $componentType the element name, all part of the DoenetML language, so
# they stay in English.
#
# With $kind `value`, it is the attribute's value that names a tag or a
# property in another case (`<collect componentType="Point">`,
# `<sort sortByProp="X">`), which is a name, matched exactly (NAMES-1.1): then
# $attribute is the attribute (spelled right), $value the value as written and
# $suggestion the value to write.
attribute-name-case = { $kind ->
        [value] Names are case-sensitive: write `{ $attribute }="{ $suggestion }"`, not `{ $attribute }="{ $value }"`, on a `<{ $componentType }>`. It is applied for now, but will be an error in a later release.
       *[other] Attribute names are case-sensitive: write `{ $suggestion }`, not `{ $attribute }`, on a `<{ $componentType }>`. It is applied for now, but will be an error in a later release.
    }

# An attribute written twice in the same case on one element
# (`<math simplify="full" simplify="none">`): the first is used and this one,
# the second (or a later one), is ignored (DIAGNOSTICS-2.8). $attribute and
# $componentType (the element name) are part of the DoenetML language, so they
# stay in English.
attribute-written-twice = The attribute `{ $attribute }` is written more than once on this `<{ $componentType }>`. The first is used, and this one is ignored.

# A boolean where a number or a math is wanted, or a number or a math where a
# boolean is wanted (VALUES-1.4): DoenetML keeps them apart, so the
# value is a blank in its place. $source is what was written: a reference
# (`$b`, when $form is `reference`), a tag (`<isInteger>`, when $form is
# `tag`), a reference to a list (`$bl`, when $form is `list`), a literal
# (`1` where a boolean is wanted, or the word `true` or `false`, as written,
# as the `newValue` of an `<updateValue>` whose target is a number or a math,
# when $form is `literal`), or an expression (`x - x + 1`, when $form is
# `expression`). $place is `attribute` when it is written in an
# attribute (`<point x="$b">`), where no tag can be written, so a
# `<number convertBoolean>` is suggested outside it, named, and referred to,
# and `content` otherwise. $reason says which mix it is:
# - `booleanAsNumber`: a boolean in a `<math>`, a `<number>`, a list of
#   numbers or a math attribute; `<number convertBoolean>` is the one place a
#   boolean counts as 1 or 0.
# - `numberAsBoolean`: a number where true or false is wanted (a `<boolean>`,
#   `hide`); a comparison such as `!= 0` decides a boolean from a number.
# - `literalAsBoolean`: a literal number where true or false is wanted.
# - `comparedWithNumber`: a boolean compared with a number (`$b = 1`).
# - `numberComparedWithBoolean`: a number compared with the word `true` or
#   `false` (`$n = true`); $literal is that word.
# - `mathInputBoundToBoolean`, `booleanInputBoundToNumber`,
#   `booleanInputBoundToText`: an input bound with `bindValueTo`, or with a
#   reference written inside it, to a value of another type. The form
#   suggested is the input holding the reference (INTERACTION-1.1).
# - `textAsBoolean`: a text, or what stands in as one (a `<label>`), where
#   true or false is wanted; a comparison such as `= true` decides a boolean
#   from a text (VALUES-1.4).
# - `pointAsBoolean`: a point or a vector ($objectType, `point` or `vector`),
#   or a list of them, where true or false is wanted (`<boolean>$P</boolean>`,
#   VALUES-1.4). Each form ends with the same general suggestion, a
#   comparison with `=`, and gives no example; for a list, comparing whole
#   lists with `=` is valid (`$pl1 = $pl2`).
# - `standsInAs`: a component that stands in as a value only through what it
#   is read as (a `<line>` as a `<math>`, its equation) in a value tag that
#   doesn't take that (`<number>$line</number>`, REFERENCES-2.2). $sourceType is its
#   tag, $componentType the value tag's, $standsInAs the tags it is read as
#   (with $standsInAsCount their number), and $property a property of it
#   that gives what is meant (`slope`), or `none`. $form `shown` is for a
#   composite written in the value tag ($source, such as
#   `<conditionalContent>`) that shows such a component, a $sourceType.
# - `functionGivenNotValues`: a list given to a function (`$$f($cl)`, or an
#   `<evaluate>`'s `input`), whose items are the arguments (LISTS-1.7), holding
#   components that are not values a function takes, neither as themselves
#   nor through what they stand in as ($itemType, their tag, such as
#   `circle`, `content` for content such as `<p>`s, or `several` for an
#   item of several components, as a `<group>` of several or an iteration of
#   a `<repeat>` holding several, which no property or index after `$l[1]`
#   reaches into). The argument is a blank. $form is `list` for a list
#   given so, `one` for a reference that is an argument by itself to one
#   component that isn't a value (`$$f($c)` of a `<circle>`; `several` for
#   a `<group>` of several, which isn't spread, LISTS-1.7), and `shown`
#   for one to a `<conditionalContent>` or a chooser picking one, which can
#   show such a component, or several components together: a `<group>` of
#   several, or a case or option holding several (`$$f($cc)`, LISTS-1.7,
#   LISTS-2.4). For several, the message says to collect the maths with a
#   `<collect>` first.
# - `listInMath`: a list in a `<math>` outside brackets (`<math>$l +
#   1</math>`, a bare `<math>$l</math>`), as a reference ($form `reference`,
#   $source as written, `$l`) or a tag written there ($form `tag`, $source
#   the tag, `<sequence>`). A math is one value (LISTS-1.7); in brackets a list is
#   its items, and a function takes them as its arguments.
# - `mathInputBoundToList`: a plain `<mathInput>` bound to a list, which
#   holds one math; `<mathInput list>` holds a list.
# - `listInCoordinates`: a list as the coordinates of a `<point>` or
#   `<vector>` (`<point>$l</point>`, `coords="$l"`), outside brackets, with
#   $form and $source as for `listInMath`. The coordinates are one value (a
#   tuple); in brackets a list is its items (LISTS-2.9), and `xs` takes a list
#   (#2794).
# $valueKind is `math` when what is not true or false is a math (a `<math>`,
# or an expression holding one or a variable), else `number`.
# The words `true`, `false`, `convertBoolean`, `bindValueTo` and the tags are
# DoenetML, so they stay in English.
boolean-number-mix = { $reason ->
        [booleanAsNumber] { $form ->
            [tag] This `{ $source }` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write it inside a `<number convertBoolean>`.
            [literal] `{ $source }` is true or false, not a number, so it is a blank here. Write a number, such as `1` or `0`.
            [list] { $place ->
                [attribute] `{ $source }` holds values that are true or false, not numbers, so it is a blank here. To count one as 1 or 0, write it inside a `<number convertBoolean>` outside this attribute, such as `<number convertBoolean>{ $source }[1]</number>`, give that a name, and refer to it here.
               *[other] `{ $source }` holds values that are true or false, not numbers, so it is a blank here. To count one as 1 or 0, write it inside a `<number convertBoolean>`, such as `<number convertBoolean>{ $source }[1]</number>`.
            }
           *[other] { $place ->
                [attribute] `{ $source }` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write `<number convertBoolean>{ $source }</number>` outside this attribute, give it a name, and refer to it here.
               *[other] `{ $source }` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write `<number convertBoolean>{ $source }</number>`.
            }
        }
        [literalAsBoolean] `{ $source }` is a number, not true or false, so it is a blank here. Write `true` or `false`, or, to test a number, a comparison such as `$n != 0`.
        [comparedWithNumber] { $form ->
            [tag] This `{ $source }` is true or false, not a number, so comparing it with a number is a blank. Compare it with `true` or `false` instead, or, to count it as 1 or 0, write it inside a `<number convertBoolean>`.
           *[other] { $place ->
                [attribute] `{ $source }` is true or false, not a number, so comparing it with a number is a blank. To compare it with true or false, write `{ $source } = true`. To count it as 1 or 0, write `<number convertBoolean>{ $source }</number>` outside this attribute, give it a name, and refer to it here.
               *[other] `{ $source }` is true or false, not a number, so comparing it with a number is a blank. To compare it with true or false, write `{ $source } = true`. To count it as 1 or 0, write `<number convertBoolean>{ $source }</number>`.
            }
        }
        [numberComparedWithBoolean] { $form ->
            [tag] This `{ $source }` is { $valueKind ->
                [math] a math
               *[other] a number
            }, not true or false, so comparing it with `{ $literal }` is a blank. To test it, write a comparison, such as one with `!= 0`.
            [literal] `{ $source }` is a number, not true or false, so comparing it with `{ $literal }` is a blank. Write `true` or `false` instead.
           *[other] `{ $source }` is { $valueKind ->
                [math] a math
               *[other] a number
            }, not true or false, so comparing it with `{ $literal }` is a blank. To test it, write a comparison such as `{ $source } != 0`.
        }
        [mathInputBoundToBoolean] A `<mathInput>` can't edit `{ $source }`, which is true or false, not a number, so it is bound to a blank. To edit it, write `<booleanInput>{ $source }</booleanInput>`.
        [booleanInputBoundToNumber] A `<booleanInput>` can't edit `{ $source }`, which is { $valueKind ->
            [math] a math
           *[other] a number
        }, not true or false, so it is bound to a blank. To edit it, write `<mathInput>{ $source }</mathInput>`.
        [booleanInputBoundToText] A `<booleanInput>` can't edit `{ $source }`, which is a text, not true or false, so it is bound to a blank. To edit it, write `<textInput>{ $source }</textInput>`.
        [textAsBoolean] { $form ->
            [tag] This `{ $source }` is a text, not true or false, so it is a blank here. To test it, write a comparison, such as one with `= true`.
            [list] `{ $source }` holds texts, not values that are true or false, so it is a blank here. To test one, write a comparison such as `{ $source }[1] = true`.
           *[other] `{ $source }` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `{ $source } = true`.
        }
        [pointAsBoolean] { $form ->
            [tag] This `{ $source }` is { $objectType ->
                [vector] a vector
               *[other] a point
            }, not true or false, so it is a blank here. To test it, write a comparison, such as one with `=`.
            [list] `{ $source }` holds { $objectType ->
                [vector] vectors
               *[other] points
            }, not values that are true or false, so it is a blank here. To test it, write a comparison, such as one with `=`.
           *[other] `{ $source }` is { $objectType ->
                [vector] a vector
               *[other] a point
            }, not true or false, so it is a blank here. To test it, write a comparison, such as one with `=`.
        }
        [standsInAs] { $form ->
            [shown] { $standsInAsCount ->
                [one] This `<{ $sourceType }>`, shown by the `{ $source }`, is read only as a { $standsInAs }, which a `<{ $componentType }>` doesn't take, so it is a blank here.
               *[other] This `<{ $sourceType }>`, shown by the `{ $source }`, is read only as one of { $standsInAs }, none of which a `<{ $componentType }>` takes, so it is a blank here.
            } { $property ->
                [none] To show it, write the `{ $source }` outside the `<{ $componentType }>`.
               *[other] To use its { $property }, give the `{ $source }` a name and write that name followed by `.{ $property }`.
            }
            [tag] { $standsInAsCount ->
                [one] This `{ $source }` is read only as a { $standsInAs }, which a `<{ $componentType }>` doesn't take, so it is a blank here.
               *[other] This `{ $source }` is read only as one of { $standsInAs }, none of which a `<{ $componentType }>` takes, so it is a blank here.
            } { $property ->
                [none] To show it, write it outside the `<{ $componentType }>`.
               *[other] To use its { $property }, give it a name and write that name followed by `.{ $property }`.
            }
           *[other] { $standsInAsCount ->
                [one] `{ $source }` is a `<{ $sourceType }>`, which is read only as a { $standsInAs }, which a `<{ $componentType }>` doesn't take, so it is a blank here.
               *[other] `{ $source }` is a `<{ $sourceType }>`, which is read only as one of { $standsInAs }, none of which a `<{ $componentType }>` takes, so it is a blank here.
            } { $property ->
                [none] To show it, write it outside the `<{ $componentType }>`.
               *[other] To use its { $property }, write `{ $source }.{ $property }`.
            }
        }
        [listInMath] { $form ->
            [tag] This `{ $source }` is a list, several values, and a math is one value, so it is a blank here. To use its items, write it in brackets, as a tuple, or give its items to a function; to use one item, write it outside the `<math>`, give it a name, and write that name followed by `[1]`.
           *[other] `{ $source }` is a list, several values, and a math is one value, so it is a blank here. To use its items, write them in brackets, such as `({ $source })`, or give them to a function, such as `$$f({ $source })`; to use one item, write `{ $source }[1]`.
        }
        [listInCoordinates] { $form ->
            [tag] This `{ $source }` is a list, several values, and coordinates are one value, a tuple, so it is a blank here. To use its items as the coordinates, write it in brackets.
           *[other] `{ $source }` is a list, several values, and coordinates are one value, a tuple, so it is a blank here. To use its items as the coordinates, write them in brackets, such as `({ $source })`, or write `xs="{ $source }"`.
        }
        [mathInputBoundToList] A `<mathInput>` holds one math, and `{ $source }` is a list, so it is bound to a blank. To edit a list, write `<mathInput list>{ $source }</mathInput>`.
        [functionGivenNotValues] { $form ->
            [one] { $itemType ->
                [several] `{ $source }` holds several components, a container, not a value, so a function can't take it as an argument, and it is a blank here. To give a function the maths it holds, make them a list first, such as `<collect name="x" componentType="math" from="{ $source }"/>`, and give the function `$x`.
                [content] `{ $source }` is content, not a value, so a function can't take it as an argument, and it is a blank here. To give a function a value from it, write its property, as `{ $source }.` followed by the property's name.
               *[other] `{ $source }` is a `<{ $itemType }>`, which isn't a value, so a function can't take it as an argument, and it is a blank here. To give a function a value from it, write its property, as `{ $source }.` followed by the property's name.
            }
            [shown] { $itemType ->
                [several] `{ $source }` can show several components together, a container, not a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function the maths it shows, make them a list first, such as `<collect name="x" componentType="math" from="{ $source }"/>`, and give the function `$x`.
                [content] `{ $source }` can show content, which isn't a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function a value from it, write a property of what it shows, as `{ $source }.` followed by the property's name.
               *[other] `{ $source }` can show a `<{ $itemType }>`, which isn't a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function a value from it, write a property of what it shows, as `{ $source }.` followed by the property's name.
            }
           *[other] { $itemType ->
                [several] `{ $source }` holds an item of several components, which isn't a value, so a function can't take its items as arguments, and it is a blank here. To give a function a value an item holds, give it a name, such as `name="P"`, and write `{ $source }[1].P`.
                [content] `{ $source }` holds content, not values, so a function can't take its items as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `{ $source }[1].` followed by the property's name.
               *[other] `{ $source }` holds `<{ $itemType }>`s, which aren't values, so a function can't take them as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `{ $source }[1].` followed by the property's name.
            }
        }
       *[numberAsBoolean] { $form ->
            [tag] This `{ $source }` is { $valueKind ->
                [math] a math
               *[other] a number
            }, not true or false, so it is a blank here. To test it, write a comparison, such as one with `!= 0`.
            [list] `{ $source }` holds numbers, not values that are true or false, so it is a blank here. To test one, write a comparison such as `{ $source }[1] != 0`.
           *[other] `{ $source }` is { $valueKind ->
                [math] a math
               *[other] a number
            }, not true or false, so it is a blank here. To test it, write a comparison such as `{ $source } != 0`.
        }
    }

# Inside a `<number convertBoolean>` (also an `<award>`'s or `<choice>`'s
# `credit`), every boolean counts as 1 or 0 (VALUES-1.4), so a boolean
# compared with a number is compared as 1 or 0. That works, but is hard to
# read, so the message suggests a plain form that means the same. $reason is
# `boolean` for a boolean compared with a number that tests it is true
# (`$b = 1`, `$b != 0`; $source is the boolean as written, `$b`, or logic in
# parentheses, `($n > 1)`), `negated`
# for one that tests it is false (`$b = 0`, `$b != 1`), `other` for any
# other comparison of a boolean with a number (`$b > 0`, `$b = $n`), and
# `literal` for a number compared with the word `true` or `false`
# (`$n = true`; $source is the number as written, $literal the word, $count
# the 1 or 0 it counts as, and $rewritten the comparison with $count in place
# of the word, `$n = 1` or `$n != 1`). `true`, `false`, `not`,
# `convertBoolean` and the references are DoenetML, so they stay in English.
counted-boolean-compared-with-number = { $reason ->
        [literal] Here `{ $literal }` counts as { $count }, so this compares `{ $source }` with { $count }. To say so, write `{ $rewritten }`, or, to test a number, a comparison such as `{ $source } != 0`.
        [negated] Here `{ $source }` counts as 1 when true and 0 when false, so comparing it with a number works, but is hard to read. To test that it is false, write `not { $source }` or `{ $source } = false`.
        [other] Here `{ $source }` counts as 1 when true and 0 when false, so comparing it with a number works, but is hard to read. To test it, compare it with `true` or `false` instead, such as `{ $source } = true`.
       *[boolean] Here `{ $source }` counts as 1 when true and 0 when false, so comparing it with a number works, but is hard to read. To test it, write `{ $source }` or `{ $source } = true`.
    }

# Ordering a text against a number with `<`, `>`, `<=` or `>=` (VALUES-1.4): it is
# never true, and nothing is converted. `=` between them compares the text with
# the number and is not warned of. $source is the text, as written (`$t`), and
# $operator the ordering written. When $isSectionNumber is `true`, $source is
# a section's `sectionNumber` (a text, such as `2.1`), and $sectionOf the
# section (`$s`), whose `ownNumber` is its position as a number (PROPERTIES-1.4).
# `sectionNumber` and `ownNumber` are DoenetML, so they stay in English.
text-ordered-against-number = { $isSectionNumber ->
        [true] `{ $source }` is a text, so ordering it against a number with `{ $operator }` is never true. To compare the section's own position as a number, write `{ $sectionOf }.ownNumber`.
       *[other] `{ $source }` is a text, so ordering it against a number with `{ $operator }` is never true.
    }

# An info, not a warning: a list written as text (`<mathList>`, a list
# attribute, the text of a `<sum>` or `<sort>`) whose brackets don't balance
# (#2492). That is valid DoenetML, often meant (`a) apple, b) banana`), so the
# message only explains how the list was read. Brackets keep what is inside
# them in one entry only when they all balance, so here none of them do: a
# comma or space inside them separates entries like any other.
# $componentType is an element name, part of the DoenetML language, so it
# stays in English.
list-brackets-unmatched = The brackets in the list of `<{ $componentType }>` don't all match, so they are ignored: the commas or spaces inside them separate entries like any others. To keep one inside an entry, balance the brackets, or, in a list written between tags, write its entries as children.

# A hint, not an error (LISTS-1.8): a `<list>` with no `type`,
# written as text alone, is a list of maths, and its pieces here are all runs
# of letters, at least one of several letters ($piece, such as `red`), which
# math reads as a product of one-letter variables (r·e·d). Text was probably
# meant. Where the list sits never changes its type. `type="text"` and the
# tag stay in English.
list-math-pieces-read-as-products = This `<list>` is a list of maths, so `{ $piece }` is read as a product of variables, one per letter. For a list of words, write `<list type="text">`.

# A math written with a comma outside brackets (`1, 2`): a math is one value
# (LISTS-1.7), so it can't hold several. Commas inside brackets (a tuple, an
# interval, a set) are fine. $where says where the math is written:
# - `list`: a `<math>` as a child of a list of maths or numbers ($component,
#   the list's tag as written: `list`, `mathList`, `numberList`, …), where
#   each `<math>` is one entry, so the items belong in the list itself, whose
#   text is split at its commas;
# - `math`: a `<math>` anywhere else; several values are a `<list>`;
# - `number`: what is written in a `<number>` or `<integer>` ($component),
#   one number; several numbers are a `<list>` written in its place (a
#   `<number>` can't hold a list), with `type="number"` for a list of
#   numbers. When $thousands is `yes`, the content may be one number written
#   with a thousands separator (`1,000`), and $plain is it without the
#   commas (`1000`);
# - `attribute`: the attribute $attribute of the tag $component, which holds
#   one math; $fix is `listInput` (a `prefill` of a `<mathInput>`: a
#   `<mathInput list>` takes a list), `and` (`assumptions`: several are
#   joined with `and`; $joined is the assumptions written, joined with
#   `and`, when $hasItems is `yes`) or `brackets` (one value such as a tuple,
#   also the `coords` of a `<point>`);
# - `content`: what is written in the tag $component, which holds one value;
#   $fix is `listInput` (a `<mathInput>`), `brackets` (an object: a
#   `<point>`, `<vector>` or `<interval>`, whose coordinates or endpoints go
#   in brackets) or `list`.
# $items is the math's content as written (`1, 2`, `$a, 2`), given when
# $hasItems is `yes`. The tags, attributes, $items, $plain and $joined are
# DoenetML, which stays in English.
list-math-child-with-commas = { $where ->
        [list] A `<math>` is one value, and each `<math>` in a `<{ $component }>` is one entry, so it can't hold several values separated by commas. Write the items in the `<{ $component }>` itself{ $hasItems ->
            [yes] , as `<{ $component }>{ $items }</{ $component }>`
           *[other] {""}
        }.
        [attribute] `{ $attribute }` on a `<{ $component }>` is one value, so it can't hold several values separated by commas{ $hasItems ->
            [yes] {" "}(`{ $attribute }="{ $items }"`)
           *[other] {""}
        }. { $fix ->
            [listInput] For an input that takes a list, write `<{ $component } list>`.
            [and] To give several, join them with `and`{ $hasItems ->
                [yes] , as `{ $attribute }="{ $joined }"`
               *[other] , as `x > 0 and y > 0`
            }.
           *[other] Write one value, or put a tuple in brackets, as `(1, 2)`.
        }
        [content] A `<{ $component }>` holds one value, so what is written in it can't be several values separated by commas{ $hasItems ->
            [yes] {" "}(`{ $items }`)
           *[other] {""}
        }. { $fix ->
            [listInput] For an input that takes a list, write `<{ $component } list>`.
            [brackets] Write one value, or put a tuple in brackets, as `(1, 2)`.
           *[other] For several values, write a `<list>`{ $hasItems ->
                [yes] , as `<list>{ $items }</list>`
               *[other] {""}
            }; for one value such as a tuple, put it in brackets.
        }
        [number] A `<{ $component }>` is one number, so it can't hold several values separated by commas{ $hasItems ->
            [yes] {" "}(`{ $items }`)
           *[other] {""}
        }. { $thousands ->
            [yes] For the number { $plain }, write it without the comma, as `<{ $component }>{ $plain }</{ $component }>`. For several numbers, write a `<list>` in place of the `<{ $component }>`, as `<list>{ $items }</list>`, or `<list type="number">{ $items }</list>`.
           *[other] For several numbers, write a `<list>` in place of the `<{ $component }>`{ $hasItems ->
                [yes] , as `<list>{ $items }</list>`, or `<list type="number">{ $items }</list>`
               *[other] , with `type="number"` for a list of numbers
            }.
        }
       *[math] A `<math>` is one value, so it can't hold several values separated by commas. For several values, write a `<list>`{ $hasItems ->
            [yes] , as `<list>{ $items }</list>`
           *[other] {""}
        }; for one value such as a tuple, put it in brackets.
    }

# A `<list>`'s `type` names no type of list: an error here (LISTS-2.8; #3072 asks
# about other attributes' values). The `type` is ignored and the list's type is decided from
# what it holds, as if no `type` were written. $type is what the author wrote,
# and $allowed the keywords a list's type may be (the value types and
# `content`), each already in double quotes and joined; the tag of an object
# is a type too. $suggestion is `number` for `integer` (integers, numbers and
# maths are one type), `content` for the tag of content (`p`, `section`: all
# content is one type), and `none` otherwise. The types and tags are
# DoenetML, which stays in English. $component is `select` for a `<select>`
# whose `type` names no type of what it selects from its text (one of
# $allowed, which are then not quoted), whose values are read as maths;
# else `list`.
list-type-unknown =
    { $component ->
        [select] `type="{ $type }"` names no type: a `<select>`'s `type` is one of { $allowed }. It is ignored, and the values are read as maths.
       *[list] `type="{ $type }"` names no type of list: a `<list>`'s `type` is one of { $allowed }, or the tag of an object, such as `point` or `atom`.{ $suggestion ->
            [number] {" "}Write `type="number"`: integers, numbers and maths are one type.
            [content] {" "}Write `type="content"`: all content is one type.
           *[none] {""}
        } It is ignored, and the list's type is decided from what it holds.
    }

# A hint, not an error (LISTS-1.8): a `<list>` with no `type`, written
# as text alone, is a list of maths, and its pieces here are all tuples
# ($piece, such as `(1, 2)`); in a `<graph>`, a list of maths draws nothing.
# Where the list sits never changes its type. `type="point"` and the tags
# stay in English.
list-math-tuples-in-graph = This `<list>` in a `<graph>` is a list of maths, so its tuples, such as `{ $piece }`, are not drawn. To draw them as points, write `<list type="point">`.

# An input ($input, the tag as written: `mathInput`, `slider`, `choiceInput`,
# …) written as a child of a tag that doesn't show its children ($tag, as
# written: `list`, a typed list such as `mathList`, `sort`, `shuffle`, a list
# operator such as `tally`, `math`, `text`, `point`, a `row` of a `matrix`,
# or a `mathInput` or `matrixInput`, which reads its children as its value,
# …); or of a `<label>`, `<title>` or `<shortDescription>` ($reason is
# `names`), which names something in a few words, so an input in it has no
# meaning; or of a `<ref>` ($reason is `link`), whose children are the text
# of its link, clicked as a whole, so an input there can't be used; or of a
# `<choice>` of an inline `<choiceInput>` or inline `<answer>` ($reason is
# `choice`), shown as text in its menu, so it can't show an input ($reason
# is `notShown` otherwise); at any depth, also in a `<group>`, an
# iteration, an option, a case or a `<p>` there, and $tag is the nearest
# such tag (in a `<list>`, `<sort>` or `<shuffle>`, only an input written
# as an item, or as the one component of a wrapper there, LISTS-2.4). An input
# is a thing shown where it is written, not a value; a reference to it (`$x`)
# is its value (REFERENCES-1.3, REFERENCES-1.11). The message suggests writing the input outside
# the tag with a name and putting the reference in it. When $copied is
# `yes`, the input isn't written there but pasted by a `copy` ($copyTag, the
# tag of the copy as written, such as `group` for `<group copy="$g"/>`;
# $copyAttribute, `copy` or `copyWithState`, as written),
# whose source holds it: a copy is its source's DoenetML pasted in place, so
# the input is a new one written there (COPIES-1.1); the message then suggests a
# reference to the input in place of the copy. When $copied is `choices`,
# the input is in a `<choice>` of the source of an inline `<choiceInput>` or
# `<answer>` made with `copy` or `extend` ($copyTag and $copyAttribute, as
# written, `extend` among them), whose source shows its choices as a list:
# the copy shows them as text in its menu, where the input can't be shown.
# The tags, $copyAttribute and `$x` are DoenetML, which stays in English.
input-written-where-not-shown = { $copied ->
        [choices] This `<{ $copyTag } { $copyAttribute }>` is inline, a menu showing each choice as text, but a choice it { $copyAttribute ->
            [extend] shows
           *[other] pastes
        } from its source holds a `<{ $input }>`, an input, which can't be shown there. Make it from a source whose choices hold no input, or show it as a list of choices, not inline.
       *[other] { $copied ->
            [yes] This `<{ $copyTag } { $copyAttribute }>` pastes its source's `<{ $input }>` here as a new input, which is shown where it is written, but the `<{ $tag }>` it is in
           *[other] This `<{ $input }>` is an input, which is shown where it is written, but the `<{ $tag }>` it is written in
        } { $reason ->
            [names] names something in a few words, so an input in it has no meaning
            [link] is the text of a link, clicked as a whole, so an input in it can't be used
            [choice] is a choice of an inline `<choiceInput>`, shown as text in its menu, so it can't show an input
           *[other] doesn't show its children
        }. { $copied ->
            [yes] To use the input's value there, put a reference to the input, such as `$x` for a `<{ $input } name="x"/>`, in place of the copy.
           *[other] Write the `<{ $input }>` outside the `<{ $tag }>` with a name, such as `<{ $input } name="x"/>`, and put `$x`, its value, in the `<{ $tag }>`.
        }
    }

# An info (LISTS-2.9): a list in brackets in a `<math>` is its items written
# there, and the list ($reference, the reference as written, such as `$l`,
# given when $hasReference is `yes`) has no items now, so `($l)`, `[$l]` or
# `⟨$l⟩` holds nothing. There is no empty tuple, array or vector, so that is
# the blank `＿`. Braces give the empty set instead. The list's count can
# change, so it is an info, gone once the list has items. $reference and the
# braces are DoenetML, which stays in English.
list-in-brackets-empty = { $hasReference ->
        [yes] `{ $reference }`
       *[other] This list
    } has no items, so the brackets around it hold nothing, which is a blank: there is no empty tuple, array or vector. Braces around a list give the empty set when it has no items{ $hasReference ->
        [yes] , as `{"{"}{ $reference }{"}"}`
       *[other] {""}
    }.

# A warning (VALUES-1.2, #2722): a `<math>` is written as an interval, with
# brackets of two kinds around it (`[1, 2, 7)`, `(1, 2, 7]`), but holds
# $count values, more than an interval's two endpoints, so it can't be read
# as math and is the blank `＿`. A list in the brackets counts as its items
# (`[$l, 7)` of a list of two is `[1, 2, 7)`), so $count can change, and the
# warning goes once there are two. The examples are DoenetML, which stays in
# English.
interval-endpoints-too-many = This math is written as an interval with { $count } endpoints, so it is a blank: an interval has two, as `[1, 7)` does. For a tuple or an array of the values, put them in brackets of one kind, as in `(1, 2, 7)` or `[1, 2, 7]`.

# An info (#2713 item 7): a list of texts shows its entries separated by
# commas, so an entry whose text holds a comma ($entry, the entry's text, such
# as `red, green`) reads as several when the list is shown: `red, green` and
# `blue` show as `red, green, blue`. Each entry is still one text. A separator
# for such lists is to be chosen later, so for now it is an info, and it goes
# away once no entry holds a comma. $component is the tag the list was written
# as (`list`, `textList`, `sort`), which is DoenetML and stays in English, or
# `none` for a list a property makes (`$ci.choiceTexts`), which has no tag the
# author wrote.
list-text-entry-holds-comma = The entry `{ $entry }` of { $component ->
        [none] this list
       *[other] this `<{ $component }>`
    } holds a comma, and a list shows its entries separated by commas, so where it is shown it reads as more than one entry. It is still one entry, which an index picks whole.

# An info (LISTS-1.7): a math is one value, so a `<mathInput>` refuses what
# the reader entered when it is a list, items separated by a comma outside
# brackets (`1, 2`), as invalid input. It is an info while that is what is
# entered. `<mathInput list>` takes a list; `<mathInput>` and `list` are
# DoenetML, which stays in English.
math-input-entered-list = What was entered in this `<mathInput>` is a list, items separated by a comma outside brackets, and a `<mathInput>` takes one value, so it is refused. To take a list, write `<mathInput list>`; for one value made of several, such as a point, the reader writes it in brackets, `(1, 2)`.

# An editor hint, not a run-time diagnostic: in a list separated by spaces
# (`<mathList>`, `<textList>` and the other list tags), a reference written
# with no space beside other text or another reference is part of the one
# entry they make together, so `2$a` is one entry and `2 $a` two (#2168,
# LISTS-1.6). The hint points at the entry so an author can see where the list was
# split. $entry is the entry as written and $componentType an element name;
# both are DoenetML, so they stay in English.
list-reference-joins-entry = `{ $entry }` is one entry of the `<{ $componentType }>`: a reference written with no space beside the text around it is part of the same entry. To make them separate entries, put a space between them.

# An `extend` is the same component again: it shares its source's content and
# state, so it can't change what the component makes or what its state can
# hold (#2404). Each message names the tag, what it makes, why an extend can't
# change it, and what to write instead. $componentType and $attribute are an
# element name and an attribute name, and $source is the reference the extend
# is of, as written (`$r`); all three are DoenetML, so they stay in English,
# as do `extend` and `copy`. A `<list>` ($componentType `list`, $attribute
# `type`) holds its source's entries, read and held as its source holds them,
# so `type` on its extend is an error whatever its value (REFERENCES-1.9,
# LISTS-2.8): the message suggests writing `type` on the source, when
# $sourceIsList is `yes` (`$source` names a `<list>` that is no extend
# itself), or a `copy`. An `<angle>` ($attribute `radians` or `degrees`) has
# its source's measure, and `inDegrees` says how that is shown.
extend-attribute-changes-content = { $componentType ->
        [angle] An `extend` of `{ $source }` has the measure of `{ $source }`, so it can't be given `{ $attribute }`. To choose whether the measure is shown in degrees, use `inDegrees`. To make an `<angle>` with a measure of its own, use `copy`.
        [list] An `extend` of `{ $source }` holds the same entries as `{ $source }`, read as `{ $source }` reads them, so it can't be given `{ $attribute }`. To read the entries as another type, { $sourceIsList ->
            [yes] write `{ $attribute }` on the `<list>` `{ $source }` names, or use `copy` to make a new `<list>`.
           *[other] use `copy` to make a new `<list>`.
        }
       *[other] A `<{ $componentType }>` makes its content from `{ $attribute }`. An `extend` shows the same content as `{ $source }`, so it can't change `{ $attribute }`. To show the content of `{ $source }` again, remove `{ $attribute }`. To make a new `<{ $componentType }>` with a different `{ $attribute }`, use `copy`.
    }

# $kind says what the children would be: the template of a repeat, the options
# of a select, the cases of a conditionalContent, the problems of a pretzel,
# more items of a `<sequence>`, `<sort>`, `<shuffle>` or `<collect>` (`items`:
# a `<list>` holding the reference and $written, the children as written, or
# `…`, is suggested, REFERENCES-1.9), or else the inputs the tag makes its content
# from. `value` and `object` are for
# children written inside an extend of a value (`<math>`, `<text>`, an input,
# an `<m>`) or an object (`<point>`, `<line>`, `<function>`), which is
# what it holds, so an extend of it can't be given more (REFERENCES-1.9). For a value,
# the message suggests a new tag holding the reference and the children, which
# gives the value meant; for an object, or an input (also a `<slider>`, a
# `<codeEditor>`, a `<subsetOfRealsInput>` or an `<orbitalDiagramInput>`),
# whose children say what it is bound to, a `copy`, which makes a new one.
# `logic` is a value whose children are one logical expression (a `<boolean>`): the children are
# joined to the reference with `and` or `or`, `and` in the example; children
# that go on from the reference (`= false`) are written right after it, with
# kind `value`. `test` is a tag that tests what its children are
# (`<isNumber>`, `<isBetween>`, `<matchesPattern>`), whose reference, true or
# false, is nothing it could test, so no form is suggested.
# $written is the children as written (`+1`), without a `<label>`,
# `<shortDescription>` or `<description>` the tag takes no such child for,
# or `…` where they hold a backtick; for `value`, it starts with a space
# where it would otherwise run into the reference (` x`, and in a list
# ` $b`, which next to the reference would be one entry with it). `presentation` is for an extend of a value or an object given only
# such children, a `<label>`, `<shortDescription>` or `<description>` its tag
# doesn't take (a `<number>` takes no `<label>`, a `<point>` no
# `<shortDescription>`): $children lists them, already joined (`<label>`, or
# several, such as `<label>`, `<description>`), with $childCount their
# number. A tag that takes one (a `<point>`'s `<label>`) may be given it on an
# extend. `and` and `or` are DoenetML, so they stay in English.
extend-children-change-content =
    { $kind ->
        [presentation] { $childCount ->
            [one] A `<{ $componentType }>` takes no { $children }, and an `extend` of `{ $source }` is the same `<{ $componentType }>`, so it can't be given one. To show `{ $source }` again, remove the { $children }.
           *[other] A `<{ $componentType }>` takes none of { $children }, and an `extend` of `{ $source }` is the same `<{ $componentType }>`, so it can't be given them. To show `{ $source }` again, remove them.
        }
        [value] Children written inside an `extend` of a `<{ $componentType }>` would change what it holds, but an extend is the same `<{ $componentType }>` as `{ $source }`. To make a new `<{ $componentType }>` from `{ $source }` and more, write `<{ $componentType }>{ $source }{ $written }</{ $componentType }>`.
        [logic] Children written inside an `extend` of a `<{ $componentType }>` would change what it holds, but an extend is the same `<{ $componentType }>` as `{ $source }`. To make a new `<{ $componentType }>` from `{ $source }` and more, write a `<{ $componentType }>` joining them with `and` or `or`, such as `<{ $componentType }>{ $source } and { $written }</{ $componentType }>`.
        [test] An `extend` of `{ $source }` is the same `<{ $componentType }>`, so it takes no children.
        [object] Children written inside an `extend` of a `<{ $componentType }>` would change what it is, but an extend is the same `<{ $componentType }>` as `{ $source }`. To make a new `<{ $componentType }>` starting from `{ $source }`, use `copy`: `<{ $componentType } copy="{ $source }">{ $written }</{ $componentType }>`.
        [template] Children written inside an `extend` of a `<{ $componentType }>` would be a new template, but an extend shows the same content as `{ $source }`. To repeat a different template, use `copy`.
        [options] Children written inside an `extend` of a `<{ $componentType }>` would be new options, but an extend shows the same choice as `{ $source }`. To choose from more options, use `copy`.
        [cases] Children written inside an `extend` of a `<{ $componentType }>` would be new cases, but an extend shows the same content as `{ $source }`. To choose from other cases, use `copy`.
        [problems] Children written inside an `extend` of a `<{ $componentType }>` would be new problems, but an extend shows the same problems as `{ $source }`, arranged the same way. To arrange more problems, use `copy`.
        [items] Children written inside an `extend` of a `<{ $componentType }>` would be more items, but a `<{ $componentType }>` makes its items itself, and an extend shows the same items as `{ $source }`. To make a list of its items and more, write `<list>{ $source } { $written }</list>`.
       *[other] Children written inside an `extend` of a `<{ $componentType }>` would be new inputs to what it makes, but an extend shows the same content as `{ $source }`. To make a `<{ $componentType }>` from different children, use `copy`.
    }

extend-choice-input-choices = Choices written inside an `extend` of a `<choiceInput>` would be new choices, but an extend shares its selection with `{ $source }`, which has no such choice. To offer more choices, use `copy`.

extend-choice-input-shuffle-order = An `extend` of a `<choiceInput>` shares its selection with `{ $source }`, which counts the choices in the order `{ $source }` shows them, so it can't change `shuffleOrder`. To show the choices in a different order, use `copy`.

# An `extend` of an `<answer>` shares its responses, credit and attempts
# with its source ($source, the reference as written), so it can't change an
# attribute that decides them ($attribute, its name as the `<answer>` declares
# it, whatever case it is written in) (REFERENCES-1.9).
extend-answer-grading-attribute = An `extend` of an `<answer>` shares its responses and credit with `{ $source }`, which grades them, so it can't change `{ $attribute }`. To grade with a different `{ $attribute }`, use `copy`.

# Inputs, awards or responses written inside an `extend` of an `<answer>`,
# which shares its responses and credit with its source ($source, the
# reference as written) (REFERENCES-1.9). A label or description may be written.
extend-answer-children = What is written inside an `extend` of an `<answer>` would be new inputs, awards or responses, but an extend shares its responses and credit with `{ $source }`. To make an answer that grades more, use `copy`. An extend may be given a `<label>`.

extend-module-attribute = A `<module>` makes its content from its attributes. An `extend` shows the same content as `{ $source }`, so it can't change `{ $attribute }`. To make the module with a different `{ $attribute }`, use `copy`.

# $componentType is `case`, `else` or `option`, and $parentType the tag it is
# part of: `conditionalContent` or `select`.
extend-part-of-choosing-tag = `<{ $componentType }>` is part of a `<{ $parentType }>`, and means something only there, so it can't be extended.

# An `extend` or `copyWithState` ($how) of an `<award>` or a `<choice>`
# ($componentType), which can only be copied (ANSWERS-2.2). Its state records the last
# submission of the `<answer>` or `<choiceInput>` ($parentType) holding it, so
# neither sharing that record nor starting from another one means anything.
# $source is the reference as written, as `$aw`.
extend-award-or-choice = `<{ $componentType }>` records the submissions of the `<{ $parentType }>` holding it, so it can't be made with `{ $how }`. Use `copy` to write it again here: `<{ $componentType } copy="{ $source }"/>`.

## A reference written as a different tag

# An `extend` or `copy` written as a different tag than what it is of (REFERENCES-2.2):
# `<math extend="$t"/>` asks for a math made from `$t`. That is allowed only
# between related types, such as math, number, text and boolean, or point,
# vector and coords. $mix says which form the message suggests:
# `booleanAsNumber` for a boolean made a number or a math, `numberAsBoolean`
# for a number or a math made a boolean (VALUES-1.4), and
# `textAsBoolean` for a text, or what stands in as one (a `<label>`, a
# `<textInput>`), made a boolean (VALUES-1.4): `<number convertBoolean>` is the one
# place a boolean is read as 1 or 0, and a comparison decides a boolean from a
# number or a text. `standsInAs` is for a component made into a type it
# doesn't stand in as (REFERENCES-2.2): $standsInAs lists the tags it does stand in as
# (`<math>`, or several, such as `<math>`, `<text>`, with $standsInAsCount
# their number), and $property is a property of it that gives what is meant
# (`slope` of a `<line>` for a `<number>`), or `none` where it has none, and
# the message then suggests nothing. `inContent` is
# for a container (a `<label>`, a `<p>`) made from a value or an object,
# which it can hold instead. `notAMeasure` is for an `<angle>` made from
# what is no value, so no measure of an angle: a `<point>`, a `<vector>`, a
# `<matrix>`, a `<line>`. Any other value of $mix is any other pair.
# $componentType is the tag the extend or copy is written as, $sourceType the
# type of what it is made from, and $source the reference, as written (`$t`);
# all three are DoenetML, so they stay in English, as do `extend`, `copy`,
# `bindValueTo`, `prefill`, `.text`, `true` and the property. A
# `<variantControl>` shows nothing, so writing the reference by itself is no
# advice for one; it is told why instead. $groupFrom is set for a `<group>`
# made from what a group can't be made from: `collection` for a collection
# (REFERENCES-2.2), a list, a `<repeat>`, a `<collect>`, a `<select>` of several and so
# on, which is many things and keeps its kind; `one` for one component that
# isn't a composite, such as a `<math>`, an input, a `<point>` or a `<p>`,
# which keeps its kind too; `onePick` for a chooser or sampler that picks
# one value of a type the DoenetML decides, $chooser, such as a
# `<selectFromSequence>` that picks one `<number>`, which stands for that one
# component. A property or an entry of a list counts as the
# component it gives: `$m.value` and `$ml[1]` as a `<math>`, a property of
# several values (`$P.xs`) as a `<mathList>`. The message names the two forms that work, a
# group holding it, and the same component again, written with $how
# (`extend`, `copy` or `copyWithState`, as the author wrote it).
type-change-unrelated =
    { $mix ->
        [booleanAsNumber] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`: true or false is not a number. To count it as 1 or 0, write `<number convertBoolean>{ $source }</number>`.
        [numberAsBoolean] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`: a number is not true or false. To test it, write a comparison such as `<boolean>{ $source } != 0</boolean>`.
        [textAsBoolean] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`: a text is not true or false. To test it, write a comparison such as `<boolean>{ $source } = true</boolean>`.
        [standsInAs] { $property ->
            [none] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`: { $standsInAsCount ->
                [one] a `<{ $sourceType }>` is read only as a { $standsInAs }, not as anything that could be made from one.
               *[other] a `<{ $sourceType }>` is read only as one of { $standsInAs }, not as anything that could be made from them.
            }
           *[other] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`: { $standsInAsCount ->
                [one] a `<{ $sourceType }>` is read only as a { $standsInAs }, not as anything that could be made from one.
               *[other] a `<{ $sourceType }>` is read only as one of { $standsInAs }, not as anything that could be made from them.
            } To use its { $property }, write `<{ $componentType }>{ $source }.{ $property }</{ $componentType }>`.
        }
        [inContent] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`. To show it in a `<{ $componentType }>`, write `<{ $componentType }>{ $source }</{ $componentType }>`.
        [notAMeasure] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`: an angle is made only from its measure, a math, a number or a text. To show it as it is, write `{ $source }`.
       *[other] { $groupFrom ->
            [collection] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: a `<{ $sourceType }>` holds many things, and keeps its kind when a tag is made from it. To put it in a group, write `<group>{ $source }</group>`, with anything else the group holds beside it. To show the same `<{ $sourceType }>` again, write `<{ $sourceType } { $how }="{ $source }"/>`.
            [one] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: a `<{ $sourceType }>` is one component, not a group, and keeps its kind when a tag is made from it. To put it in a group, write `<group>{ $source }</group>`, with anything else the group holds beside it. To show the same `<{ $sourceType }>` again, write `<{ $sourceType } { $how }="{ $source }"/>`.
            [onePick] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $chooser }>` that picks one `<{ $sourceType }>`: it stands for that one component, which is not a group. To put it in a group, write `<group>{ $source }</group>`, with anything else the group holds beside it. To show the same `<{ $sourceType }>` again, write `<{ $sourceType } { $how }="{ $source }"/>`.
           *[other] { $sourceType ->
                [variantControl] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`. A `<variantControl>` shows nothing, and nothing can be read from it.
               *[other] A `<{ $componentType }>` can't be made from `{ $source }`, which gives a `<{ $sourceType }>`. To show it as it is, write `{ $source }`.
            }
        }
    }

# $hasPrefill is "true" when the input has a `prefill` attribute. The form
# suggested to edit the value is the input holding the reference, which shows
# and writes to it as `bindValueTo` does (INTERACTION-1.1); a `<choiceInput>`,
# whose children are its choices, is bound with `bindValueTo`. $mix is
# `none`, or, when the input's value would be a type mix with the source's
# (VALUES-1.4: a `<booleanInput>` of a number or a text, a `<mathInput>` of a
# boolean), that mix, as for `type-change-unrelated`; the input that edits
# the source, $fittingInput, is named instead.
type-change-input-from-value =
    { $mix ->
        [booleanAsNumber] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value, and true or false is not a number. To edit `{ $source }`, write `<{ $fittingInput }>{ $source }</{ $fittingInput }>`.
        [numberAsBoolean] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value, and a number is not true or false. To edit `{ $source }`, write `<{ $fittingInput }>{ $source }</{ $fittingInput }>`.
        [textAsBoolean] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value, and a text is not true or false. To edit `{ $source }`, write `<{ $fittingInput }>{ $source }</{ $fittingInput }>`.
       *[none] { $hasPrefill ->
            [true] { $componentType ->
                [choiceInput] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value. To edit `{ $source }`, write `<{ $componentType } bindValueTo="{ $source }"/>`. To start from its value, write `<{ $componentType } prefill="{ $source }"/>`.
               *[other] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value. To edit `{ $source }`, write `<{ $componentType }>{ $source }</{ $componentType }>`. To start from its value, write `<{ $componentType } prefill="{ $source }"/>`.
            }
           *[other] { $componentType ->
                [choiceInput] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value. To edit `{ $source }`, write `<{ $componentType } bindValueTo="{ $source }"/>`.
               *[other] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>`: an input isn't the same thing as its value. To edit `{ $source }`, write `<{ $componentType }>{ $source }</{ $componentType }>`.
            }
        }
    }

type-change-from-container = A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>` holding other content. To use its text, write `{ $source }.text`.

# A tag written with `extend` or `copy` always makes one component (REFERENCES-2.2), so
# it can be made from a composite only when the DoenetML guarantees that the
# composite always holds exactly one component. $reason says why it may not:
# `numToSelect` for a `<select>` or another selector
# whose $attribute (`numToSelect` or `numSamples`) is not written as 1;
# `anyNumber` for a composite such as a `<repeat>` or `<collect>`, which can
# hold any number; and `count` when it, or one $part of it (`case`,
# `option` or `iteration`), holds $count components, or (`entries`) it holds
# a list alone whose entries, written out, are $count. $sourceType is the tag
# of the composite the reason is about (with `entries`, of the list), which
# may be one $source holds, or the one `$source` indexes (an iteration of a
# `<repeat>`). $holdsNothing is
# "true" when $count is zero. $mayHoldFewer is "true" when $count is the most
# it may hold, as when a `<conditionalContent>` beside other components may
# show nothing. $indexSelectsOne is "true" when `$source[1]`
# names one component (with `entries`, the list's first entry), so the
# message suggests it; an entry has no name of its own. $itemsFit is "false"
# when no component it holds is of a type the tag can be made from (a
# `<text>` from a `<collect>` of `<p>`s), so the message suggests no index
# or name, which would be an error too. To keep several, the message
# suggests a `<list>` made from `$source`, since a list in a tag of one value
# is a mismatch (LISTS-1.7): its extend, or, for an `<intersection>`, whose
# type the load can't read, a `<list>` with the `type` of the tag holding
# `$source` (`type` on an extend is an error, REFERENCES-1.9); only a case, option or iteration, or a `<group>`
# ($sourceType `group`), whose components are content, not a list, is read
# as one value by the tag holding it. `numToSelect`, `<else>`
# and the tags are DoenetML and stay in English.
type-change-composite-not-one =
    { $itemsFit ->
        [false] A `<{ $componentType }>` can't be made from `{ $source }`: it can hold several components, and they aren't of a type a `<{ $componentType }>` can be made from, so an index into it wouldn't make one either. To show what it holds, write `{ $source }`.
       *[other] { $reason ->
                [numToSelect] { $indexSelectsOne ->
                    [true] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and a `<{ $sourceType }>` holds one only when its `{ $attribute }` is written as 1 or left out. To use its first pick, write `{ $source }[1]`. To keep all it picks, write `<list extend="{ $source }"/>`.
                   *[other] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and a `<{ $sourceType }>` holds one only when its `{ $attribute }` is written as 1 or left out. To keep all it holds, write `<list extend="{ $source }"/>`.
                }
                [anyNumber] { $indexSelectsOne ->
                    [true] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and { $sourceType ->
                        [intersection] an
                       *[other] a
                    } `<{ $sourceType }>` can hold any number. To use the first, write `{ $source }[1]`. { $sourceType ->
                        [intersection] To keep them all, write `<list type="{ $componentType }">{ $source }</list>`.
                       *[other] To keep them all, write `<list extend="{ $source }"/>`.
                    }
                   *[other] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and { $sourceType ->
                        [intersection] an
                       *[other] a
                    } `<{ $sourceType }>` can hold any number. { $sourceType ->
                        [intersection] To keep them all, write `<list type="{ $componentType }">{ $source }</list>`.
                       *[other] To keep them all, write `<list extend="{ $source }"/>`.
                    }
                }
               *[count] { $part ->
                    [case] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and a case of the `<{ $sourceType }>` { $mayHoldFewer ->
                        [true] may hold up to { $count }
                       *[other] holds { $holdsNothing ->
                            [true] nothing
                           *[other] { $count }
                        }
                    }. To read what it holds as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
                    [option] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and an option of the `<{ $sourceType }>` { $mayHoldFewer ->
                        [true] may hold up to { $count }
                       *[other] holds { $holdsNothing ->
                            [true] nothing
                           *[other] { $count }
                        }
                    }. To read what it holds as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
                    [iteration] A `<{ $componentType }>` can be made from `{ $source }` only when it always holds one component, and an iteration of the `<{ $sourceType }>` { $mayHoldFewer ->
                        [true] may hold up to { $count }
                       *[other] holds { $holdsNothing ->
                            [true] nothing
                           *[other] { $count }
                        }
                    }. To read what it holds as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
                    [entries] { $indexSelectsOne ->
                        [true] A `<{ $componentType }>` can be made from a `<{ $sourceType }>` only when it holds one component, and `{ $source }` { $mayHoldFewer ->
                            [true] may hold up to
                           *[other] holds
                        } { $count }. To use one of them, write `{ $source }[1]`. To keep them all, write `<list extend="{ $source }"/>`.
                       *[other] A `<{ $componentType }>` can be made from a `<{ $sourceType }>` only when it holds one component, and `{ $source }` { $mayHoldFewer ->
                            [true] may hold up to
                           *[other] holds
                        } { $count }. To use one of them, write an index after the name of the `<{ $sourceType }>`, such as `[1]`, giving it a name if it has none. To keep them all, write `<list extend="{ $source }"/>`.
                    }
                   *[other] { $holdsNothing ->
                        [true] A `<{ $componentType }>` can't be made from `{ $source }`, a `<{ $sourceType }>` that holds nothing.
                       *[other] { $indexSelectsOne ->
                            [true] A `<{ $componentType }>` can be made from a `<{ $sourceType }>` only when it holds one component, and `{ $source }` { $mayHoldFewer ->
                            [true] may hold up to
                           *[other] holds
                        } { $count }. To use one of them, write `{ $source }[1]` or name it. To keep them all, write `<list extend="{ $source }"/>`.
                           *[other] A `<{ $componentType }>` can be made from a `<{ $sourceType }>` only when it holds one component, and `{ $source }` { $mayHoldFewer ->
                            [true] may hold up to
                           *[other] holds
                        } { $count }. To use one of them, give it a name and refer to it by that name. { $sourceType ->
                            [group] To read them all as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
                           *[other] To keep them all, write `<list extend="{ $source }"/>`.
                        }
                        }
                    }
                }
            }
    }

# $componentType is a tag that makes its list of values itself from its
# attributes, such as `<sequence>` or `<sampleRandomNumbers>`. Written with
# `extend` or `copy`, it can be made only from one component of its own type,
# and `$source` isn't always one: it holds several, or another type, or it
# is a property or an entry of a list. $makes is `content` when
# $componentType is a tag that makes its content itself, such as `<repeat>`,
# `<select>` or `<collect>`, and `$source` is a property or an entry of a
# property or a list (`$s.value`, `$l[2]`), which is a value, never such a tag
# (#2546); otherwise it is `values`. With `content`, $sourceIs is `value` for
# such a value, and `other` for anything else that isn't the same tag: a
# component of another type (`$n`), or an iteration or pick (`$r[1]`) (COPIES-2.4). With either, $sourceIs is `branch` when `$source` is a
# `<conditionalContent>` or a `<select>` that picks one, or reaches through
# one or through the picks of a `<select>` (`$cc`, `$cc.r`, `$s[2].r`), so
# that it can name a different written tag, or none, as what is shown
# changes (REFERENCES-2.2);
# $branch is then `case` or `option`, and the message suggests a `<list>` made
# from `$source`, which reads what is shown (CHOICES-1.5). The tags and
# `$source` are DoenetML and stay in English.
type-change-own-type-only = { $makes ->
        [content] { $sourceIs ->
            [other] A `<{ $componentType }>` makes its content itself, so it can be made only from another `<{ $componentType }>`, and `{ $source }` isn't one. To show it as it is, write `{ $source }`.
            [branch] A `<{ $componentType }>` makes its content itself, so it can be made only from a reference that always names the same `<{ $componentType }>`, and `{ $source }` names what the { $branch ->
                [option] option picked
               *[case] case shown
            } holds, which would change with what is shown. To keep what is shown as a list, write `<list extend="{ $source }"/>`.
           *[value] A `<{ $componentType }>` makes its content itself, so it can be made only from another `<{ $componentType }>`, and `{ $source }` is a value. To show it as it is, write `{ $source }`.
        }
       *[values] { $sourceIs ->
            [branch] A `<{ $componentType }>` makes its values from its own attributes, so it can be made only from a reference that always names the same `<{ $componentType }>`, and `{ $source }` names what the { $branch ->
                [option] option picked
               *[case] case shown
            } holds, which would change with what is shown. To keep what is shown as a list, write `<list extend="{ $source }"/>`.
           *[other] A `<{ $componentType }>` makes its values from its own attributes, so it can be made only from another `<{ $componentType }>`, and `{ $source }` isn't always one. To show it as it is, write `{ $source }`.
        }
    }

# What `$source` holds can be of more than one type, $types, a list of tags
# already joined (`<math>`, `<number>`). $isList is "true" when
# $componentType is a list, such as `<mathList>`, which takes any number of
# components, all of one type. A name the cases of a `<conditionalContent>`
# (or the options of a `<select>`) declare with different tags is
# `reference-name-type-changes-with-branch` instead, on a tag as bare.
type-change-composite-types-differ =
    { $isList ->
        [true] A `<{ $componentType }>` can be made from `{ $source }` only when what it holds is all of one type, and it holds { $types }. To read them all as one list, write `<{ $componentType }>{ $source }</{ $componentType }>`.
       *[other] A `<{ $componentType }>` can be made from `{ $source }` only when what it holds is always of one type, and it can hold { $types }. To read what it holds as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
    }

# What `$source` holds is a reference whose type the DoenetML does not give:
# $what is `property` for a property, such as `$P.x`, and `reference` for
# any other, such as an index or the value of a repeat.
type-change-composite-type-unknown =
    { $what ->
        [property] A `<{ $componentType }>` can be made from `{ $source }` only when the type of what it holds is known from the DoenetML, and it holds a property, whose type isn't. To read what it holds as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
       *[other] A `<{ $componentType }>` can be made from `{ $source }` only when the type of what it holds is known from the DoenetML, and it holds a reference whose type isn't. To read what it holds as one value, write `<{ $componentType }>{ $source }</{ $componentType }>`.
    }

# The index of `$source` names nothing now, such as an iteration past the
# last one, so the tag $componentType is missing, and shown as a blank, until
# the index names something again.
type-change-index-names-nothing = `{ $source }` names nothing now, so this `<{ $componentType }>` is missing until it does.

# `$source` is a composite that holds nothing now, such as a
# `<conditionalContent>` with no case true and no `<else>`, or one whose
# active case holds nothing, so the tag $componentType is missing, and shown
# as a blank, until it holds one component again.
type-change-composite-holds-nothing = `{ $source }` holds nothing now, so this `<{ $componentType }>` is missing until it holds one component.

# `$source` is a property whose value is a list of values, each of the type
# it is, such as the selected values of a `<choiceInput>` (`$ci`), and it
# holds no value now ($holds is `none`) or $count values, two or more
# ($holds is `several`), so the tag $componentType, made from one of them,
# is missing, and shown as a blank, until it holds one (#2546).
type-change-property-not-one-value = { $holds ->
        [none] `{ $source }` holds no value now, so this `<{ $componentType }>` is missing until it holds one.
       *[several] `{ $source }` holds { $count } values now, so this `<{ $componentType }>` is missing until it holds one.
    }

# $value is the value of `$source` now. $valueCheck says what it would have
# to be: a tuple, such as (1, 2), for a point, vector or coords; a measure
# (`measure`), not a tuple, vector, list, matrix, interval or set, for an
# angle made from a math or a text (REFERENCES-2.2), or (`measureFromText`)
# for an angle made from a text that can't be read as math at all, such as
# LaTeX (`\frac{\pi}{2}`) in a text without `isLatex`, an attribute of the
# `<text>` that stays in English; or a number, for a
# number made from a text. `numberInContent` is for a `<number>` whose
# content holds a text that isn't a number (`<number>$t</number>`, REFERENCES-2.2):
# $source is then empty. `arrayInContent` is for a `<point>` or `<vector>`
# whose content (or `coords` or `displacement`) is an array in square
# brackets, `[5, 6]`, which isn't coordinates (#2737), or a set, `{5, 6}`,
# or an interval, `(5, 6]` (#2778), as $kind says (`array`, `set` or
# `interval`): $suggestion (when $hasSuggestion is `true`) is the same
# entries (an interval's endpoints) in parentheses, `(5, 6)`; an empty set,
# `{}`, has no entries to suggest, so $hasSuggestion is `false`. $source is
# empty.
# `arrayInList` is the same for an entry of a list of points or vectors,
# written in a list and not as a tag of its own (`[3,4]` in
# `<lineSegment endpoints="[3,4] (1,2)">` or in a `<pointList>`): the message
# is at the list, or at the attribute that holds it. `arrayInAttribute` is
# the same for a point or vector written as an attribute of another tag
# (`<ray endpoint="[3,4]">`): $source is the attribute's name, and the
# message is at the attribute.
type-change-value-not-convertible =
    { $valueCheck ->
        [arrayInList] An entry of this list, { $value }, is { $kind ->
            [set] a set
            [interval] an interval
           *[array] an array
        }, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses{ $hasSuggestion ->
            [true] , such as { $suggestion }.
           *[other] .
        }
        [arrayInAttribute] `{ $source }` reads { $value }, { $kind ->
            [set] a set
            [interval] an interval
           *[array] an array
        }, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses{ $hasSuggestion ->
            [true] , such as { $suggestion }.
           *[other] .
        }
        [arrayInContent] This `<{ $componentType }>` reads { $value }, { $kind ->
            [set] a set
            [interval] an interval
           *[array] an array
        }, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses{ $hasSuggestion ->
            [true] , such as { $suggestion }.
           *[other] .
        }
        [tuple] A `<{ $componentType }>` can't be made from `{ $source }` while its value, { $value }, isn't a tuple of coordinates, so it is missing until it is.
        [measure] A `<{ $componentType }>` can't be made from `{ $source }` while its value, { $value }, isn't the measure of an angle, so it is missing until it is.
        [measureFromText] A `<{ $componentType }>` can't be made from `{ $source }` while its text, “{ $value }”, can't be read as math, so it is missing until it can. If the text is LaTeX, write `isLatex` on it.
        [numberInContent] This `<{ $componentType }>` reads the text “{ $value }”, which isn't a number, so it is missing until it is.
       *[number] A `<{ $componentType }>` can't be made from `{ $source }` while its value, “{ $value }”, isn't a number, so it is missing until it is.
    }

## Children that do not match

# An attribute written with no value, such as `for=""` on a `<repeat>`, where
# the attribute needs one: it is not a true/false attribute, for which an
# empty value means true. $attribute is its name, as written, which is
# DoenetML and stays in English.
attribute-empty = The `{ $attribute }` attribute is empty, and it needs a value. Write one, as `{ $attribute }="…"`, or remove the attribute.

# An attribute read before anything else in the document (such as
# `numVariants` on a `<variantControl>`), written empty: `numVariants=""`. It
# is read as though it weren't written. $attribute is its name, DoenetML, which
# stays in English.
attribute-empty-ignored = The `{ $attribute }` attribute is empty, so it is read as not written. Write a value, or remove the attribute.

# An attribute that is true or false, or one of a few words, given a text by
# reference: `displayXAxis="$t"` on a `<graph>`. A text that is none of the
# words, `true` and `false` among them, is not used. $canChange is `true` when
# the text can change (it is from an input, for one), where this is an info
# shown at load whatever the text is then; otherwise it is a warning that the
# text is none of the words. $isEmpty is `true` when the text is empty or only
# spaces. $attribute is the attribute's name, $words lists the words it takes,
# each already in backticks, and $value is the text. The words, `true`, `false`
# and the example are DoenetML, which stays in English.
attribute-text-not-a-word = { $canChange ->
        [true] `{ $attribute }` is read from a text that can change. While that text is not { $words }, `{ $attribute }` is read as if it weren't written.
       *[other] `{ $attribute }` is read from { $isEmpty ->
            [true] an empty text
           *[other] the text `{ $value }`
        }, which is not { $words }, so `{ $attribute }` is read as if it weren't written.
    } To test a text for true or false, write a comparison such as `$t = true`.

# An attribute that needs a number, read before anything else in the
# document (such as `numVariants` on a `<variantControl>`), written as text
# that isn't one: `numVariants="abc"`. The attribute is ignored. $attribute
# is its name and $value what was written, both DoenetML, which stay in
# English.
attribute-not-a-number = The `{ $attribute }` attribute needs a number, and `{ $value }` isn't one, so the attribute is ignored. Write a number, or remove the attribute.

children-invalid-attribute-format = Invalid format for attribute { $attribute } of `<{ $componentType }>`.

# $children is the list of child types that did not match, already joined.
# With $rowOfTabular "true", the parent is a `<matrix>` and each child it
# didn't take is a `<row>` of a `<tabular>` that the matrix references, as
# one written in a `<setup>`; $rows are those references as written, already
# joined and quoted (`$r1`), and $numRows how many. A `<row>` is a tabular's row by where it is
# written. The tags and the example stay in English.
children-invalid = { $rowOfTabular ->
        [true] { $numRows ->
            [one] { $rows } is a `<row>` of a `<tabular>`, by where it is written, so this `<matrix>` leaves it out.
           *[other] { $rows } are `<row>`s of a `<tabular>`, by where they are written, so this `<matrix>` leaves them out.
        } To write a row of a matrix in a `<setup>`, write it in a `<matrix>` there, as `<matrix name="mx"><row>1 2</row></matrix>`, and use `$mx`.
       *[other] Invalid children for `<{ $componentType }>`: Found invalid children: { $children }
    }

# An `<li>` written directly in a `<list>` (LISTS-1.8). A `<list>`
# holds values, objects or content; the items of a bulleted or numbered list
# are written in a `<ul>` or `<ol>`. The `<li>` is left out. The
# tags stay in English.
list-item-in-list = An `<li>` isn't an item of a `<list>`, so it is left out. For a bulleted list, write `<ul>` in place of `<list>`, or `<ol>` for a numbered one.

# A `<list>` with no `type` decides its type from its items when the document
# loads (LISTS-1.8), but the type of one of them can't be read then,
# so the list is read as a list of maths (the fallback). $kind is
# `reference` when $item is a reference as written (`$r[1].inner[1].a`), or
# `component` when $item is a tag name (`collect`). `type`, `<list>` and
# `<list type="text">` stay in English.
list-item-type-unknown = The type of { $kind ->
        [component] the items of `<{ $item }>`
       *[reference] `{ $item }`
    } can't be read when the document loads, so this `<list>`, which has no `type`, is read as a list of maths. If its items are values, write `type` to say which, such as `<list type="text">`.

## Attributes that do nothing as written (DIAGNOSTICS-2.8)

# An attribute the tag has, written where the tag's mode doesn't read it
# (`mean` on `<sampleRandomNumbers type="uniform">`). $attribute and $mode are
# attribute names, $componentType a tag, and $value and the items of $values
# (an "or" list, each already in backticks) values of $mode: all DoenetML, so
# they stay in English. $written is `false` when $mode isn't written and
# $value is its default.
attribute-ignored-in-mode = The `{ $attribute }` attribute is ignored: a `<{ $componentType }>` reads it only when `{ $mode }` is { $values }, and here `{ $mode }` is `{ $value }`{ $written ->
        [false] {" "}(the default)
       *[other] {""}
    }.

## Sizes (`width`, `height`, #1788)

# A size the component can't read, so it is ignored and the component has its
# default size, or, on a tag made from another with `copy`, `copyWithState`
# or `extend` ($fallback is `source`), the size of what it is made from.
# $attribute is an attribute name and $value what the author wrote; $reason
# is `no-number` when it doesn't begin with a number, `unit` when $unit is not
# a unit a size takes, and `negative` for a size below zero. Attribute names
# and units stay in English.
component-size-unreadable = The `{ $attribute }` attribute is ignored, so { $fallback ->
        [source] the size of what it is made from
       *[default] the default
    } is used: { $reason ->
        [no-number] a size begins with a number, such as `300px` or `50%`, and it is `{ $value }`.
        [negative] a size can't be negative, and it is `{ $value }`.
       *[unit] `{ $unit }` isn't a unit of size. Write pixels (`px`), a percentage (`%`), or `in`, `cm`, `mm` or `pt`.
    }

# A size written in `em`, which DoenetML reads as a multiple of 100% of the
# space available, not, as in CSS, as a multiple of the font size. $percent is
# the percentage it is read as. Attribute names and units stay in English.
component-size-em-is-percentage = The `{ $attribute }` attribute is `{ $value }`, which is read as { $percent }% of the space available, not as a size relative to the font. Write `{ $percent }%` to say so.

# A percentage size past 100% (`150%`, `2em`): more than the space there is,
# so it is read as 100%. $attribute is an attribute name and $value what the
# author wrote; both stay in English.
component-size-past-all-the-space = The `{ $attribute }` attribute is `{ $value }`, more than all the space available, so it is read as `100%`.

# A percentage size that does nothing (`50%`): a height, which a page that
# grows to fit its content gives nothing to be a share of, or the width of a
# one-line input, whose line closes around it. It is ignored. $attribute is
# `width` or `height`, and $value what the author wrote; both stay in English.
component-size-percentage-does-nothing = { $attribute ->
    [height] The `height` attribute is `{ $value }`, a percentage, which does nothing: the page grows to fit what it holds, so there is nothing for the height to be a share of. It is ignored.
   *[other] The `{ $attribute }` attribute is `{ $value }`, a percentage, which does nothing on a one-line input: its line closes around the input, so there is nothing for the width to be a share of. It is ignored.
}

# A percentage size past 100% (`150%`, `2em`), more than the space there is,
# which can't be used: an error at the attribute, which is read as not
# written. $attribute is an attribute name and $value what the author wrote;
# both stay in English.
component-size-past-all-the-space-unusable = The `{ $attribute }` attribute is `{ $value }`, more than all the space available, which can't be used: it is read as not written.

# A percentage `height` on an expanded input (`50%`), which a page that grows to
# fit its content gives nothing to be a share of: an error at the attribute,
# which is read as not written. $attribute is `height` and $value what the
# author wrote; both stay in English.
component-size-percentage-height-unusable = The `{ $attribute }` attribute is `{ $value }`, a percentage, which can't be used: the page grows to fit what it holds, so there is nothing for the height to be a share of. It is read as not written.

## Falling back to a default

# The attribute had a default to fall back to, and the message names it: the
# component went on to behave as though the author had written that value, and
# an author not told which one goes looking for the difference in the wrong
# place.
attribute-value-invalid-using-default = Invalid value `{ $value }` for attribute `{ $attribute }`, using value `{ $default }`

# The same rejection where the attribute has no default to fall back to, so
# nothing stood in for the value and the component behaves as though the
# attribute had not been written. A separate message rather than the one above
# with a blank in it: "using value `null`" would describe a substitution that
# did not happen, and name a value no author could have typed. What follows is
# usually a second message from the component itself, saying what it did
# without the attribute.
attribute-value-invalid-ignoring = Invalid value `{ $value }` for attribute `{ $attribute }`, ignoring it

## Loading a DoenetML version

# $fallback is the version that will be used instead, or `none` when the
# embedding page named a standalone bundle of its own.
doenetml-version-not-found =
    { $fallback ->
        [none] DoenetML version { $version } not found.
       *[other] DoenetML version { $version } not found. Falling back to version { $fallback }
    }

## Reading the DoenetML

# The parser's own diagnostics: what the author sees before anything runs, and
# for a beginner usually the first Doenet message they ever read.
#
# The parser writes its English beside the code rather than rendering it from
# here, because `@doenet/parser` is inside the language-server bundle and a
# catalog there is dead weight on the editor's critical path
# (`packages/lsp/scripts/check-server-bundle.mjs` fails if one arrives). The
# two copies are held together by a test in that package, which parses a
# corpus and asserts every coded error renders to exactly what the parser
# wrote — so a message edited here without its counterpart fails there.
#
# $tag, $value, $attribute and their relatives quote the author's own source
# back at them and stay exactly as written. The `Invalid DoenetML: ` opening is
# repeated in each message instead of being a shared term: a term a locale
# forgets to define renders as its own name, and a prefix on fifteen messages
# is not worth that failure mode.

parse-invalid-doenetml = Invalid DoenetML: { $content }

parse-tag-missing-close-tag = Invalid DoenetML: The tag `{ $tag }` has no closing tag. Expected a self-closing tag or a `</{ $tagName }>` tag.

parse-tag-error = Invalid DoenetML: Error in tag `<{ $tagName }>`

parse-attribute-missing-value = Invalid DoenetML: Invalid attribute `{ $attribute }` appears to be missing a value.

parse-attribute-invalid = Invalid DoenetML: Invalid attribute `{ $attribute }`

parse-attribute-value-invalid = Invalid DoenetML: Invalid attribute value `{ $value }`

# $quote is the quote character that would balance the pair: `"` or `'`.
parse-attribute-value-quote-mismatch = Invalid DoenetML: Invalid attribute value `{ $value }`. The quote marks do not match. You appear to be missing a `{ $quote }`

parse-open-tag-name-missing = Invalid DoenetML: Found a tag without a tag name, e.g. `<`

parse-tag-not-closed = Invalid DoenetML: Tag `{ $tag }` was not closed (a `>` appears to be missing).

parse-self-closing-tag-name-missing = Invalid DoenetML: Found a tag without a tag name `<{ $content }>`

parse-self-closing-tag-not-closed = Invalid DoenetML: Tag `{ $tag }` was not closed (`/>` appears to be missing).

parse-tag-invalid-attributes = Invalid DoenetML: Tag `{ $tag }` is not valid. It may have incorrect attributes.

parse-close-tag-name-missing = Invalid DoenetML: Found a closing tag without a tag name, e.g. `</`

# $attribute is the attribute name and $value the unquoted token that followed
# it, shown reassembled the way the author should have written it.
parse-attribute-value-unquoted = Attribute values must be enclosed in quotes: `{ $attribute }="{ $value }"`

parse-close-tag-without-open-tag = Invalid DoenetML: Found closing tag `{ $tag }`, but no corresponding opening tag

parse-close-tag-mismatched = Invalid DoenetML: Mismatched closing tag. Expected `</{ $expected }>`. Found `{ $found }`

# The conversion's fall-through: the syntax tree held a node shape it has no
# case for. Reaching an author means the grammar and the conversion have gone
# out of step, which is a bug in Doenet rather than in their document — hence
# `parser-` rather than the `parse-` of every message above, which is about
# what the author wrote. They are still the one looking at it, so it is
# translated like any other error. $node is the node's own name and stays as
# it is.
parser-node-unconvertible = Could not convert node { $node } to Dast node.

## Reference indices

# Raised when an element sits in brackets immediately after a reference but the
# brackets cannot be read as an index. $name is the reference as the author wrote
# it, including its leading `$` — one for a reference and two for a
# function reference. $reason says why the brackets could not be read, as a key
# rather than a phrase, so the whole sentence is translatable rather than
# assembled from halves.
#
# `parens` and `parensFunction` are `$(x)[…]` and `$$(f)[…]`, which differ only
# in how many dollars the remedy shows — following the `$(…)` one for a function
# reference would turn it into an ordinary reference. `arguments`
# is `$$f(1)[…]`, where the argument list ran past the path. `unclosed` is the
# default because it states a fact rather than offering a remedy.
#
# There is deliberately no branch for an index on a function reference that is
# then called. `$$fs[<n/>](3)` picks which of the functions in `fs` to call and
# is taken like any other index on an open path.
#
# The `parens` branch is about `$(x)[…]`. The index does belong inside the
# parentheses, but an element written in there is not read as an index either —
# what is between `$(` and `)` is read as text — so the remedy is to name the
# element first and reference it inside the parentheses.
#
# The `arguments` branch is about `$$f(1)[…]`. Neither place around the
# arguments takes the index the author wrote: inside the parentheses it would
# become one more argument, and before them it would choose which function is
# called rather than part of what the call returns. So the message offers the
# one spelling that does work, which is to name the result and index that.

index-element-not-used-as-index =
    The element in brackets after `{ $name }` was not read as an index. { $reason ->
        [parens] `$(…)` ends a reference, so `[…]` written after it is ordinary text. Give the element a name and write the index inside the parentheses, as `$(x[$idx])`.
        [parensFunction] `$$(…)` ends a function reference, so `[…]` written after it is ordinary text. Give the element a name and write the index inside the parentheses, as `$$(f[$idx])`.
        [arguments] A function reference's arguments end it, so `[…]` written after them is ordinary text. An index written before the arguments would pick which function to call rather than part of what it returns; to index the result, give the result a name and index that.
       *[unclosed] Its `[` is never closed.
    }

## Names

# $reason says which rule the name broke, as a key rather than a phrase, so the
# whole sentence is translatable rather than assembled from two halves.
name-attribute-invalid =
    Invalid attribute name='{ $name }'. { $reason ->
        [characters] Names can contain only letters, numbers, underscores or hyphens.
       *[start] Names must start with a letter.
    }

component-name-invalid-start = Invalid component name "{ $name }". Names must start with a letter.

# $attribute is an attribute name an author wrote, beginning with `_`, which
# is kept for the attributes DoenetML sets itself.
attribute-name-invalid-start = Invalid attribute "{ $attribute }". Attribute names cannot start with an underscore.

# A `<repeat>` or `<repeatForSequence>` ($componentType) whose `valueName` and
# `indexName` are the same name, $name, so a reference to it finds both. The
# tag and attribute names stay in English.
repeat-value-name-is-index-name = `valueName` and `indexName` of `<{ $componentType }>` are both `{ $name }`. Give them different names.

## `<answer>` sugar

answer-video-watched-missing-video = Answer with type videoWatched must have a video attribute

answer-video-watched-video-not-reference = Answer with type videoWatched must have video attribute that is a reference

answer-name-not-single-text = Answer name attribute must have a single text child

## Referencing another document

# $attribute is the attribute the URI was written in (`copyFrom`, `extend`, …)
# and stays as written; $uri is the author's own value.

external-doenetml-recursion-limit = Unable to retrieve external DoenetML due to too many levels of recursion. Is there a circular reference?

external-doenetml-unavailable = Unable to retrieve DoenetML from { $attribute }="{ $uri }"

external-doenetml-type-mismatch = Invalid DoenetML retrieved from { $attribute }="{ $uri }": it did not match the component type "{ $componentType }"

## Deprecated syntax

# $from and $to are attribute names and $component a tag name; all three stay
# as written. $component is `none` for a rename that applies to every component
# accepting the attribute, where naming one would be wrong.
#
# The `[deprecation]` opening is a literal marker shared by all the messages
# in this group, not a word: leave it as it is.

deprecated-attribute-renamed =
    { $component ->
        [none] [deprecation] Attribute `{ $from }` is deprecated; use `{ $to }` instead.
       *[other] [deprecation] Attribute `{ $from }` on `<{ $component }>` is deprecated; use `{ $to }` instead.
    }

deprecated-attribute-renamed-conflict =
    { $component ->
        [none] [deprecation] Attribute `{ $from }` is deprecated and ignored because `{ $to }` is also specified.
       *[other] [deprecation] Attribute `{ $from }` on `<{ $component }>` is deprecated and ignored because `{ $to }` is also specified.
    }

deprecated-attribute-ignored = [deprecation] Attribute `{ $attribute }` on `<{ $component }>` is deprecated and ignored.

# An attribute replaced by a child element rather than by another attribute:
# $attribute and $component stay as written, and so does $child, which is the
# tag name of the child to write instead.

deprecated-attribute-to-child = [deprecation] Attribute `{ $attribute }` on `<{ $component }>` is deprecated; use a `<{ $child }>` child instead.

# One value of an attribute is deprecated while the attribute itself stays:
# $value is what the author wrote and $to what to write instead, with
# $attribute and $component naming where. All four stay as written.

deprecated-attribute-value-renamed = [deprecation] Value `{ $value }` of attribute `{ $attribute }` on `<{ $component }>` is deprecated; use `{ $to }` instead.

# `modifyIndirectly`, which any component accepted, is dropped. $component is
# the tag name it was written on and stays as written, as do `modifyIndirectly`,
# `fixed` and `disabled`, which are attribute names. "This value" is the value
# of that component, and "them" the other components that use it: `fixed` goes
# on those, not on the component the warning names.

deprecated-attribute-modify-indirectly = [deprecation] Attribute `modifyIndirectly` on `<{ $component }>` is deprecated and ignored. To keep the components that use this value from changing it, add `fixed` to them. To keep users from changing an input, use `disabled`.

# A typed list tag ($tag: `mathList`, `pointList`, …) is rewritten to a
# `<list>`. $type is the value of the `type` attribute written instead
# (`math`, `point`, …); `list` and `type` stay as written. When $extend is
# `true`, the tag has `extend`, and the `<list>` written instead takes its
# source's type, so it has no `type`; $source is the extend's target as
# written (`$g`), for the `<list>` to write to make a list from something
# that isn't a list.

deprecated-typed-list-tag =
    { $extend ->
        [true] [deprecation] `<{ $tag }>` is deprecated; use `<list>` instead, which takes its type from the list it extends. To make a list from something that isn't a list, write `<list type="{ $type }">{ $source }</list>`.
       *[other] [deprecation] `<{ $tag }>` is deprecated; use `<list type="{ $type }">` instead.
    }

# An operator over its items (`<sum>`, `<mean>`, `<min>`, …) with none
# written: a `<sum/>` is 0, the others have no value. $component is its tag.

operator-no-items = `<{ $component }>` has no items to compute from.

# An index that selects a child of a container, rather than one of the items a
# component makes, which an index is for: `$g[2]` on a `<group>`, or `$r[2][1]`
# on an iteration of a `<repeat>` that holds several components. It still
# selects the child, for now.
#
# $reference is what the author wrote, up to and including that index, with its
# `$`; $suggestion is the reference to write instead, which names the child.
# Both stay as written. $container is what the index was applied to:
# `iteration` for an iteration of $component, `pick` for what $component picked,
# `case` for what $component shows, and `group` for a `<group>` itself (for which
# $component is `group`). $component is a tag name and stays as written.
# $named is `yes` when the child has a name, and $suggestion then uses it;
# otherwise the suggestion uses `x` as an example of a name to give it.

deprecated-index-selects-child =
    { $container ->
        [iteration] [deprecation] `{ $reference }` selects a child of an iteration of a `<{ $component }>` by its position, which is deprecated: an index selects among what a component makes, not among the children of one.
        [pick] [deprecation] `{ $reference }` selects a child of what a `<{ $component }>` picked by its position, which is deprecated: an index selects among what a component makes, not among the children of one.
        [case] [deprecation] `{ $reference }` selects a child of what a `<{ $component }>` shows by its position, which is deprecated: an index selects among what a component makes, not among the children of one.
       *[group] [deprecation] `{ $reference }` selects a child of a `<group>` by its position, which is deprecated: an index selects among what a component makes, not among the children of one.
    } { $named ->
        [yes] Write `{ $suggestion }` instead.
       *[no] Give the child a name, such as `name="x"`, and write `{ $suggestion }` instead.
    }


## Language coverage

# `<pluralize>` runs an English part-of-speech model over its text and puts the
# nouns in the plural. There is no equivalent for an arbitrary language — a
# correct plural needs that language's own morphology, and often its
# dictionary — so in a document written in anything else the word is left as
# the author typed it, and this says so rather than silently doing nothing.
#
# Raised only when there is nothing else to fall back on: a `pluralForm` is the
# author supplying their own language's plural, and that is honored in every
# language, which is why this can recommend it.
#
# $locale is the document's language tag, as declared.
pluralize-english-only = `<pluralize>` can only pluralize English, so its text is left unchanged in a document written in { $locale }. Write the plural form directly, or set it with the `pluralForm` attribute.


## Checking against the schema

# What the editor draws a squiggle under: the language server's own check of
# the document against the DoenetML schema, run on every keystroke and
# answered before anything is evaluated. A beginner meets these first, and
# usually only these, because a document that does not pass them rarely gets
# as far as producing a diagnostic from the core.
#
# `@doenet/lsp-tools` writes its English beside the code rather than rendering
# it from here, for the same reason `@doenet/parser` does: it is inside the
# language-server bundle, which `@doenet/codemirror` embeds verbatim and
# starts as a blob worker, and a catalog on the editor's critical path is what
# `packages/lsp/scripts/check-server-bundle.mjs` exists to reject. The two
# copies are held together by a test in that package, which runs the checker
# over a corpus and asserts every coded violation renders to exactly what the
# checker wrote — so a message edited here without its counterpart fails
# there.
#
# $tag, $parent and $attribute quote the author's own source back at them and
# stay exactly as written; the angle brackets and backticks around them are
# punctuation this catalog supplies, not part of the name.

# $suggestion (when $hasSuggestion is `true`) is the element the tag written
# differs from only in case: tag names are case-sensitive (NAMES-1.1). Tag names
# stay in English.
schema-element-unrecognized = Element `<{ $tag }>` is not a recognized Doenet element.{ $hasSuggestion ->
        [true] {" "}Did you mean `<{ $suggestion }>`?
       *[other] {""}
    }

schema-element-not-allowed-at-root = Element `<{ $tag }>` is not allowed at the root of the document.

schema-element-not-allowed-inside = Element `<{ $tag }>` is not allowed inside of `<{ $parent }>`.

schema-attribute-unrecognized = Element `<{ $tag }>` doesn't have an attribute called `{ $attribute }`.

# $allowed is the attribute's permitted values, each already in double quotes
# and joined for the reader's language. $isList says whether the attribute
# takes several of them at once: one situation, two sentences, because the
# reader has to be told they are choosing a whole list rather than a value.
schema-attribute-value-not-allowed =
    { $isList ->
        [true] Attribute `{ $attribute }` of element `<{ $tag }>` must be a list whose items are each one of: { $allowed }
       *[other] Attribute `{ $attribute }` of element `<{ $tag }>` must be one of: { $allowed }
    }


## The `<select>` family's error boxes
##
## The messages that replace the whole component with a red box rather than
## warning beside it: nothing can be selected, so there is nothing to render.
## They were the last uncoded `_error` path in the worker (#1581).
##
## Counts arrive as numbers rather than as text, so a language that agrees a
## noun with them can select on them. English does not agree here — it says
## "1 options" today and these messages reproduce it exactly, because the box's
## text is what the existing suites pin.
##
## Being numbers, they are grouped: a count of 1500 renders as "1,500" in
## English where the concatenated sentence these replaced wrote "1500". That is
## the one way the English moved, and it moved in the right direction — these
## are quantities, not identifiers like a line or a section number, which is
## the distinction that decides between a number and a string everywhere in
## these catalogs.
##
## Translators: component and attribute names — `selectFromSequence`,
## `selectPrimeNumbers`, `from`, `to`, `step` — are DoenetML identifiers, not
## words. They are written into these messages as they stand and must be left
## in English exactly as written.

select-variant-name-option-count-mismatch = Invalid variant name for select.  Variant name { $variantName } appears in { $numOptions } options but number to select is { $numToSelect }.

select-variant-name-without-options = Some variants are specified for select but no options are specified for possible variant name: { $variantName }.

select-variant-name-not-possible = Variant name { $variantName } that is specified for select is not a possible variant name.

select-too-few-options = Cannot select { $numToSelect } components from only { $numOptions }.

select-from-sequence-too-few-values = Cannot select { $numToSelect } values from a sequence of length { $length }.

select-from-sequence-indices-count-mismatch = Number of indices specified for select must match number to select

select-from-sequence-indices-not-integers = All indices specified for select must be integers

select-from-sequence-index-excluded = Specified index of selectfromsequence that was excluded

select-from-sequence-indices-excluded-combination = Specified indices of selectfromsequence that was an excluded combination

select-from-sequence-coprime-not-positive-integers = Cannot select coprime combinations as not selecting positive integers.

# Translators: from, to and step are attribute names. They are written into
# the message rather than passed in because these three never vary — an
# argument is for a name that changes from one call to the next.
select-from-sequence-coprime-common-factor = Cannot select coprime numbers. All possible values share a common factor. (Specified values of "from" or "to" must be coprime with "step".)

select-from-sequence-coprime-single-number = Cannot select coprime combinations from a single number that is not 1.

select-from-sequence-excluded-too-many-combinations = Excluded over 70% of combinations in selectFromSequence

# The sibling of `select-from-sequence-coprime-common-factor`, and a different
# situation rather than a rewording of it: that one is decided up front, from
# the sequence's own arithmetic. This one is what is left after two hundred
# draws found no coprime combination among values that could have supplied one.
select-from-sequence-coprime-none-found = Could not select coprime numbers. All possible values share a common factor.

# Not every value shares a factor, so a coprime selection may exist, but two
# hundred random draws found none. Which draws are made depends on the variant.
select-from-sequence-coprime-draws-exhausted = Could not find coprime numbers among the values in 200 random draws, so nothing is selected.

select-from-sequence-too-few-unique-values = Cannot select { $numToSelect } unique values from sequence of length { $numPossibleValues }

select-prime-numbers-too-few-values = Cannot select { $numToSelect } values from a list of primes of length { $numValues }

select-prime-numbers-values-count-mismatch = Number of values specified for select must match number to select

select-prime-numbers-values-not-prime = All values specified for select prime number must be in the list of primes

select-prime-numbers-values-excluded-combination = Specified values of selectPrimeNumbers was an excluded combination

select-prime-numbers-excluded-too-many-combinations = Excluded over 70% of combinations in selectPrimeNumbers

# Both flukes are shared by `<selectFromSequence>` and `<selectPrimeNumbers>`,
# which say the same thing in the same words. Neither is reachable in practice
# — each follows two hundred independent draws — but an unreachable box is
# still a box, and it renders in whatever language the rest of the page does.
select-random-combination-fluke = By extremely unlikely fluke, couldn't select combination of random values

select-random-value-fluke = By extremely unlikely fluke, couldn't select random value

## Inputs embedded in math

# Translators: $component is the input's own DoenetML tag and stays in English,
# as do the attribute names `inline`, `expanded` and `width`. An input written
# inside `<m>` is drawn in the place it is written, inside the typeset
# expression, which makes room for it as it grows. That needs a control small
# enough to sit in a line of mathematics, with a width the expression can
# measure, in an expression that is not drawn on a graph; $reason says which of
# those this input fails. When it fails, the input is not shown at all, and the
# expression is typeset with the input's value in its place — a text input's
# text, a math input's mathematics — or with nothing there for a choice input.
math-embedded-input-shape-unsuitable =
    { $reason ->
        [not-inline] This `<{ $component }>` is not shown because it is inside math and is not `inline`. Add `inline` so it becomes a drop-down list, which fits inside an expression.
        [expanded] This `<{ $component }>` is not shown because it is inside math and is `expanded`. Remove `expanded`; a multi-line box does not fit inside an expression.
        [on-graph] This `<{ $component }>` is not shown because it is inside math drawn on a graph, which has no room for an input.
       *[relative-width] This `<{ $component }>` is not shown because it is inside math and has a relative width. Give the width in absolute units, such as `px`, instead.
    }

## `<sampleRandomNumbers>` and `<selectRandomNumbers>`
##
## Translators: `mean`, `standardDeviation`, `variance`, `logMean`,
## `logStandardDeviation`, `logVariance`, `means`, `standardDeviations`,
## `variances`, `weights`, `numTotal`, `numSuccesses`,
## `numDraws`, `numTrials`, `probability` and `numSamples` are
## DoenetML attribute names. They are written into these messages as they stand
## and must be left in English exactly as written. Each of these names the
## attribute the author has to change, so a message that translated one would
## point at an attribute that does not exist.

# The spread reaches the sampler as a standard deviation however it was written,
# so a negative `variance` arrives here as a `standardDeviation` of NaN and the
# message has to name both for the author to know what to edit.
sample-gaussian-parameters-invalid =
    Invalid mean ({ $mean }) or standardDeviation ({ $standardDeviation }) for a gaussian random variable. The mean must be a finite number, and the standardDeviation (or the variance it is derived from) must be finite and non-negative. No numbers can be sampled.

# The log-normal's parameters describe the normal distribution its values are the
# exponential of, not the values themselves, which is why they are named apart from
# the gaussian's `mean` and `standardDeviation`. As there, a negative `logVariance`
# arrives here as a `logStandardDeviation` of NaN, so both are named.
sample-lognormal-parameters-invalid =
    Invalid logMean ({ $logMean }) or logStandardDeviation ({ $logStandardDeviation }) for a lognormal random variable. These describe the normal distribution the values are the exponential of: the logMean must be a finite number, and the logStandardDeviation (or the logVariance it is derived from) must be finite and non-negative. No numbers can be sampled.

# The mixture's parameters are lists, one entry per component, which is why they are
# named in the plural and why each arrives here already written out as a list. As
# above, a negative `variances` entry arrives as a `standardDeviations` entry of NaN,
# so both are named. `means` has no default, and leaving it off is the commonest way
# to reach this message: it arrives as `not-set` then, exactly as the hypergeometric
# attributes below do. Translate the "not set" wording, but leave the `not-set` key
# that selects it untouched.
sample-normal-mixture-parameters-invalid =
    Invalid means ({ $means ->
        [not-set] not set
       *[other] { $means }
    }), standardDeviations ({ $standardDeviations ->
        [not-set] not set
       *[other] { $standardDeviations }
    }), or weights ({ $weights ->
        [not-set] not set
       *[other] { $weights }
    }) for a normal mixture random variable. means must list at least one component and give a finite number for each. standardDeviations (or the variances they are derived from) and weights must each give either one finite, non-negative value per component or a single value standing for all of them, and the weights must add up to a total that is positive and finite. No numbers can be sampled.

# These three attributes have no default, so leaving one out is the commonest way to
# reach this message. Each arrives either as the number the author wrote or as
# `not-set` for an attribute they left off entirely; translate the "not set" wording,
# but leave the `not-set` key that selects it untouched.
sample-hypergeometric-parameters-invalid =
    Invalid numTotal ({ $numTotal ->
        [not-set] not set
       *[other] { $numTotal }
    }), numSuccesses ({ $numSuccesses ->
        [not-set] not set
       *[other] { $numSuccesses }
    }), or numDraws ({ $numDraws ->
        [not-set] not set
       *[other] { $numDraws }
    }) for a hypergeometric random variable. numTotal must be a positive whole number, and numSuccesses and numDraws must be non-negative whole numbers no larger than numTotal. All three must also stay below about nine quadrillion, past which whole numbers can no longer be counted exactly.

# $maxDraws is the largest number of random draws allowed for a single sample.
sample-hypergeometric-draws-too-many =
    Drawing { $numDraws } items from a population of { $numTotal } would need more than { $maxDraws } random draws for each sample, which would stop the page from responding. Reduce numDraws, or bring it closer to numTotal.

sample-binomial-parameters-invalid =
    Invalid numTrials ({ $numTrials }) or probability ({ $probability }) for a binomial random variable. numTrials must be a non-negative whole number below about nine quadrillion, past which whole numbers can no longer be counted exactly, and probability must be between 0 and 1.

# $maxDraws is the largest number of random draws allowed for a single sample.
sample-binomial-trials-too-many =
    Running { $numTrials } trials would need more than { $maxDraws } random draws for each sample, which would stop the page from responding. Reduce numTrials.

sample-poisson-mean-invalid =
    Invalid mean ({ $mean }) for a poisson random variable. The mean must be a finite, non-negative number.

# $maxDraws is the largest number of random draws allowed for a single sample.
sample-poisson-mean-too-large =
    A poisson mean of { $mean } would need more than { $maxDraws } random draws for each sample, which would stop the page from responding. Reduce the mean.

# $distribution names the distribution being sampled, e.g. "binomial" or
# "multivariate hypergeometric"; $draws is roughly how many random draws each value
# needs. Raised by `<sampleRandomNumbers>`, `<selectRandomNumbers>` and
# `<sampleMultivariateRandomNumber>`, which count values with `numSamples`,
# `numToSelect` and one vector respectively, so the wording names no attribute.
sample-distribution-slow =
    Each value from this { $distribution } distribution needs about { $draws } random draws, so sampling may be slow. Reduce the distribution's parameters, or ask for fewer values, if the page feels sluggish.

## List index operators

# Raised by the index-returning list operators (`<indexOf>`, `<searchSorted>`)
# when no `target` was given. $component names the tag the author wrote.
index-operator-missing-target =
    `{ $component }` has no `target` to look for, so it cannot report a position and gives 0.

# Raised when the operator had no values to look through — an empty list, or one
# whose only children were references that produced nothing.
index-operator-no-values =
    `{ $component }` has no values to look through, so it gives 0, which is not the index of any item.

# Raised by `<searchSorted>` when its values are not in ascending order, which is
# the one thing it asks of them. Deliberately names no offending value or
# position: a list can pass through many arrangements while it is being built or
# edited, and a message that changed with the arrangement would leave one entry
# behind for each. `<sort>` is a DoenetML tag name and `allowUnsorted` is an
# attribute name; both stay in English.
index-operator-values-not-sorted =
    `{ $component }` reports where a target belongs among values that are already in ascending order, and these are not in that order, so it gives 0, which is not the index of any item. Order the values first, such as with `<sort>`, or write `allowUnsorted` to have the position worked out from the values as they are.

## `<sampleMultivariateRandomNumber>`
##
## Translators: `type`, `numInCategories` and `numDraws` are DoenetML attribute
## names, and `hypergeometric` is one of the values `type` takes. They are written
## into these messages as they stand and must be left in English exactly as
## written. Each names the attribute the author has to change, so a message that
## translated one would point at an attribute that does not exist.

# Neither attribute has a default that names a population — numDraws has none at
# all, and numInCategories falls back to a list with no categories in it — so
# leaving one out is the commonest way to reach this message. Each arrives either
# as the value the author wrote or as `not-set`: for numDraws when it is missing,
# and for numInCategories when it names no categories, whether it was left off or
# written empty. Translate the "not set" wording, but leave the `not-set` key that
# selects it untouched.
sample-multivariate-parameters-invalid =
    Invalid numInCategories ({ $numInCategories ->
        [not-set] not set
       *[other] { $numInCategories }
    }) or numDraws ({ $numDraws ->
        [not-set] not set
       *[other] { $numDraws }
    }) for a multivariate hypergeometric random variable. numInCategories must list at least one category, each a non-negative whole number, and numDraws must be a non-negative whole number no larger than their total. Each category, that total, and numDraws must also stay below about nine quadrillion, past which whole numbers can no longer be counted exactly.

# $maxDraws is the largest number of random draws allowed for a single sample.
# Drawing nearly the whole population is as cheap as drawing almost none of it, so
# raising numDraws is a fix as well as lowering it. "could need" rather than "would
# need": each category is counted at the most its draw could cost, so the count
# these parameters are refused on is an upper bound on the work they really take.
sample-multivariate-draws-too-many =
    Drawing { $numDraws } items from a population of { $numTotal } split into { $numCategories } categories could need more than { $maxDraws } random draws for each sample, which would stop the page from responding. Reduce numDraws, bring it closer to numTotal, or use fewer categories.

# `type` has no default, so this is what leaving it off gets. A type the attribute
# does not recognize falls back to no type at all and reaches this message too,
# after a separate one naming the value that was rejected — hence "no distribution
# was named" rather than wording that assumes the attribute is missing.
sample-multivariate-type-not-specified =
    No multivariate distribution was named for this random variable, so nothing was sampled. Give the type attribute the name of a distribution, such as `type="hypergeometric"`.

## Counting operators

# Raised by `<tally>` when the author named `categories` explicitly and some
# values matched none of them, so those values were not counted anywhere. Info
# rather than a warning: a list fed by an input legitimately holds
# non-categories while a student is typing. It deliberately does not say how
# many such values there were: the diagnostics queue is append-only and
# deduplicates by message, so a count would leave one permanent entry behind
# for every number of stray values the list passed through while being typed.
tally-values-outside-categories =
    Some values matched none of the declared categories, so they were not counted.

# Raised by `<chart type="histogram">` when an observation falls outside the
# outermost cut points. Only cut points an author wrote can leave any — bins the
# chart chooses cover the data — so this says what a written `bins` left out.
# Info rather than a warning, for the reason the message above is: leaving part
# of a sample out of a picture is something an author may have meant, and a
# column fed by an input passes through values outside the bins while a student
# is typing. It deliberately does not say how many: the diagnostics queue is
# append-only and deduplicates by message, so a count would leave one permanent
# entry behind for every number the column passed through.
chart-histogram-values-outside-bins =
    Some observations fell outside the `bins` cut points, so they were not counted in any bar.

# Raised by `<tally>` when `categories` names the same category more than once.
# A warning rather than info: unlike a stray value, a repeated category is a
# property of what the author wrote, so it stays true of a settled document. The
# message says what the counts will be, since the behavior is defensible but not
# what an author who repeated a category by accident expects.
tally-repeated-category =
    `categories` names the same category more than once. Each count reports the values equal to its own category, so the repeated ones all report the same number.

# Raised by `<binCounts>` when no `bins` attribute was given, so there are no
# intervals to count into. $component names the tag the author wrote.
bin-counts-missing-bins =
    `{ $component }` has no `bins` cut points, so there are no intervals to count into and it gives no counts.

# Raised by `<binCounts>` when `bins` held fewer than the two cut points needed
# to define a single interval. $count is how many were given, and can be 0 or 1,
# so the sentence is worded to read for both without forking on the number.
bin-counts-too-few-cut-points =
    `bins` needs at least 2 cut points to define an interval, but received { $count }.

# Raised by `<binCounts>` at a value that is not a number, which cannot be
# placed between numeric cut points, so it is in no bin; the others are
# counted. $component names the tag the author wrote.
bin-counts-values-not-numeric =
    `{ $component }` can only count numeric values into bins, so a value that is not a number is in no bin.

# Raised by `<binCounts>` when the `bins` cut points do not climb: one is
# smaller than the one before it, so a bin would run backwards and its count
# would come out negative, or one is not a number at all, which has the same
# effect. Equal adjacent cut points are accepted, so the message says "at least
# as large as" rather than "increasing": what is rejected is a decrease, not a
# failure to strictly increase. Between two interior cut points that names an
# empty bin; at either end the outermost-edge rule can still put a value in it.
bin-counts-cut-points-decreasing =
    Each `bins` cut point must be a number at least as large as the one before it, but one is not a number or is smaller than its predecessor, so no counts were produced.

# An info. `bins` is an attribute name and stays in English.
bin-counts-items-outside =
    An item outside the `bins` cut points is in no bin, so it is not counted.

# `<summaryStatistics>` is a tag name and stays in English.
statistics-item-left-out =
    `<summaryStatistics>` leaves out an item that is not a finite number.

## Charts

# Raised by `<chart type="bar">` when a value is not a finite number, so it gets
# no bar. The alternative reading of a missing bar is a value of zero, which the
# author cannot distinguish by looking, so the absence is stated rather than left
# to be inferred. No count: the queue is append-only and deduplicates by message,
# and the number of such values changes as an input is typed into. (The message
# key is `bar-chart-…` because a code names one situation forever and this one
# was issued while the component was still spelled `<barChart>`.)
bar-chart-values-not-drawable =
    A bar chart draws no bar for a value that is not a finite number, so those places on the chart are empty rather than zero.

# Raised by `<chart type="bar">` when `barWidth` is outside the (0, 1] range a
# fraction of a bar's slot can take. $barWidth is what the author wrote.
bar-chart-bar-width-invalid =
    `barWidth` must be greater than 0 and at most 1, but { $barWidth } was given. Using 0.8 instead.

# `type` has no default, so this is what `<chart>` on its own gets. A type the
# attribute does not recognize falls back to no type at all and reaches this
# message too, after a separate one naming the value that was rejected — hence
# "no chart type was named" rather than wording that assumes the attribute is
# missing.
chart-type-not-specified =
    No chart type was named, so nothing was drawn. Give the type attribute the name of a chart, such as `type="bar"`.

# Raised by `<chart>` when values are written beside its `<series>` children.
# A value outside every series belongs to no group of the data, so there is no
# place on the chart to draw it; saying so matters because the alternative
# reading of the missing bar is that the value was zero.
chart-values-outside-series =
    A chart with `<series>` children draws only the values inside them, so values written beside a series were not drawn. Move them into a series of their own.

# Raised by `<chart type="line">` and `<chart type="scatter">` when a point
# cannot be placed. Two situations reach it and the message covers both: a value
# that is not a finite number, and a value with no `x` beside it — which is what
# a series given fewer horizontal coordinates than values produces from the
# position they run out. Neither is distinguishable by looking from having asked
# for fewer points. No count: the queue deduplicates by message, and the number
# changes as an input is typed into.
chart-points-not-drawable =
    A point needs a finite number for both coordinates, so values with no coordinate beside them, and coordinates with no value, were not drawn.

# Raised by `<chart type="pie">` for a value that is not a finite number. The
# bar chart's message says the place on the chart is empty rather than zero; a
# pie has no places, so this says the slice is missing instead. No count, for
# the reason the others give: the queue deduplicates by message.
chart-pie-values-not-drawable =
    A pie chart draws no slice for a value that is not a finite number, and leaves it out of the total.

# Raised by `<chart type="pie">` for a negative value. Its own message rather
# than the one above, because the reason is different in kind: a negative bar
# hangs below the baseline it is measured from, and a pie has no baseline to
# hang anything from, so a negative value is not merely undrawable but has no
# reading as a share of a total. It is left out of the total as well, so the
# slices that are drawn are shares of what was actually charted.
chart-pie-negative-values =
    A slice is a share of a total, so a pie chart draws no slice for a negative value and leaves it out of the total.

# Raised by `<chart type="pie">` when the values that could be shares of a
# total came to zero. Nothing is drawn: there is no share to take of zero, and
# dividing by it would put `NaN` in every angle. Not raised for a pie with no
# values at all, which is one being written rather than one that is wrong, nor
# for one whose every value was rejected — those already have a message naming
# the reason.
chart-pie-total-not-positive =
    The values of this pie chart total zero, so there are no shares to draw. A pie needs at least one value above zero.

# Raised by `<chart type="pie">` holding more than one `<series>` that is not
# hidden — a hidden one is dropped before the count, like any drawn child of a
# container that is hidden on its own account. Concentric
# rings are not a standard chart and a donut is a styling variant rather than a
# second group, so there is nowhere on a pie for a second series to go.
chart-pie-one-series =
    A pie chart draws one series, so only the first was drawn. Chart the others separately, or use a type that draws several series at once.

# Raised by `<chart type="pie">` whose `<xLabel>` or `<yLabel>` child has text
# in it; a blank one asks for nothing and is not reported. A pie
# has no axes for either to name, so the text is authored prose with nowhere on
# the page to go — which is worth a message where an ignored *attribute* is not,
# because what was dropped is something the author wrote for a reader to see.
chart-pie-axis-name-ignored =
    A pie chart has no axes, so an `<xLabel>` or `<yLabel>` was not drawn. Put the text in a `<title>` instead, or in prose beside the chart.

# Raised by `<chart type="box">` for an observation that is not a finite
# number. Left out of the summary rather than read as zero, which would move
# every quartile of the box drawn from it. No count, for the reason the others
# give: the queue deduplicates by message, and the number changes as an input is
# typed into.
chart-box-values-not-drawable =
    A box plot summarizes finite numbers, so an observation that is not one was left out of its summary.

# Raised by `<chart type="box">` carrying a `categories` attribute. A box chart
# has no categories: each of its series is one position on the axis and is named
# by its own `<label>`, so the names in `categories` are authored text with
# nowhere on the page to go — which is worth a message where an ignored
# *attribute* is not, because what was dropped is something the author wrote for
# a reader to see.
chart-box-categories-ignored =
    A box plot names each of its boxes after the series it was drawn from, so `categories` was not used. Give each `<series>` a `<label>` instead.

# Raised by `<chart type="histogram">` for an observation that is not a finite
# number, which falls in no bin. Its own message rather than the box plot's,
# because what is lost differs: there a quartile moves, here a bar is one
# shorter. No count, for the reason the others give: the queue deduplicates by
# message, and the number changes as an input is typed into.
chart-histogram-values-not-drawable =
    A histogram counts finite numbers, so an observation that is not one fell in no bin.

# Raised by `<chart type="histogram">` holding more than one `<series>` that is
# not hidden — a hidden one is dropped before the count, like any drawn child of
# a container that is hidden on its own account. Two samples counted into the
# same bars would have to be stacked or drawn through each other, and neither is
# a reading a histogram can be given without being told which was meant.
chart-histogram-one-series =
    A histogram draws one series, so only the first was drawn. Chart the others separately, or compare them with `type="box"`.

# Raised by `<chart type="histogram">` whose `bins` is a single number that is
# not a number of bins: not a whole number, not positive, or more bins than a
# picture can hold. $bins is what the author wrote and $maximum the most that
# may be asked for. Two or more numbers are read as cut points instead, and are
# reported by the message below.
chart-histogram-bin-count-invalid =
    `bins` must be a whole number of bins from 1 to { $maximum }, or two or more cut points, but { $bins } was given. Choosing bins from the data instead.

# Raised by `<chart type="histogram">` whose `bins` holds two or more numbers
# that do not describe bins to draw. `<binCounts>` has a message of its own for
# the same list, and this one differs in what happens next: a chart has data to
# choose bins from, so it draws those rather than drawing nothing.
#
# A cut point that is not finite is reported here too, where `<binCounts>`
# counts into a bin with no far end quite happily — a bar with no far end is not
# something a picture can hold.
chart-histogram-cut-points-invalid =
    Each `bins` cut point must be a finite number at least as large as the one before it. Choosing bins from the data instead.

# Raised by `<chart type="histogram">` carrying a `categories` attribute. A
# histogram has no categories: its positions are the bins it divided the scale
# into, named by the numbers they run between, so the names in `categories` are
# authored text with nowhere on the page to go — which is worth a message where
# an ignored *attribute* is not, because what was dropped is something the
# author wrote for a reader to see.
chart-histogram-categories-ignored =
    A histogram names its bars by the cut points they run between, so `categories` was not used. Give `bins` the cut points you want instead.

# Raised by `<chart type="histogram">` carrying a `barWidth` attribute. The gap
# a `barWidth` below 1 leaves is what says two bars stand for separate things,
# and a histogram's bars are neighboring stretches of one continuous scale —
# so there is no slot for a width to be a fraction of.
chart-histogram-bar-width-ignored =
    A histogram's bars are adjacent, with no gap between them, so `barWidth` was not used. Give `bins` fewer cut points to draw wider bars.

## copy and copyWithState (COPIES-1.1 to COPIES-1.3)

# `copyWithState` keeps the random choices of what it copies, so an attribute
# written on it that decides what a choosing tag chooses, $attribute, such as
# `numToSelect` on a `<select>`, can't take effect. `copy` makes a new
# $componentType that chooses again. $attribute and $componentType stay in
# English.
copy-with-state-changes-choice = `{ $attribute }` decides what this `<{ $componentType }>` chooses, so it can't be written on a `copyWithState`, which keeps the choices it copies. Use `copy` to make a new `<{ $componentType }>` that chooses again.

# As `copy-with-state-changes-choice`, for a child $childType (an `<option>` of
# a `<select>`, a `<choice>` of a `<choiceInput>` that shuffles its order)
# added inside a `copyWithState`, which would change what it chooses. $kind is
# `text` when what was added is text whose pieces become choices (the `4 5` of
# `<shuffle copyWithState="$s">4 5</shuffle>`), and `element` otherwise.
copy-with-state-adds-options =
    { $kind ->
        [text] Adding text to a `copyWithState` of a `<{ $componentType }>` would add to what it chooses from, which a `copyWithState` keeps. Use `copy` to make a new `<{ $componentType }>` that chooses again.
       *[other] Adding a `<{ $childType }>` to a `copyWithState` of a `<{ $componentType }>` would change what it chooses, which a `copyWithState` keeps. Use `copy` to make a new `<{ $componentType }>` that chooses again.
    }

# A random selection (a `<select>`, a `<selectFromSequence>`, ...) whose
# parameter $attribute reads $reference, a reference as the author wrote it
# (`$n`, `$P.x`), which reaches a `<{ $changeableType }>`. $kind is `sampler`
# when that is a sampler (`<sampleRandomNumbers>`, ...), which draws again
# when what it reads changes or when it is resampled, and `reader` otherwise:
# something a reader can change, as an input, an answer, a slider, or
# something a reader drags or writes to (a `<number>` a dragged point reads).
# $componentType is the selection's own tag. A selection's parameters must
# come from the DoenetML, so the selection is an error in every variant (
# CHOICES-2.1). The tags, attribute names and `indexName` stay in English.
choice-parameter-reader-changeable =
    { $kind ->
        [sampler] `{ $attribute }` of `<{ $componentType }>` reads `{ $reference }`, which reaches a `<{ $changeableType }>`, a sampler, which draws again when what it reads changes or when it is resampled. What a random selection chooses from must come from what the author wrote: literals, other random selections (not samplers), content that can't change, and a repeat's `indexName`.
       *[other] `{ $attribute }` of `<{ $componentType }>` reads `{ $reference }`, which reaches a `<{ $changeableType }>` that a reader can change. What a random selection chooses from must come from what the author wrote: literals, other random selections (not samplers), content that can't change, and a repeat's `indexName`.
    }

# A random selection that can't select as written for some value its
# parameters can take, decided at load (CHOICES-2.5). $when names those values, as
# "`$a` = 1, `$i` = 2" (references are DoenetML, and stay as written); for
# $kind "unproven" it gives the values at which it can't be decided, or, when
# the values were bounded instead, their ranges, as "`$i` ∈ {1, 2, 3, …}"
# (it can't be decided for some values in them).
# $attribute is the parameter that isn't a number, or, for $kind "letters",
# the `from` or `to` of a letters sequence whose text isn't letters (as text
# with space around a letter isn't) (DoenetML). $variantName is a variant
# name as the author wrote it. For $kind "variantOptions", $reference is the
# reference an option is copied with, as written (DoenetML), and $when is
# empty.
choice-not-always-possible =
    { $kind ->
        [values] `<{ $componentType }>` can't always select as written: when { $when }, it has { $numValues ->
            [one] 1 value
           *[other] { $numValues } values
        } to select { $numToSelect } from.
        [primes] `<{ $componentType }>` can't always select as written: when { $when }, it has { $numValues ->
            [one] 1 prime
           *[other] { $numValues } primes
        } to select { $numToSelect } from.
        [options] `<{ $componentType }>` can't always select as written: when { $when }, it has { $numValues ->
            [one] 1 option
           *[other] { $numValues } options
        } to select { $numToSelect } from.
        [coprime] `<{ $componentType }>` can't always select as written: when { $when }, no { $numToSelect } of its values have no common factor.
        [combinations] `<{ $componentType }>` can't always select as written: when { $when }, every combination of { $numToSelect } values is excluded.
        [variants] `<{ $componentType }>` can't always select as written: when { $when }, `numToSelect` is { $numToSelect }, but variant { $variantName } has { $numValues ->
            [one] 1 option
           *[other] { $numValues } options
        }.
        [number] `<{ $componentType }>` can't always select as written: when { $when }, `{ $attribute }` isn't a number.
        [letters] `<{ $componentType }>` can't always select as written: when { $when }, `{ $attribute }` isn't letters.
        [variantOptions] DoenetML can't show that `<{ $componentType }>` can always select as written: the option it copies with `{ $reference }` can be a different option in each variant, so a variant may have no option for it, while another option names the variants it is for (`selectForVariants`). Copy an option that the DoenetML decides, or name no variants.
       *[unproven] DoenetML can't show that `<{ $componentType }>` can always select as written: it can't decide whether it can when { $when }. Write its parameters so that it can, such as with `numToSelect` no larger than the fewest values it can have.
    }

# A parameter of a random selection that the load-time check can't analyse
# (CHOICES-2.6). $part is what isn't analysable, as written (DoenetML). With
# $through "component", it is inside the `<{ $throughType }>` that
# $reference names.
choice-parameter-not-analysable =
    { $through ->
        [component] `{ $attribute }` of `<{ $componentType }>` reads `{ $reference }`, a `<{ $throughType }>` holding `{ $part }`, which DoenetML can't analyse to show that the selection can always be made. A parameter can be a literal; a reference to one value another random selection selects, a repeat's index or value, a module attribute, or a `<number>`, `<integer>` or `<math>` of these; and these combined with `+`, `-`, `*`, `/`, `min`, `max`, `abs`, `floor`, `ceil` and `round`.
       *[other] `{ $attribute }` of `<{ $componentType }>` reads `{ $part }`, which DoenetML can't analyse to show that the selection can always be made. A parameter can be a literal; a reference to one value another random selection selects, a repeat's index or value, a module attribute, or a `<number>`, `<integer>` or `<math>` of these; and these combined with `+`, `-`, `*`, `/`, `min`, `max`, `abs`, `floor`, `ceil` and `round`.
    }

# A random selection whose parameter $attribute (an attribute name, which
# stays in English) isn't a number, or, with $kind "letters", isn't letters,
# so it can't select as written (CHOICES-2.5). $componentType is the tag.
choice-parameter-not-a-number =
    { $kind ->
        [letters] `<{ $componentType }>` can't select as written: `{ $attribute }` isn't letters.
       *[number] `<{ $componentType }>` can't select as written: `{ $attribute }` isn't a number.
    }

# A document loaded from a URI, $uri, has no reader state, so a
# `copyWithState` of it has nothing to carry and is made as a `copy`.
copy-with-state-of-uri = `copyWithState` of `{ $uri }` carries nothing more than `copy`, since a document loaded from a URI has no state. Write `copy`.

# An attribute $attribute written on a `copyWithState` reaches a choosing tag
# inside it, such as a `<module>` attribute that sets a nested `numToSelect`.
# The choices copied with the state are kept, so it changes nothing there.
copy-with-state-attribute-reaches-choice = `{ $attribute }` reaches a choice inside this `copyWithState`, which keeps the choices it copies, so it does not change them. Use `copy` to make the choices again.

# A `<sort>`, `<shuffle>` or `<list>` ($component) whose items are of more
# than one type (LISTS-2.5). $first and $second are two of the items found, each
# described by a kind: "one", a component of the tag $first; "piece", the
# text $firstPiece the author wrote, read as the tag $first; "group", a
# `<group>` of $firstCount components; or "item", the items of the
# collection $first (`repeat`, `select`, `conditionalContent`), each holding
# $firstCount components; "emptyContent", an empty list of content (an empty
# `<list type="content">`, or an empty `<list>` with no `type` written in one),
# which is content where it is an item; or, for a `<list>` only, "type", the
# list's `type` attribute, written as $first. Likewise for $second (never
# "type"). $suggestType is `yes` when
# one of them is text the author wrote and the other a number, math or text,
# so that `type` (how to read the text) can make them one type; it can't
# beside a `<p>`, a point, a boolean or a group. $wrap says how to make them
# one type when one is content an author may take for a value (LISTS-2.5): `m`, an
# `<m>` ($mTag: `m`, `me` or `men`) beside a math, which a `<math>` around it
# reads as math; `label`, a `<label>` beside a text, which a `<text>` around it
# reads as text; `type`, for a `<list>` only, one of them a reference, $emptyRef
# as written (`$l2`), to an empty `<list>` written with no `type`, so a list
# of $emptyTag, which a list naming it doesn't type (TYPES-2.1, #2735): `type`
# written on it, $suggestedType, the type of the other, makes them one type;
# `no` otherwise. $mTag is `m` when $wrap isn't `m`.
reorder-items-of-several-types = `<{ $component }>` takes items of one type, but it has { $firstKind ->
        [type] `type="{ $first }"`
        [emptyContent] an empty list of content
        [group] a `<group>` of { $firstCount } components
        [item] the items of a `<{ $first }>` (each of { $firstCount } components)
        [piece] `{ $firstPiece }` (read as a `<{ $first }>`)
       *[one] a `<{ $first }>`
    } and { $secondKind ->
        [emptyContent] an empty list of content
        [group] a `<group>` of { $secondCount } components
        [item] the items of a `<{ $second }>` (each of { $secondCount } components)
        [piece] `{ $secondPiece }` (read as a `<{ $second }>`)
       *[one] a `<{ $second }>`
    }. Give each type a `<{ $component }>` of its own{ $suggestType ->
        [yes] , or write `type` to say how to read the text
       *[other] {""}
    }.{ $wrap ->
        [m] {" "}`<{ $mTag }>` shows LaTeX; it isn't a math. To sort or shuffle it with other maths, write `<math><{ $mTag }>…</{ $mTag }></math>` (or `<math>$mm</math>` for an `<{ $mTag }>` named `mm`), which reads its LaTeX as math.
        [label] {" "}A `<label>` shows its content; it isn't a text. To sort or shuffle it with other texts, write `<text><label>…</label></text>` (or `<text>$l</text>` for a `<label>` named `l`), which reads it as text.
        [type] {" "}`{ $emptyRef }` is an empty `<list>` with no `type`, so a list of `<{ $emptyTag }>`s: an empty `<list>` takes the type of a list it is written in, not of one that names it. To give it `<{ $suggestedType }>`s, write `type="{ $suggestedType }"` on it.
       *[other] {""}
    }

# A `<sort>` or `<sortIndices>` ($component) of items with no value to
# compare, with no `sortByProp` (LISTS-2.5): content ($kind `content`, as a
# `<p>`), or objects other than points and vectors ($kind `object`, as an
# `<atom>` or a `<line>`). $item is the tag of the first item. $suggestText is
# `yes` for content with a `text` property, which `sortByProp="text"` sorts by.
# `sortByProp` and the tags stay in English.
sort-needs-sort-by-prop = `<{ $component }>` can't compare its items: { $kind ->
        [content] `<{ $item }>` is content, with no value to sort by
       *[object] `<{ $item }>` has no value to sort by
    }. Add `sortByProp` naming the property to compare{ $suggestText ->
        [yes] , as `<{ $component } sortByProp="text">` compares the text each one shows
       *[other] , as `<{ $component } sortByProp="name">` does for a property `name`
    }.

# An attribute read as text when the document loads, before references are
# resolved ($attribute, as `sortByProp` or a `<sort>`'s `type`), written
# with a reference (`sortByProp="$t"`), or with text beside one. An error, at
# the attribute, shown in place of the component (#2627 item 13). The attribute
# name stays in English.
attribute-written-as-reference = The attribute `{ $attribute }` can't be written with a reference: it is read when the document loads, before references are. Write its value as text.

# A `<sort>` or `<sortIndices>` ($component) whose `sortByProp` names no
# property ($property) of an item it sorts, the first such of the tag $item
# (#2627 item 5, DIAGNOSTICS-2.3). Reported at load. $suggestion (when $hasSuggestion is
# `true`) is the property in the case the item has it, as property names are
# case-sensitive (NAMES-1.1). `sortByProp`,
# the property and the tags stay in English.
sort-by-prop-names-nothing = `sortByProp="{ $property }"` names no property of a `<{ $item }>`, so the `<{ $component }>` can't compare its items by it{ $hasSuggestion ->
        [true] . Did you mean `sortByProp="{ $suggestion }"`?
       *[other] .
    }

# An `<answer>` reads a response from a `<conditionalContent>` that is of
# one type, $firstType, in one case and of another, $secondType, in another
# (TYPES-2.2, CHOICES-1.5): the response would change type as the case shown
# changes, so it is an error at load, shown in place of the
# `<conditionalContent>`. The tags stay in English.
answer-responses-of-several-types = An `<answer>` reads a response from this `<conditionalContent>` that is a `<{ $firstType }>` in one case and a `<{ $secondType }>` in another, but a response has one type, decided from what is written. Give it one type in every case.

# A field of an `<answer>`'s record of responses (ANSWERS-1.2) that names nothing:
# `$a.submittedResponses.m`, where the field (`m`, $field) is the path that
# reaches a response's source, resolved from the answer as a reference
# written in it would be. $reference is the reference as written, with its
# `$`; $record is `currentResponses` or `submittedResponses`. $reason is
# `noReferent` when the path names nothing, `ambiguous` when it names more
# than one component (`m` where `sec1.m` and `sec2.m` are both responses),
# `notResponse` when what it names isn't one of the answer's responses (also
# a property of a source, `mi.value`), `entry` when it reads an entry ($index)
# of a response whose source ($source, the path without the index) holds one
# value, no list (`ci[2]` of a `<choiceInput>` selecting one), and `index`
# when the path has an index ($index, as written) that is no position
# (`ci[0]`, `ci[1.5]`). $suggestion is, for `ambiguous`, the reference with a
# path that reaches one of them (`$a.submittedResponses.sec1.m`), and for
# `entry` the reference to the whole response (`$a.submittedResponses.ci`).
# References, names and tags stay in English.
answer-response-field-names-nothing = `{ $reference }` names nothing: { $reason ->
        [ambiguous] more than one component is named `{ $field }`, so `{ $field }` doesn't say which response it is. Write the path that reaches the one you mean, such as `{ $suggestion }`.
        [index] `[{ $index }]` is no position: an index counts from 1, so it is a whole number, 1 or more.
        [entry] `{ $source }` is a response holding one value, not a list, so it has no entry `[{ $index }]`. Write `{ $suggestion }` for its value.
        [notResponse] `{ $field }` isn't one of the answer's responses. A field of `{ $record }` is the name of an input, or of another component, whose value the answer records.
       *[noReferent] nothing named `{ $field }` is reached from the answer. A field of `{ $record }` is the name of an input, or of another component, whose value the answer records.
    }

# `$a.submittedResponse` or `$a.currentResponse` (singular, $property) names
# the one response of an answer that has one (ANSWERS-1.2). $reason is `several`
# when the answer has several responses, so the singular names none, or
# `positional` for a retired positional name such as `submittedResponse2`
# ($property as written). $record is `submittedResponses` or
# `currentResponses`; $reference the reference as written, with its `$`;
# $suggestion the reference with the record and a field, such as
# `$a.submittedResponses.mi` (the first named input, else `mi`). References
# and names stay in English.
answer-response-singular-of-several = { $reason ->
        [positional] `{ $reference }` names nothing: an answer's responses are reached by name, not by position.
       *[several] `{ $reference }` names nothing: `{ $property }` is the one response of an answer that has one, and this answer has several.
    } Write the name of the response's input after `{ $record }`, such as `{ $suggestion }`, and name the input if it has no name.

# A reference reads a property whose type isn't decided from what is written
# (TYPES-2.3), so it is an error in place of the reference. $source is the
# reference as written (DoenetML, which stays in English). $what is
# `responses` for an `<answer>`'s responses, `choices` for a `<choiceInput>`'s
# values, and `other` for any other property.
property-type-undecided =
    { $what ->
        [responses] `{ $source }` reads an `<answer>`'s responses, but which response is of which type isn't decided by what is written: they are of more than one type, and how many there are, or in what order, is known only once the document runs. Read the input or component that gives the response instead, or give the responses one type.
        [choices] `{ $source }` reads a `<choiceInput>`'s values, but whether they are maths or texts isn't decided by what is written in its choices. Write each choice's content so that its type is known.
       *[other] `{ $source }` reads a property whose type isn't decided by what is written, so it can't be read.
    }

# An `<answer>`'s type is its input's (ANSWERS-1.3): the awards compare their
# content with the input written inside it. This `type` disagrees, so it is
# ignored. $typeWritten is the `type` as written (trimmed), $type the type it
# names (`math`, `text` or `boolean`), $input the input's tag (DoenetML, which
# stays in English), and $inputType the type it gives (`math`, `text` or
# `boolean`, also DoenetML).
answer-type-disagrees-with-input = This `<answer>` has `type="{ $typeWritten }"`, but the `<{ $input }>` written in it gives a `{ $inputType }`, and its awards compare their content with that input. The `type` is ignored: remove it, or use an input that gives a `{ $type }`.

# An `<updateValue>` reads `newValue` as its target's type (ACTIONS-1.3), so
# a `type` that disagrees with the target is ignored. $typeWritten is the
# `type` as written (trimmed), $reference the `target` as written (with its
# `$`), $targetTag the target's tag and $type the type `newValue` is read as
# (`math`, `number`, `text` or `boolean`). All are DoenetML, which stays in
# English.
update-value-type-disagrees-with-target = This `<updateValue>` has `type="{ $typeWritten }"`, but its `target`, `{ $reference }`, is a `<{ $targetTag }>`, so `newValue` is read as a `{ $type }`. The `type` is ignored: remove it.

# An `<updateValue>`'s `target` may be of more than one type, as the cases of
# a `<conditionalContent>` or the options of a `<select>` hold components of
# different types (ACTIONS-1.3). `newValue` is one value, read one
# way, so the `<updateValue>` changes nothing. $reference is the `target` as
# written (with its `$`), $firstTag and $secondTag two of the tags it may be,
# and $firstType and $secondType the types each reads `newValue` as. All are
# DoenetML, which stays in English.
update-value-targets-of-several-types = The `target` of this `<updateValue>`, `{ $reference }`, may be a `<{ $firstTag }>` or a `<{ $secondTag }>`, but `newValue` is one value, read as one type, so this `<updateValue>` changes nothing. Give what the `target` names one type in every case or option.

# An `<updateValue>` whose `target` is a list sets the list as a whole (ACTIONS-1.4,
# #2689), and the list can't take the value, so nothing changes. $reference
# is the `target` as written (with its `$`). $reason is `count` when the
# list's entries come from elsewhere, so their number is fixed at $count
# (and the new value has $numEntries): $sources lists what they come from,
# as written (references such as `$a`, or tags such as `<math>`), and is
# empty when that is not known here. It is `maxNumber` when the new value
# has $numEntries entries, more than the list's `maxNumber`, $maxNumber.
# It is `fixed` for a fixed list, `contentFixed` for a list whose whole
# content is another list that is fixed (`<list>$fixedList</list>`), and
# `computed` for a list whose entries are computed from other values (a
# `<sequence>`, `<collect>`, `<sort>` or `<shuffle>`), which takes no value.
# It is `entryFixed` when some of the entries the list takes from elsewhere
# can't be written (a fixed component, an entry of a `<sequence>`, a point
# fixed in place), so the others aren't written either. It is `dimension`
# when the target is a point, a vector or another graphical object (or one
# of its points) of $numDimensions dimensions, and the new value has
# $numEntries coordinates: an edit doesn't change an object's dimension
# (INTERACTION-1.6, #2734). It is `dimensionsAdded` in its place when
# the new value adds tuples of different dimensions (`$P+(1,1,1)`), which
# have no sum, so it counts as one coordinate (#2809). It is `entryDimension` when the target is a
# list of points or vectors whose entries come from elsewhere, and entry
# $entry, of $numDimensions dimensions, would be given $numEntries
# coordinates: each entry is written through its source, which keeps its
# dimension (ACTIONS-1.4, INTERACTION-1.6, #2775). When several entries would, $entry
# is the first whose dimension and the new value's the DoenetML decides
# (then a warning), or else the first (then an info, DIAGNOSTICS-2.2). All but the
# numbers are DoenetML,
# which stays in English.
update-value-list-not-set = This `<updateValue>` can't set `{ $reference }`: { $reason ->
        [count] { $sourcesCount ->
            [0] its entries come from elsewhere
           *[other] its entries come from { $sources }
        }, so it can't change how many it has ({ $count }), and the new value has { $numEntries }. Give the new value that many entries, or, to add entries, write a list of its own in it (`<list name="more"/>`) and set that list.
        [maxNumber] it holds at most { $maxNumber } { $maxNumber ->
            [one] entry
           *[other] entries
        } (`maxNumber`), and the new value has { $numEntries }.
        [fixed] it is fixed.
        [dimension] it has { $numDimensions } { $numDimensions ->
            [one] coordinate
           *[other] coordinates
        }, and the new value has { $numEntries }. An action doesn't change the dimension of a point, vector or other graphical object: give the new value { $numDimensions } { $numDimensions ->
            [one] coordinate
           *[other] coordinates
        }.
        [dimensionsAdded] it has { $numDimensions } { $numDimensions ->
            [one] coordinate
           *[other] coordinates
        }, and the new value adds tuples of different dimensions, which have no sum. Give each tuple { $numDimensions } { $numDimensions ->
            [one] coordinate
           *[other] coordinates
        }.
        [entryDimension] its entries come from elsewhere, and each keeps its own dimension: entry { $entry } has { $numDimensions } { $numDimensions ->
            [one] coordinate
           *[other] coordinates
        }, and the new value's entry { $entry } has { $numEntries }, so no entry is set. An action doesn't change the dimension of a point, vector or other graphical object.
        [contentFixed] its content is another list, which is fixed.
        [entryFixed] some of its entries come from a component that is fixed or fixed in place (`fixLocation`), or from a `<sequence>`, and can't be written, so none of them are.
       *[computed] its entries are computed from other values, as a `<sequence>`, `<collect>`, `<sort>` or `<shuffle>` computes them, so it takes no new value.
    }

# The content of an `<award>` (or written in the `<answer>`) is of another type
# than the input it is compared with (ANSWERS-1.3), so it never earns credit.
# $contentType is the content's tag, $type the type it gives (`math`, `text`
# or `boolean`), $input the input's tag and $inputType the type the input
# gives. $isReference is `true` when the content is a reference, named by the
# value it gives (ANSWERS-1.3), and $reference is then the reference as
# written (`$ti`). All are DoenetML, which stays in English.
award-content-type-mix =
    { $isReference ->
        [false] This `<{ $contentType }>` is compared with the answer's `<{ $input }>`, which gives a `{ $inputType }`, so it can never earn credit. Write it as a `{ $inputType }`, or use an input of its type.
       *[true] `{ $reference }` gives a `{ $type }`, which is compared with the answer's `<{ $input }>`, which gives a `{ $inputType }`, so it can never earn credit. Compare a `{ $inputType }`, or use an input that gives a `{ $type }`.
    }

# A list of maths in an award (ANSWERS-1.8), compared with the answer's
# `<mathInput>`, which takes one value and refuses a list entered (LISTS-1.7). $ownContent is `true` when the content is written directly in the
# `<answer>` and `false` when it is in an `<award>`. Tags stay in English.
award-list-compared-with-one-value =
    { $ownContent ->
        [true] The content of this `<answer>` is a list, which is compared with its `<mathInput>`, which takes one value and refuses a list entered. Add `list` to the input: `<mathInput list>`.
       *[false] This `<award>` holds a list, which is compared with the answer's `<mathInput>`, which takes one value and refuses a list entered. Add `list` to the input: `<mathInput list>`.
    }

# An answer with more than one input compares an award's content with none of
# them (ANSWERS-1.3). $numInputs is how many inputs are written in it.
# $ownContent is `true` when the content is written directly in the `<answer>`
# and `false` when it is in an `<award>`. Tags stay in English.
award-content-several-inputs =
    { $ownContent ->
        [true] This `<answer>` has { $numInputs } inputs, so the content written in it is compared with none of them and can never earn credit. Compare the inputs in a `<when>`: `<award><when>…</when></award>`.
       *[false] This `<award>`'s content is compared with none of the answer's { $numInputs } inputs, so it can never earn credit. Compare the inputs in a `<when>`: `<award><when>…</when></award>`.
    }

# A `forAnswer` naming a component that isn't an `<answer>`. $componentType
# is the tag it names (`math`); it stays in English.
for-answer-not-an-answer = `forAnswer` names a `<{ $componentType }>`, not an `<answer>`, so this input is for no answer. Name the `<answer>` it is for.

# An award's `referencesAreResponses` written as text with no reference
# (`"n1 n2"`), which names nothing and is read as not written. $value is
# what is written.
references-are-responses-names-nothing = `referencesAreResponses` is `{ $value }`, which names nothing: write each response as a reference, such as `$mi`. It is read as not written.

# A `<graph>`'s `aspectRatio` written as a number that isn't above 0
# (`aspectRatio="-1"`), which is read as not written. $value is what is
# written.
graph-aspect-ratio-not-positive = `aspectRatio` is { $value }, which isn't above 0, so it is read as not written.

# A `credit` written as a number below 0 or above 1 (`credit="2"`), which
# counts as the nearer of 0 and 1. $value is what is written,
# $componentType the tag (`award`, `choice`), both in English, and $credit
# the credit it counts as (0 or 1).
credit-out-of-range = The `credit` `{ $value }` is not from 0 to 1, so this `<{ $componentType }>` gives credit { $credit }. Write a number from 0 to 1.

# A `credit` written as text that is no number (`credit="abc"`), which
# counts as 0. $value is what is written and $componentType the tag (`award`,
# `choice`); both stay in English.
credit-not-a-number = The `credit` `{ $value }` is not a number, so this `<{ $componentType }>` gives no credit. Write a number from 0 to 1.

# `aggregateScores="false"` on a container with `sectionWideCheckWork`, which
# aggregates its answers' scores whatever this says (answer.check-work).
# Attribute names stay in English.
aggregate-scores-false-with-check-work = This `aggregateScores="false"` does nothing: a container with `sectionWideCheckWork` aggregates its answers' scores into one. Remove it, or remove `sectionWideCheckWork` to score the answers separately.

# An answer with an input written outside it with `forAnswer` (ANSWERS-1.3): an
# award reaches that input only through a `<when>`, so its content is compared
# with an input the answer adds, or, when the answer adds none (it has a
# `<considerAsResponses>`, or its content needs no input), with no input at
# all. $inputAdded is `true` when the answer adds an input, and $input is then
# its tag. $ownContent is `true` when the content is written directly in the
# `<answer>` and `false` when it is in an `<award>`. Tags and attribute names
# stay in English.
award-content-for-answer-input =
    { $inputAdded ->
        [false] { $ownContent ->
            [true] The content written in this `<answer>` is compared with no input: the answer adds none, and the input written with `forAnswer` is reached only through a `<when>`. Compare that input in a `<when>`, or move it inside the `<answer>`.
           *[false] This `<award>`'s content is compared with no input: the answer adds none, and the input written with `forAnswer` is reached only through a `<when>`. Compare that input in a `<when>`, or move it inside the `<answer>`.
        }
       *[true] { $ownContent ->
            [true] The content written in this `<answer>` is compared with a `<{ $input }>` the answer adds, not with the input written with `forAnswer`, which is reached only through a `<when>`. Move that input inside the `<answer>`, or compare it in a `<when>`.
           *[false] This `<award>`'s content is compared with a `<{ $input }>` the answer adds, not with the input written with `forAnswer`, which is reached only through a `<when>`. Move that input inside the `<answer>`, or compare it in a `<when>`.
        }
    }

# An `<answer>`'s `<label>` labels its one input when the input is written out
# and has no label of its own (ANSWERS-1.7). Otherwise it labels no input:
# with more than one input ($numInputs) it is shown only beside the answer's
# own check-work button, which a section-wide check-work button replaces;
# with one input ($input, its tag) that has a `<label>` of its own, it is not
# shown. $element is the tag it is said of: `label`, or `shortDescription` or
# `description`, which name and describe the one input the same way (#4249).
# Tags stay in English.
answer-label-not-on-input =
    { $element ->
        [label] { $numInputs ->
            [1] The `<{ $input }>` in this `<answer>` has a `<label>` of its own, so the answer's `<label>` is not shown. Remove one of the two labels.
           *[other] This `<answer>` has { $numInputs } inputs, so its `<label>` labels none of them; it is shown only beside the answer's own check-work button, if it has one. Give each input a `<label>` of its own.
        }
       *[other] { $numInputs ->
            [1] The `<{ $input }>` in this `<answer>` has a `<{ $element }>` of its own, so the answer's `<{ $element }>` is not used for it. Remove one of the two.
           *[other] This `<answer>` has { $numInputs } inputs, so its `<{ $element }>` is used for none of them. Give each input a `<{ $element }>` of its own.
        }
    }

# A bare reference to a `<choice>` (`$c1`) in a `<choiceInput>` is whether the
# choice was submitted, a boolean (REFERENCES-1.3), not the choice, which can only
# be copied (ANSWERS-2.2). $reference is the reference as written. Tags and attribute
# names stay in English.
choice-reference-in-choice-input = `{ $reference }` is whether that `<choice>` was submitted, not the choice, so it adds no choice to this `<choiceInput>`. To include the choice, write `<choice copy="{ $reference }"/>`.

# The `target` of a `<callAction>` names a property after a component (`$p.x`,
# `$p.styleDescription[1]`), so it names no component and the action does
# nothing (NAMES-1.3). $component is the action's tag, $reference the target as
# written. Tags and attribute names stay in English.
action-target-not-a-component = The `target` of this `<{ $component }>`, `{ $reference }`, names a property, not a component, so the action does nothing. Its `target` names the component to act on: remove the property.

# The `for` of a `<repeat>` holds items of one type (REPEATS-2.1, LISTS-2.5), decided
# at load. $reason is `mix` for items of more than one type, the first two
# described as in `reorder-items-of-several-types` ($firstKind, $first,
# $firstCount, $firstPiece and the same for $second); or `type` when the
# repeat says `type="$type"` and an item, described by the $first
# arguments, is of another type. $suggestText is `yes` when text written in
# `for` is beside a text, so `type="text"` would read the text as text.
# `for`, `type` and the tags stay in English.
repeat-for-items-of-several-types = { $reason ->
        [type] This `<repeat>` says `type="{ $type }"`, so every item of its `for` is to be a { $type }, but `for` has { $firstKind ->
            [emptyContent] an empty list of content
            [group] a `<group>` of { $firstCount } components
            [item] the items of a `<{ $first }>` (each of { $firstCount } components)
            [piece] `{ $firstPiece }` (read as a `<{ $first }>`)
           *[one] a `<{ $first }>`
        }. Remove `type`, or give that item a `<repeat>` of its own.
       *[mix] The `for` of a `<repeat>` holds items of one type, but it has { $firstKind ->
            [emptyContent] an empty list of content
            [group] a `<group>` of { $firstCount } components
            [item] the items of a `<{ $first }>` (each of { $firstCount } components)
            [piece] `{ $firstPiece }` (read as a `<{ $first }>`)
           *[one] a `<{ $first }>`
        } and { $secondKind ->
            [emptyContent] an empty list of content
            [group] a `<group>` of { $secondCount } components
            [item] the items of a `<{ $second }>` (each of { $secondCount } components)
            [piece] `{ $secondPiece }` (read as a `<{ $second }>`)
           *[one] a `<{ $second }>`
        }. Give each type a `<repeat>` of its own{ $suggestText ->
            [yes] , or write `type="text"` to read the text written in `for` as text
           *[other] {""}
        }.
    }

# A `<sort>` or `<sortIndices>` ($component) of an item holding several
# components, which has nothing to be compared by (LISTS-2.5). The item is
# described by $itemKind: "group", a `<group>` of $itemCount components, or
# "item", the items of the collection $item, each holding $itemCount
# components. The message names what to write instead: a `<collect>` of the
# components, of the tag $firstType of the first of them (a name after the
# collection names nothing, LISTS-2.3); and, for a `<sort>`, a `<shuffle>`, which
# keeps them together.
sort-item-of-several = { $itemKind ->
        [item] `<{ $component }>` can't compare the items of a `<{ $item }>`, each of { $itemCount } components. To sort their components, sort a `<collect>` of them (`<collect componentType="{ $firstType }" from="$r"/>` of a repeat `r`).
       *[group] `<{ $component }>` can't compare a `<group>` of { $itemCount } components. To sort its components, sort a `<collect>` of them (`<collect componentType="{ $firstType }" from="$g"/>` of a group `g`), or write them in the `<{ $component }>` without the group.
    }{ $component ->
        [sort] {" "}Use `<shuffle>` to keep each item's components together.
       *[other] {""}
    }

# A reference to a name declared in the branches of a `<conditionalContent>`
# (its `<case>`s and its `<else>`), of a `<select>` that picks one (its
# `<option>`s), or of the items of a `<repeat>`'s `for` (REPEATS-2.1), where some
# branch has no component of that name: what it names would change with the
# branch shown, so it is an error (CHOICES-1.5), shown in the reference's place. The
# arguments are those of `reference-name-missing-in-branch`, which this
# replaces. $kind is `property` when $name is a property after a name,
# $holder, that is a collection in every branch, with different tags
# (whether or not its item types match; CHOICES-1.5), and the tag it has
# in that branch, $holderType, which stays in English, has no such property;
# $branch is then `case`, `else` or `option`.

reference-name-missing-in-some-branch = `{ $reference }` can't be used: { $branch ->
        [else] the `<else>`
        [option] option { $ordinal }
        [item] item { $ordinal } of the `for`
        [someItem] an item of the `for`
       *[case] case { $ordinal }
    } of { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } { $kind ->
        [property] has `{ $holder }` as a `<{ $holderType }>`, which has no property `{ $name }`, so what it names would change with what is shown. Use a property `{ $holder }` has in every { $branch ->
            [option] option
           *[other] case
        }.
       *[name] has no `{ $name }`, so what it names would change with what is shown. Give it one, or use a name every { $branch ->
            [option] option
            [item] item
            [someItem] item
           *[other] case
        } has.
    }

# A reference to a name the branches of a `<conditionalContent>`, a one-pick
# `<select>` or the items of a `<repeat>`'s `for` each declare as a
# collection, where the type of the items of one of them, a `<$tag>` (the
# value `unknown` when not known), can't be read when the document loads: whether its items
# are of one type in every branch can't be checked (CHOICES-1.5). The
# reference shows the collection shown. The branch and container arguments
# are those of `reference-name-missing-in-some-branch`. $remedy is what makes
# the items readable: `componentType` on the `<collect>` (`componentType`),
# `type` on the `<repeat>`, which types its value (`type`), or else items of
# a type the load reads (`items`): a `<sort>`'s or `<shuffle>`'s `type` types
# only the text written in it.

reference-name-item-type-unreadable = `{ $reference }`: the type of the items of `{ $name }` in { $branch ->
        [else] the `<else>`
        [option] option { $ordinal }
        [item] item { $ordinal } of the `for`
        [someItem] an item of the `for`
       *[case] case { $ordinal }
    } of { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } can't be read when the document loads, so it can't be checked to be the same in every { $branch ->
        [option] option
        [item] item
        [someItem] item
       *[other] case
    }. { $remedy ->
        [componentType] Write `componentType` on the `<collect>` to say which, such as `componentType="math"`.
        [type] Write `type` on the `<repeat>` to say which, such as `type="math"`.
       *[items] Give { $tag ->
            [unknown] it
           *[other] the `<{ $tag }>`
        } items whose type is known: write `componentType` on a `<collect>` it reads, or name components of one type.
    }

# As `reference-name-missing-in-some-branch`, where two branches declare $name
# with different tags, $firstType and $secondType, which stay in English. The
# arguments are those of `reference-name-types-differ-in-branches`, which this
# replaces. $branch is `case`, `option` or `item`. $kind is `items` when each
# branch declares $name as a collection whose items are of one type, and two
# of those item types, $firstItemType and $secondItemType, differ (a
# collection is compared by its item type, not its tag, CHOICES-1.5);
# they stay in English. An item type is `iteration` for a `<repeat>` whose
# iteration isn't one component (LISTS-1.3).

reference-name-type-changes-with-branch = `{ $reference }` can't be used: `{ $name }` { $kind ->
        [items] holds { $firstItemType ->
            [iteration] iterations that aren't one component
           *[other] `<{ $firstItemType }>` items
        } in one { $branch ->
            [option] option
            [item] item of the `for`
           *[other] case
        } of { $hasName ->
            [true] `{ $container }`
           *[other] the `<{ $container }>`
        } and { $secondItemType ->
            [iteration] iterations that aren't one component
           *[other] `<{ $secondItemType }>` items
        } in another, so the type of its items would change with what is shown. Use the same type, or different names.
       *[tags] is a `<{ $firstType }>` in one { $branch ->
            [option] option
            [item] item of the `for`
           *[other] case
        } of { $hasName ->
            [true] `{ $container }`
           *[other] the `<{ $container }>`
        } and a `<{ $secondType }>` in another, so its type would change with what is shown. Use the same type, or different names.
    }

# An index into a `<select>` written with no options (`$s[1]`, bare or on a
# tag): it never picks anything, whatever the variant, so the reference can
# never give anything (DIAGNOSTICS-2.7), an error at load in its place. $name is the
# select's name when $hasName is `true`. $reference is the reference as
# written, with its `$`.

reference-index-into-select-of-no-options = `{ $reference }` can't be used: { $hasName ->
        [true] `{ $name }` is a `<select>`
       *[other] the `<select>` it names is one
    } with no options, so it never picks anything and an index into it names nothing. Give it options, or remove the reference.

# A reference that names no component: no component it can reach has its
# name ($kind `name`, $name the name as written: a typo, a name never given,
# or one given only inside a repeat or a select, reached through an index),
# or a literal index in it is not a whole number from 1 ($kind
# `index`, `$l[0]`). The DoenetML alone shows it can never name anything
# (DIAGNOSTICS-2.7), so it is an error at load, shown in its place, bare or on a tag.
# $reference is the reference as written, with its `$`. $suggestion is a name
# of the document it differs from only in case, when $hasSuggestion is
# `true`; $name and $suggestion stay as written.

reference-names-nothing = `{ $reference }` names nothing: { $kind ->
        [index] an index written as a number must be a whole number from 1.
       *[name] no component named `{ $name }` can be reached from where it is written.{ $hasSuggestion ->
            [true] {" "}Did you mean `{ $suggestion }`?
           *[other] {" "}Check its spelling, or give the component it should name that name.
        }
    }

# A reference whose name names more than one component where it is written:
# the DoenetML alone shows it can never name one (DIAGNOSTICS-2.7), so it is an error at
# load, shown in its place. $reference is the reference as written, with its
# `$`.

reference-names-several = `{ $reference }` names nothing: more than one component has that name where it is written, so it names none of them. Give them different names.

# A property the component a reference names does not have, where the tag of
# that component is written in the DoenetML (`$m.bogus` of a `<math>`, or
# `$c.creditAchieved` of a `<cascade>`): it can never name anything (DIAGNOSTICS-2.7), so
# it is an error at load, shown in its place, bare or on a tag.
# $reference is the reference as written, with its `$`; $componentType the tag
# name and $property the property as written, which stay as written.
# $suggestion is the reference with the property spelled as the component has
# it, when $hasSuggestion is `true`.

reference-property-not-on-component = `{ $reference }` names nothing: a `<{ $componentType }>` has no property `{ $property }`.{ $hasSuggestion ->
        [true] {" "}Did you mean `{ $suggestion }`?
       *[other] {""}
    }

# An index after a `<conditionalContent>` or a `<select>` that picks one,
# which reaches into what the case or pick shown holds (CHOICES-1.8), where that
# would mean something different with what is shown (CHOICES-1.5): $reason is
# `several` when an option or case holds several components ($ordinals lists
# the options, or the cases, not the `<else>`, that do, and $withElse is
# `true` when the `<else>` does too), and `types` when they hold single
# components of different tags, $firstType and $secondType, which stay in
# English. $reference is the reference as written, with its `$`.
# $container is the container's name when $hasName is `true`, else its tag
# name. $branch is `option` or `case`. $byReference is `true` when one that
# holds several is a `<group>` made from a reference, $source, as written
# (`$g`); `h` and `P` are example names.

reference-index-into-branches = `{ $reference }` can't be used: an index after { $hasName ->
        [true] `{ $container }`
       *[other] the `<{ $container }>`
    } reaches into what the { $branch ->
        [option] pick
       *[case] case shown
    } holds, which must be one component of one type in every { $branch ->
        [option] option
       *[case] case
    }, and { $reason ->
        [types] one holds a `<{ $firstType }>` and another a `<{ $secondType }>`
       *[several] { $branch ->
            [option] { $ordinalsCount ->
                [one] option { $ordinals } holds
               *[other] options { $ordinals } hold
            }
           *[case] { $withElse ->
                [true] { $ordinalsCount ->
                    [0] the `<else>` holds
                    [one] case { $ordinals } and the `<else>` hold
                   *[other] cases { $ordinals } and the `<else>` hold
                }
               *[other] { $ordinalsCount ->
                    [one] case { $ordinals } holds
                   *[other] cases { $ordinals } hold
                }
            }
        } several
    }. { $reason ->
        [types] Hold one type in each.
       *[several] { $byReference ->
            [true] To use a component inside, write the group as `<group name="h" extend="{ $source }"/>` in each, and refer to the component by both names, such as { $hasName ->
                [true] `${ $container }.h.P`
               *[other] `.h.P` after the `<{ $container }>`
            }: a name inside `{ $source }` is the copy's own, and isn't found from { $hasName ->
                [true] `{ $container }`
               *[other] the `<{ $container }>`
            } alone.
           *[other] To use a component inside, give it a name in each and refer to it by that name.
        }
    }

# A `weight` written on a section, paragraph, list or other container that
# does not aggregate its scores. Such a container is looked through: its
# answers count individually, so its own weight has no effect. DoenetML names
# (`weight`, `aggregateScores`, `<problem>`) stay in English.
weight-ignored-without-aggregate-scores = This `weight` is ignored: the answers inside count individually, because scores are not aggregated here. To count them together as one part with this weight, add `aggregateScores`, or use a `<problem>`, which aggregates by default.

# A `weight` below 0, written as a number (an error) or a reference to a
# number nothing changes (a warning): it counts as 0. `weight` stays in
# English.
weight-below-zero = This `weight` is below 0, so it counts as 0. Write a weight of 0 or more.
weight-below-zero-counts-zero = This `weight` is below 0, so it counts as 0. Write a weight of 0 or more.

## `<parsons>`

# Translators: `<parsons>`, `<block>` and `<anyOrder>` are DoenetML tags, and
# `indent`, `maxIndent`, `layout` and `horizontal` are attribute names and
# values; all stay in English.
parsons-no-solution-blocks =
    This `<parsons>` has no `<block>` that belongs in the solution, so it can never be marked correct. Add at least one `<block>` that is not a distractor.

parsons-distractor-in-any-order =
    A distractor `<block>` inside `<anyOrder>` is treated as an ordinary distractor; `<anyOrder>` only groups blocks that belong in the solution.

# $indent is the indent the author gave a block; $maxIndent is the largest
# indent a student can apply.
parsons-indent-out-of-range =
    A `<block>` has indent { $indent }, but a student can only indent from 0 to { $maxIndent }, so this problem cannot be solved. Change the block's `indent` or the `maxIndent` of the `<parsons>`.

parsons-nested-any-order = An `<anyOrder>` cannot be nested inside another `<anyOrder>`.

parsons-block-outside-parsons =
    A `<block>` must be a child of `<parsons>`, or of an `<anyOrder>` inside one.

parsons-horizontal-ignores-indent =
    Indentation is not used when `layout` is `horizontal`, so the `indent` of the blocks was ignored.

# $length is the number of characters in a block's text; $max is the
# recommended limit.
parsons-horizontal-block-too-long =
    A `<block>` has { $length } characters. Blocks longer than { $max } characters are hard to arrange when `layout` is `horizontal`; shorten it or use the vertical layout.

parsons-any-order-too-few =
    An `<anyOrder>` needs at least two blocks that belong in the solution; with fewer it has no effect.

parsons-single-solution-block =
    This `<parsons>` has only one `<block>` that belongs in the solution, so there is nothing for a student to put in order.

parsons-empty-block = A `<block>` has no content, so a student sees an empty block.

# $text is the shared content of the two blocks, which is never translated.
parsons-duplicate-blocks =
    Two blocks have the same content ({ $text }), so a student cannot tell them apart and an answer that looks correct may be marked incorrect. Make them different, or put them next to each other inside an `<anyOrder>`.

tabular-column-cells-ignored =
    The `<cell>`s of a `<column>` in a `<tabular>` are ignored, because a `<tabular>` is built row by row. Put the cells in `<row>`s, and use the `<column>` only for its width, alignment and borders.

# --- The cells core's own diagnostics (codes `cells-…`) ---------------------
#
# Component and attribute names in backticks are DoenetML and stay in English.

collect-missing-from-or-component-type =
    A `<collect>` needs a `from` reference and a `componentType`.

select-from-sequence-coprime-ignored-for-one =
    `coprime` is ignored, because only one number is selected.

circle-through-points-in-a-line =
    No circle goes through three points that lie on one line.

# A warning at `variables`. $inputs is `numInputs`, a count, fewer than the
# variables named. `<function>`, `variables` and `numInputs` stay in English.
function-variables-past-inputs =
    { $inputs ->
        [one] This `<function>` has 1 input, the first of its `variables`, and the others are constants in it.
       *[other] This `<function>` has { $inputs } inputs, the first { $inputs } of its `variables`, and the others are constants in it.
    } Write a larger `numInputs`, or leave the others out of `variables`.

function-formula-ignored =
    The formula of this `<function>` is ignored: `through`, `minima`, `maxima` or `extrema` give its values. Remove the formula or those attributes.

# What is written in a `<curve>` and does nothing there. $reason is
# `controls` for a `<bezierControls>` in a curve with no `through`, and
# `function` for a function or a formula in one with `through`.
curve-content-ignored = { $reason ->
        [controls] `<bezierControls>` is ignored: it shapes a curve that goes through points, and this `<curve>` has no `through`. Remove it, or write `through`.
       *[function] This function or formula is ignored: `through` gives the points of this `<curve>`. Remove it, or remove `through`.
    }

line-through-one-point-twice =
    The two points this `<line>` goes through are the same point, so they do not make a line.

parabola-through-points-above-one-another =
    Two points this `<parabola>` is given stand one above the other, so no parabola goes through them.

parabola-through-points-may-stand-above-one-another =
    A reader can set where this `<parabola>`'s points are: while two of them stand one above the other, no parabola goes through them, and it is blank.

angle-lines-never-meet =
    The two lines of this `<angle>` never meet at one point, so it has no measure and is not drawn.

angle-lines-may-not-meet =
    The two lines of this `<angle>` don't meet at one point. Until a reader moves a point so that they do, the angle has no measure and is not drawn.

cobweb-polyline-point-invalid =
    The `initialPoint` or `defaultPoint` of this `<cobwebPolyline>` is not a point, so it is undefined.

label-labels-nothing =
    This `<label>` labels nothing, so it is shown as text. Write it inside what it labels, or name that with `for`.

ref-no-text =
    This `<ref>` has no content, and what it links to has no title or number to show, so it shows ???. Write the link's text inside the `<ref>`.

spreadsheet-cell-displaced =
    This `<cell>` is not shown, because a later cell is placed at the same row and column.

style-definitions-not-needed =
    `<styleDefinitions>` is not needed. Write its `<styleDefinition>`s without it.

# Something past what can be computed, or not supported yet. Several
# situations share this message. $limit is a whole number, given only when
# $hasLimit is `true`; $componentType is a DoenetML tag and stays in English.
cells-limit-reached =
    { $hasLimit ->
        [true] This `<{ $componentType }>` needs more than can be computed, so part of it is missing. The limit is { $limit }.
       *[other] This `<{ $componentType }>` needs something that is not supported yet, so part of it is missing.
    }

# References. $reference is always the reference as the author wrote it, with
# its `$`; it and every tag and attribute name stay as written.

reference-goes-too-far =
    `{ $reference }` can't be used: what it writes after the name names nothing there, or goes further than is supported yet.

# $reference is written with its `$$`, such as `$$s`; `$$f(2)` is an example.
reference-evaluates-nothing =
    `{ $reference }` evaluates nothing: `$$` calls a function at the inputs in parentheses after it, as `$$f(2)`. A value is named with one `$`.

# $name is a name an older version made for an entry, such as `x1`; `$P` and
# `$g` are example names.
reference-entry-by-made-name =
    `{ $reference }` reads an entry by the name made for it, `{ $name }`, which is deprecated. Read it by an index instead, such as `$P.xs[2]` for the second coordinate of a point or `$g.vertices[2]` for the second vertex of a polygon.

# $name and $to are property names: the one written, and the one to write.
reference-renamed-property =
    `{ $reference }` reads the property `{ $name }`, which is deprecated. Use `{ $to }` instead.

reference-has-no-value =
    `{ $reference }` has no value to read here. To read one of its properties, write the property's name after a `.`.

reference-index-form-unsupported =
    `{ $reference }` can't be used: an index of this form is not supported here yet. Write a whole number, the index of a repeat, or one reference to a number.

reference-index-where-no-entries =
    `{ $reference }` names nothing: an index selects among what a component makes, such as the entries of a list or the iterations of a repeat, and what it follows here has none.

# $count, given only when $holds is `some`, is how many entries, items,
# iterations or picks what the index follows has; it has none when $holds is
# `none`.
reference-index-past-the-end =
    { $holds ->
        [some] `{ $reference }` names nothing: the largest index there is { $count }.
        [none] `{ $reference }` names nothing: what its index follows has nothing to select.
       *[unknown] `{ $reference }` names nothing: its index is past the end.
    }

# $count is how many components the iteration holds.
reference-iteration-of-several =
    `{ $reference }` names an iteration that holds { $count } components, so it doesn't say which. Give the component a name, and write that name after a `.`.

reference-to-component-in-error =
    `{ $reference }` names a component with an error of its own, so nothing can be made from it. Correct that error first.

# The reference is given whole to an attribute, $property, of a
# `<{ $componentType }>`. $reason is `list` when it names a list, where the
# attribute takes one text; `notText` when the attribute takes a text and the
# reference names something else; and `text` when the reference names a text and
# the attribute takes something else.
reference-value-of-other-type =
    { $reason ->
        [list] `{ $reference }` can't be the `{ $property }` of a `<{ $componentType }>`: it is a list, and one text is needed.
        [notText] `{ $reference }` can't be the `{ $property }` of a `<{ $componentType }>`: it is not a text, and a text is needed.
       *[text] `{ $reference }` can't be the `{ $property }` of a `<{ $componentType }>`: it is a text, and another type of value is needed.
    }

# $componentType is the tag that can't be copied, or `none` when it is
# something inside the copy.
copy-unsupported =
    { $componentType ->
        [none] This can't be copied: something in it can't be copied yet.
       *[other] A `<{ $componentType }>` can't be copied.
    }

# A reference gives $got values where $expected are needed: to the attribute
# $property of a `<{ $componentType }>`, or, when $componentType is `none`,
# somewhere with no name.
reference-value-count =
    { $componentType ->
        [none] The reference gives { $got ->
            [one] { $got } value
           *[other] { $got } values
        }, and { $expected ->
            [one] { $expected } is
           *[other] { $expected } are
        } needed.
       *[other] The reference gives { $got ->
            [one] { $got } value
           *[other] { $got } values
        }, and the `{ $property }` of a `<{ $componentType }>` needs { $expected }.
    }

# $depth is a whole number, 2 or more.
repeat-count-reads-iterations =
    How many iterations this makes depends on a value inside the iterations of another repeat, so a change to that value takes { $depth } passes instead of one, which can be slow.

type-depends-on-itself =
    The type of this depends on itself, so it can't be decided.

# $types is a list of tags, such as `<math>, <text>`.
type-from-several =
    This takes its type from what it refers to, which is of more than one type ({ $types }). Give them one type.

# One value compared with (`$compare` is `equal`) or ordered against
# (`ordered`) a list. $list is the list as written (`<list>`) or the
# reference to it, with its `$`, and stays as written. $held is `none` for
# a list written with no items, else `several`. $suggestInput is `true`
# where the one value is a plain math input.
list-compared-never-equal =
    { $held ->
        [none] { $compare ->
            [ordered] `{ $list }` is written with no items, so one value is never ordered against it.
           *[other] `{ $list }` is written with no items, so one value is never equal to it.
        }
       *[other] { $compare ->
            [ordered] `{ $list }` holds several values: one value can't be ordered against it.
           *[other] `{ $list }` holds several values, and one value is never equal to it.{ $suggestInput ->
                [true] {" "}To compare a list entered, write `<mathInput list>`.
               *[other] {""}
            }
        }
    }

list-compared-may-be-one =
    { $compare ->
        [ordered] `{ $list }` holds a number of values that can change: one value is ordered against it only while it holds one.
       *[other] `{ $list }` holds a number of values that can change: one value is equal to it only while it holds one.
    }

list-compared-part-of-the-credit =
    `{ $list }` holds several values, compared with one: with `matchPartial` it can earn part of the credit, never all of it.{ $suggestInput ->
        [true] {" "}To compare a list entered, write `<mathInput list>`.
       *[other] {""}
    }

# $reason says what would make the list of lists: a `repeat`, a `collect` or a
# `select` ($reference, as written, or its tag), or a `group`, or the `case` of a conditional, written in the
# list. $suggestion, for `collect`, is it with an index.
list-of-lists-unsupported =
    { $reason ->
        [repeat] `{ $reference }` would make a list of lists, which is not supported yet: each of its iterations holds a list. Write the values without the inner list.
        [collect] `{ $reference }` would make a list of lists, which is not supported yet: each component it gathers is a list. Name one by its index, as `{ $suggestion }`, or gather the values by their own type.
        [select] `{ $reference }` would make a list of lists, which is not supported yet: each option it picks holds a list. Name one pick by its index for that list's items.
        [iteration] This iteration holds several values, so it can't be one item of the list: a list of lists is not supported yet. Write the iteration's values in a `<list>`, or name one of them.
        [case] A case of this `<conditionalContent>` holds several values, so it can't be one item of the list: a list of lists is not supported yet. Write the case's values in a `<list>`.
       *[group] This `<group>` holds several values, so it can't be one item of the list: a list of lists is not supported yet. Write the list, or the values, without the `<group>`.
    }

# $reason is `maxNumber` when that attribute is 0, else `holdsNone`:
# $reference, what the `<collect>` gathers from, holds no
# `<{ $componentType }>`.
collect-gathers-nothing =
    { $reason ->
        [maxNumber] This `<collect>` gathers nothing: its `maxNumber` is 0.
        [neverShown] This `<collect>` gathers nothing: `{ $reference }` is only in a case whose `condition` is `false`.
        [notInEvery] This `<collect>` gathers nothing while a case or an option with no `{ $reference }` is shown.
       *[holdsNone] This `<collect>` gathers nothing: `{ $reference }` holds no `<{ $componentType }>`.
    }

collect-numbers-may-change =
    A reader can change whether a math here is a number. This `<collect>` gathers it only while it is one.

# $componentType is `constrainTo` or another tag that holds an object a point
# is kept on; `$line` is an example name.
constraint-has-no-object =
    `<{ $componentType }>` has no object to constrain the point to, so it is left out. Write the object in it, such as `<{ $componentType }>$line</{ $componentType }>`.

# An attribute that does nothing as written. $attribute and $because, another
# attribute, are attribute names, which stay in English, as do the tags.
# $reason says why: `beside`, $because decides instead; `extra`, $attribute
# lists more points than are used, which are the first $used (a number, 2 or
# 3); `coordinates`, the attributes $attributes (an "and" list such as
# "`x` and `y`", each in backticks) give every coordinate $attribute lists;
# `measureWritten`, an angle's `chooseReflexAngle` beside a measure written;
# `measureGiven`, an angle's `through` of three points or `betweenLines` of
# two lines, whose second side the measure in $because places instead;
# `sized`, a regular polygon's measure, which the points written (`vertices`
# and `center`) already size it by; `extendedAngle`, an angle's
# `chooseReflexAngle` on an extend, which is its source's angle; `extendPlaces`,
# the points (`through`) or lines (`betweenLines`) on an extend of an angle
# past the first $used, which only place it; and the others, each its own
# situation.
attribute-does-nothing =
    { $reason ->
        [beside] The `{ $attribute }` attribute is ignored, because `{ $because }` takes its place.
        [extra] Only the first { $used } points written in `{ $attribute }` are used. The rest are ignored.
        [corners] The `{ $attribute }` attribute is ignored, because the corners and center written already place the rectangle.
        [ratio] The `{ $attribute }` attribute is ignored: with `identicalAxisScales` and this `aspectRatio`, the range must be longer. Leave out one of the four bounds, or the `aspectRatio`.
        [maths] The `{ $attribute }` attribute is ignored, because maths have no order to sort them by.
        [award] The `{ $attribute }` attribute is ignored: this choice's `<answer>` has an `<award>`, which gives the credit.
        [problem] The `{ $attribute }` attribute is ignored: this `<answer>` holds only a `<parsons>`, which has no type.
        [graphInGraph] The `{ $attribute }` attribute is ignored, because a graph in a graph is drawn on the outer graph's axes.
        [set] The `{ $attribute }` attribute is ignored, because a set's elements have no positions.
        [ordered] The `{ $attribute }` attribute is ignored: without `matchPartial`, nothing compared here is unordered.
        [alreadyChosen] The `{ $attribute }` attribute is ignored, because another choice already starts chosen.
        [firstShown] Of several choices with `{ $attribute }`, only the first one shown starts chosen, which the shuffle decides.
        [overspecified] The `{ $attribute }` attribute is ignored, because the `from`, `to` and `step` written already say which values the sequence has.
        [coordinates] The `{ $attribute }` attribute is ignored, because { $attributes } give every coordinate it lists.
        [sized] The `{ $attribute }` attribute is ignored, because the points written already place and size the polygon.
        [measureWritten] The `{ $attribute }` attribute is ignored, because the angle's measure is written, which is kept as it is.
        [measureGiven] Only the first side `{ $attribute }` gives is used, because `{ $because }` gives the measure, which places the second. The rest is ignored.
        [extendedAngle] The `{ $attribute }` attribute is ignored: an extend is its source's angle, as its source has chosen it. Write a `copy` for an angle of its own.
        [extendPlaces] { $attribute ->
            [through] Only the first { $used } points written in `{ $attribute }` are used: an extend is its source's angle, which they only place.
           *[other] Only the first line written in `{ $attribute }` is used: an extend is its source's angle, which it only places.
        } The rest are ignored.
        [seriesX] The `{ $attribute }` attribute is ignored: only a line or a scatter chart draws a value at an `x`.
        [names] Only the first { $used } names in `{ $attribute }` are used, one for each position of the chart. The rest are ignored.
        [numberedAxis] The `{ $attribute }` attribute is ignored, because this chart's horizontal axis is numbered by its series' `x`.
        [namedAxis] The `{ $attribute }` attribute is ignored, because this chart's horizontal axis has names, not numbers. Give a `<series>` an `x` to number it.
       *[tabular] The `{ $attribute }` attribute is ignored: a `<tabular>` is built row by row, in the order written.
    }

# $value is what the author wrote for $attribute, an attribute name. $wanted
# says what the attribute takes; for `whole`, a whole number from
# $least to $most; for `outputs`, a function's `numOutputs`, only
# $least, a whole number; for `brackets`, it is a list of points or combinations;
# for `trigger`, $attribute names a `<$componentType>`, no action or input.
attribute-value-not-taken =
    { $wanted ->
        [notNegative] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes a number 0 or more.
        [positive] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes a number above 0.
        [finite] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes a finite number.
        [numbers] Not every entry of `{ $attribute }`, `{ $value }`, is a number. The values beside the entries that aren't are not drawn.
        [letters] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes letters, such as `a` or `AB`.
        [whole] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes a whole number from { $least } to { $most }.
        [place] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes a whole number from 1, or letters, where `A` is 1.
        [letterStep] `{ $attribute }` can't be `{ $value }`, so it is ignored. A sequence of letters steps by a whole number other than 0.
        [letterLength] `{ $attribute }` can't be `{ $value }`, so it is ignored: no whole `step` makes that many letters from `from` to `to`.
        [symbol] `{ $attribute }` can't be `{ $value }`. It takes one symbol, such as `x` or `x_1`.
        [points] Not every entry of `{ $attribute }`, `{ $value }`, is a point whose coordinates are numbers, such as `(1, 2)`. The entries that aren't are ignored.
        [outputs] `{ $attribute }` can't be `{ $value }`, so it is ignored. It takes the number of outputs the function's formula has, { $least }.
        [brackets] The brackets in `{ $attribute }` don't all match, so it can't be read. Write each entry in brackets of its own, as in `(1, 2) (3, 4)`.
        [reference] `{ $attribute }` can't be `{ $value }`. It takes a reference, such as `$x`.
        [some] `{ $attribute }` is empty, and it needs a value.
        [trigger] `{ $attribute }` names a `<{ $componentType }>`, which is no action or input: nothing it does triggers this.
       *[other] `{ $attribute }` can't be `{ $value }`.
    }

# $value is what the author wrote for $attribute, an attribute name, and
# $allowed the words it takes, such as `left, right`; all stay in English.
attribute-value-not-a-keyword =
    `{ $attribute }` can't be `{ $value }`, so it is ignored. The values it takes are: { $allowed }.

# The units stay as written.
attribute-value-not-a-size =
    `{ $attribute }` can't be `{ $value }`, so it is ignored. A size is a number of pixels (`300px` or `300`), a percentage (`50%`), or a length in `in`, `cm`, `mm`, `pt` or `em`, and is not negative.

# $value is what the author wrote for $attribute, a style's attribute; $takes
# says what it takes, and for `keyword` $allowed lists the words.
style-value-not-taken =
    { $takes ->
        [number] `{ $attribute }` can't be `{ $value }`, so the style's own is used. It takes a number.
        [opacity] `{ $attribute }` can't be `{ $value }`, so the style's own is used. It takes a number from 0 to 1.
        [notNegative] `{ $attribute }` can't be `{ $value }`, so the style's own is used. It takes a number 0 or more.
        [boolean] `{ $attribute }` can't be `{ $value }`, so the style's own is used. It takes `true` or `false`.
        [keyword] `{ $attribute }` can't be `{ $value }`, so the style's own is used. The values it takes are: { $allowed }.
       *[color] `{ $attribute }` can't be `{ $value }`, so the style's own is used. It takes a color: a CSS color name, a hex color, `rgb()`, `hsl()` or `lch()`.
    }

# An attribute that nothing in $componentType reads. $reason is `reference`
# when only a value given by a reference isn't read; `child` when the tag
# takes it as a child, $child its tag (`<graph shortDescription="…">`).
attribute-unsupported =
    { $reason ->
        [reference] The `{ $attribute }` of `<{ $componentType }>` can't be given by a reference yet, so it is ignored. Write its value.
        [child] `<{ $componentType }>` does not use the `{ $attribute }` attribute, so it is ignored. Write it as a child of the `<{ $componentType }>` instead: `<{ $child }>…</{ $child }>`.
       *[other] `<{ $componentType }>` does not use the `{ $attribute }` attribute, so it is ignored.
    }

slider-range-empty =
    This `<slider>` takes no value: its `from`, { $from }, is above its `to`, { $to }.

# A slider whose `from` or `to` a reader enters, which they can make
# `from` above `to`: an info at load (DIAGNOSTICS-2.9).
slider-reader-can-empty =
    A reader can make this `<slider>`'s `from` greater than its `to`: while it is, the slider takes no other value and stays at its `from`.

# Its content is math, but no subset of the real numbers, such as `(a, b)`.
subset-of-reals-not-a-subset =
    This `<subsetOfReals>` doesn't hold a subset of the real numbers, so it is a blank, `＿`. Write one, such as `(1, 2]`, `{"{"}3{"}"}` or `x > 1`.

# Its content reads an input, which can hold anything: an info at load
# (DIAGNOSTICS-2.9).
subset-of-reals-may-be-none =
    This `<subsetOfReals>` is read from what a reader enters. While that is not a subset of the real numbers, it is a blank, `＿`.

clamp-number-range-empty =
    No value is in the range of this `<{ $componentType }>`: its `lowerValue`, { $lower }, is above its `upperValue`, { $upper }.

wrap-number-range-empty =
    This `<{ $componentType }>` has nothing to wrap into: its `lowerValue`, { $lower }, is not below its `upperValue`, { $upper }.

random-numbers-range-empty =
    This `<{ $componentType }>` has no value to draw: its `from`, `step`, `to` and `exclude` leave none.

# The situation of `choice-parameter-reader-changeable`, where what the
# reference reaches isn't one component a reader changes.
choice-parameter-may-change =
    `{ $attribute }` of `<{ $componentType }>` reads `{ $reference }`, which may change after the document loads. What a random selection chooses from must come from what the author wrote.

# $axes says which bounds: `x`, `y` or `both` of a graph, or `line` for the
# ends of a `<subsetOfRealsInput>`'s number line. $bounds is `equal` for an
# error, where a minimum equals its maximum and there is no range to draw,
# and `reversed` for an info, where a minimum is greater than its maximum
# and the axis is drawn reversed.
graph-bounds-cross =
    { $bounds ->
        [equal] { $axes ->
            [x] This `<graph>`'s `xMin` and `xMax` are equal: there is no range to draw.
            [y] This `<graph>`'s `yMin` and `yMax` are equal: there is no range to draw.
            [line] This input's `xMin` and `xMax` are equal: there is no line to draw.
           *[both] This `<graph>`'s `xMin` and `xMax`, and its `yMin` and `yMax`, are equal: there is no range to draw.
        }
       *[reversed] { $axes ->
            [x] This `<graph>`'s `xMin` is greater than its `xMax`, so its x-axis is drawn reversed.
            [y] This `<graph>`'s `yMin` is greater than its `yMax`, so its y-axis is drawn reversed.
            [line] This input's `xMin` is greater than its `xMax`, so its line is drawn reversed.
           *[both] This `<graph>`'s `xMin` is greater than its `xMax`, and its `yMin` greater than its `yMax`, so both axes are drawn reversed.
        }
    }

# $attribute is the attribute a position is read from, or "content" for
# the element's content; $componentType is its tag.
position-from-input =
    { $attribute ->
        [content] This `<{ $componentType }>`'s position is read from what a reader enters: while that isn't coordinates, it isn't drawn.
       *[other] `{ $attribute }` is read from what a reader enters: while that isn't coordinates, this `<{ $componentType }>` isn't drawn.
    }

# $componentType is `constrainToAngles` or `attractToAngles`. `center` is an
# attribute name and stays in English.
constraint-center-from-input =
    `center` is read from what a reader enters: while that isn't coordinates, this `<{ $componentType }>` does nothing.

# $componentType is `constrainToAngles` or `attractToAngles`.
constraint-angle-from-input =
    An angle of this `<{ $componentType }>` is read from what a reader enters: while that isn't a number, it is ignored.

# $componentType is `line` or `circle`: a reader can drag the points it
# goes through to where they make none (two at one place, three in a line).
# $why is `apart` for a circle's two points beside a radius it writes,
# which a reader can drag farther apart than twice the radius.
shape-reader-can-unmake =
    { $why ->
        [apart] A reader can drag the two points this `<circle>` goes through farther apart than twice its radius, where no circle of that radius goes through them: while they are, the circle is blank.
       *[other]
            { $componentType ->
                [circle] A reader can drag the three points this `<circle>` goes through into one line, where no circle goes through them: while they are in one line, the circle is blank.
                [angle] A reader can move a point on a side of this `<angle>` to its vertex, where that side has no direction: while it is there, the angle has no measure and is not drawn.
                [regularPolygon] A reader can move the two vertices this `<regularPolygon>` is given to one place, where they make no polygon: while they are there, the polygon is blank.
               *[other] A reader can drag the two points this `<line>` goes through to one place, where they make no line: while they are there, the line is blank.
            }
    }

# Two points written at one place, which leave an <angle>'s side, or a
# <regularPolygon>'s, no direction.
shape-points-coincide =
    { $componentType ->
        [angle] A point on a side of this `<angle>` is the same point as its vertex, so the angle has no measure and is not drawn.
       *[other] The two vertices this `<regularPolygon>` is given are the same point, so they do not make a polygon.
    }

# An input bound to a graph's bound or scale, where the graph's `fixAxes` is
# read from a value that can change (`fixAxes="$b"`).
input-may-be-held = This input changes nothing while the graph's `fixAxes` holds what it is bound to, which a value that can change decides: what a reader enters then snaps back.

# A <bestFitLine>'s data read a point a coordinate of which a reader enters.
fit-data-from-input = `data` is read from what a reader enters. While a point there has a coordinate that is no number, it is left out of the fit.

# A best-fit line's `variables` names an input. $reference is the input's
# reference, DoenetML, which stays in English.
fit-variables-from-input = `variables` is read from `{ $reference }`, which a reader enters: while what they enter is not a symbol, the line's equation has its usual variable, `x` or `y`, in its place

# An <intersection> of the objects of a repeat or a collect, whose number
# a value a reader sets decides: it has points only while there are two.
intersection-objects-vary = How many objects this intersection holds can change: while it is not two, it has no points.

# A <matching> each of whose premises has a `hide` that a value a reader can
# change decides, or is hidden already.
matching-premises-may-hide = Values that can change can hide every `<premise>` in this `<matching>`: while they are all hidden, the reader has nothing to match and can earn no credit.

# A circle's radius reads its own center or through points, which a reader
# can drag; $through is `true` where it has points to go through.
radius-follows-drag =
    { $through ->
        [true] `radius` is read from where a reader can drag this circle. While that makes it negative, it is read as not written, and while it is too small for the points the circle goes through, there is no circle.
       *[other] `radius` is read from where a reader can drag this circle. While that makes it negative, it is read as not written.
    }

# A circle's radius reads a coordinate of a point a reader can drag.
radius-from-dragged-point = `radius` is read from a point a reader can drag. While that makes it negative, it is read as not written.

# $attribute is a shape's attribute of points, such as `vertices`, and
# $point the point written in it with a blank coordinate, such as `(,1)`;
# both stay as written.
point-blank-coordinate = `{ $attribute }` writes the point `{ $point }`, which has a blank coordinate, so that point is blank.

# $componentType is the tag, such as `point`, and $attribute the attribute
# that gives its coordinates whole, `coords`, or a vector's `displacement`;
# both stay in English.
coords-overridden-now = `x` and `y` give every coordinate of this `<{ $componentType }>` now, so `{ $attribute }`, which is read from what a reader enters, isn't used unless it gives more coordinates.

# $reference is the reference as written, such as `$mi`.
chart-value-from-input =
    `{ $reference }` is read from what a reader enters: while that isn't a number, it has no place on this chart.

# $minimum and $maximum are attribute names, such as `yMin` and `yMax`; they
# stay in English.
chart-bounds-crossed =
    `{ $minimum }` must be less than `{ $maximum }`, so both are ignored.

chart-value-past-bound =
    A value here lies past a bound of this chart's axes, or could, and isn't drawn while it does.

# $attribute is an attribute name, such as `yMax`; it stays in English.
chart-bound-may-hide =
    A reader can set `{ $attribute }` so that a value lies past it. The value isn't drawn then.

graph-bounds-may-cross =
    { $axes ->
        [x] A reader can set this `<graph>`'s `xMin` or `xMax`: while `xMin` is greater than `xMax`, the x-axis is drawn reversed, and while they are equal, the graph can't be drawn.
        [y] A reader can set this `<graph>`'s `yMin` or `yMax`: while `yMin` is greater than `yMax`, the y-axis is drawn reversed, and while they are equal, the graph can't be drawn.
        [line] A reader can set this input's `xMin` or `xMax`: while `xMin` is greater than `xMax`, its line is drawn reversed, and while they are equal, the line can't be drawn.
       *[both] A reader can set this `<graph>`'s bounds: while a minimum is greater than its maximum, that axis is drawn reversed, and while they are equal, the graph can't be drawn.
    }

# An `anchor` read from what a reader enters (a math input's value), which
# may be no point of the plane: while it is none, the anchor keeps none. An
# info at load (DIAGNOSTICS-2.9). `anchor` is DoenetML and stays in English.
anchor-may-be-no-point =
    `anchor` is read from what a reader enters. While that is no point, the anchor stays at the last point entered, or at (0,0) before any.

# What a <$componentType> constraint (a `<constrainTo>`) constrains to is
# made by a repeat whose count a reader enters; while it makes none, the
# constraint does nothing. An info at load (DIAGNOSTICS-2.2).
constraint-may-have-no-object =
    What this `<{ $componentType }>` constrains to is made as many times as a reader enters. While that makes none, it does nothing.

# $attribute of a <$componentType> is read from an input, which can hold
# anything; while it holds no value the attribute takes, the component has
# no values (a sequence is empty, a sampler draws nothing).
parameter-empty-while-unusable =
    `{ $attribute }` is read from what a reader enters. While that is no value it takes, this `<{ $componentType }>` has no values.

# A child a component reads once (a <title>, a <label>), $componentType, that
# a later one written beside it replaces (REFERENCES-1.7).
replaced-by-a-later-one =
    This `<{ $componentType }>` isn't used: a later one written beside it replaces it.

# $attribute is read from an input, which can hold anything. $default is the
# value used when $hasDefault is `true`; `blank` when the result is a blank;
# `unwritten` when it is read as not written; `nothingLeftOut` of a list of
# values to leave out (`exclude`); otherwise a style gives it.
attribute-default-while-unusable =
    { $hasDefault ->
        [true] `{ $attribute }` is read from what a reader enters. While that is no value it takes, `{ $default }` is used.
        [blank] `{ $attribute }` is read from what a reader enters. While that is no value it takes, the result is a blank, `＿`.
        [unwritten] `{ $attribute }` is read from what a reader enters. While that is no value it takes, it is read as not written.
        [nothingLeftOut] `{ $attribute }` is read from what a reader enters. What they enter that is none of the values leaves nothing out.
        [kept] `{ $attribute }` is read from what a reader enters. While that is blank, nothing is replaced.
        [blankEach] `{ $attribute }` is read from what a reader enters. While that is blank, each match is replaced with a blank, `＿`.
        [deleted] `{ $attribute }` is read from what a reader enters. While that is blank, each match is deleted.
        [betweenLetters] `{ $attribute }` is read from what a reader enters. While that is blank, the replacement is put before, between and after the letters.
       *[other] `{ $attribute }` is read from what a reader enters. While that is no value it takes, the style's own is used.
    }

# The parameters of a <matchesPattern>, or its pattern ($from), are read
# from an input, which can hold anything: an entry that is no variable is
# no parameter, and a parameter the pattern lacks matches a blank.
pattern-parameter-may-be-lacking =
    { $from ->
        [parameters] `parameters` is read from what a reader enters. While an entry is no variable, it is no parameter, and a parameter the pattern lacks matches a blank.
       *[pattern] The pattern is read from what a reader enters. While it lacks a parameter, that parameter matches a blank.
    }

choice-input-preselect-names-none =
    `preselectChoice` names no choice, so it is read as not written and nothing starts chosen.

# $text is the math as written. An operator with nothing on one side, such as
# `2+`; `()` is how a blank is written on purpose.
math-operand-missing =
    `{ $text }` has an operator with nothing on one side, so it holds a blank there. Write what is missing, or `()` for a blank on purpose.

# $text is the math written in a `<number>`.
number-holds-blank =
    A number can't hold a blank, and `{ $text }`, written in it, holds one. Write what is missing.

# $text is what was written. $reason is `reference` for a reference read in
# math that gives no single value, and `point` where a point is needed.
math-not-read =
    { $reason ->
        [reference] `{ $text }` can't be used in math here, because it doesn't give one value.
        [point] `{ $text }` can't be read as a point. Write a point as in `(1, 2)`.
       *[other] `{ $text }` can't be read as math.
    }

# $text is plain text compared in a `<boolean>`, with quotes around it.
text-compared-with-quotes =
    The quotes in `{ $text }` are part of the text compared. Write it without them to compare with the characters between them.

# `isResponse` is an attribute name.
is-response-outside-award =
    `isResponse` on `<{ $componentType }>` is ignored: it marks a response only on a component written in an `<award>`.

# $codes lists the feedback codes with no definition, each in backticks.
feedback-codes-undefined =
    No feedback is defined for { $codes }. Write a `<feedbackDefinition>` for each code that is not built in.

# $reason is `noCount`, `noFunction` or `noInitialValue` when that attribute isn't written, and
# `initialValue` when the initial value's $found entries aren't as many as the
# function's $expected inputs.
function-iterates-none =
    { $reason ->
        [noCount] This `<functionIterates>` makes no iterates: it needs `numIterates`, how many to make.
        [noFunction] This `<functionIterates>` makes no iterates: it needs `function`, the function to iterate.
        [noInitialValue] This `<functionIterates>` makes no iterates: it needs `initialValue`, the value its function is first applied to.
        [readerSizes] The function or the initial value is read from what a reader enters. While the function's inputs, its outputs and the initial value's entries don't agree in number, the iterates are blank.
       *[initialValue] The iterates are blank: the function takes { $expected ->
            [one] { $expected } input
           *[other] { $expected } inputs
        }, and the initial value has { $found ->
            [one] { $found } entry
           *[other] { $found } entries
        }.
    }

# $children is a list of tags or pieces of text.
side-by-side-child-not-a-block =
    Each panel of a `<sideBySide>` is a block, and these children are not blocks: { $children }. Put them in a `<stack>`.

# $componentType is a math tag, such as `m`; `forAnswer` is an attribute.
answer-inside-math =
    An `<answer>` inside `<{ $componentType }>` is not drawn. Write an input in the math, and outside it an `<answer>`, which the input names with `forAnswer`.

# $componentType is an action's tag, such as `updateValue`. $reason says why it
# can never act, each its own situation: `fixed`, nothing its target reaches can
# change; `noValue`, the list's action $action needs the attribute `value`;
# `takesNoValue`, $action takes none;
# `several`, its target $target holds several components, and
# $suggestion, when $hasSuggestion is `true`, names one; `ordered`, its target
# is a `<{ $targetType }>`, which orders other values; `dimension`, the new
# value has $found coordinates and the target $expected; `maxNumber`,
# `tooManyEntries` and `tooFewEntries`, the new value has $found entries and
# the list $target takes $expected; `entryDimension`, entry $entry of the
# list $target, which comes from elsewhere, has $expected coordinates and the
# new value's entry $entry has $found; `noSuchChoice`, $value
# is the text of no choice; `noSuchWord`, $value is none of the words $words
# that the target takes; `refused`, the target has `$attribute="false"`;
# `newValueBlank`, the newValue is a blank and the target a number;
# `entryNumber`, entry $entry of the newValue is a blank or is no number and
# the target $target a list of numbers;
# `styleNumberZero`, the newValue is 0 and the target a style number that
# can't be 0; `newValueTuple`, the newValue $value is one tuple and the
# target $target a list of coordinates; `newValueOneCoordinate`, the newValue
# $value is one coordinate and the target $target a list of all of them; `boundSize`, the target is the size of a matrix input bound to
# a $targetType (`vector` or `matrix`); `matrixSize`, the newValue is a
# matrix of size $found (`3 by 1`) and the target keeps its size $expected.
action-can-never-act =
    { $reason ->
        [neverShown] This `<{ $componentType }>` can never act: its target is never shown, because its conditions are false as written.
        [several] { $hasSuggestion ->
            [true] This `<{ $componentType }>` can never act: its target `{ $target }` holds several components, and an action changes one. Name the one to change, as in `{ $suggestion }`.
           *[other] This `<{ $componentType }>` can never act: its target `{ $target }` holds several components, and an action changes one. Give the one to change a name, and use that name.
        }
        [noTarget] This `<{ $componentType }>` can never act: it has no `target`. Write the value it changes as its `target`.
        [noValue] This `<{ $componentType }>` can never act: `{ $action }` adds to the list what its `value` gives, and it has no `value`.
        [takesNoValue] This `<{ $componentType }>` can never act: `{ $action }` takes no `value`. Leave the `value` out.
        [ordered] This `<{ $componentType }>` can never act: the values of a `<{ $targetType }>` can't be changed as a whole. Change what it orders instead.
        [newValueBoolean] This `<{ $componentType }>` can never act: its `newValue` is true or false, and its target holds a number or math. Write a `newValue` of the target's type.
        [targetBoolean] This `<{ $componentType }>` can never act: its target holds true or false, and its `newValue` is a number, math or text. Write a `newValue` of the target's type.
        [newValuePoint] This `<{ $componentType }>` can never act: its `newValue` is a point, and its target holds a number. Write a `newValue` of the target's type.
        [newValueBlank] This `<{ $componentType }>` can never act: its `newValue` is a blank, and its target holds a number. Write a number as its `newValue`.
        [entryNumber] This `<{ $componentType }>` can never act: entry { $entry } of its `newValue` is not a number, and its target, `{ $target }`, is a list of numbers. Write a number as each entry.
        [newValueList] This `<{ $componentType }>` can never act: its `newValue`, `{ $value }`, is a list, and its target, `{ $target }`, is one point. Write one of them, as in `{ $value }[1]`.
        [dimension] This `<{ $componentType }>` can never act: its `newValue` has { $found ->
            [one] { $found } coordinate
           *[other] { $found } coordinates
        }, and its target has { $expected }, which can't change.
        [noSuchChoice] This `<{ $componentType }>` can never act: its `newValue`, `{ $value }`, is the text of none of its target's choices. Write the text of one of them.
        [noSuchWord] This `<{ $componentType }>` can never act: its `newValue`, `{ $value }`, is not { $words }, which are all its target takes. Write one of them.
        [maxNumber] This `<{ $componentType }>` can never act: its `newValue` has { $found ->
            [one] { $found } entry
           *[other] { $found } entries
        }, and the `maxNumber` of `{ $target }` is { $expected }.
        [tooManyEntries] This `<{ $componentType }>` can never act: its `newValue` has { $found ->
            [one] { $found } entry
           *[other] { $found } entries
        }, and `{ $target }` takes { $expected }, one for each it reads from elsewhere. To add entries, write a list of its own in it, such as `<list name="more"/>`, and set that one.
        [tooFewEntries] This `<{ $componentType }>` can never act: its `newValue` has { $found ->
            [one] { $found } entry
           *[other] { $found } entries
        }, and `{ $target }` takes { $expected }, one for each it reads from elsewhere. Write that many.
        [refused] This `<{ $componentType }>` can never act: `{ $target }` has `{ $attribute }="false"`.
        [boundSize] This `<{ $componentType }>` can never act: `{ $target }` is the size of the `<{ $targetType }>` its matrix input is bound to, which can't change.
        [matrixSize] This `<{ $componentType }>` can never act: its `newValue` is a { $found } matrix, and `{ $target }` keeps its size, { $expected }, because it has `showSizeControls="false"`.
        [entryDimension] This `<{ $componentType }>` can never act: the entries of `{ $target }` come from elsewhere, and each keeps its own dimension: entry { $entry } has { $expected } { $expected ->
            [one] coordinate
           *[other] coordinates
        }, and the new value's entry { $entry } has { $found }.
        [collected] This `<{ $componentType }>` can never act: what a `<{ $targetType }>` gathers can't be changed as a whole. Change one of them, as in `{ $target }[1]`.
        [styleNumberZero] This `<{ $componentType }>` can never act: its `newValue` is 0, and its target is the style number of what draws in a style's colors, which can't be 0. Write a style number of 1 or more.
        [newValueOneCoordinate] This `<{ $componentType }>` can never act: its `newValue` `{ $value }` is one coordinate, and its target `{ $target }` is a list of all of them: an action never changes the dimension.
        [newValueTuple] This `<{ $componentType }>` can never act: its `newValue` `{ $value }` is one tuple, and its target `{ $target }` is a list of coordinates. Write the coordinates apart, as `5 6` or `5, 6`.
       *[fixed] { $target ->
            [none] This `<{ $componentType }>` can never act: its target can never change. It is fixed, or computed in a way that can't be reversed, such as a sum of two values.
           *[other] This `<{ $componentType }>` can never act: its target `{ $target }` can never change. It is fixed, or computed in a way that can't be reversed, such as a sum of two values.
        }
    }

# $action is an action's name, which stays in English.
action-refused-now =
    `{ $action }` changed nothing: its target doesn't allow it now.

# $action is an action's name, which stays in English.
action-changes-components =
    This `<callAction>` does nothing: `{ $action }` is not supported here, such as in a repeat.

# $value is the `target` as written.
search-sorted-target-not-a-number =
    `{ $value }` is not a number, so it has no place among the numbers of this `<searchSorted>`, which gives 0.

# $property is what a reader would change, such as `mi.value`, and $component
# its component. $bound is `reference` when it is bound to $reference, and
# `computed` when $reference is computed from the math $text.
change-can-never-land =
    { $bound ->
        [computed] A change to `{ $property }` is always undone: `{ $reference }`, which it is bound to, is `{ $text }`, and that is fixed or can't be reversed. Bind it to something that can change, or make `{ $component }` disabled to only show the value.
        [reference] A change to `{ $property }` is always undone: `{ $reference }`, which it is bound to, is fixed, or computed in a way that can't be reversed. Bind it to something that can change, or make `{ $component }` disabled to only show the value.
       *[other] A change to `{ $property }` is always undone: what it is bound to is fixed, or computed in a way that can't be reversed. Bind it to something that can change, or make `{ $component }` disabled to only show the value.
    }

# $property and $source are values, such as `P.x`.
change-reaches-source-twice =
    A change to `{ $property }` is refused: it depends on `{ $source }` in more than one way, so no change to `{ $source }` is sure to give the value asked for.

# $reason is `slope` for a segment placed by a slope and a length, `list` for a
# list of points in the plane, and otherwise `attribute`.
matrix-default-entry-from-input =
    A reader can set this `<matrix>`'s `defaultEntry`: the entries filled in with it show what they enter, a blank while it is blank.

best-fit-line-data-point-left-out =
    A point in `{ $attribute }` with a coordinate that is not a number is left out of the fit.

# $reference is a value, such as `$m`.
matrix-input-size-controls-not-drawn =
    This `<matrixInput>` is bound to `{ $reference }`, whose size can't change, so its size controls aren't drawn. Write `showSizeControls="false"` to say so.

matrix-input-size-from-input =
    This `<mathInput>` is bound to `{ $reference }`, which keeps its size: what a reader enters of another size changes nothing.

coordinate-third-dropped =
    { $reason ->
        [slope] The third coordinate of a point in `{ $attribute }` is dropped: a slope and a length place the segment in the plane.
        [list] The third coordinate of a point in this list is dropped: the list takes points in the plane.
       *[attribute] The third coordinate of a point in `{ $attribute }` is dropped, because it takes points in the plane.
    }

coordinate-third-zero =
    A point in `{ $attribute }` has two coordinates beside one with three, so its third coordinate is 0.

# A `<label>` in a `<legend>`. $reason is `forObject` when it names an object
# with that attribute.
legend-label-not-drawn =
    { $reason ->
        [forObject] This `<label>` isn't drawn: the object its `forObject` names isn't drawn in the legend's graph.
       *[noStyleLeft] This `<label>` isn't drawn: the other labels of the legend have taken every style in the graph.
    }

# A `<label>` in a `<legend>` whose graph draws objects a repeat makes as
# many of as a reader enters: while there are too few for it, the label isn't
# drawn. An info at load (DIAGNOSTICS-2.2).
legend-label-may-not-be-drawn =
    How many objects this `<label>`'s graph draws is what a reader enters: while there are too few, this `<label>` isn't drawn.

cascade-message-not-shown =
    { $place ->
        [beforeFirstStep] A `<cascadeMessage>` before the first step of a `<cascade>` is never shown, because no gap comes before that step.
       *[elsewhere] This `<cascadeMessage>` is not shown. Write it directly in a `<cascade>`, or in one of its steps.
    }

# Something that can't be made as it is written, because it is not supported
# yet. $reason says what it is reported at: `attribute`, $attribute of a
# `<{ $componentType }>`; `reference`, $reference as written; `copy`, a tag
# made from $reference; `tag`, the whole tag; `blank`, a part that is left
# blank; and `change`, something a reader did. The rest say what is wrong and
# what to write; tags, attributes and references in them stay as written.
not-supported-yet =
    { $reason ->
        [attribute] `{ $attribute }` of `<{ $componentType }>` can't be written this way yet.
        [reference] `{ $reference }` can't be used this way yet.
        [copy] A `<{ $componentType }>` can't be made from `{ $reference }` this way yet.
        [tag] This `<{ $componentType }>` can't be written this way yet.
        [blank] Part of this `<{ $componentType }>` can't be worked out as it is written yet, so that part is blank.
        [change] This change is not possible yet, so nothing was changed.
        [noOptions] This `<{ $componentType }>` has no options, so it has nothing to pick.
        [nothingToCheck] This `<answer>` has nothing to check. Give it the correct response, or an `<award>`.
        [allFour] A sequence with `from`, `to`, `step` and `length` all given can't be made yet. Leave one of them out.
        [renameTo] `renameTo` can be written only on a `<problems>` or an `<exercises>`.
        [sortByProp] Components can be sorted only by a property they have. Name it in `sortByProp`.
        [misplaced] A `<{ $componentType }>` can be written only inside the tag it belongs to.
        [needsType] This `<{ $componentType }>` needs a `type`.
        [constrainTarget] A point can't be constrained to this. Name something that is drawn, such as a line, a circle or the graph of a function.
        [cells] A whole row, column or range of a spreadsheet can't be used here. Refer to one cell, such as `$s.cells[1][2]`.
        [holdsState] This can't be shown again by an `extend` or a bare reference yet, because it holds an input or something drawn. Use `copy` for a new one, or refer to an item in it.
        [tagsElsewhere] An `extend` or a `copy` that writes attributes of its own can't be made here, because what it names has tags in its content. Write the content again in this `<{ $componentType }>`.
        [property] This attribute must name a component, not one of its properties.
        [textCompared] A text can be compared only with `=` or `!=`, and only with another text.
        [textInMath] A text can't be used inside math.
        [wholePick] A reference can name a whole option of a `<select>` only when every option holds just one component, all of the same type. Name the content in each option, and use that name.
        [changingIndex] When an index can change, the reference must name a property, such as `$r[$i].value`.
        [bothControls] This reference names two controls, one on each side of a point of the curve. Add a second index: 1 for the side before the point, 2 for the side after.
       *[other] Something written here can't be used this way yet.
    }

# As `not-supported-yet`, for something DoenetML does not allow.
not-allowed-here =
    { $reason ->
        [attribute] `{ $attribute }` of `<{ $componentType }>` can't be written this way.
        [reference] `{ $reference }` can't be used this way.
        [copy] A `<{ $componentType }>` can't be made from `{ $reference }` this way.
        [tag] This `<{ $componentType }>` can't be written this way.
        [blank] Part of this `<{ $componentType }>` can't be worked out as it is written, so that part is blank.
        [change] This change is not possible, so nothing was changed.
        [needsIndex] This `<select>` can pick more than one option, so a reference to it needs an index, such as `$s[1]`.
        [iterations] This can't be copied as a whole. Refer to one item of it, such as `$r[2]`.
        [names] This can't be copied as a whole. Refer to the names inside it.
       *[other] Something written here can't be used this way.
    }

# $reason is `change` when what a reader did asks for too much, and `load`
# when the document is written with too much.
larger-than-can-be-built =
    { $reason ->
        [change] This change would make the document larger than can be built, so nothing was changed.
       *[load] This makes the document larger than can be built. Use fewer iterations, items or cases.
    }

# $componentType is a tag name and $attribute one of its attributes; both
# stay in English.
attribute-needed-missing =
    `<{ $componentType }>` can't work without `{ $attribute }`, so it is an error. Write the attribute.

# `ref`, `<annotation>`, `<graph>` and PreFigure stay in English. $reason is
# `several` for a `ref` that names more than one thing, `outside` for one that
# names what isn't in the graph, and `undrawn` for one of what isn't drawn.
annotation-ref-not-usable =
    { $reason ->
        [several] A `ref` names one thing, and this names more, so it is ignored. Write an `<annotation>` for each.
        [outside] What this `ref` names isn't in this `<graph>`, so it is ignored. It takes the graph or something drawn in it.
       *[undrawn] PreFigure draws no object for what this `ref` names, so it is ignored. It takes the graph or something drawn in it.
    }

# The tags stay in English. $reason is `renderer` for `<annotations>` in a graph
# not drawn by PreFigure, `second` for an `<annotation>` after the first, and
# `hidden` for one whose `ref` names what is always hidden.
annotation-never-read =
    { $reason ->
        [renderer] These `<annotations>` are never read: only a graph with `renderer="prefigure"` reads its annotations.
        [second] This `<annotation>` can't be reached: a reader starts from the first one. Write one that holds the others.
       *[hidden] This `<annotation>` is never read, because what its `ref` names is hidden.
    }

ode-system-no-equation =
    This `<odeSystem>` has no `<rightHandSide>`, so it has no equation to show or solve. Write each equation's right-hand side in a `<rightHandSide>` inside it.

# $componentType is a tag name, such as `slopeField`; it stays in English. The
# tag is given less than it needs, which $needs says: a function, two maths, two
# objects, items to compute from, a value among its items, or an equation.
component-needs-content =
    { $needs ->
        [function] `<{ $componentType }>` has no function, so it draws nothing. Write one in it.
        [twoMaths] `<{ $componentType }>` compares two maths, and this one has another number of them, so it is false. Write two in it.
        [twoObjects] `<{ $componentType }>` is of two objects, and this one has fewer, so it has no points. Write or refer to two in it.
        [items] `<{ $componentType }>` has no items, so its count and its sum are 0 and its other statistics are blank. Write its data in it.
        [values] Each item of this `<{ $componentType }>` is a blank, so it is a blank too. Write a value in one.
       *[equation] `<{ $componentType }>` has no equation, so it has no solutions. Write one in it.
    }

# $count is how many functions the region is given: 0 or 1.
region-between-curves-needs-two-functions =
    a `<regionBetweenCurves>` is between two functions, and this one has { $count }: nothing is drawn

# $component is a tag name, such as `mean`; it stays in English. $gives is what
# it gives with no items: `zero`, `statistics` (a count and others), or a blank.
operator-items-may-be-none =
    { $gives ->
        [position] What `<{ $component }>` looks through is read from what a reader enters. While it holds no items, `<{ $component }>` gives 0.
        [blankItems] What `<{ $component }>` looks through is read from what a reader enters. While each of its items is blank, `<{ $component }>` is a blank.
        [statistics] What `<{ $component }>` computes from is read from what a reader enters. While it holds no items, its count and its sum are 0 and its other statistics are blank.
       *[blank] What `<{ $component }>` computes from is read from what a reader enters. While it holds no items, `<{ $component }>` is a blank.
    }

# $component is the tag name `searchSorted`; it stays in English.
operator-items-may-be-unsorted =
    What `<{ $component }>` looks through is read from what a reader enters. While it isn't in ascending order, `<{ $component }>` gives 0.

tally-item-may-be-uncounted =
    What this `<tally>` counts is read from what a reader enters. While an item equals no category, it isn't counted.

tally-category-may-repeat =
    `categories` is read from what a reader enters. While it names a category twice, each of its places has the same count.

region-boundary-values-written-empty =
    `boundaryValues` is written empty, so the region is from 0 to 1, as if it weren't written.

# $count is how many points the parabola is given; $withVertex is `true`
# when it is also given a vertex, so it uses only the first point.
parabola-given-too-many-points =
    { $withVertex ->
        [true] A `<parabola>` with a vertex goes through one more point, and this one is given { $count }: only the first is used.
       *[false] A `<parabola>` goes through at most three points, and this one is given { $count }: only the first three are used.
    }

region-between-curves-function-ignored =
    A `<regionBetweenCurves>` is between its first two functions, so this one is ignored.

function-points-share-x = Two points this `<function>` is given have the same x, so no function passes through them: it is a blank.

function-points-may-share-x = A reader can bring two points this `<function>` is given to the same x: while they are there, no function passes through them, and it is a blank.

# $componentType is `atom` or `ion`; $attribute is `symbol` or
# `atomicNumber`; $text is what it holds, as written.
chemical-element-none-named =
    `{ $attribute }="{ $text }"` names no element of the periodic table, so the `<{ $componentType }>` is of none. Write an element's symbol, such as `Cl`, or its atomic number, a whole number from 1 to 118.

# $componentType is `ion`.
ion-atom-passed-over =
    This atom is passed over: an `<{ $componentType }>` is of its last atom's element.

# $componentType is `ionicCompound`.
ionic-compound-charges-same-sign =
    These two make no ionic compound: it takes a positive ion and a negative one, so it is shown as invalid.

# $componentType is `ionicCompound`.
ionic-compound-may-be-none =
    The charges of these two are read from what a reader enters. While they aren't one positive and one negative, this `<{ $componentType }>` is shown as invalid.

# What is written on one tag and isn't used. $reason is `angleContent`, an
# `<angle>`'s content beside $attribute (`radians` or `degrees`), which gives
# its measure; `licenseVersion`, an `<image>`'s, whose licenses have no
# versions; or `licenseUrl`, an `<image>`'s with no `licenseName`.
written-but-not-used =
    { $reason ->
        [angleContent] The content of this `<angle>` isn't used, because `{ $attribute }` gives its measure. Remove the content or `{ $attribute }`.
        [licenseVersion] The `licenseVersion` attribute is ignored, because no license in `licenseCodes` is a Creative Commons one, which has versions.
       *[licenseUrl] The `licenseUrl` attribute is ignored, because it is the address of a license that isn't named. Write its `licenseName` too.
    }

start-open-may-be-ignored =
    `collapsible` is read from what a reader enters. While it is false, `startOpen` is ignored and the content is shown.

# $componentType is `orbitalDiagram`.
orbital-diagram-entry-not-a-box =
    An entry of this diagram is no box: a box is `u`, `d`, `ud`, `du`, or `e` or nothing for an empty one. It is drawn empty.

# $componentType is a division shown as a list, such as `problems`.
list-draws-only-items =
    A `<{ $componentType }>` draws only the items of its list, so this isn't drawn. Put it in an item, or in an `<introduction>` or a `<conclusion>`.

# `sortByComponent` written as a number that names no coordinate of the
# points sorted. $value is the number as written; $component the tag.
sort-by-no-coordinate =
    `sortByComponent="{ $value }"` names no coordinate of a point, so the `<{ $component }>` keeps its items in the order written: write 1 or 2.

pretzel-given-answer-deprecated =
    `<givenAnswer>` in a `<problem>` of a `<pretzel>` is deprecated; use `<answer>` instead.

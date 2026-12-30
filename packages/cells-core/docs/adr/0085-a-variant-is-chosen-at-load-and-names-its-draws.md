# A variant is chosen at load and names its draws

Status: proposed 2026-11-25. The user put document variants in scope for
sweep 4. Builds on ADR 0009 (choices split by timing; variant naming was
out of scope there), ADR 0037 (a load-time choice reads constants) and ADR
0059 (a copy shares its referent's draw).

## Context

The current core gives a document a *variant*: a test or a page asks for
`requestedVariantIndex`, which `<variantControl>` (`numVariants`,
`variantNames`, `seeds`, `variantsToInclude`, `variantsToExclude`,
`uniqueVariants`) maps to an index, a name and a seed
(`document.sharedParameters`). Without `uniqueVariants="false"`, and where
every select, selection from a sequence, shuffle and shuffled choice input
can be counted from literal attributes, each variant index names a
distinct combination of their picks (`utils/variants.ts`, each type's
`determineNumberOfUniqueVariants` and `getUniqueVariant`, the
`enumerateCombinations` family of `@doenet/utils`). A `<problem>` or
`<section>` with a control has variants of its own; a document whose one
child is such a section takes the section's; an `<option
selectForVariants>` is picked for the variant it names.

The cells core had none of this: the adapter passed the requested index
as the document seed, so every draw changed with the index but nothing
named the variant, two indices could pick alike, and `<variantControl>`
was an unsupported tag.

## Decision

1. **The variants are worked out when compiled.** `compile/variants.rs`
   runs right after outlining, over outlining's elements and the source's
   literal attributes, as the current core runs over its serialized
   components. What a type is to the variants is said beside the types
   (`ComponentType::creates_variants`, a `VariantDecl`, ADR 0038): the
   document, a section, a select and its options, a selection from a
   sequence, a shuffle, a choice input, a group, a repeat or a
   conditional content, a sampler. The analysis gathers the variant
   components under the document, counts each one's unique variants by
   the current core's rules, and makes the document's (and each
   controlled section's) variant names, seeds and unique combinations
   (`determineVariantsForSection`, with `getNumVariants`'s single-section
   rule). It reads every `<variantControl>`'s attributes, so they are
   accepted; `<variantControl>` is a type that builds nothing and is not
   rendered.
2. **A load names a variant.** `LoadOptions::variant` (the wasm
   constructor's fifth argument) is the requested index, taken as the
   current core takes it: rounded, wrapped into the variants, 1 when not
   finite. The chosen variant (`ChosenVariant`: index, name, seed, every
   possible variant, the unique combination) is the session's, and its
   seed's text, hashed, is the document seed every draw starts from, so
   two variants with one seed draw alike and an edit elsewhere in the
   document does not move them. A load with no variant is a load at a raw
   seed, as before, which the viewer uses.
3. **A sampler the variant does not determine draws from the load.** A
   `<sampleRandomNumbers>`, `<samplePrimeNumbers>` or
   `<sampleMultivariateRandomNumber>` without `variantDeterminesSeed`
   draws from the load's own seed (the raw seed and the index as
   requested), as the current core draws such samples anew on each load;
   with it, from the variant's. The analysis reads the attribute, which
   decides only that and whether the variants can be counted.
4. **With unique variants, the variant names the picks.** The unique
   combination is resolved to a tree of picks (`Desired`, the current
   core's `desiredVariant`) at load, by the current core's algorithms
   ported exactly (`enumerateCombinations`,
   `enumerateSelectionCombinations`, `countOptions`, the select's walk
   over combinations, lexicographic permutations). Each build hands it
   down as it expands: a select picks the options it names and hands each
   pick's part to the picked option's components in the pick's scope; a
   selection's or a shuffle's draw is a **forced draw**, a number below 0
   naming the picks (`-(1 + the picks in base n)`), which `SequencePick`,
   `Draws` and `Shuffle` read in place of a draw in `[0, 1)`, only where
   the build's operands are as many as the analysis counted. The program
   and the check are unchanged: a draw is still a scope constant.
5. **A section with a control has a variant of its own.** Its index is the
   one the document's picks give it, else one drawn from what holds it,
   and its seed replaces the document's for every draw inside it. An
   option with `selectForVariants` is picked for the name of the variant
   it sits in: its section's, else the document's.
6. **The order of the unique combinations is the current core's.** Both
   cores shuffle the combinations with `seedrandom.alea("0")`, ported to
   the cells core, by the same partial Fisher and Yates
   (`shuffledFirstUniqueIndices`), so a document asking for more variants
   keeps the ones it had, and variant *k* names the same combination in
   each core. Amended 2026-12-30: first the cells core shuffled with
   splitmix64, and a docs example's picks differed (#5888). The open
   decision below was taken by the orchestrator, to match the current
   core for the alpha, pending the maintainer's confirmation. Draws the
   variant doesn't name still differ between the cores (ADR 0037).

## Considered options

- **Keep the requested index as the seed.** Rejected: it names no
  variant, and indices collide.
- **Port the current core's generator** (`seedrandom`'s alea), for the
  combination order and every draw, so variant *k* shows what it shows in
  the current core. Taken for the combination order (item 6); every draw
  is not.
- **Store the picks in the plan or as cells.** Rejected: a variant is a
  load's, the compile depends on the source alone (ADR 0015), and a forced
  draw keeps every instruction and the check as they are.

## Consequences

- The parity adapter loads each test document as its requested variant
  and reads `document.sharedParameters` from `Core.variant_json()` and
  `document.generatedVariantInfo` from `Core.generated_variant_json()`
  (`Document::generated_variant`), which reports the picks of a selection
  from a sequence of literal parameters, a select and a shuffle, and
  nothing else yet.
- Done (#2942): a select's and a shuffle's `generatedVariantInfo`
  (`Document::generated_variant`): a select's options picked, read off its
  pick scopes, with what the variant components inside them picked as its
  subvariants; a shuffle's `componentOrder`.
- Done (#2942): a select's `selectForVariants` that does not fit the
  variants of its section fails at the select, as in the current core: a
  variant named by a number of options other than it picks
  (`doenet-e0032`), a variant no option names (`doenet-e0033`), a name no
  variant has (`doenet-e0034`). Checked after the analysis, over the
  sections' variant names (`Variants::select_for_variants_failures`).
- Not done: a section's `sharedParameters` and `generatedVariantInfo` (the
  build keeps a section's variant only while it expands); unique
  variants of a `type="math"` selection, of `<selectPrimeNumbers>` and of a conditional
  content's branches (counted as not countable, or as one when every
  component under it has one).
- Taken for the order of unique combinations (item 6), by the
  orchestrator for the alpha, pending the maintainer's confirmation.
  Still open: the same draws in every sampler and every draw the variant
  doesn't name, which need the current core's generator and its draw
  order there.
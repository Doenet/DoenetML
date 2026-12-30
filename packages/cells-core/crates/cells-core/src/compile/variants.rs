//! A document's variants (ADR 0085): which variants it has, their names
//! and seeds, and, where every load-time choice in it can be counted, the
//! combination of picks each variant index names, as the current core
//! (`utils/variants.ts`, each type's `determineNumberOfUniqueVariants` and
//! `getUniqueVariant`) works them out.
//!
//! Outlining's elements are walked once, right after outlining, as the
//! current core walks its serialized components before it makes any: the
//! *variant components* (a select, a selection from a sequence, a shuffle,
//! a shuffled choice input, a section, a group, a repeat, a sampler, ...)
//! are gathered under the document, each with what it gathers under it,
//! and each counts its unique variants from literal attributes alone. A
//! load picks the document's variant from the requested index
//! ([`Variants::choose`]): its name, its seed, and, with unique variants,
//! the [`Desired`] picks of every variant component, which each build
//! hands down the tree as it expands it.

use crate::compile::*;
use crate::components::VariantDecl;
use crate::program::texts::{letters, letters_number};

/// The most unique variants a document enumerates: past it, as in the
/// current core, its variants draw independently.
const MAX_UNIQUE: f64 = 10_000_000.0;

/// What one variant component picks: a variant index, the picks of a
/// select or a selection (1-based), and what each of its variant
/// components under it picks, as the current core's `desiredVariant`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Desired {
    /// A section's or the document's variant index, from 1.
    pub(crate) index: Option<u64>,
    /// A select's options, a selection's positions in its sequence, a
    /// shuffle's order: each from 1.
    pub(crate) indices: Option<Vec<u64>>,
    /// What each gathered variant component under it picks; for a select,
    /// one per pick, each what the picked option's components pick.
    pub(crate) subvariants: Vec<Desired>,
}

/// The variants a sectioning component with a `<variantControl>`, or the
/// document, has.
#[derive(Debug, Clone, Default)]
pub(crate) struct SectionVariants {
    /// Every variant it may be, by index from 1: `allPossibleVariants`.
    pub(crate) names: Vec<String>,
    /// Every variant name its control names or makes, before any is left
    /// out: `allVariantNames`.
    pub(crate) all_names: Vec<String>,
    /// How many of `all_names` there are variants for: no more than the
    /// unique combinations, where each is one.
    available: usize,
    /// Whether its control excludes every variant, so none is left out.
    all_excluded: bool,
    /// Each variant's seed, by index.
    pub(crate) seeds: Vec<String>,
    /// Each variant's unique combination, from 1, by index.
    pub(crate) unique_indices: Vec<u64>,
    /// Whether each variant names a combination of picks.
    pub(crate) unique: bool,
}

/// What kind of variant component a node is, and what its count and its
/// picks read.
#[derive(Debug, Clone)]
pub(crate) enum VKind {
    /// A component whose variants are those of the components under it,
    /// combined: a group, an option, a section without a control, a
    /// sampler (which has one).
    Product,
    /// A repeat, or anything else whose components under it are stamped
    /// in scopes the tree does not know: one variant when every component
    /// under it has one, else none to count.
    Opaque,
    /// A `<select>`: its options are its children, each a [`VKind::Product`].
    Select {
        num_to_select: u32,
        with_replacement: bool,
    },
    /// A `<selectFromSequence>`: how many values it may pick, the
    /// positions (from 0) its excludes leave out, in order, and its first
    /// value and step (as numbers, a letter's number for letters).
    Sequence {
        n_options: u64,
        exclude: Vec<u64>,
        from: f64,
        step: f64,
        num_to_select: u32,
        with_replacement: bool,
        /// For a `<selectPrimeNumbers>`, the range (`from`, `to`) whose
        /// primes are the sequence, `from` and `step` then unused.
        primes: Option<(f64, f64)>,
    },
    /// A `<shuffle>` of `n` components, or a `<choiceInput shuffleOrder>`
    /// of `n` choices of which `shuffled` are shuffled.
    Shuffle { n: u32, shuffled: u32 },
    /// A `<matching>`: an order of its `premises` and one of its
    /// `responses`, each drawn (`matching.order`).
    Matching { premises: u32, responses: u32 },
    /// A section with a `<variantControl>`, or the document.
    Section(Box<SectionVariants>),
}

/// One variant component.
#[derive(Debug, Clone)]
pub(crate) struct VNode {
    /// Its element's source node; none for an option.
    pub(crate) node: NodeId,
    /// Its element; an option's is its branch template and no element.
    pub(crate) at: (TemplateId, ElemId),
    pub(crate) kind: VKind,
    /// The variant components it gathers, in document order.
    pub(crate) children: Vec<usize>,
    /// How many unique variants it has; None when they cannot be counted.
    pub(crate) count: Option<f64>,
}

/// The document's variant components and its variants.
#[derive(Debug, Clone, Default)]
pub(crate) struct Variants {
    pub(crate) nodes: Vec<VNode>,
    /// The document's node; None for a document with no root element.
    pub(crate) root: Option<usize>,
    /// Each variant component's node, by its element.
    pub(crate) by_elem: HashMap<(TemplateId, ElemId), usize>,
    /// The samplers whose samples the variant does not determine (no
    /// `variantDeterminesSeed`): they draw from the load's own seed.
    pub(crate) free_draws: HashSet<(TemplateId, ElemId)>,
    /// The errors in the `<variantControl>`s' attributes, each at its
    /// attribute (CHOICES-2.9): for the document's list, taken out before
    /// the variants are shared.
    pub(crate) diagnostics: Vec<crate::Diagnostic>,
}

/// The variant a load picked for the document (ADR 0085).
#[derive(Debug, Clone, Default)]
pub struct ChosenVariant {
    /// Its index, from 1.
    pub index: u64,
    /// Its name.
    pub name: String,
    /// Its seed, as written or numbered.
    pub seed: String,
    /// Every variant the document may be.
    pub all_possible: Vec<String>,
    /// Every name its control names or makes.
    pub all_names: Vec<String>,
    /// Its unique combination, from 1, when the document has unique variants.
    pub unique_index: Option<u64>,
    /// What each variant component picks, with unique variants.
    pub(crate) desired: Option<Desired>,
    /// The seed a sampler the variant does not determine draws from: the
    /// load's, from the raw seed and the index as requested, as the
    /// current core draws such samples anew on each load.
    pub sample_seed: u64,
}

impl ChosenVariant {
    /// The document seed its draws take: a hash of its seed's text, so two
    /// variants with one seed draw alike.
    pub fn draw_seed(&self) -> u64 {
        seed_hash(&self.seed)
    }
}

/// The draw seed of a variant seed's text (FNV-1a, which no Rust release
/// or platform changes): a section's or the document's (ADR 0085).
pub(crate) fn seed_hash(seed: &str) -> u64 {
    let h = seed.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    h ^ 0x7a71_a47e_5eed_0076
}

impl Variants {
    /// The selects whose options' `selectForVariants` do not fit the
    /// variants of the section they are in, as the current core refuses
    /// them (ADR 0085): a variant named by a number of options other than
    /// the select picks (`doenet-e0032`, with a literal `numToSelect`), a
    /// variant of the section no option names (`doenet-e0033`), and a name
    /// the section has no variant for (`doenet-e0034`). Each fails at the
    /// select, which is boxed. Variant names compare without case.
    pub(in crate::compile) fn select_for_variants_failures(
        &self,
        dast: &Dast,
        settled: &Settled,
    ) -> Vec<Failure> {
        let mut out = Vec::new();
        if let Some(r) = self.root {
            self.check_selects(r, &[], dast, settled, &mut out);
        }
        out
    }

    fn check_selects(
        &self,
        k: usize,
        names: &[String],
        dast: &Dast,
        settled: &Settled,
        out: &mut Vec<Failure>,
    ) {
        let node = &self.nodes[k];
        let own: Vec<String>;
        let names = match &node.kind {
            VKind::Section(v) => {
                own = v.all_names.iter().map(|n| n.to_lowercase()).collect();
                &own[..]
            }
            _ => names,
        };
        if matches!(node.kind, VKind::Select { .. })
            && let Some(def) = settled.choices.iter().find(|d| d.at == node.at)
            && let Some(error) = for_variants_error(def, names, dast, node.node)
        {
            out.push(Failure {
                error,
                node: Some(node.node),
            });
        }
        for &c in &node.children {
            self.check_selects(c, names, dast, settled, out);
        }
    }

    /// The document's variants; the default (one variant `a`, seed `1`)
    /// for a document without a root.
    pub(crate) fn document(&self) -> SectionVariants {
        match self.root.map(|r| &self.nodes[r].kind) {
            Some(VKind::Section(v)) => (**v).clone(),
            _ => SectionVariants {
                names: vec!["a".into()],
                all_names: vec!["a".into()],
                seeds: vec!["1".into()],
                unique_indices: vec![1],
                unique: false,
                ..Default::default()
            },
        }
    }

    /// The variant `requested` (from 1; any number, as the current core
    /// takes it: rounded, then wrapped into range; not finite is 1) picks.
    pub(crate) fn choose(&self, requested: f64, seed: u64) -> ChosenVariant {
        let doc = self.document();
        let n = doc.names.len().max(1) as i64;
        let index = if requested.is_finite() {
            let r = (requested + 0.5).floor() as i64;
            (r - 1).rem_euclid(n) + 1
        } else {
            1
        } as u64;
        let i = index as usize - 1;
        let unique_index = doc.unique.then(|| doc.unique_indices[i]);
        let desired = match (doc.unique, self.root) {
            (true, Some(r)) => self.unique_of_section(r, &doc, index),
            _ => None,
        };
        ChosenVariant {
            index,
            name: doc.names.get(i).cloned().unwrap_or_default(),
            seed: doc.seeds.get(i).cloned().unwrap_or_default(),
            all_possible: doc.names.clone(),
            all_names: doc.all_names.clone(),
            unique_index,
            desired,
            sample_seed: seed ^ (requested as i64 as u64),
        }
    }

    /// The node of the select or other variant component at `at`.
    pub(crate) fn node_at(&self, at: (TemplateId, ElemId)) -> Option<&VNode> {
        self.by_elem.get(&at).map(|&k| &self.nodes[k])
    }

    /// `getUniqueVariant` of a section or the document with its variants
    /// `v`, at variant `index`.
    pub(crate) fn unique_of_section(
        &self,
        k: usize,
        v: &SectionVariants,
        index: u64,
    ) -> Option<Desired> {
        let unique = *v.unique_indices.get(index as usize - 1)?;
        if !v.unique {
            return Some(Desired {
                index: Some(index),
                ..Desired::default()
            });
        }
        let subvariants = self.unique_of_descendants(k, unique)?;
        Some(Desired {
            index: Some(index),
            subvariants,
            ..Desired::default()
        })
    }

    /// `getVariantsForDescendantsForUniqueVariants`: what each component
    /// node `k` gathers picks at its unique combination `index`.
    fn unique_of_descendants(&self, k: usize, index: u64) -> Option<Vec<Desired>> {
        let kids = &self.nodes[k].children;
        let counts: Option<Vec<u64>> = kids
            .iter()
            .map(|&c| self.nodes[c].count.map(|n| n as u64))
            .collect();
        let counts = counts?;
        let combo = enumerate_combinations(&counts, index as usize)
            .into_iter()
            .nth(index as usize - 1)?;
        kids.iter()
            .zip(combo)
            .map(|(&c, i)| self.unique(c, i + 1))
            .collect()
    }

    /// `getUniqueVariant` of node `k` at its variant `index` (from 1).
    pub(crate) fn unique(&self, k: usize, index: u64) -> Option<Desired> {
        let node = &self.nodes[k];
        let count = node.count? as u64;
        if index < 1 || index > count {
            return None;
        }
        match &node.kind {
            VKind::Section(v) => self.unique_of_section(k, v, index),
            VKind::Product => self.unique_of_product(k, index),
            VKind::Opaque => Some(Desired {
                index: Some(index),
                ..Desired::default()
            }),
            VKind::Sequence {
                n_options,
                exclude,
                num_to_select,
                with_replacement,
                ..
            } => {
                let single = |num: u64| {
                    let mut ind = num;
                    for &x in exclude {
                        if ind >= x {
                            ind += 1;
                        }
                    }
                    ind + 1
                };
                let numbers = if *num_to_select == 1 {
                    vec![index - 1]
                } else {
                    enumerate_selection_combinations(
                        *num_to_select as usize,
                        *n_options,
                        index as usize,
                        *with_replacement,
                        false,
                    )
                    .into_iter()
                    .nth(index as usize - 1)?
                };
                Some(Desired {
                    indices: Some(numbers.into_iter().map(single).collect()),
                    ..Desired::default()
                })
            }
            VKind::Select {
                num_to_select,
                with_replacement,
            } => self.unique_of_select(k, index, *num_to_select, *with_replacement),
            VKind::Matching {
                premises,
                responses,
            } => {
                // As the current core's `Matching.getUniqueVariant`: the
                // last digit the two orders, the premises' the higher.
                let kids = &node.children;
                let (n, m) = (*premises as u64, *responses as u64);
                let mut counts: Vec<u64> = kids
                    .iter()
                    .map(|&c| self.nodes[c].count.map(|n| n as u64))
                    .collect::<Option<_>>()?;
                counts.push(factorial(n).saturating_mul(factorial(m)));
                let mut combo = enumerate_combinations(&counts, index as usize)
                    .into_iter()
                    .nth(index as usize - 1)?;
                let perm = combo.pop()?;
                let fm = factorial(m);
                let mut indices = nth_permutation(n as usize, perm / fm + 1);
                indices.extend(nth_permutation(m as usize, perm % fm + 1));
                let mut subvariants = Vec::with_capacity(kids.len());
                let mut nontrivial = false;
                for (&c, i) in kids.iter().zip(combo) {
                    if self.nodes[c].count? > 1.0 {
                        subvariants.push(self.unique(c, i + 1)?);
                        nontrivial = true;
                    } else {
                        subvariants.push(Desired::default());
                    }
                }
                Some(Desired {
                    indices: Some(indices),
                    subvariants: if nontrivial { subvariants } else { Vec::new() },
                    ..Desired::default()
                })
            }
            VKind::Shuffle { n: _, shuffled } => {
                let kids = &node.children;
                let mut counts: Vec<u64> = kids
                    .iter()
                    .map(|&c| self.nodes[c].count.map(|n| n as u64))
                    .collect::<Option<_>>()?;
                counts.push(factorial(*shuffled as u64));
                let mut combo = enumerate_combinations(&counts, index as usize)
                    .into_iter()
                    .nth(index as usize - 1)?;
                let perm = combo.pop()? + 1;
                let mut indices = nth_permutation(*shuffled as usize, perm);
                if let VKind::Shuffle { n, shuffled } = node.kind
                    && shuffled < n
                {
                    indices.push(n as u64);
                }
                let mut subvariants = Vec::with_capacity(kids.len());
                let mut nontrivial = false;
                for (&c, i) in kids.iter().zip(combo) {
                    if self.nodes[c].count? > 1.0 {
                        subvariants.push(self.unique(c, i + 1)?);
                        nontrivial = true;
                    } else {
                        subvariants.push(Desired::default());
                    }
                }
                Some(Desired {
                    indices: Some(indices),
                    subvariants: if nontrivial { subvariants } else { Vec::new() },
                    ..Desired::default()
                })
            }
        }
    }

    /// `BaseComponent.getUniqueVariant`.
    fn unique_of_product(&self, k: usize, index: u64) -> Option<Desired> {
        let kids = &self.nodes[k].children;
        let mut subvariants = Vec::with_capacity(kids.len());
        let mut nontrivial = false;
        if !kids.is_empty() {
            let counts: Vec<u64> = kids
                .iter()
                .map(|&c| self.nodes[c].count.map(|n| n as u64))
                .collect::<Option<_>>()?;
            let combo = enumerate_combinations(&counts, index as usize)
                .into_iter()
                .nth(index as usize - 1)?;
            for (&c, i) in kids.iter().zip(combo) {
                if self.nodes[c].count? > 1.0 {
                    subvariants.push(self.unique(c, i + 1)?);
                    nontrivial = true;
                } else {
                    subvariants.push(Desired::default());
                }
            }
        }
        Some(Desired {
            index: Some(index),
            subvariants: if nontrivial { subvariants } else { Vec::new() },
            ..Desired::default()
        })
    }

    /// `Select.getUniqueVariant`: the options chosen, then what each
    /// chosen option's components pick.
    fn unique_of_select(
        &self,
        k: usize,
        index: u64,
        num_to_select: u32,
        with_replacement: bool,
    ) -> Option<Desired> {
        let options = &self.nodes[k].children;
        let by_child: Vec<u64> = options
            .iter()
            .map(|&c| self.nodes[c].count.map(|n| n as u64))
            .collect::<Option<_>>()?;
        if by_child.is_empty() {
            return Some(Desired {
                indices: Some(Vec::new()),
                ..Desired::default()
            });
        }
        let n_children = by_child.len() as u64;
        let combinations: Vec<Vec<u64>> = if num_to_select == 1 {
            (0..n_children).map(|x| vec![x]).collect()
        } else {
            enumerate_selection_combinations(
                num_to_select as usize,
                n_children,
                usize::MAX,
                with_replacement,
                false,
            )
        };
        let possibilities: Vec<u64> = combinations
            .iter()
            .map(|c| c.iter().map(|&x| by_child[x as usize]).product())
            .collect();
        let mut left: Vec<usize> = (0..combinations.len()).collect();
        let mut used = 0u64;
        let mut index_left = index - 1;
        let (chosen, of_chosen) = loop {
            if left.is_empty() {
                return None;
            }
            let min = left.iter().map(|&i| possibilities[i]).min()?;
            let chunk = min - used;
            let n_left = left.len() as u64;
            if index_left < chunk * n_left {
                break (
                    left[(index_left % n_left) as usize],
                    used + index_left / n_left + 1,
                );
            }
            used += chunk;
            index_left -= chunk * n_left;
            left.retain(|&i| possibilities[i] > used);
        };
        let combination = &combinations[chosen];
        let counts: Vec<u64> = combination.iter().map(|&x| by_child[x as usize]).collect();
        let each = enumerate_combinations(&counts, of_chosen as usize)
            .into_iter()
            .nth(of_chosen as usize - 1)?;
        let mut subvariants = Vec::with_capacity(combination.len());
        let mut nontrivial = false;
        for (&child, i) in combination.iter().zip(each) {
            if by_child[child as usize] > 1 {
                subvariants.push(self.unique(options[child as usize], i + 1)?);
                nontrivial = true;
            } else {
                subvariants.push(Desired::default());
            }
        }
        Some(Desired {
            indices: Some(combination.iter().map(|x| x + 1).collect()),
            subvariants: if nontrivial { subvariants } else { Vec::new() },
            ..Desired::default()
        })
    }
}

/// `n!`, saturating at `u64::MAX`: past every count that is enumerated.
fn factorial(n: u64) -> u64 {
    (2..=n).fold(1u64, u64::saturating_mul)
}

/// The `index`-th (from 1) permutation of `1..=n` in the order the current
/// core's `enumeratePermutations` lists them: lexicographic.
pub(crate) fn nth_permutation(n: usize, index: u64) -> Vec<u64> {
    let mut left: Vec<u64> = (1..=n as u64).collect();
    let mut k = index - 1;
    let mut out = Vec::with_capacity(n);
    for i in (0..n).rev() {
        let f = factorial(i as u64);
        let j = (k / f) as usize;
        k %= f;
        out.push(left.remove(j.min(left.len() - 1)));
    }
    out
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn lcm(a: u64, b: u64) -> u64 {
    if a == 0 || b == 0 {
        0
    } else {
        a / gcd(a, b) * b
    }
}

/// The current core's `enumerateSelectionCombinations`: the combinations
/// of `n_indices` picks among `n_options` (each from 0), with or without
/// replacement, the ones of distinct picks first; at most `max`.
pub(crate) fn enumerate_selection_combinations(
    n_indices: usize,
    n_options: u64,
    max: usize,
    with_replacement: bool,
    skip_zero: bool,
) -> Vec<Vec<u64>> {
    // No picks: the one empty combination. (Without this case the
    // recursion below never ends, #3939.)
    if n_indices == 0 {
        return if max == 0 {
            Vec::new()
        } else {
            vec![Vec::new()]
        };
    }
    if n_indices == 1 {
        let mut options: Vec<u64> = (1..n_options).collect();
        if !skip_zero {
            options.push(0);
        }
        options.truncate(max);
        return options.into_iter().map(|x| vec![x]).collect();
    }
    let offsets = enumerate_selection_combinations(
        n_indices - 1,
        n_options,
        max,
        with_replacement,
        !with_replacement,
    );
    let mut results = Vec::new();
    for offs in offsets {
        for ind0 in 1..=n_options {
            let mut combination = Vec::with_capacity(n_indices);
            combination.push(ind0 % n_options);
            combination.extend(offs.iter().map(|x| (ind0 + x) % n_options));
            if skip_zero && combination.contains(&0) {
                continue;
            }
            results.push(combination);
            if results.len() >= max {
                return results;
            }
        }
    }
    results
}

/// The current core's `enumerateCombinations`: an index into each of
/// `options` (from 0), every combination once, cycling every index as
/// soon as it can; at most `max`.
pub(crate) fn enumerate_combinations(options: &[u64], max: usize) -> Vec<Vec<u64>> {
    let n = options.len();
    if n == 0 {
        return Vec::new();
    }
    let mut max_gcd = 1;
    for i in 0..n {
        for j in 0..i {
            max_gcd = max_gcd.max(gcd(options[i], options[j]));
        }
    }
    if max_gcd == 1 {
        let total = options
            .iter()
            .try_fold(1u64, |a, &c| a.checked_mul(c))
            .unwrap_or(u64::MAX)
            .min(max as u64);
        return (0..total)
            .map(|ind| options.iter().map(|&x| ind % x).collect())
            .collect();
    }
    if n == 2 {
        let l = lcm(options[0], options[1]);
        let mut results = Vec::new();
        for offset in 0..max_gcd {
            for ind in 0..l {
                results.push(vec![ind % options[0], (ind + offset) % options[1]]);
                if results.len() >= max {
                    return results;
                }
            }
        }
        return results;
    }
    // Combine the first pair, of a gcd over 1, with the least lcm.
    let mut best: Option<(u64, usize, usize)> = None;
    for i in 0..n {
        for j in 0..i {
            if gcd(options[i], options[j]) > 1 {
                let l = lcm(options[i], options[j]);
                if best.is_none_or(|b| l < b.0) {
                    best = Some((l, j, i));
                }
            }
        }
    }
    // The current core takes the first pair, in the order it scans, with
    // the least lcm: row by row, lowest column first.
    let (min_lcm, _, _) = best.expect("a pair of gcd over 1");
    let (a, b) = (0..n)
        .flat_map(|i| (0..i).map(move |j| (j, i)))
        .find(|&(j, i)| gcd(options[i], options[j]) > 1 && lcm(options[i], options[j]) == min_lcm)
        .expect("the pair found");
    let (n0, n1) = (options[a], options[b]);
    let mut outer = options.to_vec();
    outer[a] = n0 * n1;
    outer.remove(b);
    let mut outer_result = enumerate_combinations(&outer, max);
    let inner = enumerate_combinations(&[n0, n1], max);
    for r in &mut outer_result {
        let ires = &inner[r[a] as usize];
        let (i0, i1) = (ires[0], ires[1]);
        r[a] = i0;
        r.insert(b, i1);
    }
    outer_result
}

/// `countOptions`: the picks of `n_items` of `by_item` without
/// replacement, in every order, each weighted by its options.
fn count_options(by_item: &[f64], n_items: u32) -> f64 {
    if n_items == 0 {
        return 0.0;
    }
    if n_items == 1 {
        return by_item.iter().sum();
    }
    let mut total = 0.0;
    for i in 0..by_item.len() {
        let mut rest = by_item.to_vec();
        rest.remove(i);
        total += by_item[i] * count_options(&rest, n_items - 1);
    }
    total
}

/// The analysis: outlining's elements read with the source's literal
/// attributes.
struct Analysis<'a> {
    rd: Reader<'a>,
    settled: &'a Settled,
    /// The selections whose parameters a planner found unusable, which
    /// draw nothing ([`crate::compile::Attempt::draws_nothing`]).
    draws_nothing: &'a HashSet<NodeId>,
    out: Variants,
}

/// The document's variants, from outlining's elements. Reads (and so
/// accepts) every `<variantControl>`'s attributes.
pub(in crate::compile) fn analyze(
    dast: &Dast,
    settled: &Settled,
    draws_nothing: &HashSet<NodeId>,
) -> Variants {
    let mut a = Analysis {
        rd: Reader::new(dast, settled),
        settled,
        draws_nothing,
        out: Variants::default(),
    };
    let t0 = TemplateId::new(0);
    // Every control's attributes are read, wherever it sits.
    for tpl in &settled.templates {
        for el in &tpl.elems {
            // A clone's are the attributes of what it copies.
            if el.component_type.creates_variants() == Some(VariantDecl::Control)
                && el.node != NodeId::NONE
            {
                if a.made_from(el.node) {
                    // One error at the tag, and the whole of it, the
                    // attributes written on it with it, is ignored
                    // (variantControl.written-out).
                    a.out.diagnostics.push(crate::Diagnostic {
                        kind: crate::DiagnosticKind::Error,
                        sealed: crate::diagnostics::Sealed,
                        level: None,
                        code: "doenet-e0088",
                        message: "A `<variantControl>` can't be made with `extend`, `copy` or `copyWithState`. A document's variants are decided before any reference in it can be read. Write the attributes on the `<variantControl>` itself.".to_string(),
                        node: Some(el.node),
                        args: Default::default(),
                        attribute: None,
                    });
                    let d = a.rd.dast;
                    for at in d.attrs(el.node) {
                        let _ = d.attr(el.node, d.attr_name(at));
                    }
                    continue;
                }
                let _ = a.control(el.node);
                let found = a.control_diagnostics(el.node);
                a.out.diagnostics.extend(found);
            }
        }
    }
    let root = settled.templates[0].children.iter().find_map(|c| match c {
        Child::Elem(e) => Some(*e),
        _ => None,
    });
    if let Some(r) = root {
        let k = a
            .section(t0, r)
            .expect("the document is a variant component");
        a.out.root = Some(k);
    }
    a.out
}

/// What is wrong with select `def`'s options' `selectForVariants` in a
/// section of variants `names` (lower case), in the current core's order
/// (`Select.js`'s `availableVariants`): a count, a variant no option names,
/// then a name no variant has. None when no option names a variant.
fn for_variants_error(
    def: &ChoiceDef,
    names: &[String],
    dast: &Dast,
    node: NodeId,
) -> Option<Error> {
    // Each variant name the options write, in the order they write them,
    // and how many options name it.
    let mut named: Vec<(&str, usize)> = Vec::new();
    for option in &def.for_variants {
        for name in option {
            match named.iter_mut().find(|(n, _)| *n == name.as_str()) {
                Some((_, count)) => *count += 1,
                None => named.push((name, 1)),
            }
        }
    }
    if named.is_empty() {
        return None;
    }
    let literal_num = match dast.attr_peek(node, "numToSelect") {
        None => def.num_to_select,
        Some(a) => {
            let text: String = dast
                .attr_children(a)
                .iter()
                .filter(|&&c| dast.kind(c) == NodeKind::Text)
                .map(|&c| dast.str(c))
                .collect();
            text.trim().parse::<u32>().ok()
        }
    };
    if let Some(num_to_select) = literal_num
        && let Some(&(variant, options)) = named
            .iter()
            .find(|&&(_, count)| count != num_to_select as usize)
    {
        return Some(Error::SelectVariantOptionCount {
            variant: variant.to_string(),
            options,
            num_to_select,
        });
    }
    if let Some(variant) = names.iter().find(|n| !named.iter().any(|(m, _)| m == n)) {
        return Some(Error::SelectVariantWithoutOptions(variant.clone()));
    }
    if let Some((variant, _)) = named.iter().find(|(n, _)| !names.iter().any(|m| m == n)) {
        return Some(Error::SelectVariantNotPossible(variant.to_string()));
    }
    None
}

/// A `<variantControl>`'s attributes, as written.
#[derive(Debug, Default)]
struct Control {
    num_variants: Option<f64>,
    variant_names: Option<Vec<String>>,
    seeds: Option<Vec<String>>,
    include: Option<Vec<String>>,
    exclude: Option<Vec<String>>,
    unique: Option<bool>,
}

/// How many variants an error at a name of none lists before it shortens
/// the list.
const MOST_LISTED: usize = 8;

/// The page an info about unique variants links to (CHOICES-2.10).
pub(crate) const UNIQUE_VARIANTS_PAGE: &str =
    "https://docs.doenet.org/concepts/variants#unique-variants";

/// A selection's (length, excluded positions, numToSelect,
/// withReplacement, from, step), counted.
type SequenceCount = (u64, Vec<u64>, u32, bool, f64, f64);

/// Whether `code` is an info that a selection's variants can't be counted
/// (CHOICES-2.10): about the document's variants, not the element's
/// validity, so a box keeps it beside its error, as the current core
/// gives both (#4346).
pub(in crate::compile) fn is_variant_stop(code: &str) -> bool {
    Stop::CODES.contains(&code)
}

/// What stops the count of a selection's unique variants (CHOICES-2.10):
/// the info's code, as the current core's, and the attribute that stops
/// it, by name.
#[derive(Debug, Clone, Copy)]
struct Stop {
    code: &'static str,
    attribute: &'static str,
}

impl Stop {
    /// Every code a stop is reported with.
    const CODES: [&'static str; 7] = [
        "doenet-i0023",
        "doenet-i0024",
        "doenet-i0025",
        "doenet-i0026",
        "doenet-i0027",
        "doenet-i0032",
        "doenet-i0034",
    ];

    /// A reference, or a value that is no literal, in `attribute`: its
    /// code by the attribute, as the current core's.
    fn not_literal(attribute: &'static str) -> Stop {
        let code = match attribute {
            "numToSelect" => "doenet-i0023",
            "withReplacement" => "doenet-i0024",
            "exclude" => "doenet-i0034",
            _ => "doenet-i0027",
        };
        Stop { code, attribute }
    }
}

impl<'a> Analysis<'a> {
    fn elem(&self, t: TemplateId, e: ElemId) -> &'a Elem {
        &self.settled.templates[t.index()].elems[e.index()]
    }

    fn push(&mut self, mut node: VNode) -> usize {
        let k = self.out.nodes.len();
        if node.at.1 != ElemId::NONE {
            self.out.by_elem.insert(node.at, k);
            node.node = self.elem(node.at.0, node.at.1).node;
        }
        self.out.nodes.push(node);
        k
    }

    /// The info at selection `n` that its variants may repeat, as
    /// `stop` says why (CHOICES-2.10): the parameter named as written, in
    /// plain words, with the page on unique variants; the current core's
    /// wording for its code.
    fn stop_info(&mut self, n: NodeId, stop: Stop) {
        let tag = self.rd.dast.str(n).to_string();
        let what = match stop.code {
            // A weight is written on the options.
            "doenet-i0025" => "`selectWeight` or `selectForVariants` on its options".to_string(),
            _ => format!("its `{}`", stop.attribute),
        };
        let mut args: crate::diagnostics::Values = [("component", tag.clone())].into();
        if stop.code == "doenet-i0027" {
            args.push(("attribute", stop.attribute.to_string()));
        }
        self.out.diagnostics.push(crate::Diagnostic {
            kind: crate::DiagnosticKind::Info,
            sealed: crate::diagnostics::Sealed,
            level: None,
            code: stop.code,
            message: format!(
                "Some variants of this document may repeat: Doenet can't count how many different selections this <{tag}> can make, because of {what}. To learn more, see {UNIQUE_VARIANTS_PAGE}"
            ),
            node: Some(n),
            args: crate::diagnostics::texts(args),
            attribute: None,
        });
    }

    /// The text of `<variantControl>` attribute `a` with each reference in
    /// it ignored, as a space: what is written beside one is kept
    /// (CHOICES-2.9). Always some: the `Option` is to read as `attr_text`.
    fn beside_refs(&self, a: crate::dast::AttrId) -> Option<String> {
        let d = self.rd.dast;
        let mut s = String::new();
        for &c in d.attr_children(a) {
            match d.kind(c) {
                crate::dast::NodeKind::Text => s.push_str(d.str(c)),
                crate::dast::NodeKind::Macro | crate::dast::NodeKind::Element => s.push(' '),
                crate::dast::NodeKind::Other => {}
            }
        }
        Some(s)
    }

    /// The entries of attribute `name` of `n`, split as a list's text is
    /// (LISTS-1.6: at commas where there is one, else at spaces); None
    /// when absent or not literal.
    fn list(&self, n: NodeId, name: &str) -> Option<Vec<String>> {
        let a = self.rd.dast.attr(n, name)?;
        let text = self.beside_refs(a)?;
        Some(crate::components::values::list::split_pieces(&text))
    }

    /// The variant names `variantsToInclude` or `variantsToExclude` of the
    /// element at `n` lists, between commas where there is one, else
    /// between spaces (`a, c, d`; LISTS-1.6).
    fn listed_names(&self, n: NodeId, name: &str) -> Option<Vec<String>> {
        let a = self.rd.dast.attr(n, name)?;
        let text = self.beside_refs(a)?;
        Some(split_names(&text))
    }

    /// The errors in the attributes of the `<variantControl>` at `n`, each
    /// at its attribute, as the current core's (`utils/variants.ts`):
    /// a reference in any of them (`doenet-e0085`: the variants are
    /// decided before anything is read, so it is ignored), a name
    /// `variantNames` repeats (`doenet-e0086`: the first is kept), and an
    /// empty `variantsToInclude` (`doenet-e0072`: ignored).
    fn control_diagnostics(&self, n: NodeId) -> Vec<crate::Diagnostic> {
        let d = self.rd.dast;
        let error = |attribute: &str,
                     code: &'static str,
                     message: String,
                     args: &[(&'static str, String)]| {
            crate::Diagnostic {
                kind: crate::DiagnosticKind::Error,
                sealed: crate::diagnostics::Sealed,
                level: None,
                code,
                message,
                node: Some(n),
                args: crate::diagnostics::texts(args.to_vec()),
                attribute: Some(attribute.to_string()),
            }
        };
        let mut out = Vec::new();
        for a in d.attrs(n) {
            let name = d.attr_name(a).to_string();
            if self.rd.attr_text(a).is_none() {
                out.push(error(
                    &name,
                    "doenet-e0085",
                    format!("`{name}` of `<variantControl>` holds a reference. A document's variants are decided before anything else in it, so references can't be read there and are ignored. Write the value itself."),
                    &[("attribute", name.clone())],
                ));
            }
        }
        if let Some(a) = d.attr_peek(n, "variantNames")
            && let Some(text) = self.beside_refs(a)
        {
            let mut seen: Vec<String> = Vec::new();
            let mut repeated: Vec<String> = Vec::new();
            for w in crate::components::values::list::split_pieces(&text) {
                let lower = w.to_lowercase();
                if !seen.contains(&lower) {
                    seen.push(lower);
                } else if !repeated.iter().any(|r| r.to_lowercase() == lower) {
                    repeated.push(w);
                }
            }
            if !repeated.is_empty() {
                let quoted: Vec<String> = repeated.iter().map(|r| format!("`{r}`")).collect();
                let names = match quoted.as_slice() {
                    [one] => one.clone(),
                    [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
                    [] => unreachable!(),
                };
                let tail = if repeated.len() == 1 {
                    "The name is kept where it is first written, and the repeat is ignored."
                } else {
                    "Each name is kept where it is first written, and the repeats are ignored."
                };
                out.push(error(
                    d.attr_name(a),
                    "doenet-e0086",
                    format!("`variantNames` names {names} again. Variant names are compared without case, so each must be different. {tail}"),
                    &[("names", names.clone()), ("namesCount", repeated.len().to_string())],
                ));
            }
        }
        // A `numVariants` that is no number is an error at it, and one
        // that is empty a warning; each is read as not written
        // (ATTRIBUTES-1.1, DIAGNOSTICS-2.8, #5053, #5055, #5065). Written
        // with no value, it is `true`, no number.
        if let Some(a) = d.attr_peek(n, "numVariants")
            && let Some(text) = self.beside_refs(a)
        {
            let name = d.attr_name(a);
            let value = text.trim();
            if value.is_empty() {
                // A reference alone has its error.
                if self.rd.attr_text(a).is_some() {
                    out.push(crate::Diagnostic {
                        kind: crate::DiagnosticKind::Warning,
                        ..error(
                            name,
                            "doenet-w0277",
                            format!("The `{name}` attribute is empty, so it is read as not written. Write a value, or remove the attribute."),
                            &[("attribute", name.to_string())],
                        )
                    });
                }
            } else if num_variants_number(value).is_none() {
                out.push(error(
                    name,
                    "doenet-e0089",
                    format!("The `{name}` attribute needs a number, and `{value}` isn't one, so the attribute is ignored. Write a number, or remove the attribute."),
                    &[("attribute", name.to_string()), ("value", value.to_string())],
                ));
            }
        }
        if let Some(a) = d.attr_peek(n, "variantsToInclude")
            && self.rd.attr_text(a).is_some_and(|t| t.trim().is_empty())
        {
            let name = d.attr_name(a);
            out.push(error(
                name,
                "doenet-e0072",
                format!("The `{name}` attribute is empty, and it needs a value. Write one, as `{name}=\"…\"`, or remove the attribute."),
                &[("attribute", name.to_string())],
            ));
        }
        out
    }

    /// The diagnostics at what the `<variantControl>` at `n` writes that is
    /// changed or not used, its section's variants being `variants`
    /// (#5059): an error at a `numVariants` past 1 to 1000, read as not
    /// written (`variantControl.num-variants-limits`), a warning at names
    /// past the variants there are (`variantControl.names`), a warning at
    /// `seeds` where the variants are unique, and an error where they are
    /// too few to follow (`variantControl.seeds`). Each is decided from
    /// what is written alone, at compile.
    fn limit_diagnostics(
        &self,
        n: NodeId,
        control: &Control,
        variants: &SectionVariants,
    ) -> Vec<crate::Diagnostic> {
        let d = self.rd.dast;
        let said = |kind: crate::DiagnosticKind| {
            move |attribute: &str,
                  code: &'static str,
                  message: String,
                  args: Vec<(&'static str, String)>| crate::Diagnostic {
                kind,
                sealed: crate::diagnostics::Sealed,
                level: None,
                code,
                message,
                node: Some(n),
                args: crate::diagnostics::texts(args),
                attribute: Some(attribute.to_string()),
            }
        };
        let error = said(crate::DiagnosticKind::Error);
        let warning = |attribute: &str,
                       code: &'static str,
                       message: String,
                       args: Vec<(&'static str, String)>| crate::Diagnostic {
            kind: crate::DiagnosticKind::Warning,
            sealed: crate::diagnostics::Sealed,
            level: None,
            code,
            message,
            node: Some(n),
            args: crate::diagnostics::texts(args),
            attribute: Some(attribute.to_string()),
        };
        let plural =
            |k: usize, one: &str, many: String| if k == 1 { one.to_string() } else { many };
        let mut out = Vec::new();
        if let Some(v) = control.num_variants.filter(|v| v.is_finite()) {
            let rounded = (v + 0.5).floor();
            if !(1.0..=1000.0).contains(&rounded)
                && let Some(a) = d.attr_peek(n, "numVariants")
            {
                let value = self.beside_refs(a).unwrap_or_default().trim().to_string();
                out.push(error(
                    d.attr_name(a),
                    "doenet-w0273",
                    format!("`numVariants` is {value}, but a document has from 1 to 1000 variants, so it is read as not written."),
                    vec![("value", value.clone())],
                ));
            }
        }
        let names = control.variant_names.as_deref().unwrap_or_default();
        if names.len() > variants.available
            && let Some(a) = d.attr_peek(n, "variantNames")
        {
            let unused: Vec<String> = names[variants.available..]
                .iter()
                .map(|x| format!("`{x}`"))
                .collect();
            let listed = match unused.as_slice() {
                [one] => one.clone(),
                [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
                [] => unreachable!(),
            };
            let k = variants.available;
            out.push(warning(
                d.attr_name(a),
                "doenet-w0274",
                format!(
                    "`variantNames` names more variants than there are, so these names are not used: {listed}. There {}.",
                    plural(k, "is one variant", format!("are {k} variants")),
                ),
                vec![
                    ("names", listed.clone()),
                    ("count", unused.len().to_string()),
                    ("numVariants", k.to_string()),
                ],
            ));
        }
        if let Some(a) = d.attr_peek(n, "seeds") {
            let given = control.seeds.as_ref().map_or(0, Vec::len);
            let needed = variants.all_names.len();
            if variants.unique {
                out.push(warning(
                    d.attr_name(a),
                    "doenet-w0275",
                    "`seeds` has no effect: the variants are unique, each a combination of the selections rather than a draw from a seed. To draw each variant from its seed, write `uniqueVariants=\"false\"`.".to_string(),
                    Vec::new(),
                ));
            } else if given < needed && self.rd.attr_text(a).is_some() {
                // With a reference among them, the error at it is enough.
                out.push(error(
                    d.attr_name(a),
                    "doenet-w0276",
                    format!(
                        "`seeds` lists {}, but there {}, so none is used. Write a seed for each variant.",
                        plural(given, "one seed", format!("{given} seeds")),
                        plural(needed, "is one variant", format!("are {needed} variants")),
                    ),
                    vec![("given", given.to_string()), ("numVariants", needed.to_string())],
                ));
            }
        }
        out
    }

    /// The errors in what the `<variantControl>` at `n` names of the
    /// `variants` of the `tag` holding it, each at its attribute: a name of
    /// no variant (`doenet-e0079`), and names that exclude every variant
    /// (`doenet-e0087`), as the current core's (CHOICES-2.9).
    fn name_diagnostics(&mut self, n: NodeId, tag: &str, variants: &SectionVariants) {
        let d = self.rd.dast;
        let of = match tag {
            "document" => "document".to_string(),
            tag => format!("`<{tag}>`"),
        };
        let available = &variants.all_names[..variants.available];
        // Each as its author wrote it.
        let as_written = |names: &str| -> Vec<String> {
            (d.attr_peek(n, names).and_then(|a| self.beside_refs(a)))
                .map(|t| match names {
                    "variantsToInclude" | "variantsToExclude" => split_names(&t),
                    "variantNames" => crate::components::values::list::split_pieces(&t),
                    _ => t.split_whitespace().map(str::to_string).collect(),
                })
                .unwrap_or_default()
        };
        let own_names = as_written("variantNames");
        let mut found = Vec::new();
        let mut names_some = false;
        for attribute in ["variantsToInclude", "variantsToExclude"] {
            let including = attribute == "variantsToInclude";
            let mut unknown: Vec<String> = Vec::new();
            for name in as_written(attribute) {
                let lower = name.to_lowercase();
                if available.contains(&lower) {
                    names_some |= including;
                } else if !unknown.iter().any(|u| u.to_lowercase() == lower) {
                    unknown.push(name);
                }
            }
            if unknown.is_empty() {
                continue;
            }
            let quoted: Vec<String> = unknown.iter().map(|u| format!("`{u}`")).collect();
            let named = match quoted.as_slice() {
                [rest @ .., last] if rest.len() > 1 => format!("{}, and {last}", rest.join(", ")),
                _ => crate::diagnostics::Arg::List(quoted.clone()).to_string(),
            };
            // A long list of variants by its first few and its last.
            let mut shown: Vec<String> = available
                .iter()
                .map(|v| {
                    let own = own_names.iter().find(|w| w.to_lowercase() == *v);
                    format!("`{}`", own.unwrap_or(v))
                })
                .collect();
            if shown.len() > MOST_LISTED {
                shown.splice(MOST_LISTED - 2..available.len() - 1, ["…".to_string()]);
            }
            let shown = shown.join(", ");
            let one = unknown.len() == 1;
            let all = including && !names_some;
            let outcome = match (all, one) {
                (true, _) => "As `variantsToInclude` names no variant, every variant is included.",
                (false, true) => "The name is ignored.",
                (false, false) => "The names are ignored.",
            };
            let message = format!(
                "`{attribute}` names {named}, which {} of this {of}. {} {shown}. {outcome}",
                if one {
                    "is not a variant"
                } else {
                    "are not variants"
                },
                match available.len() {
                    1 => "Its one variant is named".to_string(),
                    n => format!("Its {n} variants are named"),
                },
            );
            let mut args = crate::diagnostics::texts(Vec::from([
                ("attribute", attribute.to_string()),
                ("component", tag.to_string()),
                ("numVariants", available.len().to_string()),
                ("variants", shown),
                (
                    "outcome",
                    if all { "allVariants" } else { "ignored" }.to_string(),
                ),
            ]));
            args.insert("names", quoted.into());
            found.push((attribute, "doenet-e0079", message, args));
        }
        if variants.all_excluded {
            let within = if names_some {
                " that `variantsToInclude` names"
            } else {
                ""
            };
            let message = format!(
                "`variantsToExclude` excludes every variant of this {of}{within}, which leaves none. Every variant is included."
            );
            let args = crate::diagnostics::texts(Vec::from([
                ("component", tag.to_string()),
                (
                    "withInclude",
                    if names_some { "yes" } else { "no" }.to_string(),
                ),
            ]));
            found.push(("variantsToExclude", "doenet-e0087", message, args));
        }
        for (attribute, code, message, args) in found {
            // A copy's control is told once, where it is written.
            if (self.out.diagnostics.iter()).any(|x| {
                x.node == Some(n) && x.code == code && x.attribute.as_deref() == Some(attribute)
            }) {
                continue;
            }
            self.out.diagnostics.push(crate::Diagnostic {
                kind: crate::DiagnosticKind::Error,
                sealed: crate::diagnostics::Sealed,
                level: None,
                code,
                message,
                node: Some(n),
                args,
                attribute: Some(attribute.to_string()),
            });
        }
    }

    fn control(&self, n: NodeId) -> Control {
        let d = self.rd.dast;
        let num_variants = d
            .attr(n, "numVariants")
            .and_then(|a| self.beside_refs(a))
            .and_then(|t| num_variants_number(&t));
        let unique = d.attr(n, "uniqueVariants").map(|a| {
            let text = self.rd.attr_text(a).unwrap_or_default();
            let text = text.trim();
            text.is_empty() || text.eq_ignore_ascii_case("true")
        });
        let lower = |v: Vec<String>| v.into_iter().map(|s| s.to_lowercase()).collect();
        Control {
            num_variants,
            // A repeated name is kept where it is first written.
            variant_names: self
                .list(n, "variantNames")
                .map(lower)
                .map(|v: Vec<String>| {
                    let mut kept: Vec<String> = Vec::new();
                    for name in v {
                        if !kept.contains(&name) {
                            kept.push(name);
                        }
                    }
                    kept
                }),
            // Split as a list's text is, so `50, 20, 30` is the seeds
            // `50 20 30` is (LISTS-1.6, #5045).
            seeds: self.list(n, "seeds"),
            // An empty `variantsToInclude` is ignored, with an error.
            include: self
                .listed_names(n, "variantsToInclude")
                .filter(|v| !v.is_empty())
                .map(lower),
            exclude: self.listed_names(n, "variantsToExclude").map(lower),
            unique,
        }
    }

    /// Whether the `<variantControl>` at `n` is made from another, with
    /// `extend`, `copy` or `copyWithState`: an error, and ignored
    /// (variantControl.written-out).
    fn made_from(&self, n: NodeId) -> bool {
        self.rd.dast.attr_peek(n, "extend").is_some()
    }

    /// The `<variantControl>` child of element `(t, e)` written out, if
    /// any: one made from another is passed over.
    fn control_child(&self, t: TemplateId, e: ElemId) -> Option<NodeId> {
        self.elem(t, e).children.iter().find_map(|c| match c {
            Child::Elem(k)
                if self.is(t, *k, VariantDecl::Control)
                    && !self.made_from(self.elem(t, *k).node) =>
            {
                Some(self.elem(t, *k).node)
            }
            _ => None,
        })
    }

    /// `gatherVariantComponents` over `children` of template `t`.
    fn gather(&mut self, t: TemplateId, children: &[Child]) -> Vec<usize> {
        let mut out = Vec::new();
        for c in children {
            let Child::Elem(e) = *c else { continue };
            if let Some(k) = self.component(t, e) {
                out.push(k);
                continue;
            }
            let el = self.elem(t, e);
            // A code editor's content is another document's.
            if el.node != NodeId::NONE && self.rd.dast.str(el.node) == "codeEditor" {
                continue;
            }
            match &el.body {
                Body::Repeat { template } => {
                    let template = *template;
                    let kids = self.settled.templates[template.index()].children.clone();
                    let under = self.gather(template, &kids);
                    if !under.is_empty() {
                        let k = self.opaque((t, e), under);
                        out.push(k);
                    }
                }
                _ => {
                    let mut kids = el.children.clone();
                    // A pretzel problem's random choices are those of its
                    // statement and its answer: what else it holds isn't
                    // shown, and a variantControl there is ignored
                    // (CHOICES-2.10, #5499).
                    if el.component_type.plays(Role::PretzelProblem) {
                        let d = self.rd.dast;
                        kids.retain(|c| {
                            matches!(c, Child::Elem(k) if {
                                let n = self.elem(t, *k).node;
                                n != NodeId::NONE && matches!(d.str(n), "statement" | "answer" | "givenAnswer")
                            })
                        });
                    }
                    out.extend(self.gather(t, &kids));
                }
            }
        }
        out
    }

    /// A node of kind `Opaque` over `under`.
    fn opaque(&mut self, at: (TemplateId, ElemId), under: Vec<usize>) -> usize {
        let one = under.iter().all(|&k| self.out.nodes[k].count == Some(1.0));
        self.push(VNode {
            node: NodeId::NONE,
            at,
            kind: VKind::Opaque,
            children: Vec::new(),
            count: one.then_some(1.0),
        })
    }

    /// A product node over `children`, counted.
    fn product(&mut self, at: (TemplateId, ElemId), children: Vec<usize>) -> usize {
        let count = children
            .iter()
            .try_fold(1.0, |a, &k| self.out.nodes[k].count.map(|c| a * c))
            .filter(|&n| n > 0.0);
        self.push(VNode {
            node: NodeId::NONE,
            at,
            kind: VKind::Product,
            children,
            count,
        })
    }

    /// Element `(t, e)` as a variant component, if its type makes one.
    fn component(&mut self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = self.elem(t, e);
        // The choice input an answer makes of its `<choice>`s shuffles as
        // the answer's attributes say (ADR 0088).
        let n = if el.node == NodeId::NONE
            && el.name_scope != ElemId::NONE
            && el.component_type.plays(Role::ImplicitChoiceInput)
        {
            self.elem(t, el.name_scope).node
        } else {
            el.node
        };
        // Any other element the compile made (an answer's input) is none;
        // a pretzel problem is gathered through (`gather`, #5499).
        if n == NodeId::NONE || el.component_type.plays(Role::PretzelProblem) {
            return None;
        }
        let d = self.rd.dast;
        use VariantDecl as V;
        // A selection of nothing, its `numToSelect` a literal 0 or less,
        // adds no variants and stops no count, whatever else it holds or
        // reads, in error or not (CHOICES-2.10, #5049). Options that name
        // variants are checked first: at 0 they are always in error.
        let names_variants = |n: NodeId| {
            d.children(n).iter().any(|&o| {
                d.kind(o) == NodeKind::Element && d.attr_peek(o, "selectForVariants").is_some()
            })
        };
        let checked_first = !el.component_type.plays(Role::Refused) && names_variants(n);
        if !checked_first
            && matches!(
                ComponentType::from_tag(d.str(n)).and_then(ComponentType::creates_variants),
                Some(V::Select | V::Sequence | V::Primes | V::Uncounted(_))
            )
            && (self.selects_none(n) || self.draws_nothing.contains(&n))
        {
            return Some(self.none_selected(t, e));
        }
        // A select boxed for an error (a cycle through its count, #4346)
        // still can't count its selections when they are given by no
        // literal: the info is the current core's, beside the error
        // (CHOICES-2.10).
        if el.component_type.plays(Role::Refused)
            && ComponentType::from_tag(d.str(n)).and_then(ComponentType::creates_variants)
                == Some(V::Select)
        {
            let not_literal = |name: &str| {
                d.attr_peek(n, name)
                    .is_some_and(|a| self.rd.attr_text(a).is_none())
            };
            if not_literal("numToSelect") {
                self.stop_info(n, Stop::not_literal("numToSelect"));
            } else if not_literal("withReplacement") {
                self.stop_info(n, Stop::not_literal("withReplacement"));
            }
            // Options that pick by variant or by weight can't be counted
            // in error either, as without one; the error says enough, so
            // no info (select.option-select-for-variants). One that
            // selects none adds no variants all the same (CHOICES-2.10).
            let none = d
                .attr_peek(n, "numToSelect")
                .and_then(|a| self.rd.attr_text(a))
                .is_some_and(|t| t.trim().parse::<f64>().is_ok_and(|v| v == 0.0));
            let weighted = !none
                && d.children(n).iter().any(|&o| {
                    d.kind(o) == NodeKind::Element
                        && (d.attr_peek(o, "selectForVariants").is_some()
                            || d.attr_peek(o, "selectWeight").is_some())
                });
            if weighted {
                return Some(self.push(VNode {
                    node: NodeId::NONE,
                    at: (t, e),
                    kind: VKind::Product,
                    children: Vec::new(),
                    count: None,
                }));
            }
        }
        // What its type is to the variants: its definition says (ADR 0038).
        let Some(decl) = el.component_type.creates_variants() else {
            // An element with a control is a variant component, of the
            // variants under it.
            self.control_child(t, e)?;
            let kids = el.children.clone();
            let under = self.gather(t, &kids);
            return Some(self.product((t, e), under));
        };
        Some(match decl {
            V::Select => {
                let Body::Choice(cid) = el.body else {
                    return Some(self.push(VNode {
                        node: NodeId::NONE,
                        at: (t, e),
                        kind: VKind::Product,
                        children: Vec::new(),
                        count: None,
                    }));
                };
                self.select(t, e, cid)
            }
            V::Repeat => {
                let under = match el.body {
                    Body::Repeat { template } => {
                        let kids = self.settled.templates[template.index()].children.clone();
                        self.gather(template, &kids)
                    }
                    Body::Choice(cid) => {
                        let mut under = Vec::new();
                        for &b in &self.settled.choices[cid.index()].branches {
                            let kids = self.settled.templates[b.index()].children.clone();
                            under.extend(self.gather(b, &kids));
                        }
                        under
                    }
                    _ => Vec::new(),
                };
                self.opaque((t, e), under)
            }
            V::Sequence => self.sequence(t, e),
            V::Primes => self.primes(t, e),
            V::Uncounted(stops) => {
                if let Some(stop) = self.uncounted_stop(n, stops) {
                    self.stop_info(n, stop);
                }
                self.push(VNode {
                    node: NodeId::NONE,
                    at: (t, e),
                    kind: VKind::Product,
                    children: Vec::new(),
                    count: None,
                })
            }
            V::Sampler => {
                // Every sample is the variant's in this core: whether the
                // variant determines it decides only how many variants
                // there are, which is where it is read.
                let seeded = d.attr(n, "variantDeterminesSeed").is_some_and(|a| {
                    let text = self.rd.attr_text(a).unwrap_or_default();
                    let text = text.trim().to_string();
                    text.is_empty() || text.eq_ignore_ascii_case("true")
                });
                if !seeded {
                    self.out.free_draws.insert((t, e));
                }
                self.push(VNode {
                    node: NodeId::NONE,
                    at: (t, e),
                    kind: VKind::Product,
                    children: Vec::new(),
                    count: (!seeded).then_some(1.0),
                })
            }
            V::Shuffle => {
                let kids = el.children.clone();
                // Each child one component: not a list, nor anything that
                // stands for components (a reference, a repeat, a select),
                // which the current core cannot count either.
                let one = |c: &Child| match c {
                    Child::Elem(k) => {
                        let ty = self.elem(t, *k).component_type;
                        !ty.lists_entries() && ty.structure_kind().is_none()
                    }
                    Child::Text(s) => d.strings.get(*s).trim().is_empty(),
                    Child::Macro(_) => false,
                };
                // Items written as text or references are planned as values,
                // not children: how many they are isn't counted (#4183).
                let written = d.children(n).iter().any(|&k| match d.kind(k) {
                    NodeKind::Element => false,
                    NodeKind::Text => !d.str(k).trim().is_empty(),
                    _ => true,
                });
                let simple = !written && kids.iter().all(one);
                let n_comps = kids.iter().filter(|c| matches!(c, Child::Elem(_))).count() as u32;
                // Items written as text alone are as many as its pieces,
                // as a list's text splits (#5068).
                let text_items = (d.children(n).iter())
                    .all(|&k| d.kind(k) == NodeKind::Text)
                    .then(|| {
                        let text: String = d.children(n).iter().map(|&k| d.str(k)).collect();
                        crate::components::values::list::split_pieces(&text).len() as u32
                    });
                let items = match text_items {
                    Some(k) => Some((k, k)),
                    None => simple.then_some((n_comps, n_comps)),
                };
                let under = self.gather(t, &kids);
                self.shuffle((t, e), under, items)
            }
            V::ChoiceInput => {
                let kids = el.children.clone();
                let shuffle = self.rd.attr_flag(n, "shuffleOrder");
                let under = self.gather(t, &kids);
                if !shuffle {
                    return Some(self.product((t, e), under));
                }
                let n_choices = kids
                    .iter()
                    .filter(|c| matches!(c, Child::Elem(k) if self.is(t, *k, V::Choice)))
                    .count() as u32;
                // Beside the choices, only what makes none: a label, a
                // short description (#5069).
                let simple = kids.iter().all(|c| match c {
                    Child::Elem(k) => {
                        let el = self.elem(t, *k);
                        self.is(t, *k, V::Choice)
                            || el.component_type.creates_variants().is_none()
                                && el.node != NodeId::NONE
                    }
                    Child::Text(s) => d.strings.get(*s).trim().is_empty(),
                    Child::Macro(_) => false,
                });
                let shuffled = if self.rd.attr_flag(n, "preserveLastChoice") {
                    n_choices.saturating_sub(1).max(1)
                } else {
                    n_choices
                };
                self.shuffle((t, e), under, simple.then_some((n_choices, shuffled)))
            }
            V::Arranged(crate::components::Arrangement {
                item,
                group,
                shuffle_attr,
                fixed_first,
                second,
            }) => {
                let kids = el.children.clone();
                let under = self.gather(t, &kids);
                // Shuffled unless the attribute says false; one that holds
                // a reference isn't counted.
                let shuffled = match shuffle_attr
                    .and_then(|attr| d.attr_peek(n, attr))
                    .map(|a| self.rd.attr_text(a))
                {
                    None => Some(true),
                    Some(None) => None,
                    Some(Some(text)) => Some(!text.trim().eq_ignore_ascii_case("false")),
                };
                if shuffled == Some(false) {
                    return Some(self.product((t, e), under));
                }
                let items = shuffled.and_then(|_| self.arranged_items(t, &kids, item, group, true));
                match second {
                    None => {
                        // The first kept first: the rest shuffled. A mode
                        // from a reference isn't counted.
                        let first = match fixed_first
                            .and_then(|(attr, _)| d.attr_peek(n, attr))
                            .map(|a| self.rd.attr_text(a))
                        {
                            None => Some(false),
                            Some(None) => None,
                            Some(Some(text)) => Some(
                                fixed_first
                                    .is_some_and(|(_, v)| text.trim().eq_ignore_ascii_case(v)),
                            ),
                        };
                        let items = items
                            .zip(first)
                            .map(|(k, first)| (k, if first { k.saturating_sub(1) } else { k }));
                        self.shuffle((t, e), under, items)
                    }
                    Some(second) => {
                        let seconds =
                            items.and_then(|_| self.arranged_items(t, &kids, second, group, true));
                        self.matching((t, e), under, items.zip(seconds))
                    }
                }
            }
            V::Section | V::Document => self.section(t, e)?,
            V::Product => {
                let kids = el.children.clone();
                let under = self.gather(t, &kids);
                self.product((t, e), under)
            }
            // Read where they sit, no variant component.
            V::Control | V::Choice => return None,
        })
    }

    /// How many `item`s a `<cardSort>` or a `<parsons>` holds among
    /// `children` of template `t`, those inside a `group` too (at the top
    /// only); None where something there may make items, so they can't be
    /// counted from what is written (a reference, a repeat, a select).
    fn arranged_items(
        &self,
        t: TemplateId,
        children: &[Child],
        item: ComponentType,
        group: ComponentType,
        top: bool,
    ) -> Option<u32> {
        let mut count = 0;
        for c in children {
            match c {
                Child::Text(_) => {}
                Child::Macro(_) => return None,
                Child::Elem(k) => {
                    let el = self.elem(t, *k);
                    let ty = el.component_type;
                    if ty == item {
                        count += 1;
                    } else if top && ty == group {
                        let kids = el.children.clone();
                        count += self.arranged_items(t, &kids, item, group, false)?;
                    } else if ty.creates_variants().is_some() || el.node == NodeId::NONE {
                        return None;
                    }
                }
            }
        }
        Some(count)
    }

    /// Whether the element at `(t, e)` is `decl` to the variants.
    fn is(&self, t: TemplateId, e: ElemId, decl: VariantDecl) -> bool {
        self.elem(t, e).component_type.creates_variants() == Some(decl)
    }

    /// A shuffle of `n` components, `shuffled` of them shuffled, with the
    /// components `under` it.
    fn shuffle(
        &mut self,
        at: (TemplateId, ElemId),
        under: Vec<usize>,
        n: Option<(u32, u32)>,
    ) -> usize {
        let product = under
            .iter()
            .try_fold(1.0, |a, &k| self.out.nodes[k].count.map(|c| a * c));
        let count = match (n, product) {
            (Some((_, s)), Some(p)) => Some(p * factorial(s as u64) as f64).filter(|&v| v > 0.0),
            _ => None,
        };
        let (n, shuffled) = n.unwrap_or((0, 0));
        self.push(VNode {
            node: NodeId::NONE,
            at,
            kind: VKind::Shuffle { n, shuffled },
            children: under,
            count,
        })
    }

    /// A matching of `premises` and `responses`, each shuffled, with the
    /// components `under` it: none counted when either can't be.
    fn matching(
        &mut self,
        at: (TemplateId, ElemId),
        under: Vec<usize>,
        items: Option<(u32, u32)>,
    ) -> usize {
        let product = under
            .iter()
            .try_fold(1.0, |a, &k| self.out.nodes[k].count.map(|c| a * c));
        let count = match (items, product) {
            (Some((n, m)), Some(p)) => {
                Some(p * factorial(n as u64).saturating_mul(factorial(m as u64)) as f64)
                    .filter(|&v| v > 0.0)
            }
            _ => None,
        };
        let (premises, responses) = items.unwrap_or((0, 0));
        self.push(VNode {
            node: NodeId::NONE,
            at,
            kind: VKind::Matching {
                premises,
                responses,
            },
            children: under,
            count,
        })
    }

    /// A select: one product node per option.
    /// Whether the selection at `n` writes a `numToSelect` that is a
    /// literal whole number of 0 or less: it selects nothing.
    fn selects_none(&self, n: NodeId) -> bool {
        self.rd
            .dast
            .attr_peek(n, "numToSelect")
            .and_then(|a| self.rd.attr_text(a))
            .and_then(|t| t.trim().parse::<f64>().ok())
            .is_some_and(|v| v <= 0.0 && v.fract() == 0.0)
    }

    /// The node of a selection of nothing at `(t, e)`: one combination.
    fn none_selected(&mut self, t: TemplateId, e: ElemId) -> usize {
        self.push(VNode {
            node: NodeId::NONE,
            at: (t, e),
            kind: VKind::Product,
            children: Vec::new(),
            count: Some(1.0),
        })
    }

    fn select(&mut self, t: TemplateId, e: ElemId, cid: ChoiceId) -> usize {
        let def = &self.settled.choices[cid.index()];
        let n = self.elem(t, e).node;
        let d = self.rd.dast;
        // One made from a select of nothing selects nothing too.
        if d.attr_peek(n, "numToSelect").is_none() && def.num_to_select == Some(0) {
            return self.none_selected(t, e);
        }
        let branches = def.branches.clone();
        let weighted = def.weights.iter().any(|&w| w != 1.0) || !def.for_variants.is_empty();
        // Literal `numToSelect` and `withReplacement` only, its own or
        // those it takes from the select it is made from.
        let num = match d.attr_peek(n, "numToSelect") {
            None => def.num_to_select.map(f64::from),
            Some(a) => self
                .rd
                .attr_text(a)
                .and_then(|t| t.trim().parse::<f64>().ok())
                .filter(|v| *v >= 0.0 && v.fract() == 0.0),
        };
        let with_replacement = match d.attr_peek(n, "withReplacement") {
            None => Some(def.with_replacement),
            Some(a) => self.rd.attr_text(a).and_then(|t| {
                let t = t.trim().to_lowercase();
                match t.as_str() {
                    "" | "true" => Some(true),
                    "false" => Some(false),
                    _ => None,
                }
            }),
        };
        let mut options = Vec::with_capacity(branches.len());
        for &b in &branches {
            let kids = self.settled.templates[b.index()].children.clone();
            let under = self.gather(b, &kids);
            options.push(self.product((b, ElemId::NONE), under));
        }
        let by_child: Option<Vec<f64>> = options.iter().map(|&k| self.out.nodes[k].count).collect();
        let count = match (num, with_replacement, by_child, weighted) {
            (Some(num), Some(repl), Some(by_child), false) => {
                let num = num as u32;
                if by_child.is_empty() {
                    Some(1.0)
                } else if repl || num == 1 {
                    Some(by_child.iter().sum::<f64>().powi(num as i32))
                } else if num as usize > by_child.len() {
                    None
                } else if by_child.iter().all(|&x| x == by_child[0]) {
                    let n_children = by_child.len();
                    let perms: f64 = (n_children + 1 - num as usize..=n_children)
                        .map(|x| x as f64)
                        .product();
                    Some(perms * by_child[0].powi(num as i32))
                } else {
                    Some(count_options(&by_child, num))
                }
            }
            _ => None,
        }
        .filter(|&v| v > 0.0);
        // What stops the count, said in an info (CHOICES-2.10): a weight,
        // or a parameter that is no literal. An invalid literal is an
        // error, which says enough.
        let not_literal = |name: &str| {
            d.attr_peek(n, name)
                .is_some_and(|a| self.rd.attr_text(a).is_none())
        };
        let stop = if weighted {
            let attribute = if def.for_variants.is_empty() {
                "selectWeight"
            } else {
                "selectForVariants"
            };
            Some(Stop {
                code: "doenet-i0025",
                attribute,
            })
        } else if num.is_none() && not_literal("numToSelect") {
            Some(Stop::not_literal("numToSelect"))
        } else if with_replacement.is_none() && not_literal("withReplacement") {
            Some(Stop::not_literal("withReplacement"))
        } else {
            None
        };
        if let Some(stop) = stop {
            self.stop_info(n, stop);
        }
        self.push(VNode {
            node: NodeId::NONE,
            at: (t, e),
            kind: VKind::Select {
                num_to_select: num.unwrap_or(1.0) as u32,
                with_replacement: with_replacement.unwrap_or(false),
            },
            children: options,
            count,
        })
    }

    /// A selection from a sequence, its parameters literal.
    fn sequence(&mut self, t: TemplateId, e: ElemId) -> usize {
        let n = self.elem(t, e).node;
        let counted = self.sequence_count(n);
        self.sequence_node(t, e, counted, None)
    }

    /// A selection of primes, its parameters literal, as one from the
    /// sequence of the primes in its range (`SelectPrimeNumbers.js`).
    fn primes(&mut self, t: TemplateId, e: ElemId) -> usize {
        let n = self.elem(t, e).node;
        let counted = self.primes_count(n);
        let range = counted.as_ref().ok().map(|c| (c.4, c.5));
        self.sequence_node(t, e, counted, range)
    }

    /// The node of a selection from a sequence counted as `counted`, of
    /// the primes in `primes` if given.
    fn sequence_node(
        &mut self,
        t: TemplateId,
        e: ElemId,
        counted: std::result::Result<SequenceCount, Option<Stop>>,
        primes: Option<(f64, f64)>,
    ) -> usize {
        let n = self.elem(t, e).node;
        if let Err(Some(stop)) = counted {
            self.stop_info(n, stop);
        }
        let (kind, count) = match counted.ok() {
            Some((n_options, exclude, num_to_select, with_replacement, from, step)) => {
                let left = (n_options - exclude.len() as u64) as f64;
                let count = if with_replacement || num_to_select == 1 {
                    // Past `i32::MAX` the power is 0, 1 or infinite as it is there.
                    left.powi(num_to_select.min(i32::MAX as u32) as i32)
                } else {
                    // The falling product, stopped once it is 0 or infinite:
                    // `numToSelect` may be any `u32`, a billion factors.
                    let mut count = 1.0;
                    for i in 0..num_to_select {
                        count *= left - i as f64;
                        if !(count.is_finite() && count > 0.0) {
                            break;
                        }
                    }
                    count
                };
                (
                    VKind::Sequence {
                        n_options: left as u64,
                        exclude,
                        from,
                        step,
                        num_to_select,
                        with_replacement,
                        primes,
                    },
                    Some(count).filter(|&v| v > 0.0),
                )
            }
            None => (VKind::Product, None),
        };
        self.push(VNode {
            node: NodeId::NONE,
            at: (t, e),
            kind,
            children: Vec::new(),
            count,
        })
    }

    /// What would stop the count of the uncounted selection at `n`
    /// (CHOICES-2.10), as `stops` says which of its parameters do: the
    /// first, in the current core's order.
    fn uncounted_stop(&self, n: NodeId, stops: crate::components::UncountedStops) -> Option<Stop> {
        use crate::components::UncountedStops as S;
        let d = self.rd.dast;
        let not_literal = |name: &str| {
            d.attr_peek(n, name)
                .is_some_and(|a| self.rd.attr_text(a).is_none())
        };
        match stops {
            S::DiscreteNumToSelect => {
                let discrete = d
                    .attr_peek(n, "type")
                    .and_then(|a| self.rd.attr_text(a))
                    .is_some_and(|t| {
                        matches!(
                            t.trim().to_lowercase().as_str(),
                            "discreteuniform" | "binomial" | "poisson" | "hypergeometric"
                        )
                    });
                (discrete && not_literal("numToSelect")).then(|| Stop::not_literal("numToSelect"))
            }
        }
    }

    /// A selection's (length, excluded positions, numToSelect,
    /// withReplacement, from, step), from literal attributes as the
    /// current core reads them; when it cannot tell, what stops the count,
    /// none for an invalid literal, which is an error.
    fn sequence_count(&self, n: NodeId) -> std::result::Result<SequenceCount, Option<Stop>> {
        let d = self.rd.dast;
        // An attribute's text, None when absent; a reference stops the
        // count, said in an info.
        let text = |name: &'static str| -> std::result::Result<Option<String>, Option<Stop>> {
            match d.attr_peek(n, name) {
                None => Ok(None),
                Some(a) => match self.rd.attr_text(a) {
                    Some(t) => Ok(Some(t.trim().to_string())),
                    None => Err(Some(Stop::not_literal(name))),
                },
            }
        };
        // An invalid literal is an error, which says enough: no info.
        let invalid = || None::<Stop>;
        let kind = text("type")?.map(|s| s.to_lowercase());
        let letters_type = match kind.as_deref() {
            None | Some("number") => false,
            Some("letters") => true,
            _ => return Err(invalid()),
        };
        let num = match text("numToSelect")? {
            None => 1.0,
            Some(s) => s
                .parse::<f64>()
                .ok()
                .filter(|v| *v >= 0.0 && v.fract() == 0.0)
                .ok_or_else(invalid)?,
        } as u32;
        let with_replacement = match text("withReplacement")?.map(|s| s.to_lowercase()) {
            None => false,
            Some(s) if s.is_empty() || s == "true" => true,
            Some(s) if s == "false" => false,
            Some(_) => return Err(invalid()),
        };
        if d.attr_peek(n, "excludeCombinations").is_some() {
            return Err(Some(Stop {
                code: "doenet-i0032",
                attribute: "excludeCombinations",
            }));
        }
        // Coprime picks are counted only when `coprime` is literally false,
        // as the current core counts them (ADR 0079), or does nothing: one
        // pick is coprime alone, and letters have no factors (CHOICES-2.10).
        let coprime = d.attr_peek(n, "coprime").map(|a| self.rd.attr_text(a));
        let coprime_stops = match coprime {
            None => false,
            Some(None) => true,
            Some(Some(t)) => !t.trim().eq_ignore_ascii_case("false") && num > 1 && !letters_type,
        };
        if coprime_stops {
            return Err(Some(Stop {
                code: "doenet-i0026",
                attribute: "coprime",
            }));
        }
        let value = |s: &str| -> Option<f64> {
            if letters_type {
                letters_number(s)
            } else {
                s.parse::<f64>().ok().filter(|v| v.is_finite())
            }
        };
        let from = text("from")?
            .map(|s| value(&s))
            .map_or(Some(None), |v| v.map(Some))
            .ok_or_else(invalid)?;
        let to = text("to")?
            .map(|s| value(&s))
            .map_or(Some(None), |v| v.map(Some))
            .ok_or_else(invalid)?;
        let step = text("step")?
            .map(|s| s.parse::<f64>().ok().filter(|v| v.is_finite()))
            .map_or(Some(None), |v| v.map(Some))
            .ok_or_else(invalid)?;
        let length = text("length")?
            .map(|s| s.parse::<f64>().ok().filter(|v| v.fract() == 0.0))
            .map_or(Some(None), |v| v.map(Some))
            .ok_or_else(invalid)?;
        if letters_type && step.is_some_and(|s| s.fract() != 0.0) {
            return Err(invalid());
        }
        // The current core's sort, when given, must be literal, and of one
        // pick only.
        // Not counted yet, but sorted picks can be: no info (CHOICES-2.10).
        if let Some(sort) = text("sort").map_err(|_| None)?
            && sort.to_lowercase() != "unsorted"
            && num > 1
        {
            return Err(None);
        }
        let (from, step, length) =
            crate::program::sequence_parameters(from, to, step, length.map(|l| l.max(0.0)))
                .ok_or_else(invalid)?;
        if !(length.is_finite() && length >= 0.0) {
            return Err(invalid());
        }
        let mut exclude: Vec<u64> = Vec::new();
        if let Some(words) = text("exclude")? {
            let mut xs: Vec<f64> = words
                .split_whitespace()
                .map(value)
                .collect::<Option<_>>()
                .ok_or_else(invalid)?;
            xs.order_by(f64::total_cmp);
            xs.dedup();
            for x in xs {
                if x < from {
                    continue;
                }
                let ind = (x - from) / step;
                if ind > length - 1.0 + 1e-10 {
                    break;
                }
                if (ind - ind.round()).abs() < 1e-10 {
                    exclude.push(ind.round() as u64);
                }
            }
        }
        if length as u64 <= exclude.len() as u64 {
            return Err(invalid());
        }
        Ok((length as u64, exclude, num, with_replacement, from, step))
    }

    /// A selection of primes' (number of primes in its range, excluded
    /// positions, numToSelect, withReplacement, from, to), from literal
    /// attributes as the current core reads them
    /// (`SelectPrimeNumbers.determineNumberOfUniqueVariants`); when it
    /// cannot tell, what stops the count, none for an invalid literal,
    /// which is an error.
    fn primes_count(&self, n: NodeId) -> std::result::Result<SequenceCount, Option<Stop>> {
        let d = self.rd.dast;
        let text = |name: &'static str| -> std::result::Result<Option<String>, Option<Stop>> {
            match d.attr_peek(n, name) {
                None => Ok(None),
                Some(a) => match self.rd.attr_text(a) {
                    Some(t) => Ok(Some(t.trim().to_string())),
                    None => Err(Some(Stop::not_literal(name))),
                },
            }
        };
        let invalid = || None::<Stop>;
        let num = match text("numToSelect")? {
            None => 1.0,
            Some(s) => s
                .parse::<f64>()
                .ok()
                .filter(|v| *v >= 0.0 && v.fract() == 0.0)
                .ok_or_else(invalid)?,
        } as u32;
        let with_replacement = match text("withReplacement")?.map(|s| s.to_lowercase()) {
            None => false,
            Some(s) if s.is_empty() || s == "true" => true,
            Some(s) if s == "false" => false,
            Some(_) => return Err(invalid()),
        };
        let number = |s: Option<String>, default: f64| match s {
            None => Some(default),
            Some(s) => s.parse::<f64>().ok().filter(|v| v.is_finite()),
        };
        let from = number(text("from")?, 2.0).ok_or_else(invalid)?;
        let to = number(text("to")?, 100.0).ok_or_else(invalid)?;
        if d.attr_peek(n, "excludeCombinations").is_some() {
            return Err(Some(Stop {
                code: "doenet-i0032",
                attribute: "excludeCombinations",
            }));
        }
        let excluded: Vec<f64> = match text("exclude")? {
            None => Vec::new(),
            Some(words) => words
                .split_whitespace()
                .map(|w| w.parse::<f64>().ok().filter(|v| v.is_finite()))
                .collect::<Option<_>>()
                .ok_or_else(invalid)?,
        };
        // A sort of more than one pick is not counted yet: no info, as
        // for a selection from a sequence (CHOICES-2.10).
        if let Some(sort) = text("sort").map_err(|_| None)?
            && sort.to_lowercase() != "unsorted"
            && num > 1
        {
            return Err(None);
        }
        let primes = crate::program::primes_between(from, to).ok_or_else(invalid)?;
        let mut exclude: Vec<u64> = excluded
            .iter()
            .filter(|x| x.fract() == 0.0 && **x >= 0.0)
            .filter_map(|&x| primes.binary_search(&(x as u64)).ok())
            .map(|k| k as u64)
            .collect();
        exclude.order();
        exclude.dedup();
        if primes.len() as u64 <= exclude.len() as u64 {
            return Err(invalid());
        }
        Ok((
            primes.len() as u64,
            exclude,
            num,
            with_replacement,
            from,
            to,
        ))
    }

    /// The document, or a section: `getNumVariants` and
    /// `determineVariantsForSection`. None for a section without a
    /// control that is to be gathered as a product, which it returns as
    /// that.
    fn section(&mut self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = self.elem(t, e);
        let is_document = el.component_type.creates_variants() == Some(VariantDecl::Document);
        let control = self.control_child(t, e);
        let kids = el.children.clone();
        if control.is_none() && !is_document {
            let under = self.gather(t, &kids);
            return Some(self.product((t, e), under));
        }
        if control.is_none() && is_document {
            // A document whose one child is a section with a control takes
            // that section's variants.
            let non_blank: Vec<&Child> = kids
                .iter()
                .filter(|c| match c {
                    Child::Text(s) => !self.rd.dast.strings.get(*s).trim().is_empty(),
                    _ => true,
                })
                .collect();
            if let [Child::Elem(s)] = non_blank.as_slice()
                && self.is(t, *s, VariantDecl::Section)
                && self.control_child(t, *s).is_some()
            {
                let s = *s;
                let under = self.gather(t, &kids);
                let inner =
                    self.out
                        .by_elem
                        .get(&(t, s))
                        .and_then(|&k| match &self.out.nodes[k].kind {
                            VKind::Section(v) => Some((**v).clone()),
                            _ => None,
                        });
                if let Some(v) = inner {
                    let n = v.names.len();
                    let variants = SectionVariants {
                        names: v.names,
                        all_names: v.all_names,
                        seeds: (1..=n).map(|i| i.to_string()).collect(),
                        unique_indices: (1..=n as u64).collect(),
                        unique: true,
                        ..Default::default()
                    };
                    return Some(self.push(VNode {
                        node: NodeId::NONE,
                        at: (t, e),
                        kind: VKind::Section(Box::new(variants)),
                        children: under,
                        count: Some(n as f64),
                    }));
                }
            }
        }
        let control_node = control;
        let control = control.map(|c| self.control(c)).unwrap_or_default();
        let mark = self.out.diagnostics.len();
        let under = self.gather(t, &kids);
        if control.unique == Some(false) {
            // Variants that don't ask to be unique aren't counted, so
            // nothing in them stops a count (CHOICES-2.10).
            let mut i = mark;
            while i < self.out.diagnostics.len() {
                if Stop::CODES.contains(&self.out.diagnostics[i].code) {
                    self.out.diagnostics.remove(i);
                } else {
                    i += 1;
                }
            }
        }
        let product = under
            .iter()
            .try_fold(1.0, |a, &k| self.out.nodes[k].count.map(|c| a * c))
            .filter(|&n| n > 0.0);
        let variants = section_variants(&control, product);
        if let Some(n) = control_node {
            let tag = if is_document {
                "document".to_string()
            } else {
                // A division is written by its type (`<section>`).
                let (d, el) = (self.rd.dast, self.elem(t, e).node);
                (d.attr_peek(el, "type").filter(|_| d.str(el) == "division"))
                    .and_then(|a| self.rd.attr_text(a))
                    .map_or_else(|| d.str(el).to_string(), |ty| ty.trim().to_string())
            };
            self.name_diagnostics(n, &tag, &variants);
            let found = self.limit_diagnostics(n, &control, &variants);
            self.out.diagnostics.extend(found);
        }
        let count = Some(variants.names.len() as f64);
        Some(self.push(VNode {
            node: NodeId::NONE,
            at: (t, e),
            kind: VKind::Section(Box::new(variants)),
            children: under,
            count,
        }))
    }
}

/// A `numVariants` read as any number is (ATTRIBUTES-1.1): `2+2` is 4; None
/// for one that is no finite number.
fn num_variants_number(text: &str) -> Option<f64> {
    let t = text.trim();
    t.parse::<f64>()
        .ok()
        .or_else(|| crate::components::operators::sort::real_number(t))
        .filter(|v| v.is_finite())
}

/// `determineVariantsForSection` from a control's attributes and the
/// unique combinations of what the section gathers (None: not counted).
fn section_variants(control: &Control, product: Option<f64>) -> SectionVariants {
    let specified_names = control.variant_names.clone().unwrap_or_default();
    let mut specified_unique = specified_names.clone();
    specified_unique.order();
    specified_unique.dedup();
    // With no `numVariants`, as many as the names written, else 100
    // (`variantControl.num-variants`, #2653).
    let unwritten = if specified_unique.is_empty() {
        100.0
    } else {
        specified_unique.len() as f64
    };
    // One past 1 to 1000 is an error at it, read as not written (#5059).
    let num_specified = control
        .num_variants
        .filter(|v| v.is_finite())
        .map(|v| (v + 0.5).floor())
        .filter(|v| (1.0..=1000.0).contains(v))
        .unwrap_or(unwritten)
        .clamp(1.0, 1000.0) as usize;
    let mut names = specified_names.clone();
    if names.len() < num_specified {
        let mut value = names.len() as u64;
        while names.len() < num_specified {
            value += 1;
            let mut s = letters(value, true);
            while specified_names.contains(&s) {
                value += 1;
                s = letters(value, true);
            }
            names.push(s);
        }
    } else {
        names.truncate(num_specified);
    }
    let unique = match (control.unique, product) {
        (Some(false), _) => None,
        (_, Some(n)) if n > 0.0 && n <= MAX_UNIQUE => Some(n as u64),
        _ => None,
    };
    // The variants there are: no more than the unique ones.
    let most = unique.map_or(names.len(), |n| names.len().min(n as usize));
    let available = &names[..most];
    // Names of no variant are ignored; where none is left to include, or
    // every one is excluded, every variant is included (CHOICES-2.9).
    let known = |written: &Option<Vec<String>>| {
        let mut seen: Vec<String> = Vec::new();
        for v in written.iter().flatten() {
            if !seen.contains(v) && available.contains(v) {
                seen.push(v.clone());
            }
        }
        seen
    };
    let (mut include, exclude) = (known(&control.include), known(&control.exclude));
    if include.is_empty() {
        include = available.to_vec();
    }
    include.retain(|x| !exclude.contains(x));
    let all_excluded = include.is_empty();
    if all_excluded {
        include = available.to_vec();
    }
    // Where the variants are unique, `seeds` does nothing: they are 1, 2,
    // 3 and so on (`variantControl.seeds`).
    let mut seeds = match unique {
        Some(_) => Vec::new(),
        None => control.seeds.clone().unwrap_or_default(),
    };
    if seeds.len() < num_specified {
        seeds = (1..=num_specified).map(|i| i.to_string()).collect();
    } else {
        seeds.truncate(num_specified);
    }
    // (variant, index from 1, seed)
    let chosen: Vec<(String, u64, String)> = include
        .into_iter()
        .map(|v| {
            let index = names.iter().position(|x| *x == v).expect("a name") as u64 + 1;
            let seed = seeds[index as usize - 1].clone();
            (v, index, seed)
        })
        .collect();
    let mut out = SectionVariants {
        available: most,
        all_excluded,
        all_names: names.clone(),
        ..Default::default()
    };
    match unique {
        Some(n_unique) => {
            let max_index = chosen.iter().map(|c| c.1).max().unwrap_or(0);
            let shuffled = unique_order(n_unique, max_index);
            for (v, index, seed) in chosen {
                out.unique_indices.push(shuffled[index as usize - 1]);
                out.names.push(v);
                out.seeds.push(seed);
            }
            out.unique = true;
        }
        None => {
            for (v, index, seed) in chosen {
                out.unique_indices.push(index);
                out.names.push(v);
                out.seeds.push(seed);
            }
        }
    }
    out
}

/// The first `max_index` of the unique combinations `1..=n`, shuffled as
/// the current core shuffles them (`shuffledFirstUniqueIndices` drawing
/// from `seedrandom.alea("0")`): a partial Fisher and Yates, so a document
/// asking for more variants keeps the ones it had, and variant *k* names
/// the combination it names there (ADR 0085).
fn unique_order(n: u64, max_index: u64) -> Vec<u64> {
    let mut rng = Alea::new("0");
    let mut picked: HashMap<u64, u64> = HashMap::default();
    let mut out = Vec::with_capacity(max_index as usize);
    for i in 0..max_index.min(n) {
        let j = i + ((rng.next() * (n - i) as f64).floor() as u64).min(n - i - 1);
        let at_i = *picked.get(&i).unwrap_or(&(i + 1));
        let at_j = *picked.get(&j).unwrap_or(&(j + 1));
        out.push(at_j);
        picked.insert(j, at_i);
        picked.remove(&i);
    }
    out
}

/// `seedrandom`'s alea generator, as its `alea(seed)()` draws: Johannes
/// Baagøe's Alea, seeded through his Mash.
struct Alea {
    s0: f64,
    s1: f64,
    s2: f64,
    c: f64,
}

impl Alea {
    fn new(seed: &str) -> Alea {
        let mut n: f64 = 0xefc8249d_u32 as f64;
        let mut mash = |data: &str| -> f64 {
            for unit in data.encode_utf16() {
                n += unit as f64;
                let mut h = 0.02519603282416938 * n;
                n = (h as u64 & 0xffff_ffff) as f64;
                h -= n;
                h *= n;
                n = (h as u64 & 0xffff_ffff) as f64;
                h -= n;
                n += h * 4294967296.0;
            }
            ((n as u64) & 0xffff_ffff) as f64 * 2.3283064365386963e-10
        };
        let (mut s0, mut s1, mut s2) = (mash(" "), mash(" "), mash(" "));
        s0 -= mash(seed);
        if s0 < 0.0 {
            s0 += 1.0;
        }
        s1 -= mash(seed);
        if s1 < 0.0 {
            s1 += 1.0;
        }
        s2 -= mash(seed);
        if s2 < 0.0 {
            s2 += 1.0;
        }
        Alea { s0, s1, s2, c: 1.0 }
    }

    /// A number in `[0, 1)`.
    fn next(&mut self) -> f64 {
        let t = 2091639.0 * self.s0 + self.c * 2.3283064365386963e-10;
        self.s0 = self.s1;
        self.s1 = self.s2;
        self.c = t.trunc();
        self.s2 = t - self.c;
        self.s2
    }
}

/// The names in `text`: between commas where there is one, else between
/// spaces.
fn split_names(text: &str) -> Vec<String> {
    // As a list's text splits (LISTS-1.6): at the commas where there is
    // one, so a name with a space between commas is one name (#5045).
    crate::components::values::list::split_pieces(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The current core's `seedrandom.alea("0")`, its first draws.
    #[test]
    fn alea_draws_as_seedrandom_does() {
        let mut rng = Alea::new("0");
        let got: Vec<f64> = (0..5).map(|_| rng.next()).collect();
        assert_eq!(
            got,
            [
                0.5945264333859086,
                0.8065849216654897,
                0.12979769078083336,
                0.6747123580425978,
                0.47925701597705483
            ]
        );
    }

    #[test]
    fn combinations_cycle_every_index() {
        // Coprime counts step together.
        assert_eq!(
            enumerate_combinations(&[2, 3], 6),
            vec![
                vec![0, 0],
                vec![1, 1],
                vec![0, 2],
                vec![1, 0],
                vec![0, 1],
                vec![1, 2]
            ]
        );
        // A shared factor shifts the second after each lcm.
        let all = enumerate_combinations(&[3, 3], 9);
        assert_eq!(all.len(), 9);
        assert_eq!(all[3], vec![0, 1]);
        // Three counts with a shared factor: every combination once.
        let mut three = enumerate_combinations(&[2, 2, 2], 100);
        assert_eq!(three.len(), 8);
        three.sort();
        three.dedup();
        assert_eq!(three.len(), 8);
    }

    #[test]
    fn selections_without_replacement_are_distinct() {
        let all = enumerate_selection_combinations(3, 4, usize::MAX, false, false);
        assert_eq!(all.len(), 24);
        for c in &all {
            let mut d = c.clone();
            d.sort();
            d.dedup();
            assert_eq!(d.len(), 3);
        }
        let with = enumerate_selection_combinations(2, 3, usize::MAX, true, false);
        assert_eq!(with.len(), 9);
        assert_eq!(
            enumerate_selection_combinations(0, 4, usize::MAX, false, false),
            vec![Vec::<u64>::new()]
        );
    }

    #[test]
    fn permutations_are_lexicographic() {
        assert_eq!(nth_permutation(3, 1), vec![1, 2, 3]);
        assert_eq!(nth_permutation(3, 2), vec![1, 3, 2]);
        assert_eq!(nth_permutation(3, 6), vec![3, 2, 1]);
    }

    #[test]
    fn more_variants_keep_the_first_ones() {
        let four = unique_order(100, 4);
        let six = unique_order(100, 6);
        assert_eq!(four, six[..4]);
        let mut all = unique_order(6, 6);
        all.sort();
        assert_eq!(all, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn a_control_names_and_numbers_its_variants() {
        let v = section_variants(
            &Control {
                num_variants: Some(3.5),
                ..Default::default()
            },
            None,
        );
        assert_eq!(v.names, vec!["a", "b", "c", "d"]);
        assert_eq!(v.seeds, vec!["1", "2", "3", "4"]);
        let v = section_variants(&Control::default(), Some(6.0));
        assert_eq!(v.names.len(), 6);
        assert!(v.unique);
    }
}

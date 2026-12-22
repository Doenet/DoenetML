use rustc_hash::{FxHashMap, FxHashSet};
use std::{collections::hash_map::Entry, iter, mem, ops::Range};

use crate::dast::flat_dast::{
    FlatAttribute, FlatElement, FlatFragment, FlatNode, FlatRoot, FlatRootOrFragment, Index,
    SourceDoc, UntaggedContent,
};

use super::{root_names::RootNameCache, *};

/// The names each node can reach among its descendants, keyed by the node's index plus one
/// (0 is the flat root). A node that reaches no name has no entry, so a fragment's table
/// is the size of the fragment rather than the size of the document.
type DescendantNames = FxHashMap<usize, FxHashMap<NameWithSource, Ref>>;

impl Resolver {
    pub fn from_flat_root(flat_root: &FlatRoot) -> Self {
        let mut name_map = Self::build_name_map(&FlatRootOrFragment::Root(flat_root), None);

        let mut resolver = Resolver {
            node_resolver_data: Range {
                start: 0,
                end: flat_root.nodes.len() + 1,
            }
            .map(|idx_plus_1| {
                if idx_plus_1 == 0 {
                    NodeResolverData {
                        node_parent: NodeParent::None,
                        name_map: NameMap(name_map.remove(&0).unwrap_or_default()),
                        copied_names: FxHashSet::default(),
                        index_resolutions: Vec::new(),
                        index_kind: IndexKind::Instances,
                        source_sequence: None,
                        branch_kind: None,
                        iteration_aliases: false,
                        setup: false,
                        names_per_item: false,
                        names_per_item_if_ambiguous: false,
                    }
                } else {
                    let node = &flat_root.nodes[idx_plus_1 - 1];
                    NodeResolverData {
                        node_parent: node
                            .parent()
                            .map(NodeParent::Node)
                            .unwrap_or(NodeParent::FlatRoot),
                        name_map: NameMap(name_map.remove(&idx_plus_1).unwrap_or_default()),
                        copied_names: FxHashSet::default(),
                        index_resolutions: Vec::new(),
                        index_kind: IndexKind::of_node(node, |idx| flat_root.nodes.get(idx)),
                        source_sequence: extract_source_sequence(node),
                        branch_kind: node_branch_kind(&FlatRootOrFragment::Root(flat_root), node),
                        iteration_aliases: holds_iteration_aliases(node),
                        setup: is_setup(node),
                        names_per_item: node_names_per_item(
                            &FlatRootOrFragment::Root(flat_root),
                            node,
                        ),
                        names_per_item_if_ambiguous: node_names_per_item_if_ambiguous(node),
                    }
                }
            })
            .collect(),
            root_name_cache: RootNameCache::default(),
        };

        resolver.add_implicit_index_resolutions(
            &FlatRootOrFragment::Root(flat_root),
            &CHILDREN_ARE_IMPLICIT_INDEX_RESOLUTIONS,
        );

        resolver
    }

    /// Add nodes of `flat_fragment` to the resolver.
    ///
    /// This is used when new descendants of `flat_fragment.parent_idx` are added
    /// due to expanding a composite component.
    ///
    /// For example, for this DoenetML, on the first pass of processing, `"p2"` does not have any children named `"t"`.
    /// This function allows you to manipulate the resolution tree so that added in children can be resolved by name,
    /// for example `"$p2.t"`.
    /// ```html
    /// <p name="p1"><text name="t">hi</text></p>
    /// <p name="p2" extend="$p1" />
    /// $p2.t
    /// ```
    ///
    /// Arguments:
    /// - `flat_fragment`: a `FlatFragment` containing the new descendants added to `flat_fragment.parent_idx`
    /// - `index_resolution`: used to optionally specify that the children of the `flat_fragment` should also
    ///   be added as indices of the `flat_fragment` parent.
    pub fn add_nodes(&mut self, flat_fragment: &FlatFragment, index_resolution: IndexResolution) {
        self.root_name_cache.note_added_fragment(
            flat_fragment,
            &index_resolution,
            &self.node_resolver_data,
        );

        let prev_num_nodes = self.node_resolver_data.len();
        let new_num_nodes = flat_fragment.len() + 1;

        let parent_node = match flat_fragment.parent_idx {
            Some(idx) => {
                if let Some(source_sequence) = &flat_fragment.parent_source_sequence {
                    self.node_resolver_data[idx + 1].source_sequence =
                        Some(extract_source_sequence_from_attribute(source_sequence));
                }
                // A `<select>` a copy or an extend made that picks one, as the worker decided
                // (`FlatFragment::parent_picks_one`), shows one of its options, as the select
                // it copies does: a branch container, so that its options' names and an index
                // after it reach the pick (CHOICES-1.8).
                if flat_fragment.parent_picks_one {
                    self.node_resolver_data[idx + 1].branch_kind =
                        Some(BranchContainerKind::OnePickSelect);
                    self.node_resolver_data[idx + 1].names_per_item = false;
                }
                if let Some(num_children) = flat_fragment.parent_content {
                    let content =
                        &flat_fragment.children[..num_children.min(flat_fragment.children.len())];
                    self.set_index_kind_from_content(idx, content, |idx| {
                        fragment_node(flat_fragment, idx)
                    });
                }
                NodeParent::Node(idx)
            }
            None => NodeParent::None,
        };

        // add placeholders for missing nodes as well as new nodes to be added
        if new_num_nodes > prev_num_nodes {
            let padding = new_num_nodes - prev_num_nodes;
            self.node_resolver_data.extend(iter::repeat_n(
                NodeResolverData {
                    node_parent: NodeParent::None,
                    name_map: NameMap::default(),
                    copied_names: FxHashSet::default(),
                    index_resolutions: Vec::new(),
                    index_kind: IndexKind::Instances,
                    source_sequence: None,
                    branch_kind: None,
                    iteration_aliases: false,
                    setup: false,
                    names_per_item: false,
                    names_per_item_if_ambiguous: false,
                },
                padding,
            ));
        }

        // Add parents and source sequence for new nodes
        for node in flat_fragment.nodes.iter() {
            self.node_resolver_data[node.idx() + 1].node_parent =
                node.parent().map(NodeParent::Node).unwrap_or(parent_node);
            self.node_resolver_data[node.idx() + 1].source_sequence = extract_source_sequence(node);
            self.node_resolver_data[node.idx() + 1].index_kind =
                IndexKind::of_node(node, |idx| fragment_node(flat_fragment, idx));
            self.node_resolver_data[node.idx() + 1].iteration_aliases =
                holds_iteration_aliases(node);
            self.node_resolver_data[node.idx() + 1].setup = is_setup(node);
            self.node_resolver_data[node.idx() + 1].branch_kind =
                node_branch_kind(&FlatRootOrFragment::Fragment(flat_fragment), node);
            self.node_resolver_data[node.idx() + 1].names_per_item =
                node_names_per_item(&FlatRootOrFragment::Fragment(flat_fragment), node);
            self.node_resolver_data[node.idx() + 1].names_per_item_if_ambiguous =
                node_names_per_item_if_ambiguous(node);
        }

        let base_parent_kind = flat_fragment
            .parent_idx
            .and_then(|idx| self.node_resolver_data[idx + 1].branch_kind);
        let mut subtree_name_map = Self::build_name_map(
            &FlatRootOrFragment::Fragment(flat_fragment),
            base_parent_kind,
        );

        // Add new items to `name_map`.
        // If a node was already in the `name_map`, its value is replaced.
        for node in flat_fragment.nodes.iter() {
            let Some(names) = subtree_name_map.remove(&(node.idx() + 1)) else {
                continue;
            };
            for (key, ref_) in names.into_iter() {
                self.node_resolver_data[node.idx() + 1]
                    .name_map
                    .insert(key, ref_);
            }
        }

        if let Some(parent_idx) = flat_fragment.parent_idx
            && let Some(new_parent_map) = subtree_name_map.remove(&(parent_idx + 1))
        {
            // We will add items to the resolver for parent only if the parent does not already have items with that name,
            // i.e., the resolver will continue to resolve to descendants of parent as before,
            // and now will fall back to new items if there wasn't already a ref resolution.
            //
            // If the new items are content a copy or an extend made, they are reached only through the parent's name,
            // so we record them in `copied_names`, which a search for a bare name skips.
            let parent_data = &mut self.node_resolver_data[parent_idx + 1];

            for (key, ref_) in new_parent_map.into_iter() {
                match parent_data.name_map.entry(key) {
                    Entry::Vacant(entry) => {
                        if flat_fragment.copied_content {
                            parent_data.copied_names.insert(entry.key().clone());
                        }
                        entry.insert(ref_);
                    }
                    Entry::Occupied(mut entry) => {
                        // A name declared in the branches of the parent (`Ref::Branches`) is,
                        // once the parent holds what its active branch holds, the one there.
                        // When that is deleted, the name is gone from the parent
                        // until another branch is active (`delete_nodes`),
                        // and the more distant ancestors still have the branches.
                        if *entry.get() == Ref::Branches(parent_idx) {
                            entry.insert(ref_);
                        }
                    }
                }
            }
        }

        // If the new nodes are also index resolutions for a parent,
        // add them to `index_resolutions`
        let index_parent = match &index_resolution {
            IndexResolution::ReplaceAll { parent }
            | IndexResolution::ReplaceRange { parent, .. } => Some(*parent),
            IndexResolution::None => None,
        };
        self.splice_index_resolutions(&flat_fragment.children, index_resolution);
        if let Some(index_parent) = index_parent
            && let Some(content) = flat_fragment.index_parent_reference
        {
            self.set_index_reference_content(index_parent, content);
        }

        self.add_implicit_index_resolutions(
            &FlatRootOrFragment::Fragment(flat_fragment),
            &CHILDREN_ARE_IMPLICIT_INDEX_RESOLUTIONS,
        );
    }

    /// Delete `nodes` from the resolver
    pub fn delete_nodes(&mut self, nodes: &[FlatNode]) {
        self.root_name_cache.invalidate();

        let deleted_idxs: FxHashSet<usize> = nodes.iter().map(|node| node.idx()).collect();

        for (name_with_source_doc, node_idx) in nodes
            .iter()
            .filter_map(|node| {
                if let FlatNode::Element(element) = node {
                    Some(element)
                } else {
                    None
                }
            })
            .flat_map(|element| {
                get_element_names_with_source(element)
                    .map(|name_with_source| (name_with_source, element.idx))
            })
        {
            let mut prev_parent_idx_plus_1 = node_idx + 1;

            loop {
                let parent_idx_plus_1 =
                    match self.node_resolver_data[prev_parent_idx_plus_1].node_parent {
                        NodeParent::None => break,
                        NodeParent::FlatRoot => 0,
                        NodeParent::Node(idx) => idx + 1,
                    };

                prev_parent_idx_plus_1 = parent_idx_plus_1;

                let parent_data = &mut self.node_resolver_data[parent_idx_plus_1];
                let name_map = &mut parent_data.name_map;

                let references = name_map.remove(&name_with_source_doc);

                match references {
                    Some(Ref::Unique(idx)) if idx != node_idx => {
                        // Note it is possible that `parent_idx` does not have an entry in the name map
                        // for its descendant `node_idx`. This could happen if either
                        // 1. one of its descendants had a `DontSearchChildren` `ResolutionAlgorithm`, or
                        // 2. one of its descendants was added later by `add_nodes`.
                        // In this case, the unique index found might not match the deleted node `node_idx`,
                        // so we add the name back to the name map
                        name_map.insert(name_with_source_doc.clone(), Ref::Unique(idx));
                    }
                    Some(Ref::Unique(_)) => {
                        // The name no longer reaches anything, so it no longer reaches copied content
                        parent_data.copied_names.remove(&name_with_source_doc);
                    }
                    Some(Ref::Branches(container_idx)) if deleted_idxs.contains(&container_idx) => {
                        // The name was the branches of a container in what the parent holds
                        // (a `<conditionalContent>` in the active case of another), which is deleted,
                        // so the name is gone from the parent until it holds another branch,
                        // as when the one it held is deleted (`Ref::Unique`)
                        parent_data.copied_names.remove(&name_with_source_doc);
                    }
                    Some(branches @ Ref::Branches(_)) => {
                        // The branches of a container still declare the name
                        name_map.insert(name_with_source_doc.clone(), branches);
                    }
                    Some(Ref::Ambiguous(refs)) => {
                        // Remove the deleted node `node_idx` from the ambiguous list,
                        // and the branches of a deleted container (one in the deleted content),
                        // leaving the one left as it was (`Unique` or `Branches`)
                        // if there is only one reference left
                        let mut new_refs = refs
                            .into_iter()
                            .filter(|ref_| {
                                ref_.single_idx().is_some_and(|idx| {
                                    idx != node_idx && !deleted_idxs.contains(&idx)
                                })
                            })
                            .collect::<Vec<_>>();
                        match new_refs.len() {
                            0 => {
                                parent_data.copied_names.remove(&name_with_source_doc);
                            }
                            1 => {
                                name_map.insert(name_with_source_doc.clone(), new_refs.remove(0));
                            }
                            _ => {
                                name_map
                                    .insert(name_with_source_doc.clone(), Ref::Ambiguous(new_refs));
                            }
                        }
                    }
                    None => {}
                }
            }
        }

        // Now that we have finished recursing through parents of all nodes,
        // remove nodes from `node_parent` structure
        // and clear their `index_resolutions`
        for node in nodes.iter() {
            if node.idx() + 1 < self.node_resolver_data.len() {
                self.node_resolver_data[node.idx() + 1].node_parent = NodeParent::None;
                self.node_resolver_data[node.idx() + 1]
                    .index_resolutions
                    .clear();
            }
        }
    }

    /// Build a map of all the names that are accessible from a given node
    /// and the indices of the referents.
    ///
    /// `base_parent_kind` is the kind of branch container the parent of a fragment is, if any,
    /// as the parent is not in the fragment.
    fn build_name_map(
        flat_root_or_fragment: &FlatRootOrFragment,
        base_parent_kind: Option<BranchContainerKind>,
    ) -> DescendantNames {
        let mut descendant_names = DescendantNames::default();

        // If we were given a flat root, then include root itself (with index 0),
        // else, for a flat fragment, include the fragment parent, where add one to the index
        let base_parent_idx_plus_1 = match flat_root_or_fragment {
            FlatRootOrFragment::Root(_) => Some(0),
            FlatRootOrFragment::Fragment(flat_fragment) => {
                flat_fragment.parent_idx.map(|idx| idx + 1)
            }
        };

        for element in flat_root_or_fragment
            .nodes_iter()
            .filter_map(|node| match node {
                // Only elements can have names
                FlatNode::Element(element) => Some(element),
                _ => None,
            })
        {
            let names_with_source = get_element_names_with_source(element);

            for name_with_source in names_with_source {
                // Iterate through all ancestors of element,
                // including the base parent, if it exists

                let mut parents = flat_root_or_fragment
                    .parent_iter(element.idx)
                    .map(|parent| parent.idx + 1)
                    .collect::<Vec<_>>();
                if let Some(idx) = base_parent_idx_plus_1 {
                    parents.push(idx);
                }

                // Check to see if element's name map has a reference to its own `name_with_source`.
                // If so, it's reference supersedes these descendants and should replace them in its ancestors' name maps.
                let descendant_ref_of_own_name = descendant_names
                    .get(&(element.idx + 1))
                    .and_then(|names| names.get(&name_with_source))
                    .cloned();

                // We recurse (via a loop) outward through the ancestors of `element`, building the name map of each parent.
                // We check the `Visibility` of the parent and child to stop recursing to more distant ancestors
                // if the original `element` becomes invisible to those ancestors.
                // We stop recursing based on visibility under these conditions:
                // - if the child is marked `Invisible`, then it and its descendants (including `element`) are not visible to the parent,
                //   and we stop recursing
                // - if the child is marked `InvisibleToGrandparents`, then it and its descendants (including `element`)
                //   are not visible to the parent's parent. We stop recursing after updating the parent's name map.
                // - the parent: if the parent is marked `ChildrenInvisibleToTheirGrandparents`, then its descendants (including `element`)
                //   are not visible to the parent's parent. We stop recursing after updating the parent's name map.

                let mut child_visibility = Visibility::lookup_by_flat_element(element);

                // In any iteration of the loop, `previous_parent` will be the child from the previous loop.
                // If `previous_parent` has the same `name_with_source` as `element`,
                // then `previous_parent` supersedes `element` in the name map and we do not add `element`
                // to the name map of any of `previous_parent`'s ancestors.
                let mut previous_parent = element.idx;

                // What is added to the name map of each ancestor: `element` itself,
                // until the name passes from a branch into a branch container,
                // from which it is the container's branches (`Ref::Branches`).
                let mut carried = Ref::Unique(element.idx);

                for parent_idx_plus_1 in parents {
                    // if child is invisible, then do not add `element` (which is the child or its descendant)
                    // to the name map of parent or more distant ancestors
                    if matches!(child_visibility, Visibility::Invisible) {
                        break;
                    }

                    // The parent's node: `None` for the flat fragment root or the flat root
                    let parent_node = if Some(parent_idx_plus_1) == base_parent_idx_plus_1
                        || parent_idx_plus_1 == 0
                    {
                        None
                    } else {
                        Some(flat_root_or_fragment.get_node(parent_idx_plus_1 - 1))
                    };
                    let parent_element = match parent_node {
                        Some(FlatNode::Element(parent_element)) => Some(parent_element),
                        _ => None,
                    };

                    // The kind of branch container the parent is, if any
                    let parent_kind = if Some(parent_idx_plus_1) == base_parent_idx_plus_1
                        && parent_idx_plus_1 > 0
                    {
                        base_parent_kind
                    } else {
                        parent_element.and_then(|parent_element| {
                            branch_container_kind(parent_element, |attr| {
                                literal_attribute_text(flat_root_or_fragment, attr)
                            })
                        })
                    };

                    // A name passing from a branch into its container is the container's branches
                    // from there on, so that the same name in another branch is not ambiguous with it.
                    if let Some(kind) = parent_kind
                        && previous_parent != element.idx
                        && let FlatNode::Element(branch) =
                            flat_root_or_fragment.get_node(previous_parent)
                        && kind.is_branch(&branch.name)
                    {
                        carried = Ref::Branches(parent_idx_plus_1 - 1);
                    }
                    // Add `carried` to the name map of `parent`, creating an ambiguous reference
                    // if its `name_with_source` is already in the name map
                    let parent_names = descendant_names.entry(parent_idx_plus_1).or_default();
                    match parent_names.get_mut(&name_with_source) {
                        Some(x) => {
                            if *x == carried {
                                // The branches of a container were added already, from another branch,
                                // and so were they to the more distant ancestors.
                                break;
                            }
                            match x {
                                // There is already something sharing the `name_with_source` with the current element
                                Ref::Unique(idx) | Ref::Branches(idx) => {
                                    if *idx == previous_parent {
                                        // if `name_with_source` resolves to the `previous_parent`,
                                        // then the parent supersedes the name of the descendant.
                                        // We don't change the name map, and we stop looping to additional parents
                                        break;
                                    } else if let Some(descendant_idx) = descendant_ref_of_own_name
                                        .as_ref()
                                        .and_then(Ref::single_idx)
                                        && *idx == descendant_idx
                                    {
                                        // If the `name_with_source` resolves to the descendant that `element` is superseding,
                                        // then replace it with `element`
                                        *x = carried.clone();
                                    } else {
                                        // Since is already something sharing the `name_with_source` with the current element,
                                        // the reference becomes ambiguous
                                        let existing = x.clone();
                                        *x = Ref::Ambiguous(vec![existing, carried.clone()]);
                                    }
                                }
                                Ref::Ambiguous(vec) => {
                                    if vec
                                        .iter()
                                        .any(|ref_| ref_.single_idx() == Some(previous_parent))
                                    {
                                        // if `name_with_source` contains an element that resolves to the `previous_parent`,
                                        // then the parent supersedes the name of the descendant.
                                        // We don't change the name map, and we stop looping to additional parents
                                        break;
                                    } else if matches!(carried, Ref::Branches(_))
                                        && vec.contains(&carried)
                                    {
                                        // The branches of a container were added already, from another branch
                                        break;
                                    } else {
                                        match &descendant_ref_of_own_name {
                                            Some(Ref::Unique(descendant_idx))
                                            | Some(Ref::Branches(descendant_idx)) => {
                                                // Remove the descendant that `element` is superseding,
                                                // then add `element` to the list of ambiguous references.
                                                vec.retain(|ref_| {
                                                    ref_.single_idx() != Some(*descendant_idx)
                                                });
                                                vec.push(carried.clone());
                                                *x = Ref::Ambiguous(mem::take(vec));
                                            }
                                            Some(Ref::Ambiguous(descendant_indices)) => {
                                                // Remove the descendants that `element` is superseding
                                                vec.retain(|ref_| {
                                                    !descendant_indices.iter().any(|descendant| {
                                                        descendant.single_idx() == ref_.single_idx()
                                                    })
                                                });
                                                if vec.is_empty() {
                                                    // If we removed all the previous resolutions of `name_with_source`,
                                                    // then `element` becomes the unique resolution
                                                    *x = carried.clone()
                                                } else {
                                                    // Add `element` to the list of ambiguous sources
                                                    vec.push(carried.clone());
                                                    *x = Ref::Ambiguous(mem::take(vec));
                                                }
                                            }
                                            None => {
                                                // Add `element` to the list of ambiguous sources
                                                vec.push(carried.clone());
                                                *x = Ref::Ambiguous(mem::take(vec));
                                            }
                                        }
                                    }
                                }
                            };
                        }
                        None => {
                            // There is no current match for the`name_with_source`, so we have a unique reference
                            parent_names.insert(name_with_source.clone(), carried.clone());
                        }
                    }

                    let parent_visibility = match parent_node {
                        // Always treat the flat fragment root or the flat root as visible
                        None => Visibility::Visible,
                        Some(FlatNode::Element(parent_element)) => {
                            parent_visibility(flat_root_or_fragment, parent_element, |idx| {
                                if Some(idx + 1) == base_parent_idx_plus_1 {
                                    base_parent_kind
                                } else {
                                    None
                                }
                            })
                        }
                        Some(node) => Visibility::lookup_by_flat_node(node),
                    };

                    // if parent's children are invisible to grandparents, do not add `element` (which is the child or its descendant)
                    // to the name map of the parent's parent or more distant ancestors.
                    if matches!(
                        parent_visibility,
                        Visibility::ChildrenInvisibleToTheirGrandparents
                    ) {
                        break;
                    }

                    // The previous parent becomes the child for the next iteration
                    child_visibility = parent_visibility;

                    // Note: if `parent_idx_plus_1` is `0`, we're at the end of the loop
                    if parent_idx_plus_1 > 0 {
                        previous_parent = parent_idx_plus_1 - 1;
                    }
                }
            }
        }

        descendant_names
    }
}

/// The `Visibility` of `element` as a parent, in `flat_root_or_fragment`:
/// that of its tag, except that an `<option>` of a `<select>` that picks one is `Visible`
/// (see [`branch_container_kind`]). `kind_outside` gives the kind of branch container
/// a parent that is not in `flat_root_or_fragment` (the parent of a fragment) is.
fn parent_visibility(
    flat_root_or_fragment: &FlatRootOrFragment,
    element: &FlatElement,
    kind_outside: impl Fn(usize) -> Option<BranchContainerKind>,
) -> Visibility {
    if element.name == "option"
        && let Some(select_idx) = element.parent
    {
        let select_kind = match node_in(flat_root_or_fragment, select_idx) {
            Some(FlatNode::Element(select)) => branch_container_kind(select, |attr| {
                literal_attribute_text(flat_root_or_fragment, attr)
            }),
            Some(_) => None,
            None => kind_outside(select_idx),
        };
        if select_kind == Some(BranchContainerKind::OnePickSelect) {
            return Visibility::Visible;
        }
    }
    Visibility::lookup_by_flat_element(element)
}

/// The kind of branch container `node` is, if any (see [`branch_container_kind`]).
fn node_branch_kind(
    flat_root_or_fragment: &FlatRootOrFragment,
    node: &FlatNode,
) -> Option<BranchContainerKind> {
    match node {
        FlatNode::Element(element) => branch_container_kind(element, |attr| {
            literal_attribute_text(flat_root_or_fragment, attr)
        }),
        _ => None,
    }
}

/// Whether a name after `node` is left unresolved there (see [`names_per_item`]).
fn node_names_per_item(flat_root_or_fragment: &FlatRootOrFragment, node: &FlatNode) -> bool {
    match node {
        FlatNode::Element(element) => names_per_item(element, |attr| {
            literal_attribute_text(flat_root_or_fragment, attr)
        }),
        _ => false,
    }
}

/// Whether a name after `node` that is ambiguous among what it holds is left unresolved
/// there (see [`names_per_item_if_ambiguous`]).
fn node_names_per_item_if_ambiguous(node: &FlatNode) -> bool {
    match node {
        FlatNode::Element(element) => names_per_item_if_ambiguous(element),
        _ => false,
    }
}

/// The node at `idx`, if it is in `flat_root_or_fragment`
/// (the parent of a fragment is not).
fn node_in<'a>(flat_root_or_fragment: &'a FlatRootOrFragment, idx: usize) -> Option<&'a FlatNode> {
    match flat_root_or_fragment {
        FlatRootOrFragment::Root(flat_root) => flat_root.nodes.get(idx),
        FlatRootOrFragment::Fragment(flat_fragment) => flat_fragment
            .contains_idx(idx)
            .then(|| flat_fragment.get_node(idx)),
    }
}

/// The text `attr` is written as, if it is only text.
/// In a fragment the core made, an attribute such as `numToSelect="1"` is a component,
/// an `<integer>` holding the text, which is read through.
fn literal_attribute_text(
    flat_root_or_fragment: &FlatRootOrFragment,
    attr: &FlatAttribute,
) -> Option<String> {
    fn text_of(children: &[UntaggedContent]) -> Option<String> {
        children
            .iter()
            .map(|child| match child {
                UntaggedContent::Text(text) => Some(text.as_str()),
                UntaggedContent::Ref(_) => None,
            })
            .collect::<Option<Vec<_>>>()
            .map(|texts| texts.concat())
    }
    match attr.children.as_slice() {
        [UntaggedContent::Ref(idx)] => match node_in(flat_root_or_fragment, *idx) {
            Some(FlatNode::Element(component)) => text_of(&component.children),
            _ => None,
        },
        children => text_of(children),
    }
}

/// Get a vector of the possible `NameWithSource` representations of the element.
/// The `source_doc` for a `NameWithSource` is determined in two possible ways:
/// - from the element's `name` attribute, in which case the `source_doc` is retrieved from the element itself, or
/// - from the element's attribute with a name of the form `source-n:name`, where `n` is a number,
///   in which case `n` is the `source_doc`.
///
/// For each such attribute, the value of the name is determined from the attribute's children.
/// The attribute must have exactly one text child to be considered valid.
fn get_element_names_with_source(element: &FlatElement) -> impl Iterator<Item = NameWithSource> {
    // Note: before PR #552, we tried a regex here (which was recreated each time this function was called).
    // This led the test `add_and_delete_a_large_number_of_nodes_multiple_times` in `build_resolver.test.rs`
    // to take multiple seconds to run. (Removing the regex saw about a 70-fold increase in speed for that test.)
    element.attributes.iter().filter_map(|attr| {
        // If the attribute name is `name` or of the form `source-n:name` where `n` is an integer,
        // then determine both the name (which is the attribute value)
        // and the source doc
        let source_doc: SourceDoc = if attr.name == "name" {
            // for the attribute 'name`, the source doc is the element's source doc`
            element.source_doc.into()
        } else if attr.name.starts_with("source-") && attr.name.ends_with(":name") {
            // `attr.name` is of the form "source-n:name". Extract `n`. If it is an integer, then that is the `source_doc`
            let prefix_len = 7; // "source-";
            let postfix_len = 5; // ":name";
            let end_pos: usize = attr.name.len() - postfix_len;
            match TryInto::<SourceDoc>::try_into(&attr.name[prefix_len..end_pos]) {
                // `n` is an integer, so we have a source doc
                Ok(source_doc) => source_doc,
                // `n` was not an integer, so skip
                Err(_) => return None,
            }
        } else {
            return None;
        };

        // The attribute ws either `name` or `source-n:name`.
        // Extract its value if have a single text child.
        match (attr.children.len(), attr.children.first()) {
            // A name attribute should have exactly one text child. Otherwise it is considered invalid.
            (1, Some(UntaggedContent::Text(name))) => Some(NameWithSource {
                name: name.to_string(),
                source_doc,
            }),
            _ => None,
        }
    })
}

/// If `node` has an attribute named `source:sequence`,
/// then parse its text children into `SourceDoc`s
/// and return the resulting vector.
///
/// Panics if `node` has an attribute named `source:sequence`
/// with text children that don't parse to integers.
fn extract_source_sequence(node: &FlatNode) -> Option<Vec<SourceDoc>> {
    match node {
        FlatNode::Error(_) => None,
        FlatNode::FunctionRef(_) => None,
        FlatNode::Ref(_) => None,
        FlatNode::Element(flat_element) => flat_element
            .attributes
            .iter()
            .find(|attr| attr.name == "source:sequence")
            .map(extract_source_sequence_from_attribute),
    }
}

fn extract_source_sequence_from_attribute(attr: &FlatAttribute) -> Vec<SourceDoc> {
    attr.children
        .iter()
        .filter_map(|child| match child {
            UntaggedContent::Ref(_) => None,
            UntaggedContent::Text(source_string) => {
                Some(source_string.as_str().try_into().unwrap())
            }
        })
        .collect()
}

/// The node of `flat_fragment` with index `idx`, if it holds one.
fn fragment_node(flat_fragment: &FlatFragment, idx: Index) -> Option<&FlatNode> {
    flat_fragment
        .contains_idx(idx)
        .then(|| flat_fragment.get_node(idx))
}

#[cfg(test)]
#[path = "build_resolver.test.rs"]
mod test;

use super::*;
use crate::{
    dast::{flat_dast::FlatRoot, ref_resolve::test_helpers::*},
    test_utils::*,
};

#[test]
fn can_resolve_name_among_parents() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <b name="y">
                <c name="z" />
            </b>
        </a>
        <d name="y" />
        <e />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let e_idx = find(&flat_root, "e").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);
    // Searching from `c` for `y` should find the `b` node
    let y_name = NameWithSource {
        name: "y".to_string(),
        source_doc: None.into(),
    };
    let referent = resolver.search_parents(&y_name, c_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Ok(b_idx));

    let referent = resolver.search_parents(&y_name, b_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Ok(b_idx));

    // Searching from `e` should fail because there are multiple `y`s that could be referred to.
    let referent = resolver.search_parents(&y_name, e_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
}

#[test]
fn resolve_to_parent_in_ambiguous_case() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <b name="y">
                <c name="z" />
            </b>
        </a>
        <d name="x" />
        <e />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let a_idx = find(&flat_root, "a").unwrap();
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();
    let e_idx = find(&flat_root, "e").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);
    // Searching from `c` or `b` for `x` should find its parent `<a>`
    let x_name = NameWithSource {
        name: "x".to_string(),
        source_doc: None.into(),
    };
    let referent = resolver.search_parents(&x_name, c_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Ok(a_idx));

    let referent = resolver.search_parents(&x_name, b_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Ok(a_idx));

    // Searching from `d` should find itself
    let referent = resolver.search_parents(&x_name, d_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Ok(d_idx));

    // Searching from `e` should fail because there are multiple `x`s that could be referred to.
    let referent = resolver.search_parents(&x_name, e_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
}

#[test]
fn can_resolve_names() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <b name="y">
                <c name="z" />
            </b>
        </a>
        <d name="y" />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);

    // Searching from `c` for `y` should find the `b` node
    let referent = resolver.resolve(make_path(["y"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![c_idx, b_idx],
            child_index: None,
        })
    );

    let referent = resolver.resolve(make_path(["y", "z"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y", "z"], None),
            nodes_in_resolved_path: vec![c_idx, b_idx],
            child_index: None,
        })
    );

    // Unused path part is left intact
    let referent = resolver.resolve(make_path(["y", "z", "w"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: Some(vec![FlatPathPart {
                name: "w".into(),
                index: vec![],
                position: None,
                source_doc: None.into()
            }]),
            original_path: make_path(["y", "z", "w"], None),
            nodes_in_resolved_path: vec![c_idx, b_idx],
            child_index: None,
        })
    );
}

#[test]
fn parent_name_supersedes_unique_descendant() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <b name="y">
                <c name="y" />
            </b>
        </a>
        <d name="z" />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);

    // Searching for `y` from `c` should find itself
    let referent = resolver.resolve(make_path(["y"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![c_idx],
            child_index: None,
        })
    );

    // Searching for `y` from `b`  or `d` should find `b`
    let referent = resolver.resolve(make_path(["y"], None), b_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![b_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y"], None), d_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![d_idx, b_idx],
            child_index: None,
        })
    );

    // Searching for `y.y` from `b`  or `d` should find `c`
    let referent = resolver.resolve(make_path(["y", "y"], None), b_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y"], None),
            nodes_in_resolved_path: vec![b_idx, c_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "y"], None), d_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y"], None),
            nodes_in_resolved_path: vec![d_idx, b_idx, c_idx],
            child_index: None,
        })
    );
}

#[test]
fn parent_name_supersedes_ambiguous_descendants() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <b name="y">
                <c name="y" />
                <e name="y" />
                <f/>
            </b>
        </a>
        <d name="z" />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let b_idx = find(&flat_root, "b").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();
    let f_idx = find(&flat_root, "f").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);

    // Searching for `y` from `f` is ambiguous
    let referent = resolver.resolve(make_path(["y"], None), f_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));

    // Searching for `y` from `b`  or `d` should find `b`
    let referent = resolver.resolve(make_path(["y"], None), b_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![b_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y"], None), d_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![d_idx, b_idx],
            child_index: None,
        })
    );

    // Searching for `y.y` from `b`  or `d` is ambiguous
    let referent = resolver.resolve(make_path(["y", "y"], None), b_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
    let referent = resolver.resolve(make_path(["y", "y"], None), d_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
}

#[test]
fn parent_name_supersedes_unique_descendant_swapping_order() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x"><b name="y"><c name="y" /></b></a>
        <d name="z" />"#,
    );
    let mut flat_root = FlatRoot::from_dast(&dast_root);
    let a_idx = find(&flat_root, "a").unwrap();
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();

    // Swap the the positions of `<b>`, and `<c>` so the dast becomes
    // ```
    // <a name="x"><c name="y"><b name="y" /></c></a>
    // <d name="z" />
    // ```
    // In this way, the index `c_idx` of the parent will be larger than the index `b_idx` of the child,
    // and we can test that `<c>` will supersede `<b>` when resolving "y"
    // even though `<b>` will be encountered first when building the name map

    if let FlatNode::Element(element) = &mut flat_root.nodes[a_idx] {
        element.children[0] = UntaggedContent::Ref(c_idx);
    }

    if let FlatNode::Element(element) = &mut flat_root.nodes[c_idx] {
        element.parent = Some(a_idx);
        element.children.push(UntaggedContent::Ref(b_idx));
    }

    if let FlatNode::Element(element) = &mut flat_root.nodes[b_idx] {
        element.parent = Some(c_idx);
        element.children = vec![];
    }

    let resolver = Resolver::from_flat_root(&flat_root);

    // Searching for `y` from `b` should find itself
    let referent = resolver.resolve(make_path(["y"], None), b_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![b_idx],
            child_index: None,
        })
    );

    // Searching for `y` from `c`  or `d` should find `c`
    let referent = resolver.resolve(make_path(["y"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![c_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y"], None), d_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![d_idx, c_idx],
            child_index: None,
        })
    );

    // Searching for `y.y` from `c`  or `d` should find `b`
    let referent = resolver.resolve(make_path(["y", "y"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y"], None),
            nodes_in_resolved_path: vec![c_idx, b_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "y"], None), d_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y"], None),
            nodes_in_resolved_path: vec![d_idx, c_idx, b_idx],
            child_index: None,
        })
    );
}

#[test]
fn parent_name_supersedes_ambiguous_descendants_swapping_order() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x"><b name="y"><f/><c name="y" /><e name="y" /></b></a>
        <d name="z" />"#,
    );
    let mut flat_root = FlatRoot::from_dast(&dast_root);
    let a_idx = find(&flat_root, "a").unwrap();
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();
    let e_idx = find(&flat_root, "e").unwrap();
    let f_idx = find(&flat_root, "f").unwrap();

    // Swap the the positions of `<b>`, and `<c>` so the dast becomes
    // ```
    // <a name="x"><e name="y"><f/><c name="y" /><b name="y" /></b></a>
    // <d name="z" />
    // ```
    // In this way, the index `e_idx` of the parent will be larger than the indices `b_idx` and `c_idx` of the children,
    // and we can test that `<e>` will supersede `<b>` and `<c>` when resolving "y"
    // even though `<b>` and `<c>` will be encountered first when building the name map

    if let FlatNode::Element(element) = &mut flat_root.nodes[a_idx] {
        element.children[0] = UntaggedContent::Ref(e_idx);
    }
    if let FlatNode::Element(element) = &mut flat_root.nodes[e_idx] {
        element.parent = Some(a_idx);
        element.children.push(UntaggedContent::Ref(f_idx));
        element.children.push(UntaggedContent::Ref(c_idx));
        element.children.push(UntaggedContent::Ref(b_idx));
    }
    if let FlatNode::Element(element) = &mut flat_root.nodes[b_idx] {
        element.parent = Some(e_idx);
        element.children = vec![];
    }
    if let FlatNode::Element(element) = &mut flat_root.nodes[c_idx] {
        element.parent = Some(e_idx);
    }
    if let FlatNode::Element(element) = &mut flat_root.nodes[f_idx] {
        element.parent = Some(e_idx);
    }

    let resolver = Resolver::from_flat_root(&flat_root);

    // Searching for `y` from `f` is ambiguous
    let referent = resolver.resolve(make_path(["y"], None), f_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));

    // Searching for `y` from `e`  or `d` should find `e`
    let referent = resolver.resolve(make_path(["y"], None), e_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: e_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![e_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y"], None), d_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: e_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![d_idx, e_idx],
            child_index: None,
        })
    );

    // Searching for `y.y` from `e`  or `d` is ambiguous
    let referent = resolver.resolve(make_path(["y", "y"], None), e_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
    let referent = resolver.resolve(make_path(["y", "y"], None), d_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
}

#[test]
fn can_resolve_name_at_ref_origin() {
    let dast_root = dast_root_no_position(r#"<a name="x" />$b"#);
    let flat_root = FlatRoot::from_dast(&dast_root);
    let a_idx = find(&flat_root, "a").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);
    // The ref `$b` should be right after the `a` node
    let b_idx = a_idx + 1;

    let x_name = NameWithSource {
        name: "x".to_string(),
        source_doc: None.into(),
    };
    let referent = resolver.search_parents(&x_name, b_idx).map(|(idx, _)| idx);
    assert_eq!(referent, Ok(a_idx));
}

#[test]
fn resolve_with_skip_parent_match() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <b name="y">
                <c name="z" />
            </b>
        </a>
        <d name="y" />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let a_idx = find(&flat_root, "a").unwrap();
    let b_idx = find(&flat_root, "b").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);

    // When `skip_parent_match` is set,
    // searching from `c` for `y` should not find the `b` node but stay at the `c` node and leave everything as unresolved
    let referent = resolver.resolve(make_path(["y"], None), c_idx, true);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: Some(make_path(["y"], None)),
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![c_idx],
            child_index: None,
        })
    );

    // When `skip_parent_match` is not set,
    // searching from `c` for `y` should find the `b` node
    let referent = resolver.resolve(make_path(["y"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![c_idx, b_idx],
            child_index: None,
        })
    );

    // When `skip_parent_match` is set,
    // searching from `x` for `y` should find `b`
    let referent = resolver.resolve(make_path(["y"], None), a_idx, true);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: b_idx,
            unresolved_path: None,
            original_path: make_path(["y"], None),
            nodes_in_resolved_path: vec![a_idx, b_idx],
            child_index: None,
        })
    );

    // When `skip_parent_match` is not set,
    // searching from `x` for `y` should get an ambiguous result
    let referent = resolver.resolve(make_path(["y"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NonUniqueReferent));
}

#[test]
fn elements_with_children_invisible_to_their_grandparents() {
    // Note: `<option>` is tagged with `ChildrenInvisibleToTheirGrandparents`
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <option name="y">
                <c name="z" />
            </option>
        </a>
        <d name="q" />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let a_idx = find(&flat_root, "a").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();
    let option_idx = find(&flat_root, "option").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);

    // Since an `<option>` component has invisible children,
    // a search for the name `z` starting at `a_idx` fails.
    let referent = resolver.resolve(make_path(["z"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));

    // Similarly, a search for `y.z` finds `<c>`
    let referent = resolver.resolve(make_path(["y", "z"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y", "z"], None),
            nodes_in_resolved_path: vec![a_idx, option_idx, c_idx],
            child_index: None,
        })
    );

    // Starting at `c`, one can still search outward to find `q`
    let referent = resolver.resolve(make_path(["q"], None), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: d_idx,
            unresolved_path: None,
            original_path: make_path(["q"], None),
            nodes_in_resolved_path: vec![c_idx, d_idx],
            child_index: None,
        })
    );
}

#[test]
fn names_in_branches_resolve_through_their_container() {
    // The names in the cases and the `<else>` of a `<conditionalContent>` are visible outside it,
    // and the same name in two branches is not ambiguous: `$x` is resolved as `$cc.x`,
    // left for the container to resolve with the active branch (CHOICES-1.5).
    let dast_root = dast_root_no_position(
        r#"
        <conditionalContent name="cc">
            <case><m name="x" /><r /></case>
            <else><n name="x" /></else>
        </conditionalContent>
        <p />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let cc_idx = find(&flat_root, "conditionalContent").unwrap();
    let m_idx = find(&flat_root, "m").unwrap();
    let p_idx = find(&flat_root, "p").unwrap();

    let resolver = Resolver::from_flat_root(&flat_root);

    for path in [vec!["x"], vec!["cc", "x"]] {
        let referent = resolver.resolve(make_path(&path, None), p_idx, false);
        assert_eq!(
            referent,
            Ok(RefResolution {
                node_idx: cc_idx,
                unresolved_path: Some(make_path(["x"], None)),
                original_path: make_path(&path, None),
                nodes_in_resolved_path: vec![p_idx, cc_idx],
                child_index: None,
            }),
            "{path:?}"
        );
    }

    // Inside a branch, its own `x` is found
    let r_idx = find(&flat_root, "r").unwrap();
    let referent = resolver.resolve(make_path(["x"], None), r_idx, false);
    assert_eq!(referent.map(|r| r.node_idx), Ok(m_idx));

    // A path after the name, or an index, is left for the container too
    let referent = resolver.resolve(
        make_path_with_indices(
            &[TestPathPart {
                name: "x",
                indices: vec!["2"],
            }],
            None,
        ),
        p_idx,
        false,
    );
    assert_eq!(
        referent.map(|r| (r.node_idx, r.unresolved_path.unwrap()[0].name.clone())),
        Ok((cc_idx, "x".to_string()))
    );
}

#[test]
fn a_name_beside_a_container_with_it_in_its_branches_is_ambiguous() {
    for dast in [
        r#"<m name="x" /><conditionalContent><case><n name="x" /></case></conditionalContent><p />"#,
        r#"<conditionalContent><case><n name="x" /></case></conditionalContent><m name="x" /><p />"#,
        r#"<conditionalContent><case><n name="x" /></case></conditionalContent><select><option><m name="x" /></option></select><p />"#,
    ] {
        let flat_root = FlatRoot::from_dast(&dast_root_no_position(dast));
        let p_idx = find(&flat_root, "p").unwrap();
        let resolver = Resolver::from_flat_root(&flat_root);
        let referent = resolver.resolve(make_path(["x"], None), p_idx, false);
        assert_eq!(referent, Err(ResolutionError::NonUniqueReferent), "{dast}");
    }
}

#[test]
fn options_of_a_select_are_visible_only_when_it_picks_one() {
    for (num_to_select, visible) in [
        ("", true),
        (r#"numToSelect="1""#, true),
        (r#"numtoselect=" 1 ""#, true),
        (r#"numToSelect="2""#, false),
        (r#"numToSelect="$k""#, false),
        // A copy picks as many as what it copies
        (r#"extend="$t""#, false),
        (r#"extend="$t" numToSelect="1""#, true),
        // An attribute name is matched without regard to case
        (r#"COPY="$t""#, false),
        (r#"Extend="$t""#, false),
    ] {
        let dast = format!(
            r#"<select name="s" {num_to_select}><option><m name="x" /></option><option><n name="x" /></option></select><p />"#
        );
        let flat_root = FlatRoot::from_dast(&dast_root_no_position(&dast));
        let select_idx = find(&flat_root, "select").unwrap();
        let p_idx = find(&flat_root, "p").unwrap();
        let resolver = Resolver::from_flat_root(&flat_root);
        let referent = resolver.resolve(make_path(["x"], None), p_idx, false);
        if visible {
            assert_eq!(
                referent.map(|r| (r.node_idx, r.unresolved_path)),
                Ok((select_idx, Some(make_path(["x"], None)))),
                "{dast}"
            );
        } else {
            assert_eq!(referent, Err(ResolutionError::NoReferent), "{dast}");
        }
    }
}

#[test]
fn names_in_nested_branches_resolve_through_the_outer_container() {
    let dast_root = dast_root_no_position(
        r#"
        <conditionalContent name="outer">
            <case>
                <conditionalContent name="inner">
                    <case><m name="x" /></case>
                    <else><n name="x" /></else>
                </conditionalContent>
            </case>
            <else><q name="x" /></else>
        </conditionalContent>
        <p />"#,
    );
    let flat_root = FlatRoot::from_dast(&dast_root);
    let outer_idx = find(&flat_root, "conditionalContent").unwrap();
    let p_idx = find(&flat_root, "p").unwrap();
    let resolver = Resolver::from_flat_root(&flat_root);

    let referent = resolver.resolve(make_path(["x"], None), p_idx, false);
    assert_eq!(
        referent.map(|r| (r.node_idx, r.unresolved_path)),
        Ok((outer_idx, Some(make_path(["x"], None))))
    );
    // The inner container is itself named in a branch of the outer one,
    // so it too is left for the outer one to resolve
    let referent = resolver.resolve(make_path(["inner", "x"], None), p_idx, false);
    assert_eq!(
        referent.map(|r| (r.node_idx, r.unresolved_path)),
        Ok((outer_idx, Some(make_path(["inner", "x"], None))))
    );
}

#[test]
fn cannot_reference_elements_from_other_source_doc_without_parent_reference() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <sourceSwitch name="y">
                <c name="z">
                   <d name="u" />
                </c>
            </sourceSwitch>
        </a>
        <e name="q" />"#,
    );
    let mut flat_root = FlatRoot::from_dast(&dast_root);

    let a_idx = find(&flat_root, "a").unwrap();
    let s_idx = find(&flat_root, "sourceSwitch").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();

    // Add a source doc to `<sourceSwitch>`,
    // which is mimics the case of `<sourceSwitch>` extending an external document,
    // and being name `y2` in that document.
    add_source_doc_to_descendants(
        &mut flat_root,
        s_idx,
        Some(1.into()),
        Some("y2".to_string()),
    );

    let resolver = Resolver::from_flat_root(&flat_root);

    // Name of `<sourceSwitch>` from the second doc is not searchable starting from `a_idx`.
    let referent = resolver.resolve(make_path(["y2"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));
    // Since the children of `<sourceSwitch>` are from a different doc
    // a search for the names `z` or `u` starting at `a_idx` fails.
    let referent = resolver.resolve(make_path(["z"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));
    let referent = resolver.resolve(make_path(["u"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));

    // A search for `y.y2`,`y.y2.z`, `y.u`, and `y.z.u` succeeds as the children of `<sourceSwitch>` are visible from `s_idx`
    let referent = resolver.resolve(make_path(["y", "y2"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: s_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y2"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "y2", "z"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y2", "z"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx, c_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "u"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: d_idx,
            unresolved_path: None,
            original_path: make_path(["y", "u"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx, d_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "z", "u"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: d_idx,
            unresolved_path: None,
            original_path: make_path(["y", "z", "u"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx, c_idx, d_idx],
            child_index: None,
        })
    );
}

#[test]
fn elements_from_other_source_doc_cannot_reference_outside_doc() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <sourceSwitch name="y">
                <c name="z">
                   <d name="u" />
                </c>
            </sourceSwitch>
        </a>
        <e name="q" />"#,
    );
    let mut flat_root = FlatRoot::from_dast(&dast_root);

    let s_idx = find(&flat_root, "sourceSwitch").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();

    // Add a source doc to `<sourceSwitch>`,
    // which is mimics the case of `<sourceSwitch>` extending an external document,
    // and being name `y2` in that document.
    add_source_doc_to_descendants(
        &mut flat_root,
        s_idx,
        Some(1.into()),
        Some("y2".to_string()),
    );

    let resolver = Resolver::from_flat_root(&flat_root);

    // starting at `c`, one cannot find "x", "y", or "q"
    let referent = resolver.resolve(make_path(["x"], Some(1.into())), c_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));
    let referent = resolver.resolve(make_path(["y"], Some(1.into())), c_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));
    let referent = resolver.resolve(make_path(["q"], Some(1.into())), c_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));

    // Starting at `c`, one can still find "y2"
    let referent = resolver.resolve(make_path(["y2"], Some(1.into())), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: s_idx,
            unresolved_path: None,
            original_path: make_path(["y2"], Some(1.into())),
            nodes_in_resolved_path: vec![c_idx, s_idx],
            child_index: None,
        })
    );

    // Starting at `c`, one can still find "u"
    let referent = resolver.resolve(make_path(["u"], Some(1.into())), c_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: d_idx,
            unresolved_path: None,
            original_path: make_path(["u"], Some(1.into())),
            nodes_in_resolved_path: vec![c_idx, d_idx],
            child_index: None,
        })
    );
}

#[test]
fn references_can_span_three_source_documents() {
    let dast_root = dast_root_no_position(
        r#"
        <a name="x">
            <sourceSwitch name="y">
                <c name="z">
                   <d name="u" />
                </c>
            </sourceSwitch>
        </a>
        <e name="q" />"#,
    );
    let mut flat_root = FlatRoot::from_dast(&dast_root);

    let a_idx = find(&flat_root, "a").unwrap();
    let s_idx = find(&flat_root, "sourceSwitch").unwrap();
    let c_idx = find(&flat_root, "c").unwrap();
    let d_idx = find(&flat_root, "d").unwrap();

    // Add two source docs to `<sourceSwitch>`,
    // which is mimics the case of `<sourceSwitch>` extending an external document
    // which itself extends a third document.
    add_source_doc_to_descendants(
        &mut flat_root,
        s_idx,
        Some(1.into()),
        Some("y2".to_string()),
    );

    add_source_doc_to_descendants(
        &mut flat_root,
        s_idx,
        Some(2.into()),
        Some("y3".to_string()),
    );

    let resolver = Resolver::from_flat_root(&flat_root);

    // Name of `<sourceSwitch>` from the second doc is not searchable starting from `a_idx`.
    let referent = resolver.resolve(make_path(["y2"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));
    // Since the children of `<sourceSwitch>` are from a different doc
    // a search for the names `z` or `u` starting at `a_idx` fails.
    let referent = resolver.resolve(make_path(["z"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));
    let referent = resolver.resolve(make_path(["u"], None), a_idx, false);
    assert_eq!(referent, Err(ResolutionError::NoReferent));

    // A search for `y.y2` succeeds as `y2` is the second name of `<sourceSwitch>`
    let referent = resolver.resolve(make_path(["y", "y2"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: s_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y2"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx],
            child_index: None,
        })
    );
    // Searches for `y.z` and `y.u` stop at `y` as we added a second layer of source documents
    let referent = resolver.resolve(make_path(["y", "z"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: s_idx,
            unresolved_path: Some(make_path(["z"], None)),
            original_path: make_path(["y", "z"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "u"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: s_idx,
            unresolved_path: Some(make_path(["u"], None)),
            original_path: make_path(["y", "u"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx],
            child_index: None,
        })
    );

    // A search for `y.y2.y3`,`y.y2.z` or `y.y2.u` succeeds as we have drilled down to the third document.
    let referent = resolver.resolve(make_path(["y", "y2", "y3"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: s_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y2", "y3"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "y2", "z"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: c_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y2", "z"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx, c_idx],
            child_index: None,
        })
    );
    let referent = resolver.resolve(make_path(["y", "y2", "u"], None), a_idx, false);
    assert_eq!(
        referent,
        Ok(RefResolution {
            node_idx: d_idx,
            unresolved_path: None,
            original_path: make_path(["y", "y2", "u"], None),
            nodes_in_resolved_path: vec![a_idx, s_idx, d_idx],
            child_index: None,
        })
    );
}

#[test]
fn a_name_after_a_repeat_or_a_select_of_several_is_left_unresolved() {
    // `$r.P` is never the `P` the template declares (NAMES-1.4): the path stops at the
    // collection with the name left unresolved, and the worker reports that it names
    // nothing, as a name after a collection is the collection's own (D59, LISTS-2.3). An index
    // first (`$r[1].P`) is not affected.
    for (dast, tag) in [
        (
            r#"<repeat name="r" for="1 2"><point name="P" /></repeat><p />"#,
            "repeat",
        ),
        (
            r#"<repeatForSequence name="r" length="2"><point name="P" /></repeatForSequence><p />"#,
            "repeatForSequence",
        ),
        (
            r#"<select name="r" numToSelect="2"><option><point name="P" /></option><option><point name="P" /></option></select><p />"#,
            "select",
        ),
    ] {
        let flat_root = FlatRoot::from_dast(&dast_root_no_position(dast));
        let r_idx = find(&flat_root, tag).unwrap();
        let p_idx = find(&flat_root, "p").unwrap();
        let resolver = Resolver::from_flat_root(&flat_root);
        let referent = resolver.resolve(make_path(["r", "P", "x"], None), p_idx, false);
        assert_eq!(
            referent,
            Ok(RefResolution {
                node_idx: r_idx,
                unresolved_path: Some(make_path(["P", "x"], None)),
                original_path: make_path(["r", "P", "x"], None),
                nodes_in_resolved_path: vec![p_idx, r_idx],
                child_index: None,
            }),
            "{dast}"
        );
    }

    // A select that picks one shows one branch, through which the name is resolved as before
    let flat_root = FlatRoot::from_dast(&dast_root_no_position(
        r#"<select name="s"><option><point name="P" /></option><option><point name="P" /></option></select><p />"#,
    ));
    let s_idx = find(&flat_root, "select").unwrap();
    let p_idx = find(&flat_root, "p").unwrap();
    let resolver = Resolver::from_flat_root(&flat_root);
    let referent = resolver.resolve(make_path(["s", "P"], None), p_idx, false);
    assert_eq!(
        referent.map(|r| (r.node_idx, r.unresolved_path)),
        Ok((s_idx, Some(make_path(["P"], None))))
    );
}

#[test]
fn a_name_after_a_repeat_is_left_unresolved_wherever_it_is_written() {
    // Inside the repeat's own template, inside an outer repeat, and with the repeat in
    // `<setup>`, `$r.P` still stops at the repeat named (the `which`th `<repeat>`), with `P`
    // left unresolved; `$o.r.P` stops at the outer one.
    for (dast, path, which, unresolved) in [
        (
            r#"<repeat name="r" for="1 2"><point name="P" /><p /></repeat>"#,
            vec!["r", "P"],
            0,
            vec!["P"],
        ),
        (
            r#"<repeat name="o" for="1 2"><b><repeat name="r" for="1 2"><point name="P" /></repeat></b><p /></repeat>"#,
            vec!["r", "P"],
            1,
            vec!["P"],
        ),
        (
            r#"<repeat name="o" for="1 2"><repeat name="r" for="1 2"><point name="P" /></repeat></repeat><p />"#,
            vec!["o", "r", "P"],
            0,
            vec!["r", "P"],
        ),
        (
            r#"<setup><repeat name="r" for="1 2"><point name="P" /></repeat></setup><p />"#,
            vec!["r", "P"],
            0,
            vec!["P"],
        ),
    ] {
        let flat_root = FlatRoot::from_dast(&dast_root_no_position(dast));
        let p_idx = find(&flat_root, "p").unwrap();
        let repeat_idx = flat_root
            .nodes
            .iter()
            .filter_map(|node| match node {
                FlatNode::Element(e) if e.name == "repeat" => Some(e.idx),
                _ => None,
            })
            .nth(which)
            .unwrap();
        let resolver = Resolver::from_flat_root(&flat_root);
        let referent = resolver
            .resolve(make_path(&path, None), p_idx, false)
            .map(|r| (r.node_idx, r.unresolved_path));
        assert_eq!(
            referent,
            Ok((repeat_idx, Some(make_path(&unresolved, None)))),
            "{dast}"
        );
    }
}

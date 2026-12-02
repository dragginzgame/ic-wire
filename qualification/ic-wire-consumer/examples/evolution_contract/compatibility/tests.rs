use super::*;

static U32: Shape<'static> = Shape::Scalar(Scalar::U32);
static TEXT: Shape<'static> = Shape::Text { max: 20 };
static CORE: [Slot<'static>; 1] = [Slot {
    id: "id",
    shape: &U32,
}];

fn record<'a>(extensions: &'a [Extension<'a>]) -> Shape<'a> {
    Shape::Record {
        core: &CORE,
        extensions,
    }
}

fn update<'a>(request: &'a Shape<'a>, response: &'a Shape<'a>) -> [Method<'a>; 1] {
    [Method {
        name: "save",
        id: 7,
        mode: Mode::Update,
        request,
        response,
    }]
}

fn breaking(value: Compatibility, path: &str) {
    let Compatibility::Breaking { path: actual, .. } = value else {
        panic!("expected a breaking result at {path}, got {value:?}");
    };
    assert_eq!(actual, path);
}

#[test]
fn nested_extension_and_unknown_tag_have_independent_drop_paths() {
    let old_state = Shape::OpenVariant(&[Case {
        id: 1,
        name: "Active",
        payload: None,
    }]);
    let new_state = Shape::OpenVariant(&[
        Case {
            id: 3,
            name: "Archived",
            payload: None,
        },
        Case {
            id: 1,
            name: "Active",
            payload: None,
        },
    ]);
    let old = Shape::Record {
        core: &[Slot {
            id: "state",
            shape: &old_state,
        }],
        extensions: &[],
    };
    let new = Shape::Record {
        core: &[Slot {
            id: "state",
            shape: &new_state,
        }],
        extensions: &[Extension {
            id: 2,
            name: "note",
            field: ExtensionField::Optional(&TEXT),
        }],
    };
    let old = Shape::List {
        element: &old,
        max: 128,
    };
    let new = Shape::List {
        element: &new,
        max: 128,
    };
    assert_eq!(check(&old, &new), Compatibility::Preserved);
    assert_eq!(
        check(&new, &old),
        Compatibility::Drops(vec!["$[].state<Archived#3>".into(), "$[].note#2".into()])
    );
}

#[test]
fn a_known_open_case_cannot_silently_discard_an_incompatible_body() {
    let u8 = Shape::Scalar(Scalar::U8);
    let bool = Shape::Scalar(Scalar::Bool);
    let left = Shape::List {
        element: &u8,
        max: 16,
    };
    let right = Shape::List {
        element: &bool,
        max: 16,
    };
    let a = Shape::OpenVariant(&[Case {
        id: 1,
        name: "Known",
        payload: Some(&left),
    }]);
    let b = Shape::OpenVariant(&[Case {
        id: 1,
        name: "Known",
        payload: Some(&right),
    }]);
    breaking(check(&a, &b), "$<Known#1>[]");
}

#[test]
fn fixed_slot_order_and_shape_are_part_of_the_contract() {
    let a = Shape::FixedRecord(&[
        Slot {
            id: "first",
            shape: &U32,
        },
        Slot {
            id: "last",
            shape: &U32,
        },
    ]);
    let b = Shape::FixedRecord(&[
        Slot {
            id: "last",
            shape: &U32,
        },
        Slot {
            id: "first",
            shape: &U32,
        },
    ]);
    breaking(check(&a, &b), "$.first");
    let a = Shape::Tuple(&[&U32, &TEXT]);
    let reordered = Shape::Tuple(&[&TEXT, &U32]);
    breaking(check(&a, &reordered), "$.0");
    let optional = Shape::Option(&U32);
    let longer = Shape::Tuple(&[&U32, &TEXT, &optional]);
    breaking(check(&a, &longer), "$");
    breaking(check(&longer, &a), "$");
}

#[test]
fn an_empty_extension_block_changes_the_record_framing() {
    let fixed = Shape::FixedRecord(&CORE);
    let extensible = record(&[]);
    let fixed = Shape::List {
        element: &fixed,
        max: 8,
    };
    let extensible = Shape::List {
        element: &extensible,
        max: 8,
    };
    assert_eq!(check(&fixed, &fixed), Compatibility::Preserved);
    assert_eq!(check(&extensible, &extensible), Compatibility::Preserved);
    for (writer, reader) in [(&fixed, &extensible), (&extensible, &fixed)] {
        assert_eq!(
            check(writer, reader),
            Compatibility::Breaking {
                path: "$[]".into(),
                reason: "extension block framing changed",
            },
        );
    }
}

#[test]
fn optional_extension_does_not_satisfy_a_required_extension() {
    let optional_extension = [Extension {
        id: 1,
        name: "epoch",
        field: ExtensionField::Optional(&U32),
    }];
    let required_extension = [Extension {
        id: 1,
        name: "epoch",
        field: ExtensionField::Required(&U32),
    }];
    let optional = record(&optional_extension);
    let required = record(&required_extension);
    breaking(check(&optional, &required), "$.epoch#1");
    breaking(check(&record(&[]), &required), "$.epoch#1");
    assert_eq!(check(&required, &optional), Compatibility::Preserved);
    assert_eq!(
        check(&required, &record(&[])),
        Compatibility::Drops(vec!["$.epoch#1".into()])
    );
}

#[test]
fn method_upgrade_compares_old_requests_and_new_replies() {
    let wide = Shape::Text { max: 100 };
    let narrow = Shape::Text { max: 20 };
    let old = update(&narrow, &wide);
    let new = update(&wide, &narrow);
    assert_eq!(check_upgrade(&old, &new), Compatibility::Preserved);
    breaking(check_upgrade(&new, &old), "$.save.request");
    breaking(
        check_upgrade(&old, &update(&narrow, &Shape::Text { max: 200 })),
        "$.save.response",
    );
    let mut changed = update(&wide, &narrow);
    changed[0].mode = Mode::Query;
    breaking(check_upgrade(&old, &changed), "$.save");
}

#[test]
fn history_keeps_retired_nested_ids_and_detects_a_lost_baseline_marker() {
    let live_extension = [Extension {
        id: 4,
        name: "note",
        field: ExtensionField::Optional(&TEXT),
    }];
    let live = record(&live_extension);
    let retired = record(&[Extension {
        id: 4,
        name: "note",
        field: ExtensionField::Retired,
    }]);
    let dropped = record(&[]);
    let live = Shape::List {
        element: &live,
        max: 8,
    };
    let retired = Shape::List {
        element: &retired,
        max: 8,
    };
    let dropped = Shape::List {
        element: &dropped,
        max: 8,
    };
    let a = update(&live, &U32);
    let b = update(&retired, &U32);
    let missing = update(&dropped, &U32);
    assert_eq!(
        check_history(&[&a], &b),
        Compatibility::Drops(vec!["$.save.request[].note#4".into()])
    );
    breaking(check_history(&[&a, &b], &a), "$.save.request[].note#4");
    breaking(
        check_history(&[&a, &missing], &a),
        "$.save.request[].note#4",
    );
    breaking(
        check_upgrade(&update(&U32, &retired), &update(&U32, &live)),
        "$.save.response[].note#4",
    );
}

#[test]
fn closed_variant_widening_only_works_toward_the_reader() {
    let a = Shape::ClosedVariant(&[Case {
        id: 0,
        name: "Active",
        payload: None,
    }]);
    let b = Shape::ClosedVariant(&[
        Case {
            id: 0,
            name: "Active",
            payload: None,
        },
        Case {
            id: 1,
            name: "Paused",
            payload: None,
        },
    ]);
    assert_eq!(check(&a, &b), Compatibility::Preserved);
    breaking(check(&b, &a), "$<Paused#1>");
}

#[test]
fn recursive_record_shares_shape_and_compares_additions() {
    static A: Shape<'static> = Shape::Record {
        core: &[Slot {
            id: "next",
            shape: &Shape::Option(&A),
        }],
        extensions: &[],
    };
    static B: Shape<'static> = Shape::Record {
        core: &[Slot {
            id: "next",
            shape: &Shape::Option(&B),
        }],
        extensions: &[Extension {
            id: 1,
            name: "note",
            field: ExtensionField::Optional(&TEXT),
        }],
    };
    assert_eq!(check(&A, &B), Compatibility::Preserved);
    assert_eq!(check(&B, &A), Compatibility::Drops(vec!["$.note#1".into()]));
}

#[test]
fn ambiguous_ids_are_invalid_and_unit_payloads_remain_distinct() {
    let duplicate_entries = [
        Extension {
            id: 1,
            name: "new",
            field: ExtensionField::Optional(&U32),
        },
        Extension {
            id: 1,
            name: "old",
            field: ExtensionField::Retired,
        },
    ];
    let duplicate = record(&duplicate_entries);
    breaking(check(&duplicate, &duplicate), "$");
    let empty = Shape::Tuple(&[]);
    let tuple_case = Shape::OpenVariant(&[Case {
        id: 1,
        name: "Unit",
        payload: Some(&empty),
    }]);
    let unit_case = Shape::OpenVariant(&[Case {
        id: 1,
        name: "Unit",
        payload: None,
    }]);
    assert_eq!(check(&tuple_case, &tuple_case), Compatibility::Preserved);
    breaking(check(&tuple_case, &unit_case), "$<Unit#1>");
}

use sillage_retrieval::{Evidence, Hit, Index};

#[test]
fn preserves_the_original_line_and_groups_by_document() {
    let mut index = Index::new().unwrap();
    index
        .put(1, "Notes", "intro\r\n\r\nCafé à Paris\r\nCafé à Paris")
        .unwrap();
    index.put(2, "Guide", "Paris café").unwrap();
    let hits = index.search("cafe PAR", 2).unwrap();
    assert_eq!(hits.len(), 2);
    assert!(hits.contains(&Hit {
        id: 1,
        evidence: Evidence::Passage {
            line: 3,
            text: "Café à Paris".into()
        }
    }));
    assert_eq!(index.search("Paris", 1).unwrap().len(), 1);
    assert!(index.search("Paris", 0).unwrap().is_empty());
}

#[test]
fn replacement_and_removal_leave_no_old_terms() {
    let mut index = Index::new().unwrap();
    index.put(5, "old.md", "obsolete").unwrap();
    index.put(5, "report.md", "updated").unwrap();
    for q in ["old", "obsolete"] {
        assert!(index.search(q, 4).unwrap().is_empty());
    }
    assert_eq!(
        index.search("report.md", 4).unwrap(),
        [Hit {
            id: 5,
            evidence: Evidence::Title
        }]
    );
    index.remove(5).unwrap();
    index.remove(5).unwrap();
    assert!(index.search("updated", 4).unwrap().is_empty());
    assert!(index.search("report", 4).unwrap().is_empty());
}

#[test]
fn hostile_punctuation_and_disjoint_lines_do_not_broaden_results() {
    let mut index = Index::new().unwrap();
    index.put(1, "demo", "alpha\nbeta").unwrap();
    for q in [
        "",
        "***",
        "alpha OR beta",
        "alpha beta",
        "title:demo",
        "NEAR(alpha)",
    ] {
        assert!(index.search(q, 1).unwrap().is_empty(), "{q}");
    }
    assert_eq!(index.search("\"(alpha*\")", 1).unwrap().len(), 1);
}

#[test]
fn matching_lines_preserve_source_order_and_ignore_title_and_neighbors() {
    let mut index = Index::new().unwrap();
    index.put(1, "Café", "cafe\r\n\ncaféteria\nCafé").unwrap();
    index.put(2, "Other", "cafe").unwrap();
    assert_eq!(index.matching_lines(1, "CAFÉ", 10).unwrap(), [1, 3, 4]);
    assert_eq!(index.matching_lines(1, "caf", 2).unwrap(), [1, 3]);
    assert!(index.matching_lines(1, "!!!", 5).unwrap().is_empty());
    index.remove(1).unwrap();
    assert!(index.matching_lines(1, "cafe", 5).unwrap().is_empty());
}

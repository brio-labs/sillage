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

//! Reproducible, synthetic smoke measurement. See docs/development.md.
use sillage_retrieval::Index;
use std::time::Instant;

fn main() -> Result<(), sillage_retrieval::Error> {
    let mut index = Index::new()?;
    let start = Instant::now();
    for id in 0..10_000 {
        index.put(
            id,
            &format!("note-{id}.md"),
            &format!("Project log {id}\nRésultat du dossier {id}\nMeeting notes and follow-up"),
        )?;
    }
    println!("10,000 documents indexed in {:?}", start.elapsed());
    for (query, expected) in [
        ("dossier 9876", Some(9876)),
        ("meeting", None),
        ("absent", None),
    ] {
        let mut times = Vec::new();
        for n in 0..110 {
            let start = Instant::now();
            let hits = index.search(query, 8)?;
            let elapsed = start.elapsed();
            if let Some(id) = expected {
                assert_eq!(hits.first().map(|h| h.id), Some(id));
            } else if query == "absent" {
                assert!(hits.is_empty());
            } else {
                assert_eq!(hits.len(), 8);
            }
            if n >= 10 {
                times.push(elapsed);
            }
        }
        times.sort();
        println!("{query:?} p50 {:?} p95 {:?}", times[49], times[94]);
    }
    Ok(())
}

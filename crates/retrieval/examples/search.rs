use sillage_retrieval::Index;

fn main() -> Result<(), sillage_retrieval::Error> {
    let mut index = Index::new()?;
    index.put(1, "Field notes", "Friday\nRendez-vous au Café des Arts")?;
    for hit in index.search("cafe des ar", 5)? {
        println!("{hit:?}");
    }
    Ok(())
}

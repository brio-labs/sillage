//! Local lexical search over caller-supplied UTF-8 documents.
//!
//! The caller owns consent, identifiers, decoding and freshness. A hit is a
//! snapshot. Verify the source is still authorized and current before use.

use rusqlite::{Connection, params};
use std::collections::HashSet;

/// Storage failure from the embedded index.
pub use rusqlite::Error;

/// An exact piece of the original input. Lines are one-based.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    Title,
    Passage { line: i64, text: String },
}

/// One result per caller-owned document identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub id: i64,
    pub evidence: Evidence,
}

/// An isolated in-memory collection. Drop it to discard its contents.
pub struct Index {
    db: Connection,
}

impl Index {
    /// Start empty. No filesystem discovery, background work or model downloads.
    pub fn new() -> Result<Self, Error> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(
            "PRAGMA temp_store=MEMORY;
             CREATE TABLE passages (
                 rowid INTEGER PRIMARY KEY, doc INTEGER NOT NULL,
                 line INTEGER NOT NULL, title TEXT NOT NULL, body TEXT NOT NULL
             );
             CREATE INDEX by_doc ON passages(doc);
             CREATE VIRTUAL TABLE words USING fts5(
                 title, body, content=passages, tokenize='unicode61 remove_diacritics 2'
             );
             CREATE TRIGGER inserted AFTER INSERT ON passages BEGIN
                 INSERT INTO words(rowid,title,body) VALUES(new.rowid,new.title,new.body);
             END;
             CREATE TRIGGER removed AFTER DELETE ON passages BEGIN
                 INSERT INTO words(words,rowid,title,body) VALUES('delete',old.rowid,old.title,old.body);
             END;",
        )?;
        Ok(Self { db })
    }

    /// Replace the document atomically. Queries match a title or a single line.
    pub fn put(&mut self, id: i64, title: &str, text: &str) -> Result<(), Error> {
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM passages WHERE doc=?1", [id])?;
        {
            let mut insert =
                tx.prepare_cached("INSERT INTO passages(doc,line,title,body) VALUES(?1,?2,?3,?4)")?;
            insert.execute(params![id, 0, title, ""])?;
            for (line, body) in text.lines().enumerate() {
                if !body.trim().is_empty() {
                    insert.execute(params![id, line as i64 + 1, "", body])?;
                }
            }
        }
        tx.commit()
    }

    /// Forget a document and its postings. Missing IDs are harmless.
    pub fn remove(&mut self, id: i64) -> Result<(), Error> {
        self.db.execute("DELETE FROM passages WHERE doc=?1", [id])?;
        Ok(())
    }

    /// Search literal words, ignoring case and Latin accents. The last word
    /// matches prefixes. Punctuation never enables FTS operators.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Hit>, Error> {
        let terms = Self::terms(query);
        if terms.is_empty() || limit == 0 {
            return Ok(vec![]);
        }
        let mut stmt = self.db.prepare_cached(
            "SELECT rowid FROM words
             WHERE words MATCH ?1 AND rank MATCH 'bm25(5.0,1.0)'
             ORDER BY rank",
        )?;
        let mut rows = stmt.query([terms])?;
        let mut passage = self
            .db
            .prepare_cached("SELECT doc, line, body FROM passages WHERE rowid=?1")?;
        let mut seen = HashSet::new();
        let mut hits = Vec::new();
        while let Some(row) = rows.next()? {
            let mut record = passage.query([row.get::<_, i64>(0)?])?;
            let row = record.next()?.ok_or(Error::QueryReturnedNoRows)?;
            let id = row.get(0)?;
            if seen.insert(id) {
                let line = row.get(1)?;
                let evidence = if line == 0 {
                    Evidence::Title
                } else {
                    Evidence::Passage {
                        line,
                        text: row.get(2)?,
                    }
                };
                hits.push(Hit { id, evidence });
                if hits.len() == limit {
                    break;
                }
            }
        }
        Ok(hits)
    }

    fn terms(query: &str) -> String {
        let mut terms = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
            .map(|word| format!("\"{word}\""))
            .collect::<Vec<_>>()
            .join(" ");
        if !terms.is_empty() {
            terms.push('*');
        }
        terms
    }

    /// Original line numbers in document order, using the same tokenizer as search.
    pub fn matching_lines(&self, id: i64, query: &str, limit: u32) -> Result<Vec<i64>, Error> {
        let terms = Self::terms(query);
        if terms.is_empty() || limit == 0 {
            return Ok(vec![]);
        }
        // put() inserts a document's rows contiguously in one transaction.
        let mut stmt = self.db.prepare_cached(
            "SELECT p.line FROM words w JOIN passages p ON p.rowid = w.rowid
             WHERE words MATCH ?1 AND w.rowid BETWEEN
               (SELECT MIN(rowid) FROM passages WHERE doc=?2) AND
               (SELECT MAX(rowid) FROM passages WHERE doc=?2)
             AND p.doc = ?2 AND p.line > 0 ORDER BY w.rowid LIMIT ?3",
        )?;
        stmt.query_map(params![terms, id, limit], |row| row.get(0))?
            .collect()
    }
}

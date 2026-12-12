use crate::sources::{Collection, Match, Report, Source};
use async_channel::{Receiver, Sender, bounded};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

struct Request {
    generation: u64,
    sources: Vec<Source>,
    query: String,
    serial: u64,
}

pub struct Reply {
    pub serial: u64,
    pub result: Result<(Report, Vec<Match>), sillage_retrieval::Error>,
}

pub struct Worker {
    generation: Arc<AtomicU64>,
    requests: Sender<Request>,
}

impl Worker {
    pub fn start() -> (Self, Receiver<Reply>) {
        let (requests, queue) = bounded::<Request>(1);
        let (output, replies) = bounded(1);
        let generation = Arc::new(AtomicU64::new(0));
        let current = generation.clone();
        std::thread::spawn(move || {
            let mut active = None;
            while let Ok(request) = queue.recv_blocking() {
                let cancelled = || current.load(Ordering::Acquire) != request.generation;
                if cancelled() {
                    continue;
                }
                let result = (|| {
                    if active.as_ref().map(|(id, _)| *id) != Some(request.generation) {
                        active = None;
                        let Some(collection) = Collection::scan(&request.sources, cancelled)?
                        else {
                            return Ok(None);
                        };
                        active = Some((request.generation, collection));
                    }
                    let Some((_, collection)) = &active else {
                        return Ok(None);
                    };
                    Ok(Some((
                        collection.report,
                        collection.search(&request.query)?,
                    )))
                })();
                if !cancelled()
                    && let Some(result) = result.transpose()
                {
                    let _ = output.force_send(Reply {
                        serial: request.serial,
                        result,
                    });
                }
            }
        });
        (
            Self {
                generation,
                requests,
            },
            replies,
        )
    }

    pub fn submit(&self, serial: u64, query: String, sources: &[Source], refresh: bool) {
        if refresh {
            self.generation.fetch_add(1, Ordering::AcqRel);
        }
        let _ = self.requests.force_send(Request {
            generation: self.generation.load(Ordering::Acquire),
            query,
            serial,
            sources: sources.to_owned(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        time::{Duration, Instant},
    };

    fn latest(replies: &Receiver<Reply>, serial: u64) -> (Report, Vec<Match>) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if let Ok(reply) = replies.try_recv()
                && reply.serial == serial
            {
                return reply.result.unwrap();
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("no response for query {serial}");
    }

    #[test]
    fn refresh_survives_coalescing_and_revocation_drops_the_collection() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().canonicalize().unwrap().join("notes.md");
        fs::write(&path, "alpha\nbeta").unwrap();
        let sources = [Source {
            path,
            paused: false,
        }];
        let (worker, results) = Worker::start();
        worker.submit(1, "alpha".into(), &sources, true);
        worker.submit(2, "beta".into(), &sources, false);
        let (report, hits) = latest(&results, 2);
        assert_eq!(report.files, 1);
        assert_eq!(
            hits[0].passage(&hits[0].verified().unwrap(), 2),
            Some("beta")
        );

        worker.submit(3, "alpha".into(), &sources, false);
        worker.submit(4, "alpha".into(), &[], true);
        let (report, hits) = latest(&results, 4);
        assert_eq!(report.files, 0);
        assert!(hits.is_empty());
    }
}

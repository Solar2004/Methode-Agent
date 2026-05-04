use std::sync::Arc;

use methode_memory::store::MemoryStore;

/// Background memory consolidation (dream cycle).
pub struct Consolidator {
    pub memory: Arc<MemoryStore>,
}

impl Consolidator {
    pub fn new(memory: Arc<MemoryStore>) -> Self {
        Self { memory }
    }

    /// Run one dream cycle: episodic → long-term consolidation.
    /// This is called off-peak (e.g., 2am) and should be non-blocking.
    pub async fn run(&self) -> ConsolidationReport {
        let start = std::time::Instant::now();
        tracing::info!("dream cycle started");

        let report = ConsolidationReport {
            episodic_processed: 0,
            long_term_created: 0,
            episodic_pruned: 0,
            duration_ms: 0,
            status: "success".into(),
            errors: None,
        };

        // TODO: In production, this queries episodic memories,
        // summarizes them via LLM, upserts into long-term memory,
        // and prunes low-importance episodic entries.

        let elapsed = start.elapsed().as_millis() as i64;
        tracing::info!(duration_ms = elapsed, "dream cycle completed");

        ConsolidationReport {
            duration_ms: elapsed,
            ..report
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConsolidationReport {
    pub episodic_processed: i64,
    pub long_term_created: i64,
    pub episodic_pruned: i64,
    pub duration_ms: i64,
    pub status: String,
    pub errors: Option<String>,
}

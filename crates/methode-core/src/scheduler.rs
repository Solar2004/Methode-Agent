
use chrono::{DateTime, Utc};
use tokio::time::{interval, Duration};

/// A scheduled task the agent should perform proactively.
pub struct ScheduledTask {
    pub name: String,
    pub task_type: String,
    pub cron_expression: String, // simplified: "every_30m", "daily_20:00", "hourly"
    pub last_run: Option<DateTime<Utc>>,
}

/// The scheduler — runs proactive tasks on a timer.
pub struct Scheduler {
    pub tasks: Vec<ScheduledTask>,
    pub interval_secs: u64,
}

impl Scheduler {
    pub fn new(interval_secs: u64) -> Self {
        Self {
            tasks: Vec::new(),
            interval_secs,
        }
    }

    pub fn add_task(&mut self, task: ScheduledTask) {
        let name = task.name.clone();
        tracing::info!(task = %name, "scheduled proactive task");
        self.tasks.push(task);
    }

    /// Run the scheduler loop. This never returns under normal operation.
    pub async fn run<F>(self, callback: F)
    where
        F: Fn(&ScheduledTask) -> bool + Send + Sync + 'static,
    {
        let mut ticker = interval(Duration::from_secs(self.interval_secs));

        loop {
            ticker.tick().await;
            let now = Utc::now();

            for task in &self.tasks {
                if should_run_now(task, now) {
                    tracing::info!(task = %task.name, "firing proactive task");
                    callback(task);
                }
            }
        }
    }
}

/// Simplified check: runs if never run, or if configured interval has passed.
fn should_run_now(task: &ScheduledTask, now: DateTime<Utc>) -> bool {
    match task.last_run {
        None => true,
        Some(last) => {
            let elapsed = (now - last).num_seconds();
            match task.cron_expression.as_str() {
                "every_30m" => elapsed >= 1800,
                "every_1h" => elapsed >= 3600,
                "hourly" => elapsed >= 3600,
                _ => elapsed >= 3600, // default: hourly
            }
        }
    }
}

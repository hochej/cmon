//! Estimated start time types for pending Slurm jobs.

use chrono::{DateTime, Utc};

/// Where a pending job stands in the queue relative to other pending jobs
/// in the same partition, used as a fallback when Slurm's backfill
/// scheduler cannot provide a concrete estimate.
#[derive(Debug, Clone)]
pub struct QueuePosition {
    /// 1-indexed rank by priority among pending jobs in `partition`.
    pub rank: usize,
    /// Total number of pending jobs in `partition`.
    pub total_pending: usize,
    pub partition: String,
    /// Current CPU utilization of the partition, as a percentage (0.0-100.0).
    pub partition_cpu_utilization: f64,
}

/// Estimated start time for a pending job.
///
/// The two pieces are independent and both shown when available: Slurm's
/// backfill scheduler estimate (precise but often unavailable), and the
/// job's priority rank within its partition (always computable, coarser).
#[derive(Debug, Clone, Default)]
pub struct EtaEstimate {
    /// Slurm's own backfill scheduler estimate (from `squeue --start`).
    pub scheduled: Option<DateTime<Utc>>,
    /// Priority rank within the partition's pending jobs.
    pub queue_position: Option<QueuePosition>,
}

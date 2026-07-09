//! Shared formatting utilities used by both CLI and TUI
//!
//! This module consolidates duplicated formatting functions from across the codebase
//! to provide a single source of truth for string truncation, duration formatting,
//! and byte/memory size formatting.

/// Memory size constants (in bytes)
pub mod size {
    pub const KB: u64 = 1024;
    pub const MB: u64 = KB * 1024;
    pub const GB: u64 = MB * 1024;
    pub const TB: u64 = GB * 1024;
}

/// Layout constants used across CLI and TUI
pub mod layout {
    pub const BOX_WIDTH: usize = 78;
    pub const PATH_TRUNCATE_LEN: usize = 50;
    pub const BAR_LENGTH: usize = 20;
}

/// Efficiency/utilization thresholds for color coding
pub mod thresholds {
    pub const EFFICIENCY_LOW: f64 = 30.0;
    pub const EFFICIENCY_HIGH: f64 = 70.0;
    pub const UTILIZATION_LOW: f64 = 50.0;
    pub const UTILIZATION_HIGH: f64 = 80.0;
}

/// Truncate a string to a maximum length (in characters), adding "..." at the end if truncated.
///
/// This function is Unicode-safe and counts characters, not bytes.
///
/// # Examples
/// ```
/// use cmon::formatting::truncate_string;
/// assert_eq!(truncate_string("hello", 10), "hello");
/// assert_eq!(truncate_string("hello world", 8), "hello...");
/// assert_eq!(truncate_string("ab", 2), "ab");
/// ```
#[must_use]
pub fn truncate_string(s: &str, max_len: usize) -> String {
    let char_count = s.chars().count();
    if char_count <= max_len {
        s.to_string()
    } else if max_len <= 3 {
        // Edge case: if max_len is very small, just truncate without ellipsis
        s.chars().take(max_len).collect()
    } else {
        let truncated: String = s.chars().take(max_len - 3).collect();
        format!("{}...", truncated)
    }
}

/// Wrap text to a maximum line width, breaking on word boundaries.
///
/// A single word longer than `max_width` is placed on its own line unbroken
/// (never split mid-word). Used for free-form text inside fixed-width boxes.
///
/// # Examples
/// ```
/// use cmon::formatting::wrap_text;
/// assert_eq!(wrap_text("one two three", 7), vec!["one two", "three"]);
/// assert_eq!(wrap_text("short", 20), vec!["short"]);
/// ```
#[must_use]
pub fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let candidate_len = if current.is_empty() {
            word.chars().count()
        } else {
            current.chars().count() + 1 + word.chars().count()
        };

        if candidate_len > max_width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
        }

        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }

    if !current.is_empty() {
        lines.push(current);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

/// Truncate a path, keeping the end visible (opposite of truncate_string).
///
/// Useful for file paths where the filename is more important than the directory prefix.
/// This function is Unicode-safe and counts characters, not bytes.
///
/// # Examples
/// ```
/// use cmon::formatting::truncate_path;
/// assert_eq!(truncate_path("/home/user/file.txt", 30), "/home/user/file.txt");
/// assert_eq!(truncate_path("/very/long/path/to/file.txt", 15), ".../to/file.txt");
/// ```
#[must_use]
pub fn truncate_path(path: &str, max_len: usize) -> String {
    let char_count = path.chars().count();
    if char_count <= max_len {
        path.to_string()
    } else if max_len <= 3 {
        path.chars()
            .skip(char_count.saturating_sub(max_len))
            .collect()
    } else {
        let suffix: String = path
            .chars()
            .skip(char_count.saturating_sub(max_len - 3))
            .collect();
        format!("...{}", suffix)
    }
}

/// Format duration as HH:MM:SS or D-HH:MM:SS (timestamp style).
///
/// Used primarily in TUI displays where compact, fixed-width output is preferred.
///
/// # Examples
/// ```
/// use cmon::formatting::format_duration_hms;
/// assert_eq!(format_duration_hms(3661), "01:01:01");
/// assert_eq!(format_duration_hms(90061), "1-01:01:01");
/// ```
#[must_use]
pub fn format_duration_hms(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if hours >= 24 {
        let days = hours / 24;
        let remaining_hours = hours % 24;
        format!("{}-{:02}:{:02}:{:02}", days, remaining_hours, minutes, secs)
    } else {
        format!("{:02}:{:02}:{:02}", hours, minutes, secs)
    }
}

/// Format duration in verbose human-readable style (e.g., "2d 3h", "5h 30m").
///
/// Shows at most 2 time units for readability. Used in CLI displays.
///
/// # Examples
/// ```
/// use cmon::formatting::format_duration_human;
/// assert_eq!(format_duration_human(0), "0s");
/// assert_eq!(format_duration_human(45), "45s");
/// assert_eq!(format_duration_human(3600), "1h");
/// assert_eq!(format_duration_human(3660), "1h 1m");
/// assert_eq!(format_duration_human(90000), "1d 1h");
/// ```
#[must_use]
pub fn format_duration_human(seconds: u64) -> String {
    if seconds == 0 {
        return "0s".to_string();
    }

    let days = seconds / 86400;
    let hours = (seconds % 86400) / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;

    if days > 0 {
        if hours > 0 {
            format!("{}d {}h", days, hours)
        } else {
            format!("{}d", days)
        }
    } else if hours > 0 {
        if minutes > 0 {
            format!("{}h {}m", hours, minutes)
        } else {
            format!("{}h", hours)
        }
    } else if minutes > 0 {
        if secs > 0 {
            format!("{}m {}s", minutes, secs)
        } else {
            format!("{}m", minutes)
        }
    } else {
        format!("{}s", secs)
    }
}

/// Format duration from minutes to verbose human-readable style.
///
/// Convenience wrapper around [`format_duration_human`].
#[must_use]
pub fn format_duration_human_minutes(minutes: u64) -> String {
    format_duration_human(minutes * 60)
}

/// Format megabytes to human-readable size (input is in MB).
///
/// # Examples
/// ```
/// use cmon::formatting::format_bytes_mb;
/// assert_eq!(format_bytes_mb(512), "512M");
/// assert_eq!(format_bytes_mb(1024), "1.0G");
/// assert_eq!(format_bytes_mb(1536), "1.5G");
/// assert_eq!(format_bytes_mb(1048576), "1.0T");
/// ```
#[must_use]
pub fn format_bytes_mb(mb: u64) -> String {
    const GB_IN_MB: u64 = 1024;
    const TB_IN_MB: u64 = 1024 * 1024;

    if mb >= TB_IN_MB {
        format!("{:.1}T", mb as f64 / TB_IN_MB as f64)
    } else if mb >= GB_IN_MB {
        format!("{:.1}G", mb as f64 / GB_IN_MB as f64)
    } else {
        format!("{}M", mb)
    }
}

/// Format raw bytes to human-readable size.
///
/// Handles sizes from bytes to terabytes with appropriate precision.
///
/// # Examples
/// ```
/// use cmon::formatting::format_bytes;
/// assert_eq!(format_bytes(512), "512B");
/// assert_eq!(format_bytes(1536), "1.5K");
/// assert_eq!(format_bytes(1073741824), "1.0G");
/// ```
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    use size::{GB, KB, MB, TB};

    if bytes >= TB {
        format!("{:.1}T", bytes as f64 / TB as f64)
    } else if bytes >= GB {
        format!("{:.1}G", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1}M", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1}K", bytes as f64 / KB as f64)
    } else {
        format!("{}B", bytes)
    }
}

/// Format memory as "allocated/total" with auto-scaled units.
///
/// Both inputs are in megabytes (Slurm's native unit).
///
/// # Examples
/// ```
/// use cmon::formatting::format_memory;
/// assert_eq!(format_memory(0, 1572864), "0M/1.5T");
/// assert_eq!(format_memory(512, 1024), "512M/1.0G");
/// ```
#[must_use]
pub fn format_memory(allocated_mb: u64, total_mb: u64) -> String {
    format!(
        "{}/{}",
        format_bytes_mb(allocated_mb),
        format_bytes_mb(total_mb)
    )
}

/// Compute utilization as a percentage from allocated and total values.
///
/// Returns 0.0 if total is zero to avoid division by zero.
#[must_use]
pub fn utilization_percent(allocated: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        allocated as f64 / total as f64 * 100.0
    }
}

/// Format a target time as a short relative estimate (e.g. "soon", "~2h", "~3d").
///
/// Used for compact table columns. Returns "soon" once the target time has passed
/// (the backfill estimate is stale but the job should start imminently).
#[must_use]
pub fn format_relative_eta(target: chrono::DateTime<chrono::Utc>) -> String {
    let seconds = (target - chrono::Utc::now()).num_seconds();
    if seconds <= 0 {
        "soon".to_string()
    } else {
        format!("~{}", format_duration_human(seconds as u64))
    }
}

/// Format an [`crate::models::EtaEstimate`] as a short table-column string.
///
/// Prefers Slurm's backfill estimate; falls back to priority rank, then "N/A".
/// Used where a single combined column is shown (e.g. the TUI Personal view).
#[must_use]
pub fn eta_short_display(eta: &crate::models::EtaEstimate) -> String {
    if let Some(dt) = eta.scheduled {
        format_relative_eta(dt)
    } else if let Some(pos) = &eta.queue_position {
        format!("#{}/{}", pos.rank, pos.total_pending)
    } else {
        "N/A".to_string()
    }
}

/// Format just the backfill scheduled-start portion of an [`crate::models::EtaEstimate`].
///
/// Returns "-" if Slurm has no backfill estimate. Used where the priority rank
/// is already shown in its own column, so the two aren't conflated.
#[must_use]
pub fn eta_scheduled_display(eta: &crate::models::EtaEstimate) -> String {
    eta.scheduled
        .map(format_relative_eta)
        .unwrap_or_else(|| "-".to_string())
}

/// Format just the queue-position portion of an [`crate::models::EtaEstimate`].
///
/// Returns "-" if no queue position could be determined.
#[must_use]
pub fn eta_rank_display(eta: &crate::models::EtaEstimate) -> String {
    eta.queue_position
        .as_ref()
        .map(|pos| format!("#{}/{}", pos.rank, pos.total_pending))
        .unwrap_or_else(|| "-".to_string())
}

/// Format an [`crate::models::EtaEstimate`] as a detailed, multi-line explanation.
///
/// Shows the backfill estimate and the priority rank together whenever both
/// are available, since they answer different questions (when vs. how many
/// jobs are ahead of you).
#[must_use]
pub fn eta_long_display(eta: &crate::models::EtaEstimate) -> String {
    let mut lines = Vec::new();

    if let Some(dt) = eta.scheduled {
        lines.push(format!(
            "Estimated start: {} ({})",
            dt.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M:%S"),
            format_relative_eta(dt)
        ));
    }

    if let Some(pos) = &eta.queue_position {
        lines.push(format!(
            "Queue position: #{} of {} pending jobs in partition '{}'",
            pos.rank, pos.total_pending, pos.partition
        ));
        lines.push(format!(
            "Partition Utilization: {:.0}%",
            pos.partition_cpu_utilization
        ));
    }

    if lines.is_empty() {
        "Unable to determine an estimated start time or queue position".to_string()
    } else {
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_string() {
        assert_eq!(truncate_string("hello", 10), "hello");
        assert_eq!(truncate_string("hello world", 8), "hello...");
        assert_eq!(truncate_string("abc", 3), "abc");
        assert_eq!(truncate_string("abcd", 3), "abc"); // edge case: max_len <= 3
        assert_eq!(truncate_string("abcdefgh", 6), "abc...");
    }

    #[test]
    fn test_truncate_string_unicode() {
        // Chinese characters (3 bytes each in UTF-8)
        // "\u{4e2d}\u{6587}" is 2 characters but 6 bytes
        let chinese = "\u{4e2d}\u{6587}\u{6d4b}\u{8bd5}"; // 4 chars, 12 bytes
        assert_eq!(truncate_string(chinese, 10), chinese); // no truncation
        assert_eq!(truncate_string(chinese, 4), chinese); // exact fit
        assert_eq!(truncate_string(chinese, 3), "\u{4e2d}\u{6587}\u{6d4b}"); // max_len <= 3, no ellipsis

        // Truncation with ellipsis
        let long_chinese = "\u{4e2d}\u{6587}\u{6d4b}\u{8bd5}\u{5b57}\u{7b26}"; // 6 chars
        assert_eq!(truncate_string(long_chinese, 5), "\u{4e2d}\u{6587}..."); // 2 chars + "..."

        // Mixed ASCII and multi-byte
        let mixed = "ab\u{4e2d}cd"; // 5 chars: a, b, chinese, c, d
        assert_eq!(truncate_string(mixed, 5), mixed);
        assert_eq!(truncate_string(mixed, 4), "a..."); // truncate to 1 char + "..."

        // Emoji (4 bytes each in UTF-8)
        let emoji = "\u{1F600}\u{1F601}\u{1F602}"; // 3 emoji, 12 bytes
        assert_eq!(truncate_string(emoji, 3), emoji);
        assert_eq!(truncate_string(emoji, 2), "\u{1F600}\u{1F601}"); // max_len <= 3
    }

    #[test]
    fn test_truncate_path() {
        assert_eq!(
            truncate_path("/home/user/file.txt", 30),
            "/home/user/file.txt"
        );
        assert_eq!(
            truncate_path("/very/long/path/file.txt", 12),
            ".../file.txt"
        );
        assert_eq!(truncate_path("/a/b", 3), "a/b"); // edge case: max_len <= 3 shows last max_len chars
        assert_eq!(truncate_path("/abc/def", 7), ".../def"); // shows "..." + last 4 chars
    }

    #[test]
    fn test_truncate_path_unicode() {
        // Paths with Unicode characters should not panic
        // Chinese directory name (3 bytes per char)
        // "/home/\u{7528}\u{6237}/file.txt" is 17 chars total
        let unicode_path = "/home/\u{7528}\u{6237}/file.txt";
        assert_eq!(truncate_path(unicode_path, 25), unicode_path);

        // Truncation keeps the end visible: max_len=15 means 12 chars + "..."
        // Last 12 chars of the path: "/\u{7528}\u{6237}/file.txt"
        assert_eq!(
            truncate_path(unicode_path, 15),
            ".../\u{7528}\u{6237}/file.txt"
        );

        // Very short max_len edge case
        // "/\u{4e2d}/\u{6587}" is 4 chars: /, chinese, /, chinese
        let short_unicode = "/\u{4e2d}/\u{6587}";
        assert_eq!(truncate_path(short_unicode, 3), "\u{4e2d}/\u{6587}"); // last 3 chars
    }

    #[test]
    fn test_format_duration_hms() {
        assert_eq!(format_duration_hms(0), "00:00:00");
        assert_eq!(format_duration_hms(61), "00:01:01");
        assert_eq!(format_duration_hms(3661), "01:01:01");
        assert_eq!(format_duration_hms(86400), "1-00:00:00");
        assert_eq!(format_duration_hms(90061), "1-01:01:01");
    }

    #[test]
    fn test_format_duration_human() {
        assert_eq!(format_duration_human(0), "0s");
        assert_eq!(format_duration_human(45), "45s");
        assert_eq!(format_duration_human(65), "1m 5s");
        assert_eq!(format_duration_human(3600), "1h");
        assert_eq!(format_duration_human(3660), "1h 1m");
        assert_eq!(format_duration_human(86400), "1d");
        assert_eq!(format_duration_human(90000), "1d 1h");
    }

    #[test]
    fn test_format_bytes_mb() {
        assert_eq!(format_bytes_mb(512), "512M");
        assert_eq!(format_bytes_mb(1024), "1.0G");
        assert_eq!(format_bytes_mb(1536), "1.5G");
        assert_eq!(format_bytes_mb(2048), "2.0G");
        assert_eq!(format_bytes_mb(1048576), "1.0T");
        assert_eq!(format_bytes_mb(1572864), "1.5T");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(512), "512B");
        assert_eq!(format_bytes(1024), "1.0K");
        assert_eq!(format_bytes(1536), "1.5K");
        assert_eq!(format_bytes(1048576), "1.0M");
        assert_eq!(format_bytes(1073741824), "1.0G");
        assert_eq!(format_bytes(1099511627776), "1.0T");
    }

    #[test]
    fn test_size_constants() {
        assert_eq!(size::KB, 1024);
        assert_eq!(size::MB, 1024 * 1024);
        assert_eq!(size::GB, 1024 * 1024 * 1024);
        assert_eq!(size::TB, 1024u64 * 1024 * 1024 * 1024);
    }
}

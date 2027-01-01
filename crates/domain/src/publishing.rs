use shared_types::{ContentStatus, TargetStatus};

/// Calculates the aggregate post status from its individual platform target statuses.
pub fn aggregate_content_status(targets: &[TargetStatus]) -> ContentStatus {
    if targets.is_empty() {
        return ContentStatus::Draft;
    }

    let mut published = 0usize;
    let mut processing = 0usize;
    let mut pending = 0usize;
    let mut retry_wait = 0usize;
    let mut failed = 0usize;
    let mut action_required = 0usize;
    let mut cancelled = 0usize;

    for status in targets {
        match status {
            TargetStatus::Published => published += 1,
            TargetStatus::Processing => processing += 1,
            TargetStatus::Pending => pending += 1,
            TargetStatus::RetryWait => retry_wait += 1,
            TargetStatus::Failed => failed += 1,
            TargetStatus::ActionRequired => action_required += 1,
            TargetStatus::Cancelled => cancelled += 1,
        }
    }

    let total = targets.len();
    let active_total = total - cancelled;

    if active_total == 0 {
        return ContentStatus::Cancelled;
    }
    if published == active_total {
        return ContentStatus::Published;
    }
    if processing > 0 || retry_wait > 0 {
        return ContentStatus::Publishing;
    }
    if published > 0 && (failed > 0 || action_required > 0) {
        return ContentStatus::PartiallyPublished;
    }
    if published > 0 && pending > 0 {
        return ContentStatus::Publishing;
    }
    if pending == active_total {
        return ContentStatus::Scheduled;
    }
    if failed + action_required == active_total {
        return ContentStatus::Failed;
    }

    ContentStatus::Scheduled
}

/// Enforces valid target status state-machine transitions.
pub fn can_transition_target(from: TargetStatus, to: TargetStatus) -> bool {
    if from == to {
        return true;
    }

    match from {
        TargetStatus::Pending => matches!(
            to,
            TargetStatus::Processing | TargetStatus::ActionRequired | TargetStatus::Cancelled
        ),
        TargetStatus::Processing => matches!(
            to,
            TargetStatus::Published
                | TargetStatus::RetryWait
                | TargetStatus::Failed
                | TargetStatus::ActionRequired
        ),
        TargetStatus::RetryWait => matches!(
            to,
            TargetStatus::Processing | TargetStatus::Failed | TargetStatus::Cancelled
        ),
        TargetStatus::ActionRequired => {
            matches!(to, TargetStatus::Pending | TargetStatus::Cancelled)
        }
        TargetStatus::Failed => matches!(to, TargetStatus::Pending | TargetStatus::Cancelled),
        TargetStatus::Published | TargetStatus::Cancelled => false,
    }
}

/// Media is eligible for retention/cleanup only when there is at least one target
/// and every target has been successfully published.
pub fn is_eligible_for_retention(targets: &[TargetStatus]) -> bool {
    !targets.is_empty() && targets.iter().all(|s| *s == TargetStatus::Published)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregate_handles_empty_and_all_published() {
        assert_eq!(aggregate_content_status(&[]), ContentStatus::Draft);
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Published, TargetStatus::Published]),
            ContentStatus::Published
        );
    }

    #[test]
    fn aggregate_reports_partially_published() {
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Published, TargetStatus::Failed]),
            ContentStatus::PartiallyPublished
        );
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Published, TargetStatus::ActionRequired]),
            ContentStatus::PartiallyPublished
        );
    }

    #[test]
    fn aggregate_handles_in_flight_cancelled_and_failed() {
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Published, TargetStatus::RetryWait]),
            ContentStatus::Publishing
        );
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Pending, TargetStatus::Pending]),
            ContentStatus::Scheduled
        );
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Failed, TargetStatus::ActionRequired]),
            ContentStatus::Failed
        );
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Cancelled]),
            ContentStatus::Cancelled
        );
        assert_eq!(
            aggregate_content_status(&[TargetStatus::Published, TargetStatus::Cancelled]),
            ContentStatus::Published
        );
    }

    #[test]
    fn state_machine_guards_terminal_states() {
        assert!(can_transition_target(
            TargetStatus::Pending,
            TargetStatus::Processing
        ));
        assert!(can_transition_target(
            TargetStatus::Processing,
            TargetStatus::Published
        ));
        assert!(!can_transition_target(
            TargetStatus::Published,
            TargetStatus::Failed
        ));
        assert!(!can_transition_target(
            TargetStatus::Cancelled,
            TargetStatus::Pending
        ));
    }

    #[test]
    fn retention_requires_all_targets_published() {
        assert!(!is_eligible_for_retention(&[]));
        assert!(!is_eligible_for_retention(&[
            TargetStatus::Published,
            TargetStatus::Failed
        ]));
        assert!(is_eligible_for_retention(&[
            TargetStatus::Published,
            TargetStatus::Published
        ]));
    }
}

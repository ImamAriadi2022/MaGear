use shared_types::CloudCleanupMode;

use crate::DomainError;

pub const ALLOWED_RETENTION_DAYS: [u32; 5] = [7, 14, 30, 60, 90];
pub const DEFAULT_RETENTION_DAYS: u32 = 30;
pub const STALE_WINDOWS_DEVICE_DAYS: u32 = 14;

/// Validates that retention days match one of the supported policy tiers.
pub fn validate_retention_days(days: u32) -> Result<u32, DomainError> {
    if ALLOWED_RETENTION_DAYS.contains(&days) {
        Ok(days)
    } else {
        Err(DomainError::InvalidRetentionDays { provided: days })
    }
}

/// Resolves the effective cleanup mode.
/// Users without any archive-capable (Windows) device always fall back to `AutoDeleteOnly`.
pub fn resolve_cleanup_mode(
    has_archive_capable_device: bool,
    requested: CloudCleanupMode,
) -> CloudCleanupMode {
    if !has_archive_capable_device {
        CloudCleanupMode::AutoDeleteOnly
    } else {
        requested
    }
}

/// Returns `true` when a Windows device has been offline long enough after retention
/// to trigger a stale-device warning in the UI.
pub fn is_windows_device_stale(days_since_last_seen: u32) -> bool {
    days_since_last_seen > STALE_WINDOWS_DEVICE_DAYS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_allowed_retention_values() {
        for days in ALLOWED_RETENTION_DAYS {
            assert_eq!(validate_retention_days(days), Ok(days));
        }
    }

    #[test]
    fn rejects_invalid_retention_values() {
        assert_eq!(
            validate_retention_days(10),
            Err(DomainError::InvalidRetentionDays { provided: 10 })
        );
        assert_eq!(
            validate_retention_days(0),
            Err(DomainError::InvalidRetentionDays { provided: 0 })
        );
    }

    #[test]
    fn android_only_forces_auto_delete_only() {
        assert_eq!(
            resolve_cleanup_mode(false, CloudCleanupMode::ArchiveThenDelete),
            CloudCleanupMode::AutoDeleteOnly
        );
        assert_eq!(
            resolve_cleanup_mode(true, CloudCleanupMode::ArchiveThenDelete),
            CloudCleanupMode::ArchiveThenDelete
        );
        assert_eq!(
            resolve_cleanup_mode(true, CloudCleanupMode::AutoDeleteOnly),
            CloudCleanupMode::AutoDeleteOnly
        );
    }

    #[test]
    fn detects_stale_windows_device() {
        assert!(!is_windows_device_stale(14));
        assert!(is_windows_device_stale(15));
    }
}

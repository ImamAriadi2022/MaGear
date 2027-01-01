//! Core domain rules for MaGear.
//!
//! Pure logic only — target-agnostic and Wasm-safe.

use std::fmt;

pub mod publishing;
pub mod retention;
pub mod validation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidRetentionDays { provided: u32 },
    EmptyMedia,
    UnsupportedMediaCount { platform: shared_types::Platform, count: usize },
    UnsupportedMediaMime { platform: shared_types::Platform, mime_type: String },
    MixedMediaNotSupported { platform: shared_types::Platform },
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRetentionDays { provided } => {
                write!(f, "Retention days ({provided}) must be one of 7, 14, 30, 60, 90")
            }
            Self::EmptyMedia => write!(f, "At least one media item is required"),
            Self::UnsupportedMediaCount { platform, count } => {
                write!(f, "Unsupported media count ({count}) for {platform:?}")
            }
            Self::UnsupportedMediaMime { platform, mime_type } => {
                write!(f, "Unsupported MIME type '{mime_type}' for {platform:?}")
            }
            Self::MixedMediaNotSupported { platform } => {
                write!(f, "Mixed image and video media is not supported for {platform:?}")
            }
        }
    }
}

impl std::error::Error for DomainError {}

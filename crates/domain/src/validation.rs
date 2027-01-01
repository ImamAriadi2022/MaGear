use shared_types::{MediaDescriptor, Platform};

use crate::DomainError;

pub const INSTAGRAM_MAX_CAROUSEL_ITEMS: usize = 10;
pub const TIKTOK_MAX_PHOTO_ITEMS: usize = 35;

/// Validates media count and MIME types per platform without modifying the original files.
pub fn validate_media_for_platform(
    platform: Platform,
    media: &[MediaDescriptor],
) -> Result<(), DomainError> {
    if media.is_empty() {
        return Err(DomainError::EmptyMedia);
    }

    for item in media {
        if !is_supported_mime(&item.mime_type) {
            return Err(DomainError::UnsupportedMediaMime {
                platform,
                mime_type: item.mime_type.clone(),
            });
        }
    }

    let count = media.len();
    match platform {
        Platform::Youtube => {
            if count != 1 {
                return Err(DomainError::UnsupportedMediaCount { platform, count });
            }
            if !is_video(&media[0].mime_type) {
                return Err(DomainError::UnsupportedMediaMime {
                    platform,
                    mime_type: media[0].mime_type.clone(),
                });
            }
        }
        Platform::Instagram => {
            if count > INSTAGRAM_MAX_CAROUSEL_ITEMS {
                return Err(DomainError::UnsupportedMediaCount { platform, count });
            }
        }
        Platform::Tiktok => {
            let has_video = media.iter().any(|m| is_video(&m.mime_type));
            let has_image = media.iter().any(|m| is_image(&m.mime_type));
            if has_video && has_image {
                return Err(DomainError::MixedMediaNotSupported { platform });
            }
            if has_video && count != 1 {
                return Err(DomainError::UnsupportedMediaCount { platform, count });
            }
            if has_image && count > TIKTOK_MAX_PHOTO_ITEMS {
                return Err(DomainError::UnsupportedMediaCount { platform, count });
            }
        }
    }

    Ok(())
}

fn is_image(mime: &str) -> bool {
    mime.starts_with("image/")
}

fn is_video(mime: &str) -> bool {
    mime.starts_with("video/")
}

fn is_supported_mime(mime: &str) -> bool {
    is_image(mime) || is_video(mime)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img() -> MediaDescriptor {
        MediaDescriptor {
            mime_type: "image/jpeg".to_string(),
            file_size_bytes: 1_024,
            duration_seconds: None,
        }
    }

    fn vid() -> MediaDescriptor {
        MediaDescriptor {
            mime_type: "video/mp4".to_string(),
            file_size_bytes: 10_240,
            duration_seconds: Some(15),
        }
    }

    #[test]
    fn youtube_accepts_only_single_video() {
        assert!(validate_media_for_platform(Platform::Youtube, &[vid()]).is_ok());
        assert!(matches!(
            validate_media_for_platform(Platform::Youtube, &[img()]),
            Err(DomainError::UnsupportedMediaMime { .. })
        ));
        assert!(matches!(
            validate_media_for_platform(Platform::Youtube, &[vid(), vid()]),
            Err(DomainError::UnsupportedMediaCount { .. })
        ));
    }

    #[test]
    fn instagram_allows_single_or_carousel_up_to_ten() {
        assert!(validate_media_for_platform(Platform::Instagram, &[img(), vid()]).is_ok());
        let too_many = vec![img(); INSTAGRAM_MAX_CAROUSEL_ITEMS + 1];
        assert!(matches!(
            validate_media_for_platform(Platform::Instagram, &too_many),
            Err(DomainError::UnsupportedMediaCount { .. })
        ));
    }

    #[test]
    fn tiktok_disallows_mixed_or_multi_video() {
        assert!(validate_media_for_platform(Platform::Tiktok, &[vid()]).is_ok());
        assert!(validate_media_for_platform(Platform::Tiktok, &[img(), img()]).is_ok());
        assert!(matches!(
            validate_media_for_platform(Platform::Tiktok, &[vid(), img()]),
            Err(DomainError::MixedMediaNotSupported { .. })
        ));
        assert!(matches!(
            validate_media_for_platform(Platform::Tiktok, &[vid(), vid()]),
            Err(DomainError::UnsupportedMediaCount { .. })
        ));
    }
}

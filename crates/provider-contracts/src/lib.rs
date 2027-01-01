//! Social provider contracts shared across adapters.
//!
//! Kept target-agnostic and Wasm-safe so Cloudflare Workers (`!Send` futures)
//! and native Rust code can both implement `SocialProvider` without extra macros.

use serde::{Deserialize, Serialize};
use shared_types::{
    AccountCapabilities, MediaDescriptor, Platform, ProviderError, PublishRequest, PublishResult,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshedToken {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in_seconds: Option<u64>,
}

/// Contract implemented by each official social platform adapter
/// (Instagram Graph API, TikTok Content Posting API, YouTube Data API).
#[allow(async_fn_in_trait)]
pub trait SocialProvider {
    fn platform(&self) -> Platform;

    fn validate_media(&self, media: &[MediaDescriptor]) -> Result<(), ProviderError>;

    async fn capabilities(
        &self,
        access_token: &str,
        provider_account_id: &str,
    ) -> Result<AccountCapabilities, ProviderError>;

    async fn publish(
        &self,
        access_token: &str,
        request: &PublishRequest,
    ) -> Result<PublishResult, ProviderError>;

    async fn refresh_token(&self, refresh_token: &str) -> Result<RefreshedToken, ProviderError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyProvider;

    impl SocialProvider for DummyProvider {
        fn platform(&self) -> Platform {
            Platform::Instagram
        }

        fn validate_media(&self, _media: &[MediaDescriptor]) -> Result<(), ProviderError> {
            Ok(())
        }

        async fn capabilities(
            &self,
            _access_token: &str,
            _provider_account_id: &str,
        ) -> Result<AccountCapabilities, ProviderError> {
            Ok(AccountCapabilities {
                platform: Platform::Instagram,
                can_direct_post: true,
                can_upload_inbox: false,
                max_media_count: 10,
            })
        }

        async fn publish(
            &self,
            _access_token: &str,
            _request: &PublishRequest,
        ) -> Result<PublishResult, ProviderError> {
            Ok(PublishResult {
                provider_post_id: "post_1".to_string(),
                provider_post_url: Some("https://instagram.com/p/post_1".to_string()),
            })
        }

        async fn refresh_token(
            &self,
            _refresh_token: &str,
        ) -> Result<RefreshedToken, ProviderError> {
            Ok(RefreshedToken {
                access_token: "new_token".to_string(),
                refresh_token: None,
                expires_in_seconds: Some(3600),
            })
        }
    }

    #[test]
    fn dummy_provider_implements_contract() {
        let provider = DummyProvider;
        assert_eq!(provider.platform(), Platform::Instagram);
        assert!(provider.validate_media(&[]).is_ok());
    }
}

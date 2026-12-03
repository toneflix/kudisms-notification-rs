//! A [KudiSMS](https://kudisms.net) notification channel for Laravel Rust, with SMS, voice and
//! text to speech messages.
//!
//! This is the Rust port of the [`toneflix/kudisms-notification`](https://github.com/toneflix/kudisms-notification)
//! PHP package and the [`kudi-sms-php`](https://github.com/toneflix/kudi-sms-php) client it uses.
//! Register [`KudiSmsServiceProvider`], set `KUDISMS_API_KEY` and `KUDISMS_SENDER_ID`, then send
//! through the [`KudiSms`] channel:
//!
//! ```ignore
//! use kudisms::{KudiSms, KudiSmsMessage};
//! use laravel::notification;
//! use laravel::notification::Receives;
//!
//! pub struct AccountApproved;
//!
//! #[notification]
//! impl AccountApproved {
//!     #[via(KudiSms)]
//!     fn kudi_sms(&self, user: &User) -> KudiSmsMessage {
//!         KudiSmsMessage::new(format!("Hello {}, your account was approved!", user.name))
//!     }
//! }
//!
//! impl Receives<KudiSms> for User {
//!     fn route(&self) -> Option<String> {
//!         self.phone.clone()
//!     }
//! }
//! ```

mod channel;
mod client;
mod error;
mod message;
mod notification;
mod provider;

pub use channel::KudiSms;
pub use client::{SmsSender, VoiceSender};
pub use error::Error;
pub use message::{KudiMessage, KudiSmsMessage, KudiSmsTtsMessage, KudiSmsVoiceMessage};
pub use notification::KudiNotification;
pub use provider::{KudiConfig, KudiSmsServiceProvider};

/// The configured [`KudiNotification`] client, the Rust counterpart of the PHP package's
/// `KudiNotification` facade.
///
/// # Errors
///
/// Returns [`Error::InvalidConfig`] when the API key, or both the sender ID and the caller ID,
/// aren't configured.
pub fn kudi_notification() -> Result<KudiNotification, Error> {
    let config = laravel::config();

    KudiNotification::from_config(&config.get::<KudiConfig>().cloned().unwrap_or_default())
}

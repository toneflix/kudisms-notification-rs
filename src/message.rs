use serde::{Deserialize, Serialize};

/// An SMS, sent from the configured sender ID unless it names its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KudiSmsMessage {
    pub message: String,
    pub sender_id: String,
    pub corporate: bool,
}

impl KudiSmsMessage {
    /// Create an SMS with the given text.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    /// Set the text.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    /// Send from this registered sender ID.
    #[must_use]
    pub fn sender_id(mut self, sender_id: impl Into<String>) -> Self {
        self.sender_id = sender_id.into();
        self
    }

    /// Send through the corporate endpoint.
    #[must_use]
    pub fn corporate(mut self) -> Self {
        self.corporate = true;
        self
    }
}

/// A voice call that plays a publicly available audio file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KudiSmsVoiceMessage {
    pub audio: String,
    pub caller_id: String,
}

impl KudiSmsVoiceMessage {
    /// Create a call that plays the audio file at `url`.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            audio: url.into(),
            ..Self::default()
        }
    }

    /// Set the URL of the audio file.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.audio = url.into();
        self
    }

    /// Call from this registered caller ID.
    #[must_use]
    pub fn caller_id(mut self, caller_id: impl Into<String>) -> Self {
        self.caller_id = caller_id.into();
        self
    }
}

/// A text to speech call that reads the message out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KudiSmsTtsMessage {
    pub message: String,
    pub caller_id: String,
}

impl KudiSmsTtsMessage {
    /// Create a call that reads out the given text.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Self::default()
        }
    }

    /// Set the text.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = message.into();
        self
    }

    /// Call from this registered caller ID.
    #[must_use]
    pub fn caller_id(mut self, caller_id: impl Into<String>) -> Self {
        self.caller_id = caller_id.into();
        self
    }
}

/// Any message the [`KudiSms`](crate::KudiSms) channel sends. Each message type, a `String`
/// and a `&str` convert into it, a plain string becoming an SMS.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum KudiMessage {
    Sms(KudiSmsMessage),
    Voice(KudiSmsVoiceMessage),
    Tts(KudiSmsTtsMessage),
}

impl From<KudiSmsMessage> for KudiMessage {
    fn from(message: KudiSmsMessage) -> Self {
        Self::Sms(message)
    }
}

impl From<KudiSmsVoiceMessage> for KudiMessage {
    fn from(message: KudiSmsVoiceMessage) -> Self {
        Self::Voice(message)
    }
}

impl From<KudiSmsTtsMessage> for KudiMessage {
    fn from(message: KudiSmsTtsMessage) -> Self {
        Self::Tts(message)
    }
}

impl From<String> for KudiMessage {
    fn from(message: String) -> Self {
        Self::Sms(KudiSmsMessage::new(message))
    }
}

impl From<&str> for KudiMessage {
    fn from(message: &str) -> Self {
        Self::Sms(KudiSmsMessage::new(message))
    }
}

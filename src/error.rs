use laravel::http::client;

/// An error from the package or from KudiSMS, mirroring the PHP package's exceptions.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The API key, or both the sender ID and the caller ID, are missing
    /// (`InvalidConfigException` in PHP).
    #[error("{0}")]
    InvalidConfig(String),

    /// The notification has nothing to send it from (`CouldNotSendNotification` in PHP).
    #[error("{0}")]
    CouldNotSend(String),

    /// KudiSMS rejected the credentials, or the sender has none (`InitializationException` in
    /// kudi-sms-php).
    #[error("{0}")]
    Initialization(String),

    /// KudiSMS refused an SMS or an OTP (`SmsSendingException` in kudi-sms-php).
    #[error("{0}")]
    SmsSending(String),

    /// KudiSMS refused a voice or text to speech call (`VoiceSendingException` in kudi-sms-php).
    #[error("{0}")]
    VoiceSending(String),

    /// The request could not be sent, or KudiSMS answered with a server error.
    #[error(transparent)]
    Http(#[from] client::Error),
}

impl Error {
    pub(crate) fn missing_config() -> Self {
        Self::InvalidConfig(
            "Missing config: You must set either the caller_id or sender_id.".into(),
        )
    }

    pub(crate) fn missing_token() -> Self {
        Self::InvalidConfig(
            "Missing config: The api_key is required to send a KudiSMS Notification.".into(),
        )
    }

    pub(crate) fn missing_from() -> Self {
        Self::CouldNotSend("Notification was not sent. Missing `from` number.".into())
    }

    pub(crate) fn initialization(message: &str) -> Self {
        Self::Initialization(prefixed("Configuration Error", message))
    }

    pub(crate) fn sms_sending(message: &str) -> Self {
        Self::SmsSending(prefixed("Unable to send sms", message))
    }

    pub(crate) fn voice_sending(message: &str) -> Self {
        Self::VoiceSending(prefixed("Unable to send voice message", message))
    }
}

fn prefixed(prefix: &str, message: &str) -> String {
    if message.is_empty() {
        return format!("{prefix}.");
    }

    format!("{prefix}: {message}")
}

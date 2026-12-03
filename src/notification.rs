use crate::{Error, KudiConfig, KudiMessage, SmsSender, VoiceSender};

/// The KudiSMS client the channel sends with, holding the configured sender, caller and key.
///
/// Get the configured one with [`kudi_notification`](crate::kudi_notification), or build one
/// yourself with [`KudiNotification::new`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KudiNotification {
    pub sender_id: String,
    pub caller_id: String,
    pub api_key: String,
    pub gateway: String,
}

impl KudiNotification {
    /// Create a client with the given sender ID, API key and caller ID. Pass an empty string for
    /// the one of the sender ID and caller ID you don't use.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidConfig`] when the API key is empty, or when both the sender ID and
    /// the caller ID are.
    pub fn new(
        sender_id: impl Into<String>,
        api_key: impl Into<String>,
        caller_id: impl Into<String>,
    ) -> Result<Self, Error> {
        let client = Self {
            sender_id: sender_id.into(),
            caller_id: caller_id.into(),
            api_key: api_key.into(),
            gateway: String::new(),
        };

        if client.api_key.is_empty() {
            return Err(Error::missing_token());
        }

        if client.sender_id.is_empty() && client.caller_id.is_empty() {
            return Err(Error::missing_config());
        }

        Ok(client)
    }

    /// Create a client from the package configuration.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidConfig`] as [`KudiNotification::new`] does.
    pub fn from_config(config: &KudiConfig) -> Result<Self, Error> {
        Ok(Self::new(
            config.sender_id.clone(),
            config.api_key.clone(),
            config.caller_id.clone(),
        )?
        .gateway(config.gateway.clone()))
    }

    /// The KudiSMS gateway to send through. Left empty, KudiSMS picks its default.
    #[must_use]
    pub fn gateway(mut self, gateway: impl Into<String>) -> Self {
        self.gateway = gateway.into();
        self
    }

    /// An SMS sender, from `sender_id` or else the configured sender ID.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CouldNotSend`] when there is no sender ID.
    pub fn sms(&self, sender_id: Option<&str>, api_key: Option<&str>) -> Result<SmsSender, Error> {
        let sender_id =
            first([sender_id, Some(&self.sender_id)]).ok_or_else(Error::missing_from)?;
        let api_key = first([api_key, Some(&self.api_key)]).unwrap_or_default();

        Ok(SmsSender::new(sender_id, api_key)?.gateway(&self.gateway))
    }

    /// A voice sender, from `caller_id`, else the configured caller ID, else the sender ID.
    ///
    /// # Errors
    ///
    /// Returns [`Error::CouldNotSend`] when there is no caller ID or sender ID.
    pub fn voice(
        &self,
        caller_id: Option<&str>,
        api_key: Option<&str>,
    ) -> Result<VoiceSender, Error> {
        let caller_id = first([caller_id, Some(&self.caller_id), Some(&self.sender_id)])
            .ok_or_else(Error::missing_from)?;
        let api_key = first([api_key, Some(&self.api_key)]).unwrap_or_default();

        Ok(VoiceSender::new(caller_id, api_key)?.gateway(&self.gateway))
    }

    /// Send a message to a phone number.
    ///
    /// Returns whether KudiSMS reported the message as sent.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when the message can't be sent.
    pub async fn send_message(
        &self,
        message: impl Into<KudiMessage>,
        to: &str,
    ) -> Result<bool, Error> {
        match message.into() {
            KudiMessage::Sms(message) => {
                let sender = self.sms(Some(&message.sender_id), None)?;
                let sender = if message.corporate {
                    sender.corporate()
                } else {
                    sender
                };

                sender.send(to, &message.message).await
            }
            KudiMessage::Voice(message) => {
                self.voice(Some(&message.caller_id), None)?
                    .send(to, &message.audio)
                    .await
            }
            KudiMessage::Tts(message) => {
                self.voice(Some(&message.caller_id), None)?
                    .tts(to, &message.message)
                    .await
            }
        }
    }
}

fn first<const N: usize>(values: [Option<&str>; N]) -> Option<&str> {
    values.into_iter().flatten().find(|value| !value.is_empty())
}

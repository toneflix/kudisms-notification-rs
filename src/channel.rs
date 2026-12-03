use laravel::notification;

use crate::{Error, KudiMessage};

/// The KudiSMS notification channel. Mark a notification method with `#[via(KudiSms)]`, and
/// implement `Receives<KudiSms>` on the notifiable to give its phone number.
#[derive(Debug, Clone, Copy)]
pub struct KudiSms;

#[notification::channel(name = "kudi_sms")]
impl KudiSms {
    async fn send(to: String, message: KudiMessage) -> laravel::Result<()> {
        crate::kudi_notification()?
            .send_message(message, &to)
            .await?;

        Ok(())
    }

    fn check(message: &KudiMessage) -> laravel::Result<()> {
        let empty = match message {
            KudiMessage::Sms(message) => message.message.is_empty(),
            KudiMessage::Voice(message) => message.audio.is_empty(),
            KudiMessage::Tts(message) => message.message.is_empty(),
        };

        if empty {
            return Err(Error::sms_sending("Cannot send Empty Message.").into());
        }

        Ok(())
    }
}

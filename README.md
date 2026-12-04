# KudiSMS Notifications for Laravel Rust

A [Laravel Rust](https://laravel.com/rust) notification channel for [KudiSMS](https://kudisms.net), with SMS, corporate SMS, voice and text to speech messages. It's the Rust port of [toneflix/kudisms-notification](https://github.com/toneflix/kudisms-notification), and it bundles the port of the [kudi-sms-php](https://github.com/toneflix/kudi-sms-php) client it uses.

## Requirements

- Rust 1.99 or newer
- `laravel-rust` 0.2

## Installation

```shell
cargo add kudisms-notification
```

Register the provider in `src/app.rs`:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(kudisms::KudiSmsServiceProvider);
    })
```

Then add your KudiSMS details to `.env`:

```dotenv
KUDISMS_GATEWAY= # optional
KUDISMS_API_KEY=ZYX # always required
KUDISMS_SENDER_ID=ABCD # always required for SMS
KUDISMS_CALLER_ID=ABCD # optional when the sender ID is set
KUDISMS_TEST_NUMBERS=23423423423,12312312312 # optional, numbers for your own tests
```

To set them in code instead, override the section in `with_config`:

```rust
.with_config(|config, _| {
    config.section_mut::<kudisms::KudiConfig>().sender_id = "TONEFLIX".into();
})
```

## Usage

Send through the `KudiSms` channel with a `#[via(KudiSms)]` method in your notification:

```rust
use kudisms::{KudiSms, KudiSmsMessage};
use laravel::notification;

pub struct AccountApproved;

#[notification]
impl AccountApproved {
    #[via(KudiSms)]
    fn kudi_sms(&self, user: &User) -> KudiSmsMessage {
        KudiSmsMessage::new(format!("Your {} account was approved!", user.service))
    }
}
```

The method may also return a `String`, which is sent as an SMS, a `KudiSmsVoiceMessage` for a voice call, or a `KudiSmsTtsMessage` for a text to speech call:

```rust
use kudisms::{KudiSmsTtsMessage, KudiSmsVoiceMessage};

KudiSmsVoiceMessage::new("https://download.samplelib.com/mp3/sample-3s.mp3");
KudiSmsTtsMessage::new(format!("Hello {}, how are you today?", user.name));
```

Tell the channel which number to send to or call by implementing `Receives<KudiSms>` on the notifiable. Return `None` to skip KudiSMS for that notifiable:

```rust
use kudisms::KudiSms;
use laravel::notification::Receives;

impl Receives<KudiSms> for User {
    fn route(&self) -> Option<String> {
        self.phone_number.clone()
    }
}
```

Then send or queue the notification as usual:

```rust
notification::to(&user).queue(AccountApproved).await?;
```

### Available message methods

| Message | Methods |
| --- | --- |
| `KudiSmsMessage` | `new(text)`, `message(text)`, `sender_id(id)`, `corporate()` |
| `KudiSmsVoiceMessage` | `new(url)`, `url(url)`, `caller_id(id)` |
| `KudiSmsTtsMessage` | `new(text)`, `message(text)`, `caller_id(id)` |

### Sending without a notification

`kudisms::kudi_notification()?` returns the configured client, the counterpart of the PHP `KudiNotification` facade. Its `sms` and `voice` methods return the bundled kudi-sms-php senders:

```rust
let kudi = kudisms::kudi_notification()?;

kudi.send_message(KudiSmsMessage::new("Hello!"), "2348030000000").await?;
kudi.sms(None, None)?.corporate().send_bulk(&["2348030000000", "2348040000000"], "Hello all!").await?;
kudi.sms(None, None)?.send_otp("2348030000000", "123456", "APPCODE", "TEMPLATECODE").await?;
kudi.voice(None, None)?.tts("2348030000000", "Hello!").await?;
```

You can also build the senders yourself with `SmsSender::new(sender_id, api_key)?` and `VoiceSender::new(caller_id, api_key)?`.

| PHP | Rust |
| --- | --- |
| `KudiSmsChannel::class` in `via()` | `#[via(KudiSms)]` |
| `toKudiSms($notifiable)` | the `#[via(KudiSms)]` method |
| `routeNotificationForKudiSms()` | `Receives<KudiSms>::route` |
| `KudiSmsMessage`, `KudiSmsVoiceMessage` | same names |
| `KudiSmsTTSMessage` | `KudiSmsTtsMessage` |
| `senderId()` / `callerId()` | `sender_id()` / `caller_id()` |
| `KudiNotification` facade | `kudisms::kudi_notification()?` |
| `SmsSender::sendBulk` / `sendOtp` | `send_bulk` / `send_otp`, `async` |
| `InvalidConfigException` | `Error::InvalidConfig` |
| `CouldNotSendNotification` | `Error::CouldNotSend` |
| `InitializationException` | `Error::Initialization` |
| `SmsSendingException` / `VoiceSendingException` | `Error::SmsSending` / `Error::VoiceSending` |

### Differences from the PHP package

- The notifiable gives its number with `Receives<KudiSms>`. The channel doesn't fall back to `routeNotificationForSms` or a `phone_number` or `phone` attribute, and a notifiable without a number is skipped instead of failing with `CouldNotSendNotification`.
- An empty message fails when the notification is sent or queued, before anything reaches KudiSMS.
- A failed send doesn't dispatch a `NotificationFailed` event. The error goes back to the code that sent the notification, or fails the queued job, which retries it.
- The request is a URL encoded form rather than multipart, and the credentials are no longer repeated in the query string.
- `KUDISMS_GATEWAY` reaches the client through the package config. The PHP client read it straight from the environment, and sent an empty gateway when it was unset. Here an unset gateway is left out.
- A KudiSMS server error is `Error::Http`, with the response.
- The senders don't read `.env` themselves. Pass the sender ID and API key, or use `kudi_notification()`.
- `KudiSmsVoiceMessage::url` and `KudiSmsTtsMessage::message` keep a caller ID set before them. The PHP methods cleared it.
- An SMS with its own sender ID is sent even when no default sender ID is configured.
- Messages aren't macroable.

## Testing

```shell
cargo test
```

The tests fake KudiSMS with `laravel::http::client::fake()`, so they don't need an API key or network access.

## License

MIT. See [LICENSE.md](LICENSE.md).

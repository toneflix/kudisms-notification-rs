use laravel::http::client;
use serde_json::Value;

use crate::Error;

const BASE_URL: &str = "https://my.kudisms.net/api/";

/// Error codes that KudiSMS uses for bad credentials or a bad sender.
const CONFIGURATION_ERRORS: [i64; 4] = [100, 101, 103, 105];

type Params = Vec<(&'static str, String)>;

/// Which kind of message a request sends, which decides the error it fails with.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Sms,
    Voice,
}

impl Kind {
    fn failed(self, message: &str) -> Error {
        match self {
            Self::Sms => Error::sms_sending(message),
            Self::Voice => Error::voice_sending(message),
        }
    }
}

/// The credentials every KudiSMS request carries.
#[derive(Debug, Clone)]
struct Credentials {
    sender_id: String,
    api_key: String,
    gateway: String,
}

impl Credentials {
    fn new(sender_id: String, api_key: String) -> Result<Self, Error> {
        if sender_id.is_empty() {
            return Err(Error::initialization("Sender ID is missing."));
        }

        if api_key.is_empty() {
            return Err(Error::initialization("No access token/Api key provided."));
        }

        Ok(Self {
            sender_id,
            api_key,
            gateway: String::new(),
        })
    }

    /// Build the form fields for a request, adding `message` unless `options` are given.
    fn params(
        &self,
        recipients: String,
        message: Option<&str>,
        options: Params,
        voice: bool,
    ) -> Result<Params, Error> {
        let mut params = vec![
            ("token", self.api_key.clone()),
            (
                if voice { "callerID" } else { "senderID" },
                self.sender_id.clone(),
            ),
            ("recipients", recipients),
        ];

        if !self.gateway.is_empty() {
            params.push(("gateway", self.gateway.clone()));
        }

        if !options.is_empty() {
            params.extend(options);

            return Ok(params);
        }

        match message {
            Some(message) if !message.is_empty() => {
                params.push(("message", message.to_owned()));

                Ok(params)
            }
            _ => Err(Error::sms_sending("Cannot send Empty Message.")),
        }
    }
}

/// Sends SMS and OTP messages through KudiSMS, the port of kudi-sms-php's `SmsSender`.
#[derive(Debug, Clone)]
pub struct SmsSender {
    credentials: Credentials,
    endpoint: &'static str,
}

impl SmsSender {
    /// Create a sender for the given sender ID and API key.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Initialization`] when either value is empty.
    pub fn new(sender_id: impl Into<String>, api_key: impl Into<String>) -> Result<Self, Error> {
        Ok(Self {
            credentials: Credentials::new(sender_id.into(), api_key.into())?,
            endpoint: "sms",
        })
    }

    /// The KudiSMS gateway to send through. Left empty, KudiSMS picks its default.
    #[must_use]
    pub fn gateway(mut self, gateway: impl Into<String>) -> Self {
        self.credentials.gateway = gateway.into();
        self
    }

    /// Send through the corporate endpoint.
    #[must_use]
    pub fn corporate(mut self) -> Self {
        self.endpoint = "corporate";
        self
    }

    /// Send an SMS to a single recipient.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when KudiSMS refuses the message.
    pub async fn send(&self, recipient: &str, message: &str) -> Result<bool, Error> {
        self.send_bulk(&[recipient], message).await
    }

    /// Send an SMS to several recipients.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when KudiSMS refuses the message.
    pub async fn send_bulk(
        &self,
        recipients: &[impl AsRef<str>],
        message: &str,
    ) -> Result<bool, Error> {
        let recipients = join(recipients);
        let params = self
            .credentials
            .params(recipients, Some(message), Vec::new(), false)?;

        post(self.endpoint, params, Kind::Sms).await
    }

    /// Send an OTP from one of your KudiSMS app templates.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when KudiSMS refuses the OTP.
    pub async fn send_otp(
        &self,
        recipient: &str,
        otp: &str,
        app_name_code: &str,
        template_code: &str,
    ) -> Result<bool, Error> {
        let params = self.credentials.params(
            recipient.to_owned(),
            None,
            vec![
                ("otp", otp.to_owned()),
                ("appnamecode", app_name_code.to_owned()),
                ("templatecode", template_code.to_owned()),
            ],
            false,
        )?;

        post("otp", params, Kind::Sms).await
    }
}

/// Places voice and text to speech calls through KudiSMS, the port of kudi-sms-php's
/// `VoiceSender`.
#[derive(Debug, Clone)]
pub struct VoiceSender {
    credentials: Credentials,
}

impl VoiceSender {
    /// Create a sender for the given caller ID and API key.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Initialization`] when either value is empty.
    pub fn new(caller_id: impl Into<String>, api_key: impl Into<String>) -> Result<Self, Error> {
        Ok(Self {
            credentials: Credentials::new(caller_id.into(), api_key.into())?,
        })
    }

    /// The KudiSMS gateway to send through. Left empty, KudiSMS picks its default.
    #[must_use]
    pub fn gateway(mut self, gateway: impl Into<String>) -> Self {
        self.credentials.gateway = gateway.into();
        self
    }

    /// Call a number and play the audio file at `url`.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when KudiSMS refuses the call.
    pub async fn send(&self, to: &str, url: &str) -> Result<bool, Error> {
        let params =
            self.credentials
                .params(to.to_owned(), None, vec![("audio", url.to_owned())], true)?;

        post("voice", params, Kind::Voice).await
    }

    /// Call a number and read `message` out.
    ///
    /// # Errors
    ///
    /// Returns an [`Error`] when KudiSMS refuses the call.
    pub async fn tts(&self, to: &str, message: &str) -> Result<bool, Error> {
        let params = self
            .credentials
            .params(to.to_owned(), Some(message), Vec::new(), true)?;

        post("texttospeech", params, Kind::Voice).await
    }
}

fn join(recipients: &[impl AsRef<str>]) -> String {
    recipients
        .iter()
        .map(AsRef::as_ref)
        .collect::<Vec<_>>()
        .join(",")
}

fn int(value: Option<&Value>) -> Option<i64> {
    value.and_then(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()))
}

fn text<'a>(data: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .find_map(|key| data.get(*key).and_then(Value::as_str))
        .unwrap_or_default()
}

/// Post the form to an endpoint and read KudiSMS's answer, as kudi-sms-php does.
async fn post(endpoint: &str, params: Params, kind: Kind) -> Result<bool, Error> {
    let response = client::post(format!("{BASE_URL}{endpoint}"))
        .form(&params)
        .accept_json()
        .await?;

    if response.server_error() {
        return Err(response
            .ensure_successful()
            .map_or_else(Error::Http, |_| kind.failed("")));
    }

    let data = serde_json::from_str::<Value>(&response.text()).unwrap_or_default();

    if response.client_error() {
        let message = text(&data, &["msg", "message"]);

        if response.status().as_u16() == 401 {
            return Err(Error::initialization(message));
        }

        return Err(kind.failed(message));
    }

    match data.get("status").and_then(Value::as_str) {
        Some("error") => {
            let code = int(data.get("error_code")).unwrap_or_default();

            if CONFIGURATION_ERRORS.contains(&code) {
                return Err(Error::initialization(text(&data, &["msg"])));
            }

            Err(kind.failed(text(&data, &["msg", "message"])))
        }
        Some("success") => Ok(int(data.get("error_code")) == Some(0)),
        _ => Ok(false),
    }
}

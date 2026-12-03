use kudisms::{
    Error, KudiConfig, KudiMessage, KudiNotification, KudiSms, KudiSmsMessage,
    KudiSmsServiceProvider, KudiSmsTtsMessage, KudiSmsVoiceMessage, SmsSender, VoiceSender,
};
use laravel::foundation::ApplicationBuilder;
use laravel::http::client;
use laravel::notification;
use laravel::notification::Receives;
use laravel::testing::prelude::*;
use serde_json::json;

const PHONE: &str = "2348030000000";
const AUDIO: &str = "https://download.samplelib.com/mp3/sample-3s.mp3";

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("KUDISMS_API_KEY", "api-key"),
            ("KUDISMS_SENDER_ID", "TONEFLIX"),
            ("KUDISMS_CALLER_ID", ""),
            ("KUDISMS_GATEWAY", "2"),
            ("KUDISMS_TEST_NUMBERS", "2348030000000, 2348040000000"),
        ])
        .with_providers(|providers| {
            providers.add(KudiSmsServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

fn sent() -> serde_json::Value {
    json!({ "status": "success", "error_code": "000", "msg": "Sent" })
}

pub struct User {
    pub name: String,
    pub phone: Option<String>,
}

impl Receives<KudiSms> for User {
    fn route(&self) -> Option<String> {
        self.phone.clone()
    }
}

fn user() -> User {
    User {
        name: "John".into(),
        phone: Some(PHONE.into()),
    }
}

pub struct SendSms;

#[notification]
impl SendSms {
    #[via(KudiSms)]
    fn kudi_sms(&self, user: &User) -> KudiSmsMessage {
        KudiSmsMessage::new(format!("Hello {}!", user.name))
    }
}

pub struct SendCorpSms;

#[notification]
impl SendCorpSms {
    #[via(KudiSms)]
    fn kudi_sms(&self, _user: &User) -> KudiSmsMessage {
        KudiSmsMessage::default()
            .corporate()
            .sender_id("CORP")
            .message("Corporate hello")
    }
}

pub struct SendText;

#[notification]
impl SendText {
    #[via(KudiSms)]
    fn kudi_sms(&self, _user: &User) -> String {
        "Plain hello".into()
    }
}

pub struct SendCall;

#[notification]
impl SendCall {
    #[via(KudiSms)]
    fn kudi_sms(&self, _user: &User) -> KudiSmsVoiceMessage {
        KudiSmsVoiceMessage::new(AUDIO)
    }
}

pub struct SendTtsCall;

#[notification]
impl SendTtsCall {
    #[via(KudiSms)]
    fn kudi_sms(&self, _user: &User) -> KudiSmsTtsMessage {
        KudiSmsTtsMessage::new("Hello from KudiSMS").caller_id("CALLER")
    }
}

pub struct SendEmpty;

#[notification]
impl SendEmpty {
    #[via(KudiSms)]
    fn kudi_sms(&self, _user: &User) -> KudiSmsMessage {
        KudiSmsMessage::default()
    }
}

#[laravel::test(app = create)]
async fn the_provider_reads_the_environment(_app: Application) {
    let config = laravel::config().section::<KudiConfig>().clone();

    assert_eq!(config.api_key, "api-key");
    assert_eq!(config.sender_id, "TONEFLIX");
    assert_eq!(config.caller_id, "TONEFLIX");
    assert_eq!(config.gateway, "2");
    assert_eq!(config.test_numbers, ["2348030000000", "2348040000000"]);
    assert_eq!(
        kudisms::kudi_notification().unwrap(),
        KudiNotification {
            sender_id: "TONEFLIX".into(),
            caller_id: "TONEFLIX".into(),
            api_key: "api-key".into(),
            gateway: "2".into(),
        }
    );
}

#[laravel::test]
async fn a_missing_key_or_sender_is_an_invalid_config_error() {
    let app = configure().with_envs([("KUDISMS_API_KEY", "")]).create();

    app.scope(async || {
        let error = kudisms::kudi_notification().unwrap_err();

        assert!(matches!(error, Error::InvalidConfig(_)));
        assert_eq!(
            error.to_string(),
            "Missing config: The api_key is required to send a KudiSMS Notification."
        );
    })
    .await;

    let error = KudiNotification::new("", "api-key", "").unwrap_err();

    assert_eq!(
        error.to_string(),
        "Missing config: You must set either the caller_id or sender_id."
    );
}

#[laravel::test]
async fn an_sms_needs_a_sender_id() {
    let kudi = KudiNotification::new("", "api-key", "CALLER").unwrap();

    assert!(matches!(kudi.sms(None, None), Err(Error::CouldNotSend(_))));
    assert!(kudi.sms(Some("OTHER"), None).is_ok());
    assert!(kudi.voice(None, None).is_ok());
    assert_eq!(
        SmsSender::new("", "key").unwrap_err().to_string(),
        "Configuration Error: Sender ID is missing."
    );
    assert_eq!(
        VoiceSender::new("CALLER", "").unwrap_err().to_string(),
        "Configuration Error: No access token/Api key provided."
    );
}

#[laravel::test(app = create)]
async fn a_user_receives_an_sms(_app: Application) {
    let http = client::fake().with("my.kudisms.net/api/sms", sent());

    notification::to(&user()).send(SendSms).await.unwrap();

    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let data = request.data();

        request.url() == "https://my.kudisms.net/api/sms"
            && data["token"] == "api-key"
            && data["senderID"] == "TONEFLIX"
            && data["recipients"] == PHONE
            && data["gateway"] == "2"
            && data["message"] == "Hello John!"
    });
}

#[laravel::test(app = create)]
async fn a_user_receives_a_corporate_sms(_app: Application) {
    let http = client::fake().with("my.kudisms.net/api/corporate", sent());

    notification::to(&user()).send(SendCorpSms).await.unwrap();

    http.assert_sent(|request| {
        let data = request.data();

        data["senderID"] == "CORP" && data["message"] == "Corporate hello"
    });
}

#[laravel::test(app = create)]
async fn a_plain_string_is_sent_as_an_sms(_app: Application) {
    let http = client::fake().with("my.kudisms.net/api/sms", sent());

    notification::to(&user()).send(SendText).await.unwrap();

    http.assert_sent(|request| request.data()["message"] == "Plain hello");
}

#[laravel::test(app = create)]
async fn a_user_receives_a_voice_call(_app: Application) {
    let http = client::fake().with("my.kudisms.net/api/voice", sent());

    notification::to(&user()).send(SendCall).await.unwrap();

    http.assert_sent(|request| {
        let data = request.data();

        data["callerID"] == "TONEFLIX" && data["audio"] == AUDIO && data.get("message").is_none()
    });
}

#[laravel::test(app = create)]
async fn a_user_receives_a_text_to_speech_call(_app: Application) {
    let http = client::fake().with("my.kudisms.net/api/texttospeech", sent());

    notification::to(&user()).send(SendTtsCall).await.unwrap();

    http.assert_sent(|request| {
        let data = request.data();

        data["callerID"] == "CALLER" && data["message"] == "Hello from KudiSMS"
    });
}

#[laravel::test(app = create)]
async fn a_user_without_a_phone_is_skipped(_app: Application) {
    let http = client::fake();
    let user = User {
        name: "Jane".into(),
        phone: None,
    };

    notification::to(&user).send(SendSms).await.unwrap();

    http.assert_nothing_sent();
}

#[laravel::test(app = create)]
async fn an_empty_message_fails_before_sending(_app: Application) {
    let http = client::fake();

    let error = notification::to(&user()).send(SendEmpty).await.unwrap_err();

    assert!(
        error
            .to_string()
            .contains("Unable to send sms: Cannot send Empty Message.")
    );
    http.assert_nothing_sent();
}

#[laravel::test(app = create)]
async fn the_notification_fake_records_the_message(_app: Application) {
    let notifications = notification::fake();

    notification::to(&user()).send(SendCorpSms).await.unwrap();

    notifications.assert_sent_to_where::<SendCorpSms>(&user(), |sent| {
        sent.message::<KudiSms>().is_some_and(|message| {
            matches!(message, KudiMessage::Sms(sms) if sms.corporate && sms.sender_id == "CORP")
        })
    });
}

#[laravel::test(app = create)]
async fn the_client_sends_bulk_sms_and_otps(_app: Application) {
    let http = client::fake()
        .with("my.kudisms.net/api/sms", sent())
        .with("my.kudisms.net/api/otp", sent());
    let sms = kudisms::kudi_notification()
        .unwrap()
        .sms(None, None)
        .unwrap();

    assert!(
        sms.send_bulk(&[PHONE, "2348040000000"], "Hi all")
            .await
            .unwrap()
    );
    assert!(
        sms.send_otp(PHONE, "123456", "TonEfLiX", "1111")
            .await
            .unwrap()
    );

    http.assert_sent(|request| request.data()["recipients"] == format!("{PHONE},2348040000000"));
    http.assert_sent(|request| {
        let data = request.data();

        request.url().ends_with("/otp")
            && data["otp"] == "123456"
            && data["appnamecode"] == "TonEfLiX"
            && data["templatecode"] == "1111"
            && data.get("message").is_none()
    });
}

#[laravel::test(app = create)]
async fn an_unknown_answer_is_not_sent(_app: Application) {
    let _http = client::fake().with("my.kudisms.net/api/sms", json!({ "status": "queued" }));
    let sms = kudisms::kudi_notification()
        .unwrap()
        .sms(None, None)
        .unwrap();

    assert!(!sms.send(PHONE, "Hi").await.unwrap());
}

#[laravel::test(app = create)]
async fn kudisms_errors_become_package_errors(_app: Application) {
    let _http = client::fake()
        .with(
            "my.kudisms.net/api/sms",
            json!({ "status": "error", "error_code": "101", "msg": "Invalid token" }),
        )
        .with(
            "my.kudisms.net/api/corporate",
            json!({ "status": "error", "error_code": 109, "msg": "The sender ID does not exist." }),
        )
        .with(
            "my.kudisms.net/api/otp",
            client::response()
                .status(401)
                .json(json!({ "message": "Unauthenticated" })),
        )
        .with(
            "my.kudisms.net/api/voice",
            client::response()
                .status(422)
                .json(json!({ "msg": "No voice access" })),
        )
        .with(
            "my.kudisms.net/api/texttospeech",
            client::response().status(500),
        );
    let kudi = kudisms::kudi_notification().unwrap();
    let sms = kudi.sms(None, None).unwrap();
    let voice = kudi.voice(None, None).unwrap();

    let invalid = sms.send(PHONE, "Hi").await.unwrap_err();
    let refused = sms.clone().corporate().send(PHONE, "Hi").await.unwrap_err();
    let unauthorized = sms.send_otp(PHONE, "1", "a", "b").await.unwrap_err();
    let no_access = voice.send(PHONE, AUDIO).await.unwrap_err();
    let server = voice.tts(PHONE, "Hi").await.unwrap_err();

    assert!(matches!(invalid, Error::Initialization(_)));
    assert_eq!(invalid.to_string(), "Configuration Error: Invalid token");
    assert!(matches!(refused, Error::SmsSending(_)));
    assert_eq!(
        refused.to_string(),
        "Unable to send sms: The sender ID does not exist."
    );
    assert_eq!(
        unauthorized.to_string(),
        "Configuration Error: Unauthenticated"
    );
    assert!(matches!(no_access, Error::VoiceSending(_)));
    assert_eq!(
        no_access.to_string(),
        "Unable to send voice message: No voice access"
    );
    assert!(matches!(server, Error::Http(_)));
}

#[test]
fn a_message_survives_the_queue() {
    let message = KudiMessage::from(KudiSmsVoiceMessage::new(AUDIO).caller_id("CALLER"));
    let stored = serde_json::to_string(&message).unwrap();

    assert_eq!(
        serde_json::from_str::<KudiMessage>(&stored).unwrap(),
        message
    );
}

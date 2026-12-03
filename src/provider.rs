use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// The package configuration, read from the `KUDISMS_*` environment variables.
///
/// Override it in your application's `with_config` callback:
///
/// ```ignore
/// config.section_mut::<kudisms::KudiConfig>().sender_id = "TONEFLIX".into();
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KudiConfig {
    /// `KUDISMS_GATEWAY`. Left empty, KudiSMS picks its default.
    pub gateway: String,
    /// `KUDISMS_API_KEY`, always required.
    pub api_key: String,
    /// `KUDISMS_SENDER_ID`, required for SMS.
    pub sender_id: String,
    /// `KUDISMS_CALLER_ID`, which falls back to the sender ID.
    pub caller_id: String,
    /// `KUDISMS_TEST_NUMBERS`, a comma separated list of numbers for your own tests.
    pub test_numbers: Vec<String>,
}

/// Registers [`KudiConfig`].
pub struct KudiSmsServiceProvider;

impl ServiceProvider for KudiSmsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let sender_id: String = env.get("KUDISMS_SENDER_ID").unwrap_or_default();
        let caller_id = env
            .get("KUDISMS_CALLER_ID")
            .filter(|caller_id: &String| !caller_id.is_empty())
            .unwrap_or_else(|| sender_id.clone());
        let test_numbers: String = env.get("KUDISMS_TEST_NUMBERS").unwrap_or_default();

        config.set(KudiConfig {
            gateway: env.get("KUDISMS_GATEWAY").unwrap_or_default(),
            api_key: env.get("KUDISMS_API_KEY").unwrap_or_default(),
            sender_id,
            caller_id,
            test_numbers: test_numbers
                .split(',')
                .map(str::trim)
                .filter(|number| !number.is_empty())
                .map(str::to_owned)
                .collect(),
        });
    }
}

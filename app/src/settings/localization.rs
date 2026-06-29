use settings::macros::define_settings_group;
use settings::{RespectUserSyncSetting, SupportedPlatforms, SyncToCloud};

pub const SYSTEM_LOCALE_PREFERENCE: &str = "system";

define_settings_group!(LocalizationSettings, settings: [
    locale_preference: LocalePreference {
        type: String,
        default: SYSTEM_LOCALE_PREFERENCE.to_string(),
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Globally(RespectUserSyncSetting::Yes),
        private: false,
        storage_key: "LocalePreference",
        toml_path: "appearance.localization.locale",
        description: "The language used by Foundry. Use `system` to follow the operating system locale.",
    },
]);

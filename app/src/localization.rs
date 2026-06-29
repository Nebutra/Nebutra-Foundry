use foundry_i18n::{L10nProvider, LocaleId, MessageArgs, MessageKey};
use settings::Setting as _;
use warpui::{AppContext, Entity, ModelContext, SingletonEntity};

use crate::settings::{LocalizationSettings, SYSTEM_LOCALE_PREFERENCE};

pub(crate) struct L10nModel {
    provider: L10nProvider,
}

impl L10nModel {
    pub(crate) fn new(ctx: &mut ModelContext<Self>) -> Self {
        ctx.subscribe_to_model(&LocalizationSettings::handle(ctx), |me, _, ctx| {
            me.provider = provider_for_current_settings(ctx);
            ctx.emit(L10nEvent::LocaleChanged);
        });

        Self {
            provider: provider_for_current_settings(ctx),
        }
    }

    pub(crate) fn t(&self, key: MessageKey) -> String {
        self.provider.t(key)
    }

    pub(crate) fn t_args(&self, key: MessageKey, args: MessageArgs) -> String {
        self.provider.t_args(key, args)
    }
}

pub(crate) enum L10nEvent {
    LocaleChanged,
}

impl Entity for L10nModel {
    type Event = L10nEvent;
}

impl SingletonEntity for L10nModel {}

pub(crate) fn t(ctx: &AppContext, key: MessageKey) -> String {
    L10nModel::as_ref(ctx).t(key)
}

pub(crate) fn t_args(ctx: &AppContext, key: MessageKey, args: MessageArgs) -> String {
    L10nModel::as_ref(ctx).t_args(key, args)
}

fn provider_for_current_settings(ctx: &AppContext) -> L10nProvider {
    let preference = LocalizationSettings::as_ref(ctx).locale_preference.value();
    let locale = if preference == SYSTEM_LOCALE_PREFERENCE {
        system_locale()
    } else {
        LocaleId::parse(preference).unwrap_or_else(|error| {
            log::warn!("Invalid locale preference `{preference}`: {error}");
            en_us_locale()
        })
    };

    L10nProvider::new(locale).unwrap_or_else(|error| {
        log::warn!("Failed to initialize localization provider: {error}");
        L10nProvider::new(en_us_locale()).expect("en-US localization provider should initialize")
    })
}

fn system_locale() -> LocaleId {
    std::env::var("LANG")
        .ok()
        .and_then(|locale| normalize_posix_locale(&locale))
        .and_then(|locale| LocaleId::parse(locale).ok())
        .unwrap_or_else(en_us_locale)
}

fn normalize_posix_locale(locale: &str) -> Option<String> {
    let locale = locale.split('.').next().unwrap_or(locale);
    let locale = locale.split('@').next().unwrap_or(locale);
    if locale.is_empty() || locale == "C" || locale == "POSIX" {
        return None;
    }

    Some(locale.replace('_', "-"))
}

fn en_us_locale() -> LocaleId {
    LocaleId::parse("en-US").expect("valid en-US locale")
}

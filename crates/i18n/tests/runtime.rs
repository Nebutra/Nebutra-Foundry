use foundry_i18n::{args, Direction, L10nProvider, LocaleId, LocaleStatus, MessageKey};

#[test]
fn resolves_en_us_catalog_messages() {
    let l10n = L10nProvider::new(LocaleId::parse("en-US").unwrap()).unwrap();

    assert_eq!(l10n.t(MessageKey::BrandProductShortName), "Foundry");
    assert_eq!(
        l10n.t(MessageKey::SettingsAboutTitle),
        "About Nebutra Foundry"
    );
    assert_eq!(
        l10n.t(MessageKey::CloudHandoffOpenFailedText),
        "Couldn't open a cloud pane for handoff. Try again, or restart Foundry if this keeps happening."
    );
}

#[test]
fn applies_selected_locale_then_en_us_fallback() {
    let l10n = L10nProvider::new(LocaleId::parse("zh-CN").unwrap()).unwrap();

    assert_eq!(l10n.t(MessageKey::BrandProductShortName), "Foundry");
    assert_eq!(l10n.t(MessageKey::SettingsLocaleLabel), "语言");
    assert_eq!(
        l10n.t(MessageKey::SettingsLocaleSystemDefault),
        "Use system language"
    );
    assert_eq!(l10n.t(MessageKey::PaywallOutOfCreditsTitle), "额度已用完");
    assert_eq!(
        l10n.t(MessageKey::PluginUpdateSuccessText),
        "Foundry 插件已更新。请重启会话以启用。"
    );
}

#[test]
fn formats_arguments_with_fluent_placeholders() {
    let l10n = L10nProvider::new(LocaleId::parse("en-US").unwrap()).unwrap();
    let count = 7;

    assert_eq!(
        l10n.t_args(MessageKey::AgentRunCount, args![count]),
        "7 agent runs"
    );
}

#[test]
fn exposes_registry_metadata_for_global_launch_locales() {
    let registry = foundry_i18n::LocaleRegistry::load_embedded().unwrap();
    let zh_cn = registry.locale(&LocaleId::parse("zh-CN").unwrap()).unwrap();
    let ar_sa = registry.locale(&LocaleId::parse("ar-SA").unwrap()).unwrap();

    assert_eq!(zh_cn.status, LocaleStatus::Production);
    assert_eq!(zh_cn.direction, Direction::Ltr);
    assert_eq!(ar_sa.status, LocaleStatus::Beta);
    assert_eq!(ar_sa.direction, Direction::Rtl);
    assert!(registry.production_locales().count() >= 12);
    assert!(registry.all().count() >= 23);
}

#[test]
fn pseudo_locale_expands_and_marks_strings() {
    let l10n = L10nProvider::new(LocaleId::parse("en-XA").unwrap()).unwrap();
    let localized = l10n.t(MessageKey::SettingsAboutTitle);

    assert!(localized.starts_with('⟦'));
    assert!(localized.ends_with('⟧'));
    assert!(localized.len() > "About Nebutra Foundry".len());
}

#[test]
fn missing_key_is_visible_in_development() {
    let l10n = L10nProvider::for_development(LocaleId::parse("en-US").unwrap()).unwrap();

    assert_eq!(
        l10n.t(MessageKey::ExperimentalMissingSentinel),
        "⟦missing:experimental-missing-sentinel⟧"
    );
}

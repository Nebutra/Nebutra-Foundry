use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::fmt;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use regex::Regex;
use serde::Deserialize;
use thiserror::Error;
use unic_langid::LanguageIdentifier;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocaleId(String);

impl LocaleId {
    pub fn parse(locale: impl AsRef<str>) -> Result<Self, I18nError> {
        let locale = locale.as_ref().trim();
        if locale.is_empty() {
            return Err(I18nError::InvalidLocale(locale.to_owned()));
        }
        locale
            .parse::<LanguageIdentifier>()
            .map_err(|_| I18nError::InvalidLocale(locale.to_owned()))?;
        Ok(Self(locale.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn regional_parent(&self) -> Option<Self> {
        let (language, _) = self.0.split_once('-')?;
        LocaleId::parse(language).ok()
    }

    fn is_expansion_pseudo(&self) -> bool {
        self.0 == "en-XA"
    }

    fn is_rtl_pseudo(&self) -> bool {
        self.0 == "ar-XB"
    }
}

impl fmt::Display for LocaleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Ltr,
    Rtl,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum LocaleStatus {
    Production,
    Beta,
    Preview,
    Hidden,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LocaleMetadata {
    pub locale: LocaleIdSerde,
    pub display_name: String,
    pub native_name: String,
    pub status: LocaleStatus,
    pub market_tier: u8,
    pub direction: Direction,
    pub fallback_chain: Vec<LocaleIdSerde>,
    pub font_stack: Vec<String>,
    pub coverage_required: f32,
}

#[derive(Clone, Debug, Deserialize)]
struct LocaleRegistryFile {
    locales: Vec<LocaleMetadata>,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LocaleIdSerde(pub LocaleId);

impl<'de> Deserialize<'de> for LocaleIdSerde {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        LocaleId::parse(&value)
            .map(Self)
            .map_err(|error| serde::de::Error::custom(error.to_string()))
    }
}

impl LocaleMetadata {
    pub fn locale_id(&self) -> &LocaleId {
        &self.locale.0
    }

    pub fn fallback_chain(&self) -> impl Iterator<Item = &LocaleId> {
        self.fallback_chain.iter().map(|locale| &locale.0)
    }
}

#[derive(Clone, Debug)]
pub struct LocaleRegistry {
    locales: Vec<LocaleMetadata>,
}

impl LocaleRegistry {
    pub fn load_embedded() -> Result<Self, I18nError> {
        let file: LocaleRegistryFile = serde_yaml::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../resources/i18n/locales.yml"
        )))?;
        Ok(Self {
            locales: file.locales,
        })
    }

    pub fn locale(&self, locale: &LocaleId) -> Option<&LocaleMetadata> {
        self.locales
            .iter()
            .find(|metadata| metadata.locale_id() == locale)
    }

    pub fn all(&self) -> impl Iterator<Item = &LocaleMetadata> {
        self.locales.iter()
    }

    pub fn production_locales(&self) -> impl Iterator<Item = &LocaleMetadata> {
        self.locales
            .iter()
            .filter(|locale| locale.status == LocaleStatus::Production)
    }

    fn fallback_chain_for(&self, selected: &LocaleId) -> Vec<LocaleId> {
        let mut chain = Vec::new();
        chain.push(selected.clone());
        if let Some(metadata) = self.locale(selected) {
            for locale in metadata.fallback_chain() {
                if !chain.contains(locale) {
                    chain.push(locale.clone());
                }
            }
        }
        if let Some(parent) = selected.regional_parent() {
            if !chain.contains(&parent) {
                chain.push(parent);
            }
        }
        let en_us = LocaleId::parse("en-US").expect("valid en-US locale");
        if !chain.contains(&en_us) {
            chain.push(en_us);
        }
        chain
    }
}

pub struct L10nProvider {
    selected_locale: LocaleId,
    registry: LocaleRegistry,
    bundles: HashMap<String, FluentBundle<FluentResource>>,
    dev_missing_markers: bool,
}

impl L10nProvider {
    pub fn new(locale: LocaleId) -> Result<Self, I18nError> {
        Self::with_missing_markers(locale, false)
    }

    pub fn for_development(locale: LocaleId) -> Result<Self, I18nError> {
        Self::with_missing_markers(locale, true)
    }

    fn with_missing_markers(
        locale: LocaleId,
        dev_missing_markers: bool,
    ) -> Result<Self, I18nError> {
        let registry = LocaleRegistry::load_embedded()?;
        let mut bundles = HashMap::new();
        for catalog in EMBEDDED_CATALOGS {
            let langid = catalog
                .locale
                .parse::<LanguageIdentifier>()
                .map_err(|_| I18nError::InvalidLocale(catalog.locale.to_owned()))?;
            let bundle = bundles.entry(catalog.locale.to_owned()).or_insert_with(|| {
                let mut bundle = FluentBundle::new(vec![langid]);
                bundle.set_use_isolating(false);
                bundle
            });
            let resource =
                FluentResource::try_new(catalog.source.to_owned()).map_err(|(_, errors)| {
                    I18nError::FluentParse {
                        locale: catalog.locale.to_owned(),
                        file_name: catalog.file_name.to_owned(),
                        errors: errors.iter().map(ToString::to_string).collect(),
                    }
                })?;
            bundle
                .add_resource(resource)
                .map_err(|errors| I18nError::FluentAddResource {
                    locale: catalog.locale.to_owned(),
                    file_name: catalog.file_name.to_owned(),
                    errors: errors.iter().map(ToString::to_string).collect(),
                })?;
        }
        Ok(Self {
            selected_locale: locale,
            registry,
            bundles,
            dev_missing_markers,
        })
    }

    pub fn selected_locale(&self) -> &LocaleId {
        &self.selected_locale
    }

    pub fn t(&self, key: MessageKey) -> String {
        self.t_args(key, MessageArgs::default())
    }

    pub fn t_args(&self, key: MessageKey, args: MessageArgs) -> String {
        let Some(resolved) = self.resolve(key, Some(&args.0)) else {
            tracing::warn!(message_key = key.as_str(), "missing localized message");
            if self.dev_missing_markers {
                return format!("⟦missing:{}⟧", key.as_str());
            }
            return key.as_str().to_owned();
        };

        if self.selected_locale.is_expansion_pseudo() {
            expand_pseudo(&resolved)
        } else if self.selected_locale.is_rtl_pseudo() {
            rtl_pseudo(&resolved)
        } else {
            resolved
        }
    }

    pub fn rich(&self, key: MessageKey, args: MessageArgs) -> LocalizedString {
        LocalizedString(self.t_args(key, args))
    }

    fn resolve(&self, key: MessageKey, args: Option<&FluentArgs<'_>>) -> Option<String> {
        for locale in self.registry.fallback_chain_for(&self.selected_locale) {
            let Some(bundle) = self.bundles.get(locale.as_str()) else {
                continue;
            };
            let Some(message) = bundle.get_message(key.as_str()) else {
                continue;
            };
            let Some(pattern) = message.value() else {
                continue;
            };
            let mut errors = Vec::new();
            let formatted = bundle.format_pattern(pattern, args, &mut errors);
            if errors.is_empty() {
                return Some(formatted.into_owned());
            }
            tracing::warn!(
                message_key = key.as_str(),
                locale = locale.as_str(),
                ?errors,
                "failed to format localized message"
            );
        }
        None
    }
}

#[derive(Debug, Default)]
pub struct MessageArgs(FluentArgs<'static>);

impl MessageArgs {
    pub fn new() -> Self {
        Self(FluentArgs::new())
    }

    pub fn set_number(mut self, name: &'static str, value: impl Into<f64>) -> Self {
        self.0.set(name, FluentValue::from(value.into()));
        self
    }

    pub fn set_string(mut self, name: &'static str, value: impl Into<Cow<'static, str>>) -> Self {
        self.0.set(name, FluentValue::from(value.into()));
        self
    }
}

#[macro_export]
macro_rules! args {
    () => {
        $crate::MessageArgs::new()
    };
    ($name:ident) => {
        $crate::MessageArgs::new().set_number(stringify!($name), $name)
    };
    ($name:ident = $value:expr) => {
        $crate::MessageArgs::new().set_number(stringify!($name), $value)
    };
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LocalizedString(pub String);

impl fmt::Display for LocalizedString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct EmbeddedCatalog {
    locale: &'static str,
    file_name: &'static str,
    source: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/generated.rs"));

#[derive(Debug, Error)]
pub enum I18nError {
    #[error("invalid locale `{0}`")]
    InvalidLocale(String),
    #[error("failed to parse locale registry: {0}")]
    Registry(#[from] serde_yaml::Error),
    #[error("failed to parse Fluent catalog {locale}/{file_name}: {errors:?}")]
    FluentParse {
        locale: String,
        file_name: String,
        errors: Vec<String>,
    },
    #[error("failed to add Fluent catalog {locale}/{file_name}: {errors:?}")]
    FluentAddResource {
        locale: String,
        file_name: String,
        errors: Vec<String>,
    },
}

pub mod governance {
    use super::*;

    #[derive(Debug)]
    pub struct GovernanceReport {
        pub production_locales: usize,
        pub total_locales: usize,
        pub failures: Vec<String>,
    }

    impl GovernanceReport {
        pub fn is_clean(&self) -> bool {
            self.failures.is_empty()
        }
    }

    pub fn check_embedded(strict: bool) -> Result<GovernanceReport, I18nError> {
        let registry = LocaleRegistry::load_embedded()?;
        let all_keys = MessageKey::ALL
            .iter()
            .map(|key| key.as_str())
            .collect::<BTreeSet<_>>();
        let en_us_placeholders = placeholders_by_key("en-US");
        let protected_terms = protected_terms();
        let metadata = metadata_keys();
        let mut failures = Vec::new();

        if !metadata.is_empty() {
            for key in &all_keys {
                if !metadata.contains(*key) {
                    failures.push(format!("missing metadata for `{key}`"));
                }
            }
        }

        let source_catalog_keys = catalog_keys_by_locale();
        for locale in registry.all() {
            let keys = source_catalog_keys
                .get(locale.locale_id().as_str())
                .cloned()
                .unwrap_or_default();
            let missing = all_keys.difference(&keys).copied().collect::<Vec<_>>();
            let coverage = if all_keys.is_empty() {
                1.0
            } else {
                (all_keys.len() - missing.len()) as f32 / all_keys.len() as f32
            };
            if strict && locale.status == LocaleStatus::Production && coverage < 0.95 {
                failures.push(format!(
                    "{} coverage {:.1}% below production threshold",
                    locale.locale_id(),
                    coverage * 100.0
                ));
            }
            if strict && coverage < locale.coverage_required {
                failures.push(format!(
                    "{} coverage {:.1}% below registry requirement {:.1}%",
                    locale.locale_id(),
                    coverage * 100.0,
                    locale.coverage_required * 100.0
                ));
            }

            for key in keys.intersection(&all_keys) {
                let placeholders = placeholders_for(locale.locale_id().as_str(), key);
                let baseline = en_us_placeholders.get(*key).cloned().unwrap_or_default();
                if placeholders != baseline {
                    failures.push(format!(
                        "{} `{}` placeholder mismatch: {:?} != {:?}",
                        locale.locale_id(),
                        key,
                        placeholders,
                        baseline
                    ));
                }

                if strict {
                    let baseline_value = message_value_for_locale("en-US", key);
                    let localized_value =
                        message_value_for_locale(locale.locale_id().as_str(), key);
                    for term in &protected_terms {
                        if baseline_value
                            .as_deref()
                            .is_some_and(|value| value.contains(term))
                            && localized_value
                                .as_deref()
                                .is_some_and(|value| !value.contains(term))
                        {
                            failures.push(format!(
                                "{} `{}` must preserve protected term `{}`",
                                locale.locale_id(),
                                key,
                                term
                            ));
                        }
                    }
                }
            }
        }

        if strict && registry.production_locales().count() < 12 {
            failures.push("expected at least 12 production locales".to_owned());
        }
        if strict && registry.all().count() < 23 {
            failures.push("expected at least 23 registered locales".to_owned());
        }

        Ok(GovernanceReport {
            production_locales: registry.production_locales().count(),
            total_locales: registry.all().count(),
            failures,
        })
    }

    fn catalog_keys_by_locale() -> HashMap<&'static str, BTreeSet<&'static str>> {
        let mut by_locale = HashMap::<_, BTreeSet<_>>::new();
        for catalog in EMBEDDED_CATALOGS {
            let keys = by_locale.entry(catalog.locale).or_default();
            for key in parse_message_ids(catalog.source) {
                keys.insert(key);
            }
        }
        by_locale
    }

    fn placeholders_by_key(locale: &'static str) -> HashMap<&'static str, BTreeSet<String>> {
        let mut by_key = HashMap::new();
        for catalog in EMBEDDED_CATALOGS
            .iter()
            .filter(|catalog| catalog.locale == locale)
        {
            for key in parse_message_ids(catalog.source) {
                by_key.insert(key, placeholders_for(locale, key));
            }
        }
        by_key
    }

    fn placeholders_for(locale: &str, key: &str) -> BTreeSet<String> {
        let regex = Regex::new(r"\{\s*\$([A-Za-z][A-Za-z0-9_-]*)").expect("valid regex");
        EMBEDDED_CATALOGS
            .iter()
            .filter(|catalog| catalog.locale == locale)
            .filter_map(|catalog| message_value(catalog.source, key))
            .flat_map(|value| {
                regex
                    .captures_iter(value)
                    .filter_map(|captures| {
                        captures.get(1).map(|capture| capture.as_str().to_owned())
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn parse_message_ids(source: &'static str) -> Vec<&'static str> {
        source
            .lines()
            .filter_map(|line| {
                let trimmed = line.trim();
                if trimmed.starts_with('#') || trimmed.is_empty() {
                    return None;
                }
                let (id, _) = trimmed.split_once('=')?;
                let id = id.trim();
                if id
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
                {
                    Some(id)
                } else {
                    None
                }
            })
            .collect()
    }

    fn message_value<'a>(source: &'a str, key: &str) -> Option<&'a str> {
        source.lines().find_map(|line| {
            let trimmed = line.trim();
            let (id, value) = trimmed.split_once('=')?;
            if id.trim() == key {
                Some(value.trim())
            } else {
                None
            }
        })
    }

    fn message_value_for_locale(locale: &str, key: &str) -> Option<String> {
        EMBEDDED_CATALOGS
            .iter()
            .filter(|catalog| catalog.locale == locale)
            .filter_map(|catalog| message_value(catalog.source, key))
            .map(ToOwned::to_owned)
            .next()
    }

    fn protected_terms() -> Vec<String> {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../resources/i18n/termbase.yml"
        ));
        let Ok(value) = serde_yaml::from_str::<serde_yaml::Value>(source) else {
            return Vec::new();
        };
        value
            .get("terms")
            .and_then(|terms| terms.as_sequence())
            .into_iter()
            .flatten()
            .filter(|term| {
                term.get("protected")
                    .and_then(|protected| protected.as_bool())
                    .unwrap_or(false)
            })
            .filter_map(|term| {
                term.get("term")
                    .and_then(|term| term.as_str())
                    .map(ToOwned::to_owned)
            })
            .collect()
    }

    fn metadata_keys() -> BTreeSet<String> {
        let source = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../resources/i18n/metadata.yml"
        ));
        let Ok(value) = serde_yaml::from_str::<serde_yaml::Value>(source) else {
            return BTreeSet::new();
        };
        value
            .get("messages")
            .and_then(|messages| messages.as_mapping())
            .map(|messages| {
                messages
                    .iter()
                    .filter_map(|(key, _)| key.as_str().map(ToOwned::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    }
}

fn expand_pseudo(input: &str) -> String {
    let expanded = input
        .chars()
        .map(|ch| match ch {
            'a' | 'A' => "aa",
            'e' | 'E' => "ee",
            'i' | 'I' => "ii",
            'o' | 'O' => "oo",
            'u' | 'U' => "uu",
            _ => "",
        })
        .zip(input.chars())
        .map(|(extra, ch)| format!("{ch}{extra}"))
        .collect::<String>();
    format!("⟦{expanded}⟧")
}

fn rtl_pseudo(input: &str) -> String {
    let reversed = input.chars().rev().collect::<String>();
    format!("\u{202B}{reversed}\u{202C}")
}

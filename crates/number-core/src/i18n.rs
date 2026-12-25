use std::collections::BTreeMap;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

use crate::error::{CoreError, CoreResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableLocale {
    pub code: String,
    pub display_name: String,
}

/// Thread-safe Fluent localization manager with automatic fallback to the default locale.
pub struct LocalizationManager {
    bundles: BTreeMap<String, FluentBundle<FluentResource>>,
    available: Vec<AvailableLocale>,
    default_locale: String,
    active_locale: String,
}

impl LocalizationManager {
    pub fn from_entries(entries: &[(&str, &str)], default_locale: &str) -> CoreResult<Self> {
        let mut bundles = BTreeMap::new();
        let mut available = Vec::new();

        for &(code, source) in entries {
            let lang_id: LanguageIdentifier = code
                .parse()
                .map_err(|_| CoreError::InvalidLanguageId(code.to_string()))?;

            let resource = FluentResource::try_new(source.to_string()).map_err(|(_, errs)| {
                let details = errs
                    .iter()
                    .map(|e| format!("{e:?}"))
                    .collect::<Vec<_>>()
                    .join("; ");
                CoreError::LocalizationParse {
                    locale: code.to_string(),
                    details,
                }
            })?;

            let mut bundle = FluentBundle::new_concurrent(vec![lang_id]);
            bundle.set_use_isolating(false);
            bundle.add_resource(resource).map_err(|errs| {
                let details = errs
                    .iter()
                    .map(|e| format!("{e:?}"))
                    .collect::<Vec<_>>()
                    .join("; ");
                CoreError::LocalizationParse {
                    locale: code.to_string(),
                    details,
                }
            })?;

            let display_name = format_from_bundle(&bundle, "language-name", None)
                .unwrap_or_else(|| code.to_string());

            available.push(AvailableLocale {
                code: code.to_string(),
                display_name,
            });
            bundles.insert(code.to_string(), bundle);
        }

        let resolved_default = resolve_locale_key(&bundles, default_locale)
            .ok_or_else(|| CoreError::LocaleNotFound(default_locale.to_string()))?;

        Ok(Self {
            bundles,
            available,
            active_locale: resolved_default.clone(),
            default_locale: resolved_default,
        })
    }

    pub fn available_locales(&self) -> &[AvailableLocale] {
        &self.available
    }

    pub fn active_locale(&self) -> &str {
        &self.active_locale
    }

    pub fn default_locale(&self) -> &str {
        &self.default_locale
    }

    pub fn set_locale_or_default(&mut self, code: &str) {
        if let Some(key) = resolve_locale_key(&self.bundles, code) {
            self.active_locale = key;
        } else {
            self.active_locale = self.default_locale.clone();
        }
    }

    /// Formats a localization key without arguments, falling back to default locale or the key itself.
    pub fn t(&self, key: &str) -> String {
        self.t_args(key, &[])
    }

    /// Formats a localization key with `(name, value)` arguments.
    pub fn t_args(&self, key: &str, args: &[(&str, FluentValue<'_>)]) -> String {
        let fluent_args = if args.is_empty() {
            None
        } else {
            let mut map = FluentArgs::new();
            for (k, v) in args {
                map.set(*k, v.clone());
            }
            Some(map)
        };

        if let Some(bundle) = self.bundles.get(&self.active_locale)
            && let Some(text) = format_from_bundle(bundle, key, fluent_args.as_ref())
        {
            return text;
        }
        if let Some(bundle) = self.bundles.get(&self.default_locale)
            && let Some(text) = format_from_bundle(bundle, key, fluent_args.as_ref())
        {
            return text;
        }
        key.to_string()
    }

    pub fn t_int(&self, key: &str, arg_name: &str, value: i64) -> String {
        self.t_args(key, &[(arg_name, FluentValue::from(value))])
    }
}

fn resolve_locale_key(
    bundles: &BTreeMap<String, FluentBundle<FluentResource>>,
    requested: &str,
) -> Option<String> {
    if bundles.contains_key(requested) {
        return Some(requested.to_string());
    }
    let lower = requested.trim().to_ascii_lowercase();
    for key in bundles.keys() {
        if key.to_ascii_lowercase() == lower {
            return Some(key.clone());
        }
    }
    if let Some((prefix, _)) = lower.split_once(['-', '_']) {
        for key in bundles.keys() {
            if key.to_ascii_lowercase() == prefix {
                return Some(key.clone());
            }
        }
    }
    None
}

fn format_from_bundle(
    bundle: &FluentBundle<FluentResource>,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let msg = bundle.get_message(key)?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let formatted = bundle.format_pattern(pattern, args, &mut errors);
    Some(formatted.into_owned())
}

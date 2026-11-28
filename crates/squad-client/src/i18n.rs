use std::fmt;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use sys_locale::get_locale;
use unic_langid::LanguageIdentifier;

const FTL_EN: &str = include_str!("../locales/en.ftl");
const FTL_RU: &str = include_str!("../locales/ru.ftl");
const FTL_UK: &str = include_str!("../locales/uk.ftl");
const FTL_TR: &str = include_str!("../locales/tr.ftl");
const FTL_PT_BR: &str = include_str!("../locales/pt-BR.ftl");
const FTL_KO: &str = include_str!("../locales/ko.ftl");
const FTL_ES_419: &str = include_str!("../locales/es-419.ftl");
const FTL_ZH_CN: &str = include_str!("../locales/zh-CN.ftl");
const FTL_PL: &str = include_str!("../locales/pl.ftl");
const FTL_KK: &str = include_str!("../locales/kk.ftl");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppLocale {
    En,
    Ru,
    Uk,
    Tr,
    PtBr,
    Ko,
    Es419,
    ZhCn,
    Pl,
    Kk,
}

impl AppLocale {
    pub const ALL: &'static [AppLocale] = &[
        AppLocale::En,
        AppLocale::Ru,
        AppLocale::Uk,
        AppLocale::Tr,
        AppLocale::PtBr,
        AppLocale::Ko,
        AppLocale::Es419,
        AppLocale::ZhCn,
        AppLocale::Pl,
        AppLocale::Kk,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
            Self::Uk => "uk",
            Self::Tr => "tr",
            Self::PtBr => "pt-BR",
            Self::Ko => "ko",
            Self::Es419 => "es-419",
            Self::ZhCn => "zh-CN",
            Self::Pl => "pl",
            Self::Kk => "kk",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Ru => "Русский",
            Self::Uk => "Українська",
            Self::Tr => "Türkçe",
            Self::PtBr => "Português (BR)",
            Self::Ko => "한국어",
            Self::Es419 => "Español (LATAM)",
            Self::ZhCn => "简体中文",
            Self::Pl => "Polski",
            Self::Kk => "Қазақша",
        }
    }

    pub fn ftl_source(self) -> &'static str {
        match self {
            Self::En => FTL_EN,
            Self::Ru => FTL_RU,
            Self::Uk => FTL_UK,
            Self::Tr => FTL_TR,
            Self::PtBr => FTL_PT_BR,
            Self::Ko => FTL_KO,
            Self::Es419 => FTL_ES_419,
            Self::ZhCn => FTL_ZH_CN,
            Self::Pl => FTL_PL,
            Self::Kk => FTL_KK,
        }
    }

    pub fn from_tag(tag: &str) -> Option<Self> {
        let base = tag.trim().split(['.', '@']).next().unwrap_or("");
        if base.is_empty() {
            return None;
        }
        let normalized = base.replace('_', "-").to_ascii_lowercase();
        match normalized.as_str() {
            "en" => Some(Self::En),
            s if s.starts_with("en-") => Some(Self::En),
            "ru" => Some(Self::Ru),
            s if s.starts_with("ru-") => Some(Self::Ru),
            "uk" => Some(Self::Uk),
            s if s.starts_with("uk-") => Some(Self::Uk),
            "tr" => Some(Self::Tr),
            s if s.starts_with("tr-") => Some(Self::Tr),
            "pt" => Some(Self::PtBr),
            s if s.starts_with("pt-") => Some(Self::PtBr),
            "ko" => Some(Self::Ko),
            s if s.starts_with("ko-") => Some(Self::Ko),
            "es" => Some(Self::Es419),
            s if s.starts_with("es-") => Some(Self::Es419),
            "zh" => Some(Self::ZhCn),
            s if s.starts_with("zh-") => Some(Self::ZhCn),
            "pl" => Some(Self::Pl),
            s if s.starts_with("pl-") => Some(Self::Pl),
            "kk" => Some(Self::Kk),
            s if s.starts_with("kk-") => Some(Self::Kk),
            _ => None,
        }
    }
}

impl fmt::Display for AppLocale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.native_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageOption {
    pub code: Option<String>,
    pub label: String,
}

impl fmt::Display for LanguageOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label)
    }
}

pub fn detect_system_locale() -> AppLocale {
    get_locale()
        .as_deref()
        .and_then(AppLocale::from_tag)
        .unwrap_or(AppLocale::En)
}

fn build_bundle(locale: AppLocale) -> FluentBundle<FluentResource> {
    let langid: LanguageIdentifier = locale
        .code()
        .parse()
        .unwrap_or_else(|_| "en".parse().expect("valid fallback langid"));
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    bundle.set_use_isolating(false);

    let resource = match FluentResource::try_new(locale.ftl_source().to_string()) {
        Ok(res) => res,
        Err((res, _errors)) => res,
    };
    let _ = bundle.add_resource(resource);
    bundle
}

fn format_in_bundle(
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

pub struct I18n {
    configured: Option<AppLocale>,
    active_locale: AppLocale,
    active_bundle: FluentBundle<FluentResource>,
    fallback_bundle: FluentBundle<FluentResource>,
}

impl I18n {
    pub fn new(configured_code: Option<&str>) -> Self {
        let configured = configured_code.and_then(AppLocale::from_tag);
        let active_locale = configured.unwrap_or_else(detect_system_locale);
        let fallback_bundle = build_bundle(AppLocale::En);
        let active_bundle = build_bundle(active_locale);

        Self {
            configured,
            active_locale,
            active_bundle,
            fallback_bundle,
        }
    }

    pub fn set_language(&mut self, configured_code: Option<&str>) {
        let configured = configured_code.and_then(AppLocale::from_tag);
        let active_locale = configured.unwrap_or_else(detect_system_locale);
        self.configured = configured;
        self.active_locale = active_locale;
        self.active_bundle = build_bundle(active_locale);
    }

    #[allow(dead_code)]
    pub fn active_locale(&self) -> AppLocale {
        self.active_locale
    }

    #[allow(dead_code)]
    pub fn configured_code(&self) -> Option<&'static str> {
        self.configured.map(AppLocale::code)
    }

    pub fn language_options(&self) -> Vec<LanguageOption> {
        let detected = detect_system_locale();
        let mut options = Vec::with_capacity(AppLocale::ALL.len() + 1);
        options.push(LanguageOption {
            code: None,
            label: format!(
                "{} ({})",
                self.t("settings-language-system"),
                detected.native_name()
            ),
        });
        for &locale in AppLocale::ALL {
            options.push(LanguageOption {
                code: Some(locale.code().to_string()),
                label: locale.native_name().to_string(),
            });
        }
        options
    }

    pub fn selected_language_option(&self) -> LanguageOption {
        match self.configured {
            None => {
                let detected = detect_system_locale();
                LanguageOption {
                    code: None,
                    label: format!(
                        "{} ({})",
                        self.t("settings-language-system"),
                        detected.native_name()
                    ),
                }
            }
            Some(locale) => LanguageOption {
                code: Some(locale.code().to_string()),
                label: locale.native_name().to_string(),
            },
        }
    }

    pub fn t(&self, key: &str) -> String {
        self.format_with_args(key, None)
    }

    pub fn tf(&self, key: &str, args: &[(&str, FluentValue<'_>)]) -> String {
        let mut fluent_args = FluentArgs::with_capacity(args.len());
        for (k, v) in args {
            fluent_args.set(*k, v.clone());
        }
        self.format_with_args(key, Some(&fluent_args))
    }

    pub fn t_count(&self, key: &str, count: usize) -> String {
        self.tf(key, &[("count", FluentValue::from(count))])
    }

    fn format_with_args(&self, key: &str, args: Option<&FluentArgs<'_>>) -> String {
        if let Some(text) = format_in_bundle(&self.active_bundle, key, args) {
            return text;
        }
        if self.active_locale != AppLocale::En {
            if let Some(text) = format_in_bundle(&self.fallback_bundle, key, args) {
                return text;
            }
        }
        key.to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn extract_message_keys(source: &str) -> HashSet<String> {
        let mut keys = HashSet::new();
        for line in source.lines() {
            if line.starts_with([' ', '\t', '#']) || line.trim().is_empty() {
                continue;
            }
            if let Some((lhs, _rhs)) = line.split_once('=') {
                let key = lhs.trim();
                if !key.is_empty() {
                    keys.insert(key.to_string());
                }
            }
        }
        keys
    }

    #[test]
    fn from_tag_recognizes_all_locales_and_variants() {
        for &locale in AppLocale::ALL {
            assert_eq!(
                AppLocale::from_tag(locale.code()),
                Some(locale),
                "exact tag failed for {}",
                locale.code()
            );
        }

        assert_eq!(AppLocale::from_tag("en-US"), Some(AppLocale::En));
        assert_eq!(AppLocale::from_tag("en_GB.UTF-8"), Some(AppLocale::En));
        assert_eq!(AppLocale::from_tag("ru_RU"), Some(AppLocale::Ru));
        assert_eq!(AppLocale::from_tag("uk-UA"), Some(AppLocale::Uk));
        assert_eq!(AppLocale::from_tag("tr-TR"), Some(AppLocale::Tr));
        assert_eq!(AppLocale::from_tag("pt"), Some(AppLocale::PtBr));
        assert_eq!(AppLocale::from_tag("pt-PT"), Some(AppLocale::PtBr));
        assert_eq!(AppLocale::from_tag("pt_BR"), Some(AppLocale::PtBr));
        assert_eq!(AppLocale::from_tag("ko-KR"), Some(AppLocale::Ko));
        assert_eq!(AppLocale::from_tag("es"), Some(AppLocale::Es419));
        assert_eq!(AppLocale::from_tag("es-MX"), Some(AppLocale::Es419));
        assert_eq!(AppLocale::from_tag("es_419"), Some(AppLocale::Es419));
        assert_eq!(AppLocale::from_tag("zh"), Some(AppLocale::ZhCn));
        assert_eq!(AppLocale::from_tag("zh-Hans-CN"), Some(AppLocale::ZhCn));
        assert_eq!(AppLocale::from_tag("zh_CN"), Some(AppLocale::ZhCn));
        assert_eq!(AppLocale::from_tag("pl-PL"), Some(AppLocale::Pl));
        assert_eq!(AppLocale::from_tag("kk-KZ"), Some(AppLocale::Kk));

        assert_eq!(AppLocale::from_tag("fr-FR"), None);
        assert_eq!(AppLocale::from_tag("de"), None);
        assert_eq!(AppLocale::from_tag(""), None);
    }

    #[test]
    fn all_locales_parse_and_have_identical_keys() {
        let en_res = FluentResource::try_new(AppLocale::En.ftl_source().to_string())
            .expect("en.ftl must parse with zero syntax errors");
        drop(en_res);
        let en_keys = extract_message_keys(AppLocale::En.ftl_source());
        assert!(!en_keys.is_empty(), "en.ftl must not be empty");

        for &locale in AppLocale::ALL {
            if locale == AppLocale::En {
                continue;
            }
            FluentResource::try_new(locale.ftl_source().to_string()).unwrap_or_else(
                |(_res, errs)| {
                    panic!(
                        "{}.ftl failed to parse with {} syntax errors: {:?}",
                        locale.code(),
                        errs.len(),
                        errs
                    )
                },
            );
            let locale_keys = extract_message_keys(locale.ftl_source());

            let missing: Vec<&String> = en_keys.difference(&locale_keys).collect();
            assert!(
                missing.is_empty(),
                "{}.ftl is missing keys present in en.ftl: {:?}",
                locale.code(),
                missing
            );

            let extra: Vec<&String> = locale_keys.difference(&en_keys).collect();
            assert!(
                extra.is_empty(),
                "{}.ftl has extra keys not in en.ftl: {:?}",
                locale.code(),
                extra
            );
        }
    }

    #[test]
    fn formats_variables_and_plurals() {
        let en = I18n::new(Some("en"));
        assert_eq!(en.active_locale(), AppLocale::En);
        assert_eq!(en.configured_code(), Some("en"));
        assert_eq!(en.t_count("chat-msg-count", 1), "1 msg");
        assert_eq!(en.t_count("chat-msg-count", 5), "5 msgs");
        assert_eq!(en.t_count("room-online-count", 4), "4 Online");
        assert_eq!(en.t_count("friends-online-count", 3), "3 online");

        let meta = en.tf(
            "lobby-lan-room-meta",
            &[
                ("host", FluentValue::from("Alex")),
                ("count", FluentValue::from(2usize)),
                ("max", FluentValue::from(8usize)),
                ("kind", FluentValue::from("Open")),
            ],
        );
        assert_eq!(meta, "Host: Alex  •  2/8 online  •  Open");
        assert!(!meta.contains('\u{2068}'));
        assert!(!meta.contains('\u{2069}'));

        let mut ru = I18n::new(Some("ru"));
        assert_eq!(ru.active_locale(), AppLocale::Ru);
        assert_eq!(ru.t_count("chat-msg-count", 1), "1 сообщ.");
        assert_eq!(ru.t_count("chat-msg-count", 5), "5 сообщ.");

        ru.set_language(Some("uk"));
        assert_eq!(ru.active_locale(), AppLocale::Uk);
        assert_eq!(ru.t_count("room-online-count", 2), "2 в мережі");
    }
}

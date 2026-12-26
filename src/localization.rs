//! Shared UI language selection and embedded translations. INI keys and diagnostic details
//! remain stable across languages; English is the source and fallback for unknown messages.
mod messages;

use std::cell::Cell;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum Language {
    #[default]
    System,
    English,
    German,
    Spanish,
    French,
    Italian,
    Polish,
    PortugueseBrazil,
    Russian,
    Ukrainian,
    Japanese,
    Korean,
    SimplifiedChinese,
    TraditionalChinese,
}

impl Language {
    pub const ALL: [Self; 14] = [
        Self::System,
        Self::English,
        Self::German,
        Self::Spanish,
        Self::French,
        Self::Italian,
        Self::Polish,
        Self::PortugueseBrazil,
        Self::Russian,
        Self::Ukrainian,
        Self::Japanese,
        Self::Korean,
        Self::SimplifiedChinese,
        Self::TraditionalChinese,
    ];

    #[cfg(test)]
    pub const TRANSLATED: [Self; 12] = [
        Self::German,
        Self::Spanish,
        Self::French,
        Self::Italian,
        Self::Polish,
        Self::PortugueseBrazil,
        Self::Russian,
        Self::Ukrainian,
        Self::Japanese,
        Self::Korean,
        Self::SimplifiedChinese,
        Self::TraditionalChinese,
    ];

    #[must_use]
    pub fn parse(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|language| language.as_ini_value().eq_ignore_ascii_case(value))
            .unwrap_or_default()
    }

    #[must_use]
    pub const fn as_ini_value(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::English => "en",
            Self::German => "de",
            Self::Spanish => "es",
            Self::French => "fr",
            Self::Italian => "it",
            Self::Polish => "pl",
            Self::PortugueseBrazil => "pt-BR",
            Self::Russian => "ru",
            Self::Ukrainian => "uk",
            Self::Japanese => "ja",
            Self::Korean => "ko",
            Self::SimplifiedChinese => "zh-Hans",
            Self::TraditionalChinese => "zh-Hant",
        }
    }

    #[must_use]
    pub fn native_name(self) -> &'static str {
        match self {
            Self::System => tr("System"),
            Self::English => "English",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::French => "Français",
            Self::Italian => "Italiano",
            Self::Polish => "Polski",
            Self::PortugueseBrazil => "Português (Brasil)",
            Self::Russian => "Русский",
            Self::Ukrainian => "Українська",
            Self::Japanese => "日本語",
            Self::Korean => "한국어",
            Self::SimplifiedChinese => "简体中文",
            Self::TraditionalChinese => "繁體中文",
        }
    }

    /// The first supported language in the OS's ordered UI preferences, then English.
    /// Simplified and Traditional Chinese are distinguished by script and region subtags.
    #[must_use]
    pub fn from_preferences(preferences: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        preferences
            .into_iter()
            .find_map(|tag| Self::from_tag(tag.as_ref()))
            .unwrap_or(Self::English)
    }

    fn from_tag(tag: &str) -> Option<Self> {
        let normalized = tag.replace('_', "-").to_ascii_lowercase();
        let parts: Vec<_> = normalized.split('-').collect();
        match *parts.first()? {
            "en" => Some(Self::English),
            "de" => Some(Self::German),
            "es" => Some(Self::Spanish),
            "fr" => Some(Self::French),
            "it" => Some(Self::Italian),
            "pl" => Some(Self::Polish),
            "pt" => Some(Self::PortugueseBrazil),
            "ru" => Some(Self::Russian),
            "uk" => Some(Self::Ukrainian),
            "ja" => Some(Self::Japanese),
            "ko" => Some(Self::Korean),
            "zh" => {
                if parts.contains(&"hant") {
                    Some(Self::TraditionalChinese)
                } else if parts.contains(&"hans") {
                    Some(Self::SimplifiedChinese)
                } else if parts.iter().any(|part| matches!(*part, "tw" | "hk" | "mo")) {
                    Some(Self::TraditionalChinese)
                } else {
                    Some(Self::SimplifiedChinese)
                }
            }
            _ => None,
        }
    }

    #[must_use]
    pub fn translate(self, source: &str) -> &str {
        messages::translate(self, source)
    }
}

#[cfg(test)]
#[must_use]
pub fn has_message(source: &str) -> bool {
    messages::has_source(source)
}

static SYSTEM: AtomicU8 = AtomicU8::new(Language::English as u8);
static SELECTED: AtomicU8 = AtomicU8::new(Language::System as u8);
thread_local! { static PREVIEW: Cell<Option<Language>> = const { Cell::new(None) }; }

fn decode(value: u8) -> Language {
    Language::ALL
        .get(usize::from(value))
        .copied()
        .unwrap_or_default()
}

/// Called outside native callbacks after querying the platform's UI preferences.
pub fn set_system_language(language: Language) {
    SYSTEM.store(
        if language == Language::System {
            Language::English
        } else {
            language
        } as u8,
        Ordering::Relaxed,
    );
}

/// Commits the language only after the settings change succeeds.
pub fn set_language(language: Language) {
    SELECTED.store(language as u8, Ordering::Relaxed);
}

#[must_use]
pub fn current_language() -> Language {
    let selected = PREVIEW
        .get()
        .unwrap_or_else(|| decode(SELECTED.load(Ordering::Relaxed)));
    if selected == Language::System {
        decode(SYSTEM.load(Ordering::Relaxed))
    } else {
        selected
    }
}

/// A modal Settings preview is local to its UI thread and is restored on every exit path.
pub struct PreviewLanguage {
    previous: Option<Language>,
    _thread: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl PreviewLanguage {
    #[must_use]
    pub fn new(language: Language) -> Self {
        Self {
            previous: PREVIEW.replace(Some(language)),
            _thread: std::marker::PhantomData,
        }
    }

    pub fn set(&self, language: Language) {
        PREVIEW.set(Some(language));
    }
}

impl Drop for PreviewLanguage {
    fn drop(&mut self) {
        PREVIEW.set(self.previous);
    }
}

#[must_use]
pub fn tr(source: &str) -> &str {
    current_language().translate(source)
}

/// Substitutes named placeholders once, without interpreting inserted window names or errors.
#[must_use]
pub fn message(source: &str, values: &[(&str, &str)]) -> String {
    interpolate(tr(source), values)
}

fn interpolate(mut template: &str, values: &[(&str, &str)]) -> String {
    let mut output = String::with_capacity(template.len());
    while let Some(start) = template.find('{') {
        output.push_str(&template[..start]);
        let remaining = &template[start + 1..];
        let Some(end) = remaining.find('}') else {
            output.push_str(&template[start..]);
            return output;
        };
        let name = &remaining[..end];
        if let Some((_, value)) = values.iter().find(|(key, _)| *key == name) {
            output.push_str(value);
        } else {
            output.push_str(&template[start..start + end + 2]);
        }
        template = &remaining[end + 1..];
    }
    output.push_str(template);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_ui_languages_match_language_and_script() {
        for (tag, expected) in [
            ("en-GB", Language::English),
            ("de-DE", Language::German),
            ("de-AT", Language::German),
            ("es-ES", Language::Spanish),
            ("es-MX", Language::Spanish),
            ("fr-FR", Language::French),
            ("fr-CA", Language::French),
            ("it-IT", Language::Italian),
            ("pl-PL", Language::Polish),
            ("pt", Language::PortugueseBrazil),
            ("pt-BR", Language::PortugueseBrazil),
            ("pt-PT", Language::PortugueseBrazil),
            ("ru-RU", Language::Russian),
            ("ru-UA", Language::Russian),
            ("RU_ru", Language::Russian),
            ("uk-UA", Language::Ukrainian),
            ("ja-JP", Language::Japanese),
            ("ko-KR", Language::Korean),
            ("zh", Language::SimplifiedChinese),
            ("zh-CN", Language::SimplifiedChinese),
            ("zh-SG", Language::SimplifiedChinese),
            ("zh-Hans", Language::SimplifiedChinese),
            ("zh-Hans-HK", Language::SimplifiedChinese),
            ("zh-Hant", Language::TraditionalChinese),
            ("zh-Hant-CN", Language::TraditionalChinese),
            ("zh-TW", Language::TraditionalChinese),
            ("zh-HK", Language::TraditionalChinese),
            ("zh-MO", Language::TraditionalChinese),
        ] {
            assert_eq!(Language::from_preferences([tag]), expected, "tag {tag}");
        }
        assert_eq!(
            Language::from_preferences(["sv-SE", "ru", "en"]),
            Language::Russian
        );
        assert_eq!(
            Language::from_preferences(["en-GB", "ru"]),
            Language::English
        );
        assert_eq!(Language::from_preferences(["sv-SE"]), Language::English);
        for (index, language) in Language::ALL.into_iter().enumerate() {
            assert_eq!(usize::from(language as u8), index);
            assert_eq!(decode(language as u8), language);
        }
    }

    #[test]
    fn preview_restores_previous_language_even_when_nested() {
        let initial = current_language();
        let outer = PreviewLanguage::new(Language::Russian);
        assert_eq!(tr("Settings"), "Настройки");
        {
            let _inner = PreviewLanguage::new(Language::SimplifiedChinese);
            assert_eq!(tr("Settings"), "设置");
        }
        assert_eq!(tr("Settings"), "Настройки");
        outer.set(Language::English);
        assert_eq!(tr("Settings"), "Settings");
        drop(outer);
        assert_eq!(current_language(), initial);
    }

    #[test]
    fn substitutions_preserve_user_content_and_unknown_messages() {
        assert_eq!(
            interpolate(
                "{app}: {error}",
                &[("app", "Notes {error}"), ("error", "ошибка")]
            ),
            "Notes {error}: ошибка"
        );
        assert_eq!(
            interpolate("{unknown} {unfinished", &[]),
            "{unknown} {unfinished"
        );
        assert_eq!(
            Language::Russian.translate("external diagnostic"),
            "external diagnostic"
        );
    }
}

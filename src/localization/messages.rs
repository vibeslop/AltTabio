//! Embedded message catalogs for all supported UI languages.
mod de;
mod es;
mod fr;
mod it;
mod ja;
mod ko;
mod pl;
mod pt_br;
mod ru;
mod uk;
mod zh_hans;
mod zh_hant;

use super::Language;

fn catalog(language: Language) -> Option<&'static [(&'static str, &'static str)]> {
    match language {
        Language::System | Language::English => None,
        Language::German => Some(de::ENTRIES),
        Language::Spanish => Some(es::ENTRIES),
        Language::French => Some(fr::ENTRIES),
        Language::Italian => Some(it::ENTRIES),
        Language::Polish => Some(pl::ENTRIES),
        Language::PortugueseBrazil => Some(pt_br::ENTRIES),
        Language::Russian => Some(ru::ENTRIES),
        Language::Ukrainian => Some(uk::ENTRIES),
        Language::Japanese => Some(ja::ENTRIES),
        Language::Korean => Some(ko::ENTRIES),
        Language::SimplifiedChinese => Some(zh_hans::ENTRIES),
        Language::TraditionalChinese => Some(zh_hant::ENTRIES),
    }
}

pub(super) fn translate(language: Language, source: &str) -> &str {
    let Some(entries) = catalog(language) else {
        return source;
    };
    entries
        .iter()
        .find_map(|&(key, value)| (key == source).then_some(value))
        .unwrap_or(source)
}

#[cfg(test)]
pub(super) fn has_source(source: &str) -> bool {
    ru::ENTRIES.iter().any(|&(key, _)| key == source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn placeholders(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(key, _)| key))
            .collect()
    }

    fn shortcut_suffix(text: &str) -> Option<&str> {
        text.split_once('\t').map(|(_, shortcut)| shortcut)
    }

    #[test]
    fn every_translation_is_complete_unique_and_preserves_placeholders() {
        let canonical: BTreeSet<&str> = ru::ENTRIES.iter().map(|&(en, _)| en).collect();
        assert_eq!(canonical.len(), ru::ENTRIES.len(), "duplicate Russian keys");

        for language in Language::TRANSLATED {
            let Some(entries) = catalog(language) else {
                panic!("missing catalog for {language:?}");
            };
            let mut sources = BTreeSet::new();
            for &(en, translated) in entries {
                assert_eq!(translate(language, en), translated);
                assert!(sources.insert(en), "duplicate source in {language:?}: {en}");
                assert!(
                    !translated.trim().is_empty(),
                    "missing {language:?} translation: {en}"
                );
                assert_eq!(
                    placeholders(en),
                    placeholders(translated),
                    "placeholders for {language:?}: {en}"
                );
                assert_eq!(
                    shortcut_suffix(en),
                    shortcut_suffix(translated),
                    "shortcut suffix for {language:?}: {en}"
                );
            }
            assert_eq!(
                sources, canonical,
                "catalog keys differ from canonical set for {language:?}"
            );
        }
    }
}

# Interface translations

AltTabio embeds UI translations in the portable library for English, German, Spanish, French,
Italian, Polish, Brazilian Portuguese, Russian, Ukrainian, Japanese, Korean, Simplified Chinese,
and Traditional Chinese.
`src/localization/messages.rs` dispatches to per-language catalogs in `src/localization/messages/`,
where each file pairs every English source message with its translation.
UI code calls `tr` for a label or `message` for a template with named placeholders.
Window titles, application names, file paths, INI keys, and technical error details are not
translated. New translations must retain the same placeholder names and keyboard shortcuts.

The `[General]` INI key `Language` accepts `System`, `en`, `de`, `es`, `fr`, `it`, `pl`,
`pt-BR`, `ru`, `uk`, `ja`, `ko`, `zh-Hans`, and `zh-Hant`.
Missing or unknown values select System. System examines the operating system's ordered
preferred UI languages and uses the first supported language, then English. Simplified Chinese
(`zh-Hans`, `zh-CN`, `zh-SG`, `zh`) and Traditional Chinese (`zh-Hant`, `zh-TW`, `zh-HK`,
`zh-MO`) are matched separately by script and region subtags, while all `pt` tags map to
`pt-BR`. Explicit language names in the picker always use their own language.

The Settings dialog previews the selected language. Saving commits it after the settings file
is written. Closing or cancelling restores the previous language.
Native menus and update status use the selected language
without restarting the application.

To add a language, extend `Language`, its storage tag, native name, and preference matching;
add its catalog module under `src/localization/messages/` and wire it in `messages.rs`; and
verify its native layouts.
Catalog tests check unique sources, matching key sets across all catalogs, nonempty translations,
matching placeholders, and preserved shortcut suffixes. Settings tests check coverage, INI round
trips, and English fallback. Windows tests exercise hidden native language previews and measure
translated labels and buttons at multiple DPIs.

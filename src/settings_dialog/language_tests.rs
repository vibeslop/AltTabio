//! Hidden native controls exercise the real preview, commit, cancellation, and string copies.
use super::page_tests::{dialog, pump, resize_client};
use super::*;
use alttabio::dialog_layout::{BASE_DPI, scale};
use alttabio::settings_form::SELECTOR_WIDTH;
use windows::Win32::UI::WindowsAndMessaging::{
    BM_CLICK, CB_SETCURSEL, GWL_STYLE, GetWindowLongPtrW, GetWindowTextW, SendMessageW, WS_VISIBLE,
};

fn visible_controls(state: &DialogState) -> Vec<Control> {
    state
        .controls
        .iter()
        .filter_map(|(control, window)| {
            // SAFETY: this hidden test dialog owns every queried child.
            let visible = unsafe { GetWindowLongPtrW(window, GWL_STYLE) }.cast_unsigned()
                & WS_VISIBLE.0 as usize
                != 0;
            visible.then_some(control)
        })
        .collect()
}

fn language_index(language: Language) -> usize {
    Language::ALL
        .iter()
        .position(|item| *item == language)
        .unwrap_or_default()
}

#[test]
fn language_preview_preserves_page_visibility_and_scroll_position() -> Result<()> {
    let dialog = dialog()?;
    let host = dialog.host()?;
    resize_client(&dialog, Size::new(640, 420))?;
    for category in Category::visible() {
        let mut state = host.state_mut()?;
        state.select_category(category)?;
        state.scroll_to(i32::MAX)?;
        let offset = state.pages.offset();
        let visible = visible_controls(&state);
        let combo = state.controls.get(Control::Selector(Selector::Language));
        for index in (0..Language::ALL.len()).rev() {
            // SAFETY: the hidden test combo contains every language entry in Language::ALL.
            unsafe { SendMessageW(combo, CB_SETCURSEL, Some(WPARAM(index)), None) };
            state.apply_selected_language()?;
            assert_eq!(
                state.pages.offset(),
                offset,
                "{category:?} scrolled on a language change"
            );
            assert_eq!(
                visible_controls(&state),
                visible,
                "{category:?} changed visible controls"
            );
            assert_eq!(
                unsafe {
                    // SAFETY: querying the fixture's own visibility does not affect the desktop.
                    GetWindowLongPtrW(dialog.window(), GWL_STYLE)
                }
                .cast_unsigned()
                    & WS_VISIBLE.0 as usize,
                0,
                "language preview revealed the hidden dialog"
            );
        }
    }
    dialog.destroy()?;
    Ok(())
}

fn window_text(window: HWND) -> String {
    let mut buffer = [0_u16; 512];
    // SAFETY: the test owns this hidden window; the buffer is writable for the native copy.
    let count = unsafe { GetWindowTextW(window, &mut buffer) };
    String::from_utf16_lossy(&buffer[..usize::try_from(count).unwrap_or_default()])
}

#[test]
fn language_preview_preserves_drafts_and_cancel_restores_the_ui_language() -> Result<()> {
    let original = alttabio::localization::current_language();
    let dialog = dialog()?;
    let window = dialog.window();
    let host = dialog.host()?;
    let checkbox = host
        .state_mut()?
        .controls
        .checkbox(SettingOption::Autostart);
    // SAFETY: only a hidden, test-owned checkbox is clicked; no autostart side effect is applied.
    unsafe {
        SendMessageW(checkbox, BM_CLICK, None, None);
    }
    for (language, expected) in [
        (Language::Russian, "Настройки AltTabio"),
        (Language::German, "AltTabio-Einstellungen"),
        (Language::Japanese, "AltTabio の設定"),
        (Language::SimplifiedChinese, "AltTabio 设置"),
        (Language::TraditionalChinese, "AltTabio 設定"),
        (Language::System, "AltTabio Settings"),
    ] {
        let index = language_index(language);
        let combo = host
            .state_mut()?
            .controls
            .get(Control::Selector(Selector::Language));
        // SAFETY: this live hidden combo contains all Language::ALL entries and accepts a scalar index.
        unsafe {
            SendMessageW(combo, CB_SETCURSEL, Some(WPARAM(index)), None);
        }
        host.state_mut()?.queue_selector_preview(Selector::Language);
        pump(window);
        assert_eq!(window_text(window), expected);
        assert!(is_checked(checkbox));
        assert!(host.state_mut()?.current_settings().general.autostart);
        assert_eq!(
            host.state_mut()?.settings.general.language,
            Language::System
        );
        host.state_mut()?.select_category(Category::Appearance)?;
        host.state_mut()?.select_category(Category::General)?;
    }
    host.state_mut()?.cancel();
    assert!(!host.state_mut()?.accepted);
    dialog.destroy()?;
    assert_eq!(alttabio::localization::current_language(), original);
    Ok(())
}

fn assert_language_fits_layout(
    dc: windows::Win32::Graphics::Gdi::HDC,
    state: &DialogState,
    language: Language,
    dpi: u32,
) -> Result<()> {
    let Some(fonts) = state.fonts.as_ref() else {
        panic!("test dialog fonts");
    };
    let layout = state.layout();
    let sidebar_title = Control::SidebarTitle;
    let title_size =
        crate::native_drawing::measure_text(dc, sidebar_title.text(), fonts.of(sidebar_title))?;
    let title_width = sidebar_title.rect(&layout).width;
    assert!(
        title_size.cx <= title_width,
        "{language:?} sidebar title ({}) at {dpi}: {} > {title_width}",
        sidebar_title.text(),
        title_size.cx
    );
    for category in Category::visible() {
        let size = crate::native_drawing::measure_text(dc, category.title(), fonts.strong.0)?;
        let rect = Control::Navigation(category).rect(&layout);
        assert!(
            size.cx <= rect.width - scale(48, dpi),
            "{language:?} {category:?} at {dpi}: {} > {}",
            size.cx,
            rect.width - scale(48, dpi)
        );
        if !category.intro().is_empty() {
            let intro_size = crate::native_drawing::measure_text(
                dc,
                category.intro(),
                fonts.of(Control::PageIntro),
            )?;
            let intro_width = Control::PageIntro.rect(&layout).width;
            assert!(
                intro_size.cx <= intro_width,
                "{language:?} {category:?} intro ({}) at {dpi}: {} > {intro_width}",
                category.intro(),
                intro_size.cx
            );
        }
    }
    for selector in Selector::ALL {
        let field_width = scale(SELECTOR_WIDTH, dpi) - scale(2, dpi) - scale(28, dpi);
        let pad = scale(8, dpi);
        let closed_available = match selector {
            Selector::Language | Selector::ListScale => field_width - 2 * pad,
            Selector::Icon => field_width - 3 * pad - scale(20, dpi),
            Selector::Theme => field_width - 3 * pad - scale(32, dpi),
        };
        let popup_available = if selector == Selector::Language {
            scale(SELECTOR_WIDTH, dpi) - scale(17, dpi) - 2 - scale(16, dpi) - 2 * pad
        } else {
            closed_available
        };
        let entry_available = closed_available.min(popup_available);
        for entry in selector.entries() {
            let size = crate::native_drawing::measure_text(dc, entry, fonts.body.0)?;
            assert!(
                size.cx <= entry_available,
                "{language:?} {selector:?} entry ({entry}) at {dpi}: {} > {entry_available}",
                size.cx
            );
        }
        let label = Control::Label(selector);
        let size = crate::native_drawing::measure_text(dc, label.text(), fonts.body.0)?;
        let available = label.rect(&layout).width;
        assert!(
            size.cx <= available,
            "{language:?} selector {selector:?} at {dpi}: {} > {available}",
            size.cx
        );
    }
    for button in [DialogButton::Ok, DialogButton::Cancel] {
        let control = Control::Button(button);
        let size = crate::native_drawing::measure_text(dc, control.text(), fonts.button.0)?;
        let available = control.rect(&layout).width - scale(12, dpi);
        assert!(
            size.cx <= available,
            "{language:?} button {button:?} ({}) at {dpi}: {} > {available}",
            control.text(),
            size.cx
        );
    }
    for option in SettingOption::ALL {
        let available = Control::Checkbox(option).rect(&layout).width - scale(52, dpi);
        for (text, font) in [
            (option.label(), fonts.body.0),
            (option.help(), fonts.help.0),
        ] {
            if text.is_empty() {
                continue;
            }
            let size = crate::native_drawing::measure_text(dc, text, font)?;
            assert!(
                size.cx <= available,
                "{language:?} at {dpi}: {text}, {} > {available}",
                size.cx
            );
        }
    }
    Ok(())
}

#[test]
fn translated_navigation_and_language_choices_fit_native_fonts() -> Result<()> {
    let dialog = dialog()?;
    let host = dialog.host()?;
    let image = super::test_support::RenderTarget::new(800, 800)?;
    let explicit_languages: Vec<_> = Language::ALL
        .into_iter()
        .filter(|language| *language != Language::System)
        .collect();
    for dpi in [BASE_DPI, 120, 144, 168, 192] {
        host.state_mut()?.update_dpi(dpi)?;
        resize_client(&dialog, Size::new(640, 420).scaled(dpi))?;
        for &language in &explicit_languages {
            let index = language_index(language);
            let combo = host
                .state_mut()?
                .controls
                .get(Control::Selector(Selector::Language));
            // SAFETY: the combo is owned by this hidden test dialog and the index is in range.
            unsafe {
                SendMessageW(combo, CB_SETCURSEL, Some(WPARAM(index)), None);
            }
            host.state_mut()?.apply_selected_language()?;
            let state = host.state_mut()?;
            assert_language_fits_layout(image.dc, &state, language, dpi)?;
        }
    }
    host.state_mut()?.accept();
    assert_eq!(
        host.state_mut()?.settings.general.language,
        Language::TraditionalChinese
    );
    dialog.destroy()?;
    Ok(())
}

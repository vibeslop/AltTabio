use super::{
    PANEL_RADIUS, PREVIEW_RADIUS, PreviewFrame, RenderOptions, RenderResources, TextFormats,
};
use alttabio::close_button::CloseButtonVisualState;
use alttabio::filter_feedback::{hint_width, match_range};
use alttabio::localization::tr;
use alttabio::overlay_layout::{
    LogicalRect, OverlayLayout, close_glyph_geometry, task_text_vertical_layout,
    window_frame_geometry,
};
use alttabio::switcher::{SwitchTask, Switcher};
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D_SIZE_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_ROUNDED_RECT, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL, DWRITE_TEXT_RANGE, IDWriteFactory,
    IDWriteTextFormat,
};
use windows::core::Result;
use windows_numerics::Vector2;

/// What one paint draws with. The parts it draws run only between the `BeginDraw` and `EndDraw`
/// of `draw_switcher`.
pub(super) struct Canvas<'a> {
    pub(super) write_factory: &'a IDWriteFactory,
    pub(super) resources: &'a RenderResources,
    pub(super) text: &'a TextFormats,
    pub(super) layout: OverlayLayout,
    pub(super) options: RenderOptions,
    pub(super) scale: f32,
    pub(super) close_button_state: Option<CloseButtonVisualState>,
}

impl Canvas<'_> {
    pub(super) fn draw_switcher(
        &self,
        switcher: &Switcher,
        preview_frame: Option<PreviewFrame>,
        utf16: &mut Vec<u16>,
        icons: &mut super::IconBitmaps,
    ) -> Result<Option<super::IconPassFailure>> {
        let target = &self.resources.target;
        let size = unsafe {
            // SAFETY: the target is valid for this UI-thread paint operation.
            target.GetSize()
        };
        let layout = self.layout;
        let list_width = layout.list_width(size.width, self.scale);
        let list_height = size.height;
        let visible_rows = layout.visible_row_count(list_height);
        let visible_range = switcher.visible_range(visible_rows);
        let start = visible_range.start;
        let selected_handle = switcher.selected_task().map(|task| task.window_handle);

        unsafe {
            // SAFETY: the target is valid on this UI thread and the color outlives the call.
            target.BeginDraw();
            target.Clear(None);
        }
        self.fill(
            LogicalRect {
                left: 0.,
                top: 0.,
                right: size.width,
                bottom: size.height,
            },
            self.frame_radius(PANEL_RADIUS),
            &self.resources.background,
        );
        if self.options.visible_borders {
            self.draw_window_border(size);
        }
        if let Some(frame) = preview_frame {
            self.draw_preview_frame(frame);
        }
        if self.options.style.search {
            self.draw_search(switcher, list_width, utf16);
        }
        if visible_rows > 0 && switcher.visible_task_count() == 0 && !switcher.filter().is_empty() {
            self.draw_text(
                encode(utf16, alttabio::localization::tr("No matching windows")),
                &self.text.detail,
                LogicalRect {
                    left: layout.text_left(),
                    ..layout.row_bounds(0, list_width)
                },
                &self.resources.secondary_brush,
            );
        }
        for (visible_position, task) in switcher
            .positioned_visible_tasks()
            .skip(start)
            .take(visible_rows)
        {
            let visible_index = visible_position.saturating_sub(1);
            self.draw_row(
                layout.row_bounds(visible_index - start, list_width),
                selected_handle == Some(task.window_handle),
                visible_position - start,
                task,
                switcher.filter(),
                utf16,
            );
        }
        if let Some(thumb) =
            layout.scroll_thumb(list_width, visible_range, switcher.visible_task_count())
        {
            self.fill(thumb, 1.0, &self.resources.scroll_brush);
        }
        let icon_failure = icons.draw(target, switcher, self.options, layout, list_height);
        let presented = unsafe {
            // SAFETY: the target is valid on this UI thread, and this ends the BeginDraw above on
            // it; nothing between them returns early, so every BeginDraw gets its EndDraw.
            target.EndDraw(None, None)
        };
        if let Err(error) = presented {
            if let Some(failure) = icon_failure {
                eprintln!("{failure}");
            }
            return Err(error);
        }
        Ok(icon_failure)
    }

    fn fill(&self, bounds: LogicalRect, radius: f32, brush: &ID2D1SolidColorBrush) {
        // SAFETY: the brush belongs to this live target within its drawing pass.
        unsafe {
            self.resources
                .target
                .FillRoundedRectangle(&rounded_rect(bounds, radius), brush);
        }
    }

    fn draw_search(&self, switcher: &Switcher, width: f32, buffer: &mut Vec<u16>) {
        let x = self.layout.outer_padding + self.layout.icon_slot_width / 2.0 - 1.5;
        let r = self.resources;
        let idle = switcher.filter().is_empty();
        if idle {
            draw_search_glyph(&r.target, &r.secondary_brush, x, 30.5);
            self.draw_text(
                encode(buffer, tr("Type to search")),
                &self.text.search,
                LogicalRect {
                    left: self.layout.text_left(),
                    top: 12.0,
                    right: width,
                    bottom: 52.0,
                },
                &r.secondary_brush,
            );
        } else if hint_width(width) > 0.0 && switcher.selected_task().is_some() {
            self.draw_text(
                encode(buffer, tr("Enter to switch")),
                &self.text.hint,
                LogicalRect {
                    left: width - hint_width(width),
                    top: 12.0,
                    right: width - 14.0,
                    bottom: 52.0,
                },
                &r.secondary_brush,
            );
        }
    }

    fn frame_radius(&self, radius: f32) -> f32 {
        radius * f32::from(self.resources.metrics.dpi) / f32::from(self.layout.dpi)
    }

    fn draw_window_border(&self, size: D2D_SIZE_F) {
        let frame = window_frame_geometry(size.width, size.height, self.scale);
        let rect = rounded_rect(
            frame.rect,
            self.frame_radius(PANEL_RADIUS) - 0.5 / self.scale,
        );
        unsafe {
            // SAFETY: the target and brush are valid on this UI thread and `rect` outlives the
            // call.
            self.resources.target.DrawRoundedRectangle(
                &raw const rect,
                &self.resources.window_border_brush,
                frame.stroke_width,
                None,
            );
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "the preview frame is an on-screen pixel rectangle represented exactly as f32"
    )]
    fn draw_preview_frame(&self, frame: PreviewFrame) {
        let inset = if self.options.visible_borders {
            0.5
        } else {
            1.0
        };
        let radius = self.frame_radius(PREVIEW_RADIUS) - inset / frame.scale;
        let rect = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: (frame.rect.left as f32 + inset) / frame.scale,
                top: (frame.rect.top as f32 + inset) / frame.scale,
                right: (frame.rect.right as f32 - inset) / frame.scale,
                bottom: (frame.rect.bottom as f32 - inset) / frame.scale,
            },
            radiusX: radius,
            radiusY: radius,
        };
        let target = &self.resources.target;
        unsafe {
            // SAFETY: the target and brushes are valid on this UI thread and `rect` outlives both
            // calls.
            target.FillRoundedRectangle(&raw const rect, &self.resources.preview_background_brush);
            if self.options.visible_borders {
                target.DrawRoundedRectangle(
                    &raw const rect,
                    &self.resources.preview_border_brush,
                    1.0 / frame.scale,
                    None,
                );
            }
        }
    }

    fn draw_row(
        &self,
        bounds: LogicalRect,
        selected: bool,
        visible_position: usize,
        task: &SwitchTask,
        query: &str,
        utf16: &mut Vec<u16>,
    ) {
        let layout = self.layout;
        let options = self.options;
        let (shortcut, close) = layout.row_controls(bounds, visible_position, query);
        let close_button = (selected && self.close_button_state.is_some()).then_some(close);
        let r = self.resources;
        let (title_brush, detail_brush, format, key_brush) = if selected {
            self.fill(bounds, layout.selection_radius, &r.selected_brush);
            (
                &r.selected_title_brush,
                &r.selected_detail_brush,
                &self.text.selected_title,
                &r.selected_shortcut_brush,
            )
        } else {
            (
                &r.primary_brush,
                &r.secondary_brush,
                &self.text.title,
                &r.shortcut_brush,
            )
        };
        if let Some(key) = shortcut {
            self.fill(key, 5.0, key_brush);
            self.draw_text(
                encode_number(utf16, visible_position),
                &self.text.number,
                LogicalRect {
                    top: key.top + self.text.number_offset,
                    bottom: key.bottom + self.text.number_offset,
                    ..key
                },
                if selected { title_brush } else { detail_brush },
            );
        }
        let left = layout.text_left();
        let right = layout.text_right(bounds, close_button.or(shortcut));
        let (title, app) = task.row_labels(options.show_app_names);
        let lines = task_text_vertical_layout(
            bounds.top,
            bounds.bottom,
            app.is_some(),
            options.style.compact,
        );
        let highlight = if selected {
            title_brush
        } else {
            &r.accent_brush
        };
        let mut label =
            |text: &str, format: &IDWriteTextFormat, top, bottom, brush: &ID2D1SolidColorBrush| {
                let area = LogicalRect {
                    left,
                    top,
                    right,
                    bottom,
                };
                let encoded = encode(utf16, text);
                if let Some(range) = match_range(text, query)
                    && self
                        .highlight(encoded, format, area, brush, (range, highlight))
                        .is_ok()
                {
                    return;
                }
                self.draw_text(encoded, format, area, brush);
            };
        label(
            title,
            format,
            lines.title_top,
            lines.title_bottom,
            title_brush,
        );
        if let (Some(app), Some((top, bottom))) = (app, lines.app_name) {
            label(app, &self.text.detail, top, bottom, detail_brush);
        }
        if let Some(close_button) = close_button
            && let Some(state) = self.close_button_state
        {
            self.draw_close_button(close_button, state);
        }
    }

    fn highlight(
        &self,
        text: &[u16],
        format: &IDWriteTextFormat,
        area: LogicalRect,
        brush: &ID2D1SolidColorBrush,
        matched: (std::ops::Range<u32>, &ID2D1SolidColorBrush),
    ) -> Result<()> {
        let (span, ink) = matched;
        let range = DWRITE_TEXT_RANGE {
            startPosition: span.start,
            length: span.end - span.start,
        };
        // SAFETY: the matched range indexes this UTF-16 run. Both brushes live through drawing.
        unsafe {
            let layout = self.write_factory.CreateTextLayout(
                text,
                format,
                area.right - area.left,
                area.bottom - area.top,
            )?;
            layout.SetFontWeight(DWRITE_FONT_WEIGHT_SEMI_BOLD, range)?;
            layout.SetDrawingEffect(ink, range)?;
            self.resources.target.DrawTextLayout(
                Vector2::new(area.left, area.top),
                &layout,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
        Ok(())
    }

    fn draw_text(
        &self,
        text: &[u16],
        format: &IDWriteTextFormat,
        bounds: LogicalRect,
        brush: &ID2D1SolidColorBrush,
    ) {
        unsafe {
            // SAFETY: the target, format and brush are valid on this UI thread, and the text and
            // rectangle outlive the synchronous call.
            self.resources.target.DrawText(
                text,
                format,
                &d2d_rect(bounds),
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn draw_close_button(&self, bounds: LogicalRect, state: CloseButtonVisualState) {
        let resources = self.resources;
        let target = &resources.target;
        let background = match state {
            CloseButtonVisualState::Normal => None,
            CloseButtonVisualState::Hovered => Some(&resources.close_hover_brush),
            CloseButtonVisualState::Pressed => Some(&resources.close_pressed_brush),
        };
        let glyph = close_glyph_geometry(bounds, self.options.style.compact, self.scale);
        unsafe {
            // SAFETY: the target and brushes are valid on this UI thread and the rectangle
            // outlives the call.
            if let Some(background) = background {
                target.FillRoundedRectangle(
                    &rounded_rect(bounds, self.layout.selection_radius - 1.0),
                    background,
                );
            }
            target.DrawLine(
                Vector2::new(glyph.bounds.left, glyph.bounds.top),
                Vector2::new(glyph.bounds.right, glyph.bounds.bottom),
                &resources.selected_title_brush,
                glyph.stroke_width,
                None,
            );
            target.DrawLine(
                Vector2::new(glyph.bounds.right, glyph.bounds.top),
                Vector2::new(glyph.bounds.left, glyph.bounds.bottom),
                &resources.selected_title_brush,
                glyph.stroke_width,
                None,
            );
        }
    }
}

fn encode<'a>(buffer: &'a mut Vec<u16>, text: &str) -> &'a [u16] {
    buffer.clear();
    buffer.extend(text.encode_utf16());
    buffer
}

fn encode_number(buffer: &mut Vec<u16>, number: usize) -> &[u16] {
    buffer.clear();
    let mut rest = number;
    loop {
        let digit = u16::try_from(rest % 10).unwrap_or_default();
        buffer.push(u16::from(b'0') + digit);
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    buffer.reverse();
    buffer
}

const fn d2d_rect(rect: LogicalRect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

const fn rounded_rect(rect: LogicalRect, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: d2d_rect(rect),
        radiusX: radius,
        radiusY: radius,
    }
}

pub(crate) fn draw_search_glyph(
    target: &windows::Win32::Graphics::Direct2D::ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    x: f32,
    y: f32,
) {
    let lens = D2D1_ELLIPSE {
        point: Vector2::new(x, y),
        radiusX: 6.0,
        radiusY: 6.0,
    };
    // SAFETY: the ellipse and brush are live throughout this drawing pass.
    unsafe {
        target.DrawEllipse(&raw const lens, brush, 1.6, None);
        target.DrawLine(
            Vector2::new(x + 4.5, y + 4.5),
            Vector2::new(x + 9.0, y + 9.0),
            brush,
            1.6,
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_text_reuses_one_buffer() {
        let mut buffer = Vec::new();

        for (number, expected) in [(0, "0"), (7, "7"), (10, "10"), (123, "123")] {
            assert_eq!(
                encode_number(&mut buffer, number),
                expected.encode_utf16().collect::<Vec<_>>()
            );
        }
        assert_eq!(
            encode(&mut buffer, "Größe 📁"),
            "Größe 📁".encode_utf16().collect::<Vec<_>>()
        );
        assert!(encode(&mut buffer, "").is_empty());
    }
}

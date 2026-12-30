//! The query, its selection and the task rows share one Direct2D presentation.
#[cfg(test)]
mod tests;
mod text;

use super::{color_from_rgb8, create_brush};
use alttabio::failure_run::FailureRun;
use alttabio::filter_feedback::FilterGeometry;
use alttabio::overlay_layout::OverlayLayout;
use alttabio::text_edit::QueryText;
use alttabio::theme::ResolvedTheme;
use std::ops::Range;
use text::TextRun;
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, ID2D1RenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{IDWriteFactory, IDWriteTextFormat};
use windows::core::Result;
use windows_numerics::{Matrix3x2, Vector2};

pub(super) struct FilterBrushes {
    background: ID2D1SolidColorBrush,
    edge: ID2D1SolidColorBrush,
}

impl FilterBrushes {
    pub(super) fn new(target: &ID2D1RenderTarget, theme: ResolvedTheme) -> Result<Self> {
        let palette = theme.palette();
        Ok(Self {
            background: create_brush(target, color_from_rgb8(palette.filter_background))?,
            edge: create_brush(
                target,
                D2D1_COLOR_F {
                    a: 0.35,
                    ..color_from_rgb8(palette.window_border)
                },
            )?,
        })
    }
}

struct Frame {
    geometry: FilterGeometry,
    query: String,
    caret: usize,
    selection: Range<usize>,
    run: TextRun,
}

pub(crate) struct FilterField {
    write: IDWriteFactory,
    format: IDWriteTextFormat,
    frame: Option<Frame>,
    failures: FailureRun,
}

impl FilterField {
    pub(super) fn new(write: IDWriteFactory, format: IDWriteTextFormat) -> Self {
        Self {
            write,
            format,
            frame: None,
            failures: FailureRun::default(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.frame = None;
    }

    pub(super) fn prepare(
        &mut self,
        editor: &QueryText,
        client: (i32, i32),
        layout: OverlayLayout,
    ) {
        let geometry = (!editor.text().is_empty())
            .then(|| FilterGeometry::for_client(client, layout))
            .flatten();
        let Some(geometry) = geometry else {
            self.reset();
            return;
        };
        match self.update(editor, geometry) {
            Ok(()) => self.failures.succeed(),
            Err(error) => {
                if self.failures.fail() {
                    eprintln!("Could not lay out the typed filter: {error}");
                }
            }
        }
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "field dimensions in client pixels fit f32"
    )]
    fn update(&mut self, editor: &QueryText, geometry: FilterGeometry) -> Result<()> {
        if self.frame.as_ref().is_some_and(|frame| {
            frame.geometry == geometry
                && frame.query == editor.text()
                && frame.caret == editor.caret()
                && frame.selection == editor.selection()
        }) {
            return Ok(());
        }
        let previous = self.frame.take();
        let scroll = previous.as_ref().map_or(0.0, |frame| frame.run.scroll);
        let factor = f32::from(geometry.dpi) / 96.0;
        let run = TextRun::new(
            &self.write,
            &self.format,
            editor,
            geometry.bounds.width as f32 / factor,
            geometry.bounds.height as f32 / factor,
            scroll,
        )?;
        let mut query = previous.map(|frame| frame.query).unwrap_or_default();
        editor.text().clone_into(&mut query);
        self.frame = Some(Frame {
            geometry,
            query,
            caret: editor.caret(),
            selection: editor.selection(),
            run,
        });
        Ok(())
    }

    pub(crate) fn query(&self) -> Option<&str> {
        self.frame.as_ref().map(|frame| frame.query.as_str())
    }

    pub(crate) fn geometry(&self) -> Option<FilterGeometry> {
        self.frame.as_ref().map(|frame| frame.geometry)
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "mouse coordinates relative to the field fit f32"
    )]
    pub(crate) fn position(&self, client_x: i32, query: &str) -> Result<Option<usize>> {
        let Some(frame) = self.frame.as_ref().filter(|frame| frame.query == query) else {
            return Ok(None);
        };
        let local_x = client_x.saturating_sub(frame.geometry.bounds.x);
        let position = frame
            .run
            .hit_test(local_x as f32 * 96.0 / f32::from(frame.geometry.dpi))?;
        let mut utf16 = 0;
        for (byte, character) in query.char_indices() {
            if utf16 >= position {
                return Ok(Some(byte));
            }
            utf16 += u32::try_from(character.len_utf16()).unwrap_or(1);
        }
        Ok(Some(query.len()))
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "bounded client positions and dimensions fit f32"
    )]
    pub(super) fn draw(
        &self,
        target: &ID2D1RenderTarget,
        brushes: &FilterBrushes,
        text: &ID2D1SolidColorBrush,
        secondary: &ID2D1SolidColorBrush,
        selected: &ID2D1SolidColorBrush,
    ) {
        let Some(frame) = &self.frame else { return };
        let bounds = frame.geometry.bounds;
        let factor = f32::from(frame.geometry.dpi) / 96.0;
        let width = bounds.width as f32 / factor;
        let height = bounds.height as f32 / factor;
        let offset = Matrix3x2::translation(bounds.x as f32 / factor, bounds.y as f32 / factor);
        let field = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 0.5,
                top: 0.5,
                right: width - 0.5,
                bottom: height - 0.5,
            },
            radiusX: 6.0,
            radiusY: 6.0,
        };
        let mut original = Matrix3x2::default();
        unsafe {
            // SAFETY: the caller holds the draw pass for this target and its brushes. All stack
            // data outlives each call. There are no early returns before restoring both settings.
            target.GetTransform(&raw mut original);
            let antialias = target.GetTextAntialiasMode();
            target.SetTransform(&raw const offset);
            target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            target.FillRoundedRectangle(&raw const field, &brushes.background);
            target.DrawRoundedRectangle(&raw const field, &brushes.edge, 1.0, None);
            draw_search_glyph(target, secondary, height);
            frame.run.draw(target, text, selected);
            draw_clear_glyph(target, secondary, width, height);
            target.SetTextAntialiasMode(antialias);
            target.SetTransform(&raw const original);
        }
    }
}

fn draw_search_glyph(target: &ID2D1RenderTarget, brush: &ID2D1SolidColorBrush, height: f32) {
    let center = height / 2.0 - 1.0;
    unsafe {
        // SAFETY: the caller holds BeginDraw/EndDraw for this live target and its brush.
        target.DrawEllipse(
            &D2D1_ELLIPSE {
                point: Vector2::new(15.0, center),
                radiusX: 4.0,
                radiusY: 4.0,
            },
            brush,
            1.3,
            None,
        );
        target.DrawLine(
            Vector2::new(18.0, center + 3.0),
            Vector2::new(22.0, center + 7.0),
            brush,
            1.3,
            None,
        );
    }
}

fn draw_clear_glyph(
    target: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    width: f32,
    height: f32,
) {
    let center = width - 18.0;
    let middle = height / 2.0;
    unsafe {
        // SAFETY: the caller keeps this target and brush live inside its BeginDraw/EndDraw pair.
        target.DrawLine(
            Vector2::new(center - 3.0, middle - 3.0),
            Vector2::new(center + 3.0, middle + 3.0),
            brush,
            1.3,
            None,
        );
        target.DrawLine(
            Vector2::new(center + 3.0, middle - 3.0),
            Vector2::new(center - 3.0, middle + 3.0),
            brush,
            1.3,
            None,
        );
    }
}

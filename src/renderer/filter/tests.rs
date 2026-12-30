use super::*;
use crate::renderer::Renderer;
use crate::test_support::RenderTarget;
use crate::win32::ComApartment;
use alttabio::dialog_layout::Rect;
use alttabio::text_edit::TextCommand;
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{D2D1_RENDER_TARGET_PROPERTIES, ID2D1DCRenderTarget};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

struct Fixture {
    target: ID2D1DCRenderTarget,
    filter: FilterField,
}

impl Fixture {
    fn new() -> Result<Self> {
        let renderer = Renderer::new(ResolvedTheme::Dark)?;
        let properties = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            ..D2D1_RENDER_TARGET_PROPERTIES::default()
        };
        // SAFETY: the initialized properties request a DC-compatible BGRA alpha target.
        let target = unsafe {
            renderer
                .d2d_factory
                .CreateDCRenderTarget(&raw const properties)
        }?;
        Ok(Self {
            target,
            filter: renderer.filter,
        })
    }

    fn draw(
        &mut self,
        query: &str,
        width: i32,
        height: i32,
        dpi: u16,
        theme: ResolvedTheme,
    ) -> Result<RenderTarget> {
        let mut editor = QueryText::default();
        editor.insert(query);
        self.draw_editor(&editor, width, height, dpi, theme)
    }

    fn draw_editor(
        &mut self,
        editor: &QueryText,
        width: i32,
        height: i32,
        dpi: u16,
        theme: ResolvedTheme,
    ) -> Result<RenderTarget> {
        let image = RenderTarget::new(width, height)?;
        let target = &self.target;
        let rect = RECT {
            right: width,
            bottom: height,
            ..RECT::default()
        };
        let geometry = FilterGeometry {
            bounds: Rect::new(0, 0, width, height),
            dpi,
        };
        self.filter.update(editor, geometry)?;
        let palette = theme.palette();
        let brushes = FilterBrushes::new(target, theme)?;
        let text = create_brush(target, color_from_rgb8(palette.primary))?;
        let secondary = create_brush(target, color_from_rgb8(palette.secondary))?;
        let selected = create_brush(target, color_from_rgb8(palette.selected))?;
        unsafe {
            // SAFETY: the image owns the entire bound DC for this synchronous draw pass.
            // Every brush belongs to this target. No fallible work occurs inside the pass.
            target.BindDC(image.dc, &raw const rect)?;
            target.SetDpi(f32::from(dpi), f32::from(dpi));
            target.BeginDraw();
            target.Clear(Some(&D2D1_COLOR_F::default()));
            self.filter
                .draw(target, &brushes, &text, &secondary, &selected);
            target.EndDraw(None, None)?;
        }
        Ok(image)
    }
}

#[test]
fn hit_testing_uses_the_rendered_origin_and_returns_utf8_boundaries() -> Result<()> {
    let _apartment = ComApartment::initialize()?;
    let mut field = Fixture::new()?.filter;
    let mut editor = QueryText::default();
    editor.insert("a🦀文z");
    for dpi in [96, 120, 168, 240] {
        let geometry = FilterGeometry {
            bounds: Rect::new(117, 200, 720, 80),
            dpi,
        };
        field.update(&editor, geometry)?;
        assert_eq!(field.position(0, editor.text())?, Some(0));
        assert_eq!(
            field.position(837, editor.text())?,
            Some(editor.text().len())
        );
        assert_eq!(field.position(182, "new query")?, None);
        let mut hits = Vec::new();
        for x in 117..837 {
            if let Some(position) = field.position(x, editor.text())? {
                assert!(editor.text().is_char_boundary(position));
                hits.push(position);
            }
        }
        hits.dedup();
        assert_eq!(hits, [0, 1, 5, 8, 9]);
    }
    Ok(())
}

#[test]
fn repeated_draws_reuse_the_layout_until_the_editor_or_geometry_changes() -> Result<()> {
    let _apartment = ComApartment::initialize()?;
    let mut field = Fixture::new()?.filter;
    let mut editor = QueryText::default();
    editor.insert("firefox");
    let layout = alttabio::overlay_layout::for_compact_list(false);
    let identity = |field: &FilterField| field.frame.as_ref().map(|frame| frame.run.layout.clone());
    field.prepare(&editor, (900, 600), layout);
    let original = identity(&field);
    assert!(original.is_some());
    field.prepare(&editor, (900, 600), layout);
    assert_eq!(identity(&field), original);
    editor.command(TextCommand::SelectAll);
    field.prepare(&editor, (900, 600), layout);
    let selected = identity(&field);
    assert_ne!(selected, original);
    field.prepare(&editor, (1200, 600), layout);
    assert_ne!(identity(&field), selected);
    field.prepare(&editor, (40, 20), layout);
    assert_eq!(field.geometry(), None);
    field.prepare(&editor, (900, 600), layout);
    editor.reset("");
    field.prepare(&editor, (900, 600), layout);
    assert_eq!(field.geometry(), None);
    Ok(())
}

#[test]
fn field_is_opaque_in_both_themes_with_only_its_rounded_corners_transparent() -> Result<()> {
    let _apartment = ComApartment::initialize()?;
    let mut painter = Fixture::new()?;
    for theme in [ResolvedTheme::Light, ResolvedTheme::Dark] {
        let surface = painter.draw("firefox", 240, 32, 96, theme)?;
        let pixels = surface.pixels()?;
        assert_eq!(pixels[3], 0, "rounded corner must be transparent");
        let plain_background = (10 * 240 + 190) * 4;
        let background = theme.palette().filter_background;
        assert_eq!(
            &pixels[plain_background..plain_background + 4],
            &[background.blue, background.green, background.red, 255]
        );
        assert!(
            pixels.chunks_exact(4).enumerate().all(|(index, pixel)| {
                !(8..232).contains(&(index % 240))
                    || !(6..26).contains(&(index / 240))
                    || pixel[3] == 255
            }),
            "the field's entire interior must block the content behind it"
        );
        assert!(
            pixels
                .chunks_exact(4)
                .all(|pixel| pixel[..3].iter().all(|channel| *channel <= pixel[3])),
            "the test target uses premultiplied pixels"
        );
    }
    Ok(())
}

#[test]
fn selection_is_painted_and_replacing_long_text_resets_horizontal_scrolling() -> Result<()> {
    let _apartment = ComApartment::initialize()?;
    let mut painter = Fixture::new()?;
    let mut editor = QueryText::default();
    editor.insert("firefox");
    editor.command(alttabio::text_edit::TextCommand::SelectAll);
    let image = painter.draw_editor(&editor, 240, 36, 96, ResolvedTheme::Dark)?;
    let pixels = image.pixels()?;
    let selected = ResolvedTheme::Dark.palette().selected;
    assert!(
        pixels
            .chunks_exact(4)
            .any(|pixel| pixel == [selected.blue, selected.green, selected.red, 255])
    );
    assert_eq!(painter.filter.position(32, "firefox")?, Some(0));
    editor.reset(&"long prefix ".repeat(30));
    let _surface = painter.draw_editor(&editor, 240, 36, 96, ResolvedTheme::Dark)?;
    editor.reset("x");
    let reused = painter
        .draw_editor(&editor, 240, 36, 96, ResolvedTheme::Dark)?
        .pixels()?
        .to_vec();
    let mut fresh = Fixture::new()?;
    assert_eq!(
        reused,
        fresh
            .draw_editor(&editor, 240, 36, 96, ResolvedTheme::Dark)?
            .pixels()?
    );
    let _surface = painter.draw_editor(&editor, 420, 63, 168, ResolvedTheme::Light)?;
    assert_eq!(painter.filter.position(0, "x")?, Some(0));
    Ok(())
}

#[test]
fn long_queries_keep_their_latest_characters_visible() -> Result<()> {
    let _apartment = ComApartment::initialize()?;
    let mut painter = Fixture::new()?;
    let query = format!("{}latest query", "a long prefix ".repeat(30));
    let surface = painter.draw(&query, 240, 32, 96, ResolvedTheme::Dark)?;
    let opaque_query_pixels = surface
        .pixels()?
        .chunks_exact(4)
        .enumerate()
        .filter(|(index, pixel)| {
            let x = index % 240;
            let y = index / 240;
            (36..195).contains(&x) && (6..26).contains(&y) && pixel[0] > 150
        })
        .count();
    assert!(
        opaque_query_pixels > 20,
        "long text must remain visible before the caret"
    );
    Ok(())
}

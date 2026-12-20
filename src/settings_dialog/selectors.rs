//! Shared preview content for the selected fields and the native drop-down lists.

use super::paint_state::PaintState;
use crate::app_icon;
use crate::native_drawing::{
    DRAW_TEXT_END_ELLIPSIS, DRAW_TEXT_NO_PREFIX, DRAW_TEXT_SINGLE_LINE, DRAW_TEXT_VCENTER,
    draw_text_with_font, fill_color, frame_color, rgb,
};
use alttabio::dialog_layout::{Point, hairline, scale};
use alttabio::icon_scale::downscale_bgra_to_premultiplied;
use alttabio::settings::{IconColor, Theme};
use alttabio::settings_form::{Control, Selector, THEME_CHOICES};
use alttabio::theme::{ResolvedTheme, Rgb8};
use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::{COLORREF, E_FAIL, HINSTANCE, LRESULT, RECT};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, DrawFocusRect,
    GdiAlphaBlend, GetDIBits, GetObjectW, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, ODS_COMBOBOXEDIT, ODS_DISABLED, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED,
    ODT_COMBOBOX,
};
use windows::Win32::UI::WindowsAndMessaging::{GetIconInfo, HICON, ICONINFO};
use windows::core::{Error, Result};

const APP_MASTER_SIZE: i32 = 256;
const GITHUB_MASTER_SIZE: i32 = 64;

struct AlphaBitmap {
    bitmap: HBITMAP,
    size: i32,
}

impl AlphaBitmap {
    fn from_bgra(source: &[u8], source_size: usize, size: i32) -> Result<Self> {
        let size = size.max(1);
        let target = usize::try_from(size).map_err(|_| Error::from_hresult(E_FAIL))?;
        let scaled = downscale_bgra_to_premultiplied(source, source_size, target);
        let expected = target
            .checked_mul(target)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| Error::from_hresult(E_FAIL))?;
        if scaled.len() != expected {
            return Err(Error::from_hresult(E_FAIL));
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or_default(),
                biWidth: size,
                biHeight: -size,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        // SAFETY: info describes a valid top-down 32-bit BGRA DIB and bits is writable.
        // The created HBITMAP is uniquely owned by AlphaBitmap and freed on drop.
        let bitmap = unsafe {
            CreateDIBSection(
                None,
                &raw const info,
                DIB_RGB_COLORS,
                &raw mut bits,
                None,
                0,
            )
        }?;
        let owned = Self { bitmap, size };
        if bits.is_null() {
            return Err(Error::from_hresult(E_FAIL));
        }
        // SAFETY: the owned DIB section exposes exactly expected writable bytes for this size.
        unsafe {
            std::slice::from_raw_parts_mut(bits.cast::<u8>(), expected).copy_from_slice(&scaled);
        }
        Ok(owned)
    }

    fn paint(&self, dc: HDC, x: i32, y: i32) -> Result<()> {
        let memory = MemoryDc::compatible(dc)?;
        let _selected = SelectedBitmap::select(memory.0, self.bitmap)?;
        let blend = BLENDFUNCTION {
            BlendOp: u8::try_from(AC_SRC_OVER).unwrap_or_default(),
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: u8::try_from(AC_SRC_ALPHA).unwrap_or_default(),
        };
        // SAFETY: dc is borrowed for this synchronous paint, memory owns this 32-bit
        // premultiplied BGRA DIB of size x size, and the destination bounds match 1:1.
        if !unsafe {
            GdiAlphaBlend(
                dc, x, y, self.size, self.size, memory.0, 0, 0, self.size, self.size, blend,
            )
        }
        .as_bool()
        {
            return Err(Error::from_thread());
        }
        Ok(())
    }
}

impl Drop for AlphaBitmap {
    fn drop(&mut self) {
        // SAFETY: AlphaBitmap uniquely owns this HBITMAP and never leaves it selected into a DC.
        if !unsafe { DeleteObject(HGDIOBJ::from(self.bitmap)) }.as_bool() {
            eprintln!("Could not release a settings preview bitmap");
        }
    }
}

struct MemoryDc(HDC);

impl MemoryDc {
    fn screen_compatible() -> Result<Self> {
        // SAFETY: None creates a private screen-compatible memory DC owned by this guard.
        let memory = unsafe { CreateCompatibleDC(None) };
        if memory.is_invalid() {
            Err(Error::from_thread())
        } else {
            Ok(Self(memory))
        }
    }

    fn compatible(dc: HDC) -> Result<Self> {
        // SAFETY: dc is live for this synchronous paint; the returned memory DC is uniquely owned.
        let memory = unsafe { CreateCompatibleDC(Some(dc)) };
        if memory.is_invalid() {
            Err(Error::from_thread())
        } else {
            Ok(Self(memory))
        }
    }
}

impl Drop for MemoryDc {
    fn drop(&mut self) {
        // SAFETY: this guard uniquely owns the memory DC and any selected bitmap has been restored.
        if !unsafe { DeleteDC(self.0) }.as_bool() {
            eprintln!("Could not release a settings preview DC");
        }
    }
}

struct SelectedBitmap {
    dc: HDC,
    previous: HGDIOBJ,
}

impl SelectedBitmap {
    fn select(dc: HDC, bitmap: HBITMAP) -> Result<Self> {
        // SAFETY: dc is our owned memory DC and bitmap stays alive for the guard's lifetime.
        let previous = unsafe { SelectObject(dc, HGDIOBJ::from(bitmap)) };
        if previous.is_invalid() {
            Err(Error::from_thread())
        } else {
            Ok(Self { dc, previous })
        }
    }
}

impl Drop for SelectedBitmap {
    fn drop(&mut self) {
        // SAFETY: dc is still alive and previous was returned when selecting our bitmap.
        if unsafe { SelectObject(self.dc, self.previous) }.is_invalid() {
            eprintln!("Could not restore a settings preview bitmap");
        }
    }
}

struct IconBitmaps {
    color: HBITMAP,
    mask: HBITMAP,
}

impl Drop for IconBitmaps {
    fn drop(&mut self) {
        for bitmap in [self.color, self.mask] {
            if !bitmap.is_invalid() {
                // SAFETY: GetIconInfo transferred unique ownership of both bitmaps to this guard.
                if !unsafe { DeleteObject(HGDIOBJ::from(bitmap)) }.as_bool() {
                    eprintln!("Could not release an icon bitmap");
                }
            }
        }
    }
}

fn read_icon_bgra(icon: HICON) -> Result<(Vec<u8>, usize)> {
    let mut info = ICONINFO::default();
    // SAFETY: icon is live and info is writable; its returned bitmaps are handed to IconBitmaps.
    unsafe { GetIconInfo(icon, &raw mut info)? };
    let bitmaps = IconBitmaps {
        color: info.hbmColor,
        mask: info.hbmMask,
    };
    if bitmaps.color.is_invalid() {
        return Err(Error::from_hresult(E_FAIL));
    }
    let mut descriptor = BITMAP::default();
    let descriptor_size = i32::try_from(size_of::<BITMAP>()).unwrap_or_default();
    // SAFETY: bitmaps.color is owned and descriptor is a writable BITMAP of descriptor_size bytes.
    let read = unsafe {
        GetObjectW(
            HGDIOBJ::from(bitmaps.color),
            descriptor_size,
            Some((&raw mut descriptor).cast()),
        )
    };
    if read == 0 || descriptor.bmWidth <= 0 || descriptor.bmWidth != descriptor.bmHeight {
        return Err(Error::from_hresult(E_FAIL));
    }
    let side = usize::try_from(descriptor.bmWidth).map_err(|_| Error::from_hresult(E_FAIL))?;
    let byte_len = side
        .checked_mul(side)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| Error::from_hresult(E_FAIL))?;
    let mut pixels = vec![0_u8; byte_len];
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or_default(),
            biWidth: descriptor.bmWidth,
            biHeight: -descriptor.bmHeight,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let lines = u32::try_from(descriptor.bmHeight).map_err(|_| Error::from_hresult(E_FAIL))?;
    let memory = MemoryDc::screen_compatible()?;
    // SAFETY: bitmaps.color is not selected into any DC, memory is live, and pixels holds
    // exactly lines * width * 4 writable bytes matching bmi.
    let copied = unsafe {
        GetDIBits(
            memory.0,
            bitmaps.color,
            0,
            lines,
            Some(pixels.as_mut_ptr().cast()),
            &raw mut bmi,
            DIB_RGB_COLORS,
        )
    };
    if copied != descriptor.bmHeight {
        return Err(Error::from_thread());
    }
    Ok((pixels, side))
}

pub(super) struct Previews {
    icons: Vec<AlphaBitmap>,
    logos: Vec<AlphaBitmap>,
    github: [AlphaBitmap; 2],
}

impl Previews {
    pub(super) fn paint_logo(&self, dc: HDC, x: i32, y: i32, color: IconColor) -> Result<()> {
        self.logos[icon_index(color)].paint(dc, x, y)
    }

    pub(super) fn paint_github(&self, dc: HDC, x: i32, y: i32, dark: bool) -> Result<()> {
        self.github[usize::from(dark)].paint(dc, x, y)
    }

    pub(super) fn load(instance: HINSTANCE, dpi: u32) -> Result<Self> {
        let icon_size = scale(20, dpi);
        let logo_size = scale(42, dpi);
        let github_size = scale(18, dpi);
        let mut icons = Vec::with_capacity(IconColor::ALL.len());
        let mut logos = Vec::with_capacity(IconColor::ALL.len());
        for color in IconColor::ALL {
            let master = app_icon::load_app_sized(instance, color, APP_MASTER_SIZE)?;
            let (pixels, side) = read_icon_bgra(master.handle())?;
            icons.push(AlphaBitmap::from_bgra(&pixels, side, icon_size)?);
            logos.push(AlphaBitmap::from_bgra(&pixels, side, logo_size)?);
        }
        let load_github = |dark| -> Result<AlphaBitmap> {
            let master = app_icon::load_github(instance, dark, GITHUB_MASTER_SIZE)?;
            let (pixels, side) = read_icon_bgra(master.handle())?;
            AlphaBitmap::from_bgra(&pixels, side, github_size)
        };
        let github = [load_github(false)?, load_github(true)?];
        Ok(Self {
            icons,
            logos,
            github,
        })
    }
}

fn icon_index(color: IconColor) -> usize {
    IconColor::ALL
        .iter()
        .position(|candidate| *candidate == color)
        .unwrap_or_default()
}

pub(super) fn paint_list_item(item: &DRAWITEMSTRUCT, state: &PaintState) -> Option<LRESULT> {
    if item.CtlType != ODT_COMBOBOX {
        return None;
    }
    let Control::Selector(selector) = state.controls.find(item.hwndItem)? else {
        return None;
    };
    let selected =
        item.itemState.0 & ODS_SELECTED.0 != 0 && item.itemState.0 & ODS_COMBOBOXEDIT.0 == 0;
    let color = if item.itemState.0 & ODS_DISABLED.0 != 0 {
        state.palette.label_text(false)
    } else {
        state.palette.text
    };
    let result = (|| {
        fill_color(
            item.hDC,
            item.rcItem,
            if selected {
                state.palette.selected
            } else {
                state.palette.control_surface
            },
        )?;
        if item.itemID != u32::MAX {
            let popup = item.itemState.0 & ODS_COMBOBOXEDIT.0 == 0;
            let mut entry = item.rcItem;
            if popup {
                entry.right -= scale(16, state.dpi);
            }
            paint_entry(
                item.hDC,
                entry,
                selector,
                usize::try_from(item.itemID).unwrap_or(usize::MAX),
                color,
                state,
            )?;
            if popup && state.checked_index(selector) == usize::try_from(item.itemID).ok() {
                let x = item.rcItem.right - scale(16, state.dpi);
                let y = item.rcItem.top + (item.rcItem.bottom - item.rcItem.top) / 2;
                super::drawing::polyline(
                    item.hDC,
                    &[
                        Point::new(x, y),
                        Point::new(x + scale(3, state.dpi), y + scale(3, state.dpi)),
                        Point::new(x + scale(8, state.dpi), y - scale(3, state.dpi)),
                    ],
                    color,
                    hairline(state.dpi),
                )?;
            }
        }
        if item.itemState.0 & ODS_FOCUS.0 != 0 && item.itemState.0 & ODS_NOFOCUSRECT.0 == 0 {
            let inset = scale(2, state.dpi);
            let focus = RECT {
                left: item.rcItem.left + inset,
                top: item.rcItem.top + inset,
                right: item.rcItem.right - inset,
                bottom: item.rcItem.bottom - inset,
            };
            // SAFETY: the native owner-draw message supplies this live DC and item rectangle.
            if !unsafe { DrawFocusRect(item.hDC, &raw const focus) }.as_bool() {
                return Err(Error::from_thread());
            }
        }
        Ok::<(), Error>(())
    })();
    if let Err(error) = result {
        eprintln!("Could not paint a settings choice preview: {error}");
    }
    Some(LRESULT(1))
}

pub(super) fn paint_entry(
    dc: HDC,
    rect: RECT,
    selector: Selector,
    index: usize,
    text_color: COLORREF,
    state: &PaintState,
) -> Result<()> {
    let entries = selector.entries();
    let Some(label) = entries.get(index) else {
        return Ok(());
    };
    let fonts = state
        .fonts
        .as_ref()
        .ok_or_else(|| Error::from_hresult(E_FAIL))?;
    let padding = scale(8, state.dpi);
    let size = scale(20, state.dpi);
    let width = scale(if selector == Selector::Icon { 20 } else { 32 }, state.dpi);
    let preview = RECT {
        left: rect.left + padding,
        top: rect.top + (rect.bottom - rect.top - size) / 2,
        right: rect.left + padding + width,
        bottom: rect.top + (rect.bottom - rect.top - size) / 2 + size,
    };
    match selector {
        Selector::Icon => {
            let icon = state
                .previews
                .as_ref()
                .and_then(|previews| previews.icons.get(index))
                .ok_or_else(|| Error::from_hresult(E_FAIL))?;
            icon.paint(dc, preview.left, preview.top)?;
        }
        Selector::Theme => {
            paint_theme_preview(dc, preview, THEME_CHOICES.value_at(index), state.dpi)?;
        }
        Selector::Language | Selector::ListScale => {}
    }
    draw_text_with_font(
        dc,
        label,
        RECT {
            left: if matches!(selector, Selector::Language | Selector::ListScale) {
                rect.left + padding
            } else {
                preview.right + padding
            },
            right: rect.right - padding,
            ..rect
        },
        text_color,
        DRAW_TEXT_VCENTER | DRAW_TEXT_SINGLE_LINE | DRAW_TEXT_NO_PREFIX | DRAW_TEXT_END_ELLIPSIS,
        fonts.body.0,
    )
}

fn paint_theme_preview(dc: HDC, rect: RECT, theme: Theme, dpi: u32) -> Result<()> {
    match theme {
        Theme::Light => paint_theme_sample(dc, rect, ResolvedTheme::Light, dpi),
        Theme::Dark => paint_theme_sample(dc, rect, ResolvedTheme::Dark, dpi),
        Theme::Auto => {
            let middle = rect.left + (rect.right - rect.left) / 2;
            paint_theme_sample(
                dc,
                RECT {
                    right: middle,
                    ..rect
                },
                ResolvedTheme::Light,
                dpi,
            )?;
            paint_theme_sample(
                dc,
                RECT {
                    left: middle,
                    ..rect
                },
                ResolvedTheme::Dark,
                dpi,
            )
        }
    }
}

fn paint_theme_sample(dc: HDC, rect: RECT, theme: ResolvedTheme, dpi: u32) -> Result<()> {
    let palette = theme.palette();
    fill_color(dc, rect, rgb_color(palette.background))?;
    let inset = scale(3, dpi);
    let row = RECT {
        left: rect.left + inset,
        top: rect.top + inset,
        right: rect.right - inset,
        bottom: rect.top + scale(9, dpi),
    };
    fill_color(dc, row, rgb_color(palette.selected))?;
    for (y, ink) in [(5, palette.primary), (13, palette.secondary)] {
        fill_color(
            dc,
            RECT {
                left: row.left + scale(2, dpi),
                top: rect.top + scale(y, dpi),
                right: row.right - scale(2, dpi),
                bottom: rect.top + scale(y + 1, dpi),
            },
            rgb_color(ink),
        )?;
    }
    frame_color(dc, rect, rgb_color(palette.window_border), hairline(dpi))
}

const fn rgb_color(color: Rgb8) -> COLORREF {
    rgb(color.red, color.green, color.blue)
}

#[cfg(test)]
#[path = "selectors_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "selector_hover_tests.rs"]
mod hover_tests;

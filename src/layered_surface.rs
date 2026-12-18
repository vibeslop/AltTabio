//! A private, top-down BGRA bitmap for the layered popup. Its DC never escapes the painter.

use std::ffi::c_void;
use std::mem::size_of;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{Error, Result};

pub(crate) struct Surface {
    pub dc: HDC,
    pub size: SIZE,
    bitmap: HBITMAP,
    pixel_count: usize,
    bits: *mut c_void,
}

impl Surface {
    pub fn new(width: i32, height: i32) -> Result<Self> {
        let pixel_count = width
            .checked_mul(height)
            .filter(|&count| width > 0 && height > 0 && count <= i32::MAX / 4)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or_else(|| Error::from_hresult(windows::Win32::Foundation::E_INVALIDARG))?;
        let mut surface = Self {
            pixel_count,
            dc: unsafe {
                // SAFETY: None creates a uniquely owned memory DC without borrowing a window.
                CreateCompatibleDC(None)
            },
            size: SIZE {
                cx: width,
                cy: height,
            },
            bitmap: HBITMAP::default(),
            bits: std::ptr::null_mut(),
        };
        if surface.dc.is_invalid() {
            return Err(Error::from_thread());
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or_default(),
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..BITMAPINFOHEADER::default()
            },
            ..BITMAPINFO::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        surface.bitmap = unsafe {
            // SAFETY: the initialized bitmap info and writable bits output outlive the call;
            // positive, bounded screen dimensions describe a private top-down 32-bit bitmap.
            CreateDIBSection(
                Some(surface.dc),
                &raw const info,
                DIB_RGB_COLORS,
                &raw mut bits,
                None,
                0,
            )
        }?;
        if bits.is_null() {
            return Err(Error::from_thread());
        }
        let previous = unsafe {
            // SAFETY: this bitmap and DC are uniquely owned; the DC dies before the bitmap.
            SelectObject(surface.dc, HGDIOBJ::from(surface.bitmap))
        };
        if previous.is_invalid() {
            return Err(Error::from_thread());
        }
        surface.bits = bits;
        Ok(surface)
    }

    pub fn pixels_mut(&mut self) -> &mut [[u8; 4]] {
        let length = self.pixel_count;
        unsafe {
            // SAFETY: this top-down 32-bit DIB owns width times height BGRA pixels. The exclusive
            // borrow prevents painting with the DC while the caller writes the pixels.
            std::slice::from_raw_parts_mut(self.bits.cast(), length)
        }
    }

    pub fn present(&self, hwnd: HWND, position: POINT) -> Result<()> {
        let source = POINT::default();
        let blend = BLENDFUNCTION {
            BlendOp: u8::try_from(AC_SRC_OVER).unwrap_or_default(),
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: u8::try_from(AC_SRC_ALPHA).unwrap_or(1),
        };
        unsafe {
            // SAFETY: the layered HWND and the DC containing premultiplied BGRA pixels are
            // live on this thread. All pointer arguments outlive the synchronous call.
            UpdateLayeredWindow(
                hwnd,
                None,
                Some(&raw const position),
                Some(&raw const self.size),
                Some(self.dc),
                Some(&raw const source),
                COLORREF(0),
                Some(&raw const blend),
                ULW_ALPHA,
            )
        }
    }

    #[cfg(test)]
    pub fn pixels(&self) -> &[u8] {
        let length = self.pixel_count * 4;
        unsafe {
            // SAFETY: the successful top-down DIB allocation contains exactly these pixels and
            // remains owned by self. Tests read only after EndDraw has flushed the DC.
            std::slice::from_raw_parts(self.bits.cast(), length)
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        if !self.dc.is_invalid() {
            let deleted = unsafe {
                // SAFETY: the private DC has no remaining drawing operation; destroying it also
                // deselects the bitmap, so the uniquely owned bitmap can be deleted next.
                DeleteDC(self.dc)
            };
            if !deleted.as_bool() {
                eprintln!("Could not release the layered surface DC");
            }
        }
        if !self.bitmap.is_invalid() {
            let deleted = unsafe {
                // SAFETY: this wrapper uniquely owns the bitmap, whose private DC was destroyed.
                DeleteObject(HGDIOBJ::from(self.bitmap))
            };
            if !deleted.as_bool() {
                eprintln!("Could not release the layered surface bitmap");
            }
        }
    }
}

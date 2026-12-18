use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_AXIS_TAG_WEIGHT, DWRITE_FONT_AXIS_VALUE, DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT, DWRITE_TEXT_RANGE,
    IDWriteFactory, IDWriteFactory5, IDWriteFactory6, IDWriteFontCollection2,
    IDWriteInMemoryFontFileLoader, IDWriteTextFormat, IDWriteTextLayout, IDWriteTextLayout1,
};
use windows::core::{Interface, Result, w};

static INTER: &[u8] = include_bytes!("../assets/fonts/Inter.ttf");

struct Registration {
    factory: IDWriteFactory6,
    loader: IDWriteInMemoryFontFileLoader,
}

impl Drop for Registration {
    fn drop(&mut self) {
        // SAFETY: this guard owns exactly one successful registration on this factory.
        if let Err(error) = unsafe { self.factory.UnregisterFontFileLoader(&self.loader) } {
            eprintln!("Could not unregister the switcher font: {error}");
        }
    }
}

pub(crate) struct SwitcherFont {
    collection: IDWriteFontCollection2,
    registration: Registration,
}

impl SwitcherFont {
    pub fn load(factory: &IDWriteFactory) -> Option<Self> {
        match Self::register(factory) {
            Ok(font) => Some(font),
            Err(error) => {
                eprintln!("Using the system font for the switcher: {error}");
                None
            }
        }
    }

    fn register(factory: &IDWriteFactory) -> Result<Self> {
        let factory = factory.cast::<IDWriteFactory6>()?;
        // SAFETY: the embedded font is immutable for the process lifetime. The guard keeps the
        // loader registered through all format and layout use, including early error paths.
        unsafe {
            let loader = factory.CreateInMemoryFontFileLoader()?;
            factory.RegisterFontFileLoader(&loader)?;
            let registration = Registration { factory, loader };
            let file = registration.loader.CreateInMemoryFontFileReference(
                &registration.factory,
                INTER.as_ptr().cast(),
                u32::try_from(INTER.len()).unwrap_or_default(),
                None,
            )?;
            let builder = IDWriteFactory5::CreateFontSetBuilder(&registration.factory)?;
            builder.AddFontFile(&file)?;
            let collection = registration.factory.CreateFontCollectionFromFontSet(
                &builder.CreateFontSet()?,
                DWRITE_FONT_FAMILY_MODEL_TYPOGRAPHIC,
            )?;
            Ok(Self {
                collection,
                registration,
            })
        }
    }
}

pub(crate) fn format(
    factory: &IDWriteFactory,
    font: Option<&SwitcherFont>,
    size: f32,
    weight: u16,
) -> Result<IDWriteTextFormat> {
    // SAFETY: the collection and axis slice outlive the call. All names are static UTF-16.
    unsafe {
        if let Some(font) = font {
            let axis = DWRITE_FONT_AXIS_VALUE {
                axisTag: DWRITE_FONT_AXIS_TAG_WEIGHT,
                value: f32::from(weight),
            };
            return font
                .registration
                .factory
                .CreateTextFormat(w!("Inter"), &font.collection, &[axis], size, w!("en-us"))?
                .cast();
        }
        factory.CreateTextFormat(
            w!("Segoe UI"),
            None,
            DWRITE_FONT_WEIGHT(i32::from(weight)),
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!("en-us"),
        )
    }
}

pub(crate) fn track(layout: &IDWriteTextLayout, text: &[u16], spacing: f32) -> Result<()> {
    let range = DWRITE_TEXT_RANGE {
        startPosition: 0,
        length: u32::try_from(text.len()).unwrap_or(u32::MAX),
    };
    // SAFETY: range covers this layout's UTF-16 text. Adjust advances before measuring the caret.
    unsafe {
        layout
            .cast::<IDWriteTextLayout1>()?
            .SetCharacterSpacing(0., spacing, 0., range)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_FACTORY_TYPE_SHARED, DWriteCreateFactory, IDWriteTextFormat3,
    };

    #[test]
    fn embedded_font_preserves_variable_weights_and_has_a_system_fallback() -> Result<()> {
        // SAFETY: DirectWrite owns its references. The formats are dropped before the loader.
        unsafe {
            let factory = DWriteCreateFactory::<IDWriteFactory>(DWRITE_FACTORY_TYPE_SHARED)?;
            let fallback = format(&factory, None, 15., 455)?;
            let mut family = [0; 32];
            fallback.GetFontFamilyName(&mut family)?;
            assert!(family.starts_with(w!("Segoe UI").as_wide()));
            if factory.cast::<IDWriteFactory6>().is_err() {
                return Ok(());
            }
            let font = SwitcherFont::register(&factory)?;
            assert_eq!(font.collection.GetFontFamilyCount(), 1);
            for weight in [400, 420, 455, 540, 600] {
                let text = format(&factory, Some(&font), 15., weight)?;
                text.GetFontFamilyName(&mut family)?;
                assert!(family.starts_with(w!("Inter").as_wide()));
                let format = text.cast::<IDWriteTextFormat3>()?;
                let mut axes = [DWRITE_FONT_AXIS_VALUE::default()];
                format.GetFontAxisValues(&mut axes)?;
                assert_eq!(axes[0].axisTag, DWRITE_FONT_AXIS_TAG_WEIGHT);
                assert!((axes[0].value - f32::from(weight)).abs() < f32::EPSILON);
            }
        }
        Ok(())
    }
}

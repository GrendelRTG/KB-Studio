//! The fonts installed on a Windows PC, for Create's font list. Windows has no `fc-list`, so this asks
//! DirectWrite, the font system WebView2 draws text with: a name listed here is one the page can use.
use windows::core::{w, Result, BOOL};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteFontFamily, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
};

/// One family name per line, like `fc-list` gives on Linux. A family that can't be read is left out.
pub fn listing() -> Result<String> {
    // SAFETY: DirectWrite needs no COM set-up, and every out-pointer below is a live local.
    unsafe {
        let factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let mut fonts = None;
        factory.GetSystemFontCollection(&mut fonts, false)?;
        let Some(fonts) = fonts else { return Ok(String::new()) };
        let names: Vec<String> = (0..fonts.GetFontFamilyCount())
            .filter_map(|i| fonts.GetFontFamily(i).and_then(|family| english_name(&family)).ok().flatten())
            .collect();
        Ok(names.join("\n"))
    }
}

/// The family's name, or None for one that can't write English: symbol fonts such as Wingdings, icon fonts,
/// and fonts without Latin letters.
unsafe fn english_name(family: &IDWriteFontFamily) -> Result<Option<String>> {
    let font = family.GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL)?;
    if font.IsSymbolFont().as_bool() {
        return Ok(None);
    }
    for letter in ['A', 'Z', 'a', 'z'] {
        if !font.HasCharacter(letter as u32)?.as_bool() {
            return Ok(None);
        }
    }
    // The English name where there is one, so a design names the font the same way on every computer.
    let names = family.GetFamilyNames()?;
    let (mut index, mut exists) = (0, BOOL(0));
    names.FindLocaleName(w!("en-us"), &mut index, &mut exists)?;
    if !exists.as_bool() {
        index = 0;
    }
    let mut text = vec![0u16; names.GetStringLength(index)? as usize + 1]; // room for the closing zero
    names.GetString(index, &mut text)?;
    text.pop();
    Ok(Some(String::from_utf16_lossy(&text)))
}

#[cfg(test)]
mod tests {
    #[test]
    fn installed_fonts_are_listed_without_symbol_fonts() {
        let listing = super::listing().unwrap();
        let names: Vec<&str> = listing.lines().collect();
        println!("{} families: {names:?}", names.len());
        assert!(names.iter().any(|n| ["Arial", "Tahoma"].contains(n)), "{names:?}");
        assert!(names.iter().all(|n| !n.is_empty() && !n.contains('\0')));
        assert!(!names.iter().any(|n| ["Wingdings", "Webdings", "Symbol", "Marlett"].contains(n)), "{names:?}");
    }
}

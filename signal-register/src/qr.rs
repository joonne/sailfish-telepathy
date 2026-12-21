//! Signal's link for another phone to scan, as a QR code QML can draw.

use qrcode::{Color, QrCode};

/// `text` as QR code rows of 1 (dark) and 0 (light), one per line, without
/// the quiet zone around it. None if it is too long for a QR code.
pub fn rows(text: &str) -> Option<String> {
    let code = QrCode::new(text).ok()?;
    let width = code.width();
    let modules = code.into_colors();
    Some(
        modules
            .chunks(width)
            .map(|row| {
                row.iter()
                    .map(|color| if *color == Color::Dark { '1' } else { '0' })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

//! Minimal JPEG header parsing so JPEG data can be embedded as-is with `/DCTDecode`.

/// Image properties read from a JPEG frame header.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpegInfo {
    /// Width in pixels.
    pub width: u16,
    /// Height in pixels.
    pub height: u16,
    /// Color components: 1 (gray), 3 (YCbCr/RGB), or 4 (CMYK).
    pub components: u8,
    /// Bits per component, usually 8.
    pub bits_per_component: u8,
    /// Adobe APP14 marker present. Adobe CMYK JPEGs store inverted values.
    pub adobe: bool,
    /// Horizontal resolution from the JFIF header, in dots per inch.
    pub dpi: Option<f32>,
    /// EXIF orientation tag, `1` through `8`. `1` when the file has none.
    pub orientation: u8,
}

/// A JPEG header could not be read.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum JpegHeaderError {
    /// The data does not start with a JPEG start-of-image marker.
    #[error("Data is not a JPEG (missing SOI marker)")]
    NotJpeg,
    /// The data ended, or the scan data started, before a frame header was found.
    #[error("JPEG ended before a frame header was found")]
    Truncated,
    /// The frame has a component count other than 1, 3, or 4.
    #[error("Unsupported JPEG component count: {0}")]
    UnsupportedComponents(u8),
    /// The frame uses a sample precision other than 8 bits, which `/DCTDecode` cannot embed.
    #[error("Unsupported JPEG bit depth: {0}")]
    UnsupportedBitDepth(u8),
}

/// Reads the size and color layout of a JPEG from its headers, without decoding the image.
///
/// # Errors
/// Returns a [`JpegHeaderError`] if `data` is not a JPEG, has no frame header before the image
/// data, or uses an unsupported number of color components.
pub fn read_jpeg_info(data: &[u8]) -> Result<JpegInfo, JpegHeaderError> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return Err(JpegHeaderError::NotJpeg);
    }
    let mut adobe = false;
    let mut dpi = None;
    let mut orientation = 1;
    let mut pos = 2;
    loop {
        while pos < data.len() && data[pos] == 0xFF {
            pos += 1;
        }
        let marker = *data.get(pos).ok_or(JpegHeaderError::Truncated)?;
        pos += 1;
        // Standalone markers carry no length field.
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        let len_bytes = data.get(pos..pos + 2).ok_or(JpegHeaderError::Truncated)?;
        let segment_len = u16::from_be_bytes([len_bytes[0], len_bytes[1]]) as usize;
        if segment_len < 2 {
            return Err(JpegHeaderError::Truncated);
        }
        let segment = data
            .get(pos + 2..pos + segment_len)
            .ok_or(JpegHeaderError::Truncated)?;
        match marker {
            0xEE if segment.starts_with(b"Adobe") => adobe = true,
            0xE0 if segment.starts_with(b"JFIF\0") => dpi = jfif_dpi(&segment[5..]),
            0xE1 if segment.starts_with(b"Exif\0\0") => {
                orientation = exif_orientation(&segment[6..]).unwrap_or(1);
            }
            // SOF0..SOF15, excluding DHT (C4), JPG (C8) and DAC (CC).
            0xC0..=0xCF if !matches!(marker, 0xC4 | 0xC8 | 0xCC) => {
                if segment.len() < 6 {
                    return Err(JpegHeaderError::Truncated);
                }
                let components = segment[5];
                if !matches!(components, 1 | 3 | 4) {
                    return Err(JpegHeaderError::UnsupportedComponents(components));
                }
                return Ok(JpegInfo {
                    bits_per_component: segment[0],
                    height: u16::from_be_bytes([segment[1], segment[2]]),
                    width: u16::from_be_bytes([segment[3], segment[4]]),
                    components,
                    adobe,
                    dpi,
                    orientation,
                });
            }
            0xDA | 0xD9 => return Err(JpegHeaderError::Truncated),
            _ => {}
        }
        pos += segment_len;
    }
}

/// Reads the density from the body of a JFIF APP0 segment (after the `JFIF\0` identifier).
fn jfif_dpi(jfif: &[u8]) -> Option<f32> {
    let [_major, _minor, units, x_hi, x_lo, ..] = *jfif else {
        return None;
    };
    let density = f32::from(u16::from_be_bytes([x_hi, x_lo]));
    match units {
        1 if density > 0.0 => Some(density),
        2 if density > 0.0 => Some(density * 2.54),
        // 0 means the density is only an aspect ratio.
        _ => None,
    }
}

/// Reads the orientation tag (0x0112) from IFD0 of a TIFF-structured EXIF block.
fn exif_orientation(tiff: &[u8]) -> Option<u8> {
    let read_u16 = |at: usize| -> Option<u16> {
        let bytes = [*tiff.get(at)?, *tiff.get(at + 1)?];
        match &tiff[..2] {
            b"II" => Some(u16::from_le_bytes(bytes)),
            b"MM" => Some(u16::from_be_bytes(bytes)),
            _ => None,
        }
    };
    let read_u32 = |at: usize| -> Option<u32> {
        let first = u32::from(read_u16(at)?);
        let second = u32::from(read_u16(at + 2)?);
        match &tiff[..2] {
            b"II" => Some(second << 16 | first),
            _ => Some(first << 16 | second),
        }
    };
    if tiff.len() < 8 || read_u16(2)? != 42 {
        return None;
    }
    let ifd = read_u32(4)? as usize;
    let entries = read_u16(ifd)? as usize;
    (0..entries)
        .map(|i| ifd + 2 + i * 12)
        .find(|&entry| read_u16(entry) == Some(0x0112))
        .and_then(|entry| read_u16(entry + 8))
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| (1..=8).contains(value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_jpeg() {
        assert_eq!(
            read_jpeg_info(b"\x89PNG\r\n"),
            Err(JpegHeaderError::NotJpeg)
        );
    }

    #[test]
    fn reads_sof0() {
        let data: Vec<u8> = vec![
            0xFF, 0xD8, // SOI
            0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00, // APP0 stub
            0xFF, 0xC0, 0x00, 0x11, 0x08, 0x03, 0xA8, 0x02, 0xA0,
            0x03, // SOF0 672x936, 3 comps
            0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01,
        ];
        let info = read_jpeg_info(&data).unwrap();
        assert_eq!(info.width, 672);
        assert_eq!(info.height, 936);
        assert_eq!(info.components, 3);
        assert_eq!(info.bits_per_component, 8);
        assert!(!info.adobe);
        assert_eq!(info.orientation, 1);
        assert_eq!(info.dpi, None);
    }

    fn with_segments(segments: &[&[u8]]) -> Vec<u8> {
        let mut data = vec![0xFF, 0xD8];
        for segment in segments {
            data.extend_from_slice(segment);
        }
        data.extend_from_slice(&[
            0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x00, 0x01, 0x00, 0x01, 0x01, 0x01, 0x11, 0x00,
        ]);
        data
    }

    #[test]
    fn reads_jfif_dpi() {
        let app0: &[u8] = &[
            0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0, 1, 2, 1, 0x00, 0x48, 0x00, 0x48, 0,
            0,
        ];
        assert_eq!(
            read_jpeg_info(&with_segments(&[app0])).unwrap().dpi,
            Some(72.0)
        );
    }

    #[test]
    fn reads_exif_orientation_both_byte_orders() {
        let little: &[u8] = &[
            0xFF, 0xE1, 0x00, 0x22, b'E', b'x', b'i', b'f', 0, 0, b'I', b'I', 42, 0, 8, 0, 0, 0, 1,
            0, 0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
        ];
        let big: &[u8] = &[
            0xFF, 0xE1, 0x00, 0x22, b'E', b'x', b'i', b'f', 0, 0, b'M', b'M', 0, 42, 0, 0, 0, 8, 0,
            1, 0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 8, 0, 0, 0, 0, 0, 0,
        ];
        assert_eq!(
            read_jpeg_info(&with_segments(&[little]))
                .unwrap()
                .orientation,
            6
        );
        assert_eq!(
            read_jpeg_info(&with_segments(&[big])).unwrap().orientation,
            8
        );
    }
}

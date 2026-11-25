//! Minimal JPEG header parsing so JPEG data can be embedded as-is with `/DCTDecode`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpegInfo {
    pub width: u16,
    pub height: u16,
    pub components: u8,
    pub bits_per_component: u8,
    /// Adobe APP14 marker present. Adobe CMYK JPEGs store inverted values.
    pub adobe: bool,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum JpegHeaderError {
    #[error("Data is not a JPEG (missing SOI marker)")]
    NotJpeg,
    #[error("JPEG ended before a frame header was found")]
    Truncated,
    #[error("Unsupported JPEG component count: {0}")]
    UnsupportedComponents(u8),
}

pub fn read_jpeg_info(data: &[u8]) -> Result<JpegInfo, JpegHeaderError> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return Err(JpegHeaderError::NotJpeg);
    }
    let mut adobe = false;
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
                });
            }
            0xDA | 0xD9 => return Err(JpegHeaderError::Truncated),
            _ => {}
        }
        pos += segment_len;
    }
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
    }
}

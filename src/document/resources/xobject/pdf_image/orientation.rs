use crate::graphics::primitives::ctm::CurTransMat;

/// How the stored pixels must be turned to display the image upright, as given by the EXIF
/// orientation tag.
///
/// Rotations are clockwise, matching EXIF. The image is never re-encoded; the orientation is
/// applied when the image is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageOrientation {
    /// EXIF 1: stored upright.
    #[default]
    Normal,
    /// EXIF 2: mirrored left to right.
    FlipHorizontal,
    /// EXIF 3: rotated 180 degrees.
    Rotate180,
    /// EXIF 4: mirrored top to bottom.
    FlipVertical,
    /// EXIF 5: mirrored left to right, then rotated 270 degrees.
    Transpose,
    /// EXIF 6: rotated 90 degrees.
    Rotate90,
    /// EXIF 7: mirrored left to right, then rotated 90 degrees.
    Transverse,
    /// EXIF 8: rotated 270 degrees.
    Rotate270,
}

impl ImageOrientation {
    /// Maps an EXIF orientation value (`1..=8`). Anything else is treated as upright.
    pub fn from_exif(value: u8) -> Self {
        match value {
            2 => Self::FlipHorizontal,
            3 => Self::Rotate180,
            4 => Self::FlipVertical,
            5 => Self::Transpose,
            6 => Self::Rotate90,
            7 => Self::Transverse,
            8 => Self::Rotate270,
            _ => Self::Normal,
        }
    }
    /// Returns `true` if the displayed image is the stored image turned on its side, so its
    /// width and height are swapped.
    pub fn swaps_dimensions(&self) -> bool {
        matches!(
            self,
            Self::Transpose | Self::Rotate90 | Self::Transverse | Self::Rotate270
        )
    }
    /// The transform that maps the image's unit square onto itself so the stored pixels show
    /// upright. It is applied before the image is scaled to its displayed size.
    pub(crate) fn unit_square_transform(&self) -> CurTransMat {
        CurTransMat::Raw(match self {
            Self::Normal => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            Self::FlipHorizontal => [-1.0, 0.0, 0.0, 1.0, 1.0, 0.0],
            Self::Rotate180 => [-1.0, 0.0, 0.0, -1.0, 1.0, 1.0],
            Self::FlipVertical => [1.0, 0.0, 0.0, -1.0, 0.0, 1.0],
            Self::Transpose => [0.0, -1.0, -1.0, 0.0, 1.0, 1.0],
            Self::Rotate90 => [0.0, -1.0, 1.0, 0.0, 0.0, 1.0],
            Self::Transverse => [0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
            Self::Rotate270 => [0.0, 1.0, -1.0, 0.0, 1.0, 0.0],
        })
    }
}

impl From<image::metadata::Orientation> for ImageOrientation {
    fn from(value: image::metadata::Orientation) -> Self {
        Self::from_exif(value.to_exif())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(orientation: ImageOrientation, (x, y): (f32, f32)) -> (f32, f32) {
        let [a, b, c, d, e, f]: [f32; 6] = orientation.unit_square_transform().into();
        (a * x + c * y + e, b * x + d * y + f)
    }

    /// Where the stored image's top-left pixel ends up. PDF's y axis points up, so the top-left
    /// corner of the unit square is `(0, 1)`.
    #[test]
    fn stored_top_left_lands_where_exif_says() {
        use ImageOrientation::*;
        let top_left = (0.0, 1.0);
        assert_eq!(apply(Normal, top_left), (0.0, 1.0));
        assert_eq!(apply(FlipHorizontal, top_left), (1.0, 1.0));
        assert_eq!(apply(Rotate180, top_left), (1.0, 0.0));
        assert_eq!(apply(FlipVertical, top_left), (0.0, 0.0));
        assert_eq!(apply(Transpose, top_left), (0.0, 1.0));
        assert_eq!(apply(Rotate90, top_left), (1.0, 1.0));
        assert_eq!(apply(Transverse, top_left), (1.0, 0.0));
        assert_eq!(apply(Rotate270, top_left), (0.0, 0.0));
    }

    #[test]
    fn exif_round_trip() {
        for value in 1..=8 {
            let orientation = ImageOrientation::from_exif(value);
            let via_image: ImageOrientation = image::metadata::Orientation::from_exif(value)
                .unwrap()
                .into();
            assert_eq!(orientation, via_image);
        }
    }
}

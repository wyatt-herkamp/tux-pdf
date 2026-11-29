/// Splits interleaved pixels whose last channel is alpha into separate color and alpha buffers.
///
/// `channels` counts the alpha channel, and `bytes_per_sample` is 1 for 8-bit or 2 for 16-bit
/// data.
pub(crate) fn split_alpha(
    data: &[u8],
    channels: usize,
    bytes_per_sample: usize,
) -> (Vec<u8>, Vec<u8>) {
    let pixel_size = channels * bytes_per_sample;
    let color_size = pixel_size - bytes_per_sample;
    let pixel_count = data.len() / pixel_size;
    let mut color = Vec::with_capacity(pixel_count * color_size);
    let mut alpha = Vec::with_capacity(pixel_count * bytes_per_sample);
    for pixel in data.chunks_exact(pixel_size) {
        let (pixel_color, pixel_alpha) = pixel.split_at(color_size);
        color.extend_from_slice(pixel_color);
        alpha.extend_from_slice(pixel_alpha);
    }
    (color, alpha)
}

/// The `image` crate hands out 16-bit samples in native byte order, but PDF requires big-endian.
pub(crate) fn u16_samples_to_big_endian(data: &mut [u8]) {
    if cfg!(target_endian = "little") {
        for sample in data.as_chunks_mut::<2>().0 {
            sample.swap(0, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_rgba8() {
        let (rgb, alpha) = split_alpha(&[1, 2, 3, 4, 5, 6, 7, 8], 4, 1);
        assert_eq!(rgb, [1, 2, 3, 5, 6, 7]);
        assert_eq!(alpha, [4, 8]);
    }

    #[test]
    fn split_la16() {
        let (gray, alpha) = split_alpha(&[1, 2, 3, 4, 5, 6, 7, 8], 2, 2);
        assert_eq!(gray, [1, 2, 5, 6]);
        assert_eq!(alpha, [3, 4, 7, 8]);
    }
}

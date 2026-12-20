//! Premultiplied area-averaging downscale for alpha-channel UI icons.

/// Scales a square straight-alpha BGRA image to `target_size` as premultiplied BGRA.
///
/// Premultiplying before averaging keeps transparent pixels from bleeding dark fringes into
/// rounded edges and guarantees every output channel satisfies `channel <= alpha` for
/// `GdiAlphaBlend`.
#[must_use]
pub fn downscale_bgra_to_premultiplied(
    source: &[u8],
    source_size: usize,
    target_size: usize,
) -> Vec<u8> {
    if source_size == 0 || target_size == 0 {
        return Vec::new();
    }
    let expected = source_size
        .checked_mul(source_size)
        .and_then(|pixels| pixels.checked_mul(4));
    if expected != Some(source.len()) {
        return Vec::new();
    }
    let Some(output_len) = target_size
        .checked_mul(target_size)
        .and_then(|pixels| pixels.checked_mul(4))
    else {
        return Vec::new();
    };
    let mut output = vec![0_u8; output_len];
    let src_len = u64::try_from(source_size).unwrap_or(1);
    let dst_len = u64::try_from(target_size).unwrap_or(1);
    let total_weight = u128::from(src_len) * u128::from(src_len);
    for row in 0..target_size {
        let (y_start, y_end, first_row, last_row) = axis_span(row, src_len, dst_len);
        for col in 0..target_size {
            let (x_start, x_end, first_col, last_col) = axis_span(col, src_len, dst_len);
            let (mut sum_b, mut sum_g, mut sum_r, mut sum_a) = (0_u128, 0_u128, 0_u128, 0_u128);
            for src_row in first_row..=last_row {
                let row_weight = overlap(src_row, dst_len, y_start, y_end);
                let row_offset = src_row * source_size * 4;
                for src_col in first_col..=last_col {
                    let col_weight = overlap(src_col, dst_len, x_start, x_end);
                    let weight = u128::from(col_weight) * u128::from(row_weight);
                    let offset = row_offset + src_col * 4;
                    let alpha = u128::from(source[offset + 3]);
                    sum_b += u128::from(source[offset]) * alpha * weight;
                    sum_g += u128::from(source[offset + 1]) * alpha * weight;
                    sum_r += u128::from(source[offset + 2]) * alpha * weight;
                    sum_a += alpha * weight;
                }
            }
            let alpha = rounded_channel(sum_a, total_weight);
            let denom = total_weight * 255;
            let out = (row * target_size + col) * 4;
            output[out] = rounded_channel(sum_b, denom).min(alpha);
            output[out + 1] = rounded_channel(sum_g, denom).min(alpha);
            output[out + 2] = rounded_channel(sum_r, denom).min(alpha);
            output[out + 3] = alpha;
        }
    }
    output
}

fn axis_span(index: usize, src_len: u64, dst_len: u64) -> (u64, u64, usize, usize) {
    let position = u64::try_from(index).unwrap_or_default();
    let start = position * src_len;
    let end = (position + 1) * src_len;
    let first = usize::try_from(start / dst_len).unwrap_or_default();
    let last = usize::try_from((end - 1) / dst_len).unwrap_or_default();
    (start, end, first, last)
}

fn overlap(source_index: usize, dst_len: u64, start: u64, end: u64) -> u64 {
    let position = u64::try_from(source_index).unwrap_or_default();
    let cell_start = position.saturating_mul(dst_len);
    let cell_end = (position + 1).saturating_mul(dst_len);
    cell_end.min(end).saturating_sub(cell_start.max(start))
}

fn rounded_channel(numerator: u128, denominator: u128) -> u8 {
    let value = (numerator + denominator / 2) / denominator;
    u8::try_from(value.min(255)).unwrap_or(255)
}

#[cfg(test)]
mod tests {
    use super::downscale_bgra_to_premultiplied;

    #[test]
    fn transparent_neighbors_do_not_darken_premultiplied_edges() {
        let mut source = vec![0_u8; 4 * 4 * 4];
        for y in 0..4 {
            for x in 0..2 {
                let offset = (y * 4 + x) * 4;
                source[offset..offset + 4].copy_from_slice(&[200, 120, 40, 255]);
            }
        }
        let scaled = downscale_bgra_to_premultiplied(&source, 4, 1);
        assert_eq!(scaled, vec![100, 60, 20, 128]);
    }

    #[test]
    fn non_integer_downscale_preserves_symmetry_and_premultiplied_bounds() {
        let size = 64;
        let mut source = vec![0_u8; size * size * 4];
        for y in 4..size - 4 {
            for x in 4..size - 4 {
                let offset = (y * size + x) * 4;
                let alpha = if y == 4 || y == size - 5 || x == 4 || x == size - 5 {
                    140
                } else {
                    255
                };
                source[offset..offset + 4].copy_from_slice(&[240, 180, 90, alpha]);
            }
        }
        for target in [20, 25, 30, 40, 42] {
            let scaled = downscale_bgra_to_premultiplied(&source, size, target);
            assert_eq!(scaled.len(), target * target * 4);
            for pixel in scaled.chunks_exact(4) {
                assert!(pixel[0] <= pixel[3]);
                assert!(pixel[1] <= pixel[3]);
                assert!(pixel[2] <= pixel[3]);
            }
            for y in 0..target {
                for x in 0..target / 2 {
                    let left = (y * target + x) * 4;
                    let right = (y * target + (target - 1 - x)) * 4;
                    assert_eq!(scaled[left..left + 4], scaled[right..right + 4]);
                }
            }
        }
    }
}

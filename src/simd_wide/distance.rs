use wide::f32x8;

/// Euclidean distance (SIMD, wide crate)
#[inline]
pub fn euclidean_distance(a: &[f32], b: &[f32]) -> f32 {
    let (a_chunks, a_remainder) = a.split_at(a.len() - a.len() % 8);
    let (b_chunks, b_remainder) = b.split_at(b.len() - b.len() % 8);

    let mut acc = f32x8::ZERO;

    for (a_chunk, b_chunk) in a_chunks.chunks(8).zip(b_chunks.chunks(8)) {
        let va = f32x8::from(<[f32; 8]>::try_from(a_chunk).unwrap());
        let vb = f32x8::from(<[f32; 8]>::try_from(b_chunk).unwrap());
        let diff = va - vb;
        acc += diff * diff;
    }

    // horizontal sum
    let arr: [f32; 8] = acc.into();
    let simd_sum: f32 = arr.iter().sum();

    let remainder_sum: f32 = a_remainder
        .iter()
        .zip(b_remainder.iter())
        .map(|(x, y)| {
            let diff = x - y;
            diff * diff
        })
        .sum();

    (simd_sum + remainder_sum).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_euclidean_distance() {
        let a = vec![0.0, 0.0, 0.0];
        let b = vec![3.0, 4.0, 0.0];
        // sqrt(9 + 16) = 5
        assert!((euclidean_distance(&a, &b) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn test_euclidean_distance_large() {
        let a = vec![0.0; 100];
        let b = vec![1.0; 100];
        // sqrt(100) = 10
        assert!((euclidean_distance(&a, &b) - 10.0).abs() < 1e-5);
    }

    #[test]
    fn test_euclidean_distance_same_point() {
        let a = vec![1.0, 2.0, 3.0];
        let b = vec![1.0, 2.0, 3.0];
        assert!((euclidean_distance(&a, &b) - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_euclidean_distance_exact_chunk() {
        let a = vec![0.0; 8];
        let b = vec![1.0; 8];
        // sqrt(8) ≈ 2.828
        assert!((euclidean_distance(&a, &b) - 8.0_f32.sqrt()).abs() < 1e-6);
    }
}

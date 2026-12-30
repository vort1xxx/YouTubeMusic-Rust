//! Shared vector-style icon renderer for the native window and PE resource.
pub fn rgba(size: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    const N: u32 = 4;
    for y in 0..size {
        for x in 0..size {
            let mut covered = 0u32;
            let mut white = 0u32;
            for sy in 0..N {
                for sx in 0..N {
                    let px = (x as f64 + (sx as f64 + 0.5) / N as f64) / size as f64;
                    let py = (y as f64 + (sy as f64 + 0.5) / N as f64) / size as f64;
                    let r = ((px - 0.5).powi(2) + (py - 0.5).powi(2)).sqrt();
                    if r <= 0.475 {
                        covered += 1;
                        let triangle = px >= 0.423 && px <= 0.625
                            && (py - 0.5).abs() <= (0.625 - px) * 0.58;
                        if (0.282..=0.317).contains(&r) || triangle {
                            white += 1;
                        }
                    }
                }
            }
            if covered == 0 {
                pixels.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                let red = [255u32, 0, 51];
                for channel in red {
                    pixels.push(((channel * (covered - white) + 255 * white + covered / 2) / covered) as u8);
                }
                pixels.push(((255 * covered + N * N / 2) / (N * N)) as u8);
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    #[test]
    fn rgba_dimensions_and_transparency() {
        let data = super::rgba(32);
        assert_eq!(data.len(), 32 * 32 * 4);
        assert_eq!(&data[0..4], &[0, 0, 0, 0]);
        let center = (16 * 32 + 16) * 4;
        assert_eq!(&data[center..center + 4], &[255, 255, 255, 255]);
    }
}

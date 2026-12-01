use smithay::utils::{Logical, Point, Rectangle, Size};

/// Input window descriptor for messy (Exposé-style) overview layout.
#[derive(Debug, Clone, Copy)]
pub struct MessyWindowInput {
    /// Deterministic identifier used only for subtle organic jitter.
    pub id: u64,
    /// Visual tile size in logical pixels.
    pub size: Size<f64, Logical>,
}

/// Computed target placement for a window in messy overview.
#[derive(Debug, Clone, Copy)]
pub struct MessyWindowPlacement {
    pub target_rect: Rectangle<f64, Logical>,
    pub scale: f64,
}

/// Deterministic pseudo-random float in `[-1.0, 1.0]` from a u64 seed.
fn signed_hash(seed: u64, salt: u64) -> f64 {
    let mut x = seed.wrapping_add(salt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    let unit = (x >> 11) as f64 / ((1u64 << 53) as f64);
    unit * 2.0 - 1.0
}

/// Pack windows into an organic, non-overlapping macOS Mission Control / Exposé layout.
pub fn compute_messy_layout(
    windows: &[MessyWindowInput],
    view_size: Size<f64, Logical>,
) -> Vec<MessyWindowPlacement> {
    if windows.is_empty() || view_size.w <= 0.0 || view_size.h <= 0.0 {
        return Vec::new();
    }

    let margin_x = view_size.w * 0.045;
    let margin_y = view_size.h * 0.055;
    let gap = (view_size.w.min(view_size.h) * 0.025).clamp(18.0, 34.0);
    let avail_w = (view_size.w - 2.0 * margin_x).max(100.0);
    let avail_h = (view_size.h - 2.0 * margin_y).max(100.0);

    // Gently compress extreme area ratios so tiny windows stay legible and huge windows
    // don't dominate, while preserving each window's exact aspect ratio.
    let mut areas: Vec<f64> = windows
        .iter()
        .map(|w| w.size.w.max(1.0) * w.size.h.max(1.0))
        .collect();
    areas.sort_by(|a, b| a.total_cmp(b));
    let median_area = areas[areas.len() / 2].max(1.0);

    let weighted_sizes: Vec<Size<f64, Logical>> = windows
        .iter()
        .map(|w| {
            let bw = w.size.w.max(1.0);
            let bh = w.size.h.max(1.0);
            let area = bw * bh;
            let boost = (median_area / area).powf(0.18).clamp(0.75, 1.35);
            Size::from((bw * boost, bh * boost))
        })
        .collect();

    // Helper: pack weighted sizes at global scale `s` into rows, returning (fits, rows).
    // Each row stores indices into `windows`.
    let pack_at_scale = |s: f64| -> (bool, Vec<Vec<usize>>, Vec<f64>) {
        let mut rows: Vec<Vec<usize>> = Vec::new();
        let mut row_heights: Vec<f64> = Vec::new();
        let mut cur_row: Vec<usize> = Vec::new();
        let mut cur_w = 0.0;
        let mut cur_h = 0.0f64;

        for (i, sz) in weighted_sizes.iter().enumerate() {
            let sw = sz.w * s;
            let sh = sz.h * s;
            if sw > avail_w || sh > avail_h {
                return (false, Vec::new(), Vec::new());
            }

            let next_w = if cur_row.is_empty() {
                sw
            } else {
                cur_w + gap + sw
            };

            if !cur_row.is_empty() && next_w > avail_w {
                rows.push(std::mem::take(&mut cur_row));
                row_heights.push(cur_h);
                cur_w = sw;
                cur_h = sh;
            } else {
                cur_w = next_w;
                cur_h = cur_h.max(sh);
            }
            cur_row.push(i);
        }

        if !cur_row.is_empty() {
            rows.push(cur_row);
            row_heights.push(cur_h);
        }

        let total_h: f64 =
            row_heights.iter().sum::<f64>() + gap * (row_heights.len().saturating_sub(1) as f64);
        (total_h <= avail_h, rows, row_heights)
    };

    // Binary search for the largest scale `s` that fits cleanly inside `avail_w x avail_h`.
    let mut lo = 0.04f64;
    let mut hi = 0.88f64;
    for _ in 0..22 {
        let mid = (lo + hi) * 0.5;
        if pack_at_scale(mid).0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }

    let (_, rows, row_heights) = pack_at_scale(lo);
    if rows.is_empty() {
        return Vec::new();
    }

    let num_rows = rows.len();
    let total_rows_h: f64 =
        row_heights.iter().sum::<f64>() + gap * (num_rows.saturating_sub(1) as f64);
    let extra_y = (avail_h - total_rows_h).max(0.0);
    let row_gap = gap + (extra_y * 0.45 / (num_rows as f64 + 1.0)).min(28.0);
    let used_h = row_heights.iter().sum::<f64>() + row_gap * (num_rows.saturating_sub(1) as f64);
    let mut cur_y = margin_y + ((avail_h - used_h) * 0.5).max(0.0);

    let mut placements = vec![
        MessyWindowPlacement {
            target_rect: Rectangle::default(),
            scale: 1.0,
        };
        windows.len()
    ];

    for (row_idx, row) in rows.iter().enumerate() {
        let row_h = row_heights[row_idx];
        let row_w: f64 = row
            .iter()
            .map(|&i| weighted_sizes[i].w * lo)
            .sum::<f64>()
            + gap * (row.len().saturating_sub(1) as f64);

        let extra_x = (avail_w - row_w).max(0.0);
        // Slight alternating row shift so rows don't align into a rigid grid.
        let row_shift = if num_rows > 1 {
            let dir = if row_idx % 2 == 0 { -1.0 } else { 1.0 };
            dir * (extra_x * 0.18).min(gap * 0.6)
        } else {
            0.0
        };
        let mut cur_x = margin_x + extra_x * 0.5 + row_shift;

        for &i in row {
            let orig_w = windows[i].size.w.max(1.0);
            let win_w = weighted_sizes[i].w * lo;
            let win_h = weighted_sizes[i].h * lo;
            let scale = win_w / orig_w;

            // Organic jitter bounded strictly within available gaps so windows never overlap.
            let max_jx = (gap * 0.25).min(margin_x * 0.4);
            let max_jy = ((row_h - win_h) * 0.35 + row_gap * 0.18).min(20.0);
            let jx = signed_hash(windows[i].id, 1) * max_jx;
            let jy = signed_hash(windows[i].id, 2) * max_jy;

            let x = (cur_x + jx).clamp(margin_x * 0.4, view_size.w - margin_x * 0.4 - win_w);
            let y = (cur_y + (row_h - win_h) * 0.5 + jy)
                .clamp(margin_y * 0.4, view_size.h - margin_y * 0.4 - win_h);

            placements[i] = MessyWindowPlacement {
                target_rect: Rectangle::new(Point::from((x, y)), Size::from((win_w, win_h))),
                scale,
            };

            cur_x += win_w + gap;
        }

        cur_y += row_h + row_gap;
    }

    placements
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_returns_empty() {
        let out = compute_messy_layout(&[], Size::from((1920.0, 1080.0)));
        assert!(out.is_empty());
    }

    #[test]
    fn single_window_preserves_aspect_and_fits() {
        let inputs = [MessyWindowInput {
            id: 42,
            size: Size::from((1600.0, 900.0)),
        }];
        let view = Size::from((1920.0, 1080.0));
        let out = compute_messy_layout(&inputs, view);
        assert_eq!(out.len(), 1);
        let r = out[0].target_rect;
        assert!(r.loc.x >= 0.0 && r.loc.y >= 0.0);
        assert!(r.loc.x + r.size.w <= view.w && r.loc.y + r.size.h <= view.h);
        let aspect_in = 1600.0 / 900.0;
        let aspect_out = r.size.w / r.size.h;
        assert!((aspect_in - aspect_out).abs() < 1e-6);
    }

    #[test]
    fn many_windows_no_overlap_and_aspect_preserved() {
        let sizes = [
            (1200.0, 800.0),
            (1100.0, 720.0),
            (1150.0, 760.0),
            (520.0, 380.0),
            (600.0, 420.0),
            (1050.0, 780.0),
            (640.0, 440.0),
            (620.0, 400.0),
            (580.0, 420.0),
            (610.0, 430.0),
            (630.0, 390.0),
            (590.0, 410.0),
            (600.0, 415.0),
        ];
        let inputs: Vec<_> = sizes
            .iter()
            .enumerate()
            .map(|(i, &(w, h))| MessyWindowInput {
                id: (i as u64) + 100,
                size: Size::from((w, h)),
            })
            .collect();
        let view = Size::from((1920.0, 1080.0));
        let out = compute_messy_layout(&inputs, view);
        assert_eq!(out.len(), inputs.len());

        for (i, p) in out.iter().enumerate() {
            let r = p.target_rect;
            assert!(r.loc.x >= 0.0 && r.loc.y >= 0.0);
            assert!(r.loc.x + r.size.w <= view.w && r.loc.y + r.size.h <= view.h);

            let aspect_in = inputs[i].size.w / inputs[i].size.h;
            let aspect_out = r.size.w / r.size.h;
            assert!((aspect_in - aspect_out).abs() < 1e-6);

            for (j, q) in out.iter().enumerate().skip(i + 1) {
                let a = r;
                let b = q.target_rect;
                let overlap_x = a.loc.x < b.loc.x + b.size.w && b.loc.x < a.loc.x + a.size.w;
                let overlap_y = a.loc.y < b.loc.y + b.size.h && b.loc.y < a.loc.y + a.size.h;
                assert!(
                    !(overlap_x && overlap_y),
                    "windows {i} and {j} overlapped: {a:?} vs {b:?}"
                );
            }
        }
    }
}

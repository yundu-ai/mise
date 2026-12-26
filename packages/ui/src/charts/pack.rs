//! Deterministic greedy circle packing used by [`super::BubblePack`].

/// One laid-out circle, in container pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PackedCircle {
    /// Centre x.
    pub cx: f32,
    /// Centre y.
    pub cy: f32,
    /// Radius (proportional to `sqrt(weight)`).
    pub r: f32,
}

impl PackedCircle {
    /// `true` when `(x, y)` lies inside the circle.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let (dx, dy) = (x - self.cx, y - self.cy);
        dx * dx + dy * dy <= self.r * self.r
    }
}

#[derive(Clone, Copy)]
struct Raw {
    x: f64,
    y: f64,
    r: f64,
}

/// Packs one circle per weight into a `width × height` box, keeping at least `gap` pixels
/// between neighbours.
///
/// Radii are proportional to `sqrt(weight)` (area ∝ weight); non-finite or negative weights
/// become zero-radius circles at the centre. The largest circle is placed first at the
/// centre, every following one greedily at the tangent position closest to the centre that
/// overlaps nothing. The result is uniformly scaled to fit and centred. Output order matches
/// input order. The algorithm is fully deterministic.
pub fn pack_circles(weights: &[f64], width: f32, height: f32, gap: f32) -> Vec<PackedCircle> {
    let width = f64::from(if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    });
    let height = f64::from(if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    });
    let gap = f64::from(if gap.is_finite() { gap.max(0.0) } else { 0.0 });
    let radii: Vec<f64> = weights
        .iter()
        .map(|w| {
            if w.is_finite() && *w > 0.0 {
                w.sqrt()
            } else {
                0.0
            }
        })
        .collect();
    let max_r = radii.iter().copied().fold(0.0_f64, f64::max);
    if max_r <= 0.0 || width <= 0.0 || height <= 0.0 {
        return radii
            .iter()
            .map(|_| PackedCircle {
                cx: (width * 0.5) as f32,
                cy: (height * 0.5) as f32,
                r: 0.0,
            })
            .collect();
    }
    let radii: Vec<f64> = radii.iter().map(|r| r / max_r).collect();

    // The gap is specified in output pixels but packing happens in normalised units, so
    // iterate: pack, measure the scale, convert the gap and repack.
    let mut raw_gap = 0.0;
    let mut placed = place_all(&radii, raw_gap);
    for _ in 0..4 {
        let scale = fit_scale(&placed, width, height);
        raw_gap = gap / scale;
        placed = place_all(&radii, raw_gap);
    }
    let scale = fit_scale(&placed, width, height);
    let (min_x, min_y, max_x, max_y) = bounds(&placed);
    let off_x = (width - (max_x - min_x) * scale) * 0.5 - min_x * scale;
    let off_y = (height - (max_y - min_y) * scale) * 0.5 - min_y * scale;
    placed
        .iter()
        .map(|c| PackedCircle {
            cx: (c.x * scale + off_x) as f32,
            cy: (c.y * scale + off_y) as f32,
            r: (c.r * scale) as f32,
        })
        .collect()
}

/// Index of the first circle containing `(x, y)`, if any.
pub fn hit_test(circles: &[PackedCircle], x: f32, y: f32) -> Option<usize> {
    circles.iter().position(|c| c.r > 0.0 && c.contains(x, y))
}

fn fit_scale(placed: &[Raw], width: f64, height: f64) -> f64 {
    let (min_x, min_y, max_x, max_y) = bounds(placed);
    let (bw, bh) = ((max_x - min_x).max(1e-9), (max_y - min_y).max(1e-9));
    (width / bw).min(height / bh)
}

fn bounds(placed: &[Raw]) -> (f64, f64, f64, f64) {
    placed.iter().filter(|c| c.r > 0.0).fold(
        (f64::MAX, f64::MAX, f64::MIN, f64::MIN),
        |(a, b, c, d), p| {
            (
                a.min(p.x - p.r),
                b.min(p.y - p.r),
                c.max(p.x + p.r),
                d.max(p.y + p.r),
            )
        },
    )
}

fn place_all(radii: &[f64], gap: f64) -> Vec<Raw> {
    let mut order: Vec<usize> = (0..radii.len()).collect();
    // Stable sort keeps equal radii in input order -> deterministic.
    order.sort_by(|a, b| radii[*b].total_cmp(&radii[*a]));
    let mut out = vec![
        Raw {
            x: 0.0,
            y: 0.0,
            r: 0.0
        };
        radii.len()
    ];
    let mut done: Vec<Raw> = Vec::with_capacity(radii.len());
    for idx in order {
        let r = radii[idx];
        let c = if r <= 0.0 {
            Raw {
                x: 0.0,
                y: 0.0,
                r: 0.0,
            }
        } else if done.is_empty() {
            Raw { x: 0.0, y: 0.0, r }
        } else {
            best_spot(&done, r, gap)
        };
        if r > 0.0 {
            done.push(c);
        }
        out[idx] = c;
    }
    out
}

fn fits(done: &[Raw], x: f64, y: f64, r: f64, gap: f64) -> bool {
    done.iter()
        .all(|o| ((x - o.x).powi(2) + (y - o.y).powi(2)).sqrt() >= o.r + r + gap - 1e-9)
}

fn best_spot(done: &[Raw], r: f64, gap: f64) -> Raw {
    let mut best: Option<(f64, f64, f64)> = None;
    let mut consider = |x: f64, y: f64| {
        if fits(done, x, y, r, gap) {
            let d = x * x + y * y;
            if best.is_none_or(|(bd, _, _)| d < bd - 1e-12) {
                best = Some((d, x, y));
            }
        }
    };
    for (i, a) in done.iter().enumerate() {
        for b in &done[i + 1..] {
            for [x, y] in tangent_both(a, b, r, gap) {
                consider(x, y);
            }
        }
        for k in 0..12 {
            let ang = f64::from(k) * std::f64::consts::TAU / 12.0;
            let d = a.r + r + gap;
            consider(a.x + d * ang.cos(), a.y + d * ang.sin());
        }
    }
    match best {
        Some((_, x, y)) => Raw { x, y, r },
        None => {
            // Unreachable in practice: the far side of the bounding box is always free.
            let far = done.iter().map(|o| o.x + o.r).fold(f64::MIN, f64::max);
            Raw {
                x: far + gap + r,
                y: 0.0,
                r,
            }
        }
    }
}

/// Positions where a circle of radius `r` touches both `a` and `b` (with `gap`).
fn tangent_both(a: &Raw, b: &Raw, r: f64, gap: f64) -> Vec<[f64; 2]> {
    let (da, db) = (a.r + r + gap, b.r + r + gap);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let d = (dx * dx + dy * dy).sqrt();
    if d <= 1e-12 || d > da + db || d < (da - db).abs() {
        return Vec::new();
    }
    let along = (da * da - db * db + d * d) / (2.0 * d);
    let h = (da * da - along * along).max(0.0).sqrt();
    let (ux, uy) = (dx / d, dy / d);
    let (px, py) = (a.x + along * ux, a.y + along * uy);
    vec![[px - h * uy, py + h * ux], [px + h * uy, py - h * ux]]
}

//! Deterministic area-proportional bubble packing geometry and hierarchy lookup.

use super::{BubbleItem, BubblePlacement};

const GOLDEN_ANGLE: f32 = 2.399_963_2;
const RELAX_STEPS: usize = 180;
const SEPARATE_STEPS: usize = 80;

#[derive(Clone, Copy)]
struct Disk {
    orig_idx: usize,
    x: f32,
    y: f32,
    r: f32,
}

/// Deterministic area-proportional bubble packing fitted inside `(width, height)`.
pub fn pack_bubbles(
    items: &[BubbleItem],
    width: f32,
    height: f32,
    padding: f32,
) -> Vec<BubblePlacement> {
    if items.is_empty() {
        return Vec::new();
    }
    let w = if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    };
    let h = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    let pad = if padding.is_finite() {
        padding.max(0.0)
    } else {
        0.0
    };
    let (mid_x, mid_y) = (w * 0.5, h * 0.5);
    let mut out: Vec<_> = items
        .iter()
        .map(|it| BubblePlacement {
            id: it.id.clone(),
            label: it.label.clone(),
            value: it.value,
            cx: mid_x,
            cy: mid_y,
            r: 0.0,
            color: it.color,
        })
        .collect();
    if w <= 0.0 || h <= 0.0 {
        return out;
    }

    let mut disks: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(orig_idx, it)| {
            (it.value.is_finite() && it.value > 0.0).then_some(Disk {
                orig_idx,
                x: 0.0,
                y: 0.0,
                r: it.value.sqrt() as f32,
            })
        })
        .collect();
    if disks.is_empty() {
        return out;
    }
    if disks.len() == 1 {
        out[disks[0].orig_idx].r = w.min(h) * 0.5;
        return out;
    }

    disks.sort_by(|a, b| {
        b.r.total_cmp(&a.r)
            .then_with(|| a.orig_idx.cmp(&b.orig_idx))
    });
    let step = disks[0].r * 1.15;
    for (k, d) in disks.iter_mut().enumerate().skip(1) {
        let (ang, dist) = (k as f32 * GOLDEN_ANGLE, step * (k as f32).sqrt());
        d.x = dist * ang.cos();
        d.y = dist * ang.sin();
    }
    let base_gap = disks[0].r * 0.04;
    for _ in 0..RELAX_STEPS {
        for d in &mut disks {
            d.x *= 0.965;
            d.y *= 0.965;
        }
        separate_pairs(&mut disks, base_gap);
    }
    for _ in 0..SEPARATE_STEPS {
        if !separate_pairs(&mut disks, base_gap) {
            break;
        }
    }

    let (min_x, max_x, min_y, max_y) = disk_bounds(&disks);
    let (bx_c, by_c) = ((min_x + max_x) * 0.5, (min_y + max_y) * 0.5);
    let mut scale = (w / (max_x - min_x).max(1e-4)).min(h / (max_y - min_y).max(1e-4));
    let base_disks = disks.clone();
    for attempt in 0..10 {
        for (dst, src) in disks.iter_mut().zip(&base_disks) {
            dst.x = mid_x + (src.x - bx_c) * scale;
            dst.y = mid_y + (src.y - by_c) * scale;
            dst.r = src.r * scale;
        }
        let eff_pad = if attempt < 8 { pad } else { 0.0 };
        let mut clean = false;
        for _ in 0..SEPARATE_STEPS {
            let moved = separate_pairs(&mut disks, eff_pad);
            for d in &mut disks {
                d.x = d.x.clamp(d.r, (w - d.r).max(d.r));
                d.y = d.y.clamp(d.r, (h - d.r).max(d.r));
            }
            if !moved {
                clean = true;
                break;
            }
        }
        if clean && !has_overlap(&disks, eff_pad) {
            break;
        }
        scale *= 0.92;
    }

    // Rigid shift centers the cluster inside (w, h) without altering pairwise distances.
    let (min_x, max_x, min_y, max_y) = disk_bounds(&disks);
    let shift_x = (mid_x - (min_x + max_x) * 0.5).clamp(-min_x, (w - max_x).max(-min_x));
    let shift_y = (mid_y - (min_y + max_y) * 0.5).clamp(-min_y, (h - max_y).max(-min_y));
    for d in disks {
        out[d.orig_idx].cx = d.x + shift_x;
        out[d.orig_idx].cy = d.y + shift_y;
        out[d.orig_idx].r = d.r;
    }
    out
}

fn separate_pairs(disks: &mut [Disk], gap: f32) -> bool {
    let mut moved = false;
    for i in 0..disks.len() {
        for j in (i + 1)..disks.len() {
            let (dx, dy) = (disks[j].x - disks[i].x, disks[j].y - disks[i].y);
            let min_dist = disks[i].r + disks[j].r + gap;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= min_dist * min_dist {
                continue;
            }
            let (nx, ny, dist) = if dist_sq > 1e-8 {
                let d = dist_sq.sqrt();
                (dx / d, dy / d, d)
            } else {
                let a = ((i * 31 + j * 17) as f32) * GOLDEN_ANGLE;
                (a.cos(), a.sin(), 0.0)
            };
            let push = (min_dist - dist) * 0.5 + 1e-4;
            disks[i].x -= nx * push;
            disks[i].y -= ny * push;
            disks[j].x += nx * push;
            disks[j].y += ny * push;
            moved = true;
        }
    }
    moved
}

fn has_overlap(disks: &[Disk], gap: f32) -> bool {
    for i in 0..disks.len() {
        for j in (i + 1)..disks.len() {
            let (dx, dy) = (disks[j].x - disks[i].x, disks[j].y - disks[i].y);
            let min_dist = disks[i].r + disks[j].r + gap - 1e-2;
            if dx * dx + dy * dy < min_dist * min_dist {
                return true;
            }
        }
    }
    false
}

fn disk_bounds(disks: &[Disk]) -> (f32, f32, f32, f32) {
    disks.iter().fold(
        (
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ),
        |b, d| {
            (
                b.0.min(d.x - d.r),
                b.1.max(d.x + d.r),
                b.2.min(d.y - d.r),
                b.3.max(d.y + d.r),
            )
        },
    )
}

pub(super) fn resolve_level<'a>(
    items: &'a [BubbleItem],
    active_id: Option<&str>,
) -> (
    &'a [BubbleItem],
    Option<&'a str>,
    Option<String>,
    Option<&'a str>,
    bool,
) {
    let Some((node, parent)) = active_id.and_then(|id| find_item(items, id, None)) else {
        return (items, None, None, None, false);
    };
    if !node.children.is_empty() {
        return (
            &node.children,
            None,
            parent.map(|p| p.id.clone()),
            Some(node.label.as_str()),
            true,
        );
    }
    match parent {
        Some(p) => (
            &p.children,
            Some(node.id.as_str()),
            Some(p.id.clone()),
            Some(p.label.as_str()),
            true,
        ),
        None => (items, Some(node.id.as_str()), None, None, true),
    }
}

fn find_item<'a>(
    items: &'a [BubbleItem],
    target_id: &str,
    parent: Option<&'a BubbleItem>,
) -> Option<(&'a BubbleItem, Option<&'a BubbleItem>)> {
    for item in items {
        if item.id == target_id {
            return Some((item, parent));
        }
        if let Some(found) = find_item(&item.children, target_id, Some(item)) {
            return Some(found);
        }
    }
    None
}

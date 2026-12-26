//! Vector overlay generator for the scanning viewfinder state of [`super::ScanExtractCard`].

use ironside_core::semantic::VectorGraphicData;
use ironside_core::style::Color;

use crate::cards::{positive, rect_prim, stroke_path, unit};
use crate::theme::with_alpha;

/// Builds the scanning-state vector overlay (document frame, corners, OCR boxes, scan beam).
pub fn build_scan_overlay(
    width: f32,
    height: f32,
    progress: f32,
    accent: Color,
    box_count: usize,
    highlight_flags: &[bool],
) -> VectorGraphicData {
    let (w, h, p, pad) = (
        positive(width, 280.0),
        positive(height, 180.0),
        unit(progress),
        16.0,
    );
    let (doc_w, doc_h) = ((w - pad * 2.0).max(40.0), (h - pad * 2.0).max(40.0));
    let mut prims = vec![rect_prim(
        pad + 12.0,
        pad + 8.0,
        (doc_w - 24.0).max(20.0),
        (doc_h - 16.0).max(20.0),
        8.0,
        Some(Color::rgba(255, 255, 255, 22)),
        Some((Color::rgba(255, 255, 255, 58), 1.0)),
        "scan-document",
    )];

    let c = 18.0_f32.min(doc_w * 0.25).min(doc_h * 0.25);
    let (x0, y0, x1, y1) = (pad, pad, pad + doc_w, pad + doc_h);
    let corners = [
        (
            format!(
                "M {x0:.1} {:.1} L {x0:.1} {y0:.1} L {:.1} {y0:.1}",
                y0 + c,
                x0 + c
            ),
            "corner-tl",
        ),
        (
            format!(
                "M {:.1} {y0:.1} L {x1:.1} {y0:.1} L {x1:.1} {:.1}",
                x1 - c,
                y0 + c
            ),
            "corner-tr",
        ),
        (
            format!(
                "M {x1:.1} {:.1} L {x1:.1} {y1:.1} L {:.1} {y1:.1}",
                y1 - c,
                x1 - c
            ),
            "corner-br",
        ),
        (
            format!(
                "M {:.1} {y1:.1} L {x0:.1} {y1:.1} L {x0:.1} {:.1}",
                x0 + c,
                y1 - c
            ),
            "corner-bl",
        ),
    ];
    for (d, label) in corners {
        prims.push(stroke_path(d, accent, 2.5, label));
    }

    let boxes = box_count.clamp(1, 5);
    let (inner_x, inner_w, gap) = (pad + 26.0, (doc_w - 52.0).max(24.0), 10.0);
    let band_h =
        ((doc_h - 40.0 - gap * (boxes.saturating_sub(1) as f32)) / boxes as f32).clamp(12.0, 26.0);
    for i in 0..boxes {
        let hi = highlight_flags.get(i).copied().unwrap_or(i == 0);
        let y = pad + 22.0 + i as f32 * (band_h + gap);
        let bw = if i % 2 == 0 { inner_w } else { inner_w * 0.68 };
        let fill = if hi {
            with_alpha(accent, 52)
        } else {
            Color::rgba(255, 255, 255, 20)
        };
        let stroke = if hi {
            (accent, 1.5)
        } else {
            (Color::rgba(255, 255, 255, 64), 1.0)
        };
        prims.push(rect_prim(
            inner_x,
            y,
            bw,
            band_h,
            5.0,
            Some(fill),
            Some(stroke),
            if hi { "ocr-box-highlight" } else { "ocr-box" },
        ));
    }

    let beam_y = y0 + 10.0 + (doc_h - 20.0).max(0.0) * p;
    prims.push(rect_prim(
        x0 + 4.0,
        beam_y - 10.0,
        (doc_w - 8.0).max(1.0),
        14.0,
        4.0,
        Some(with_alpha(accent, 44)),
        None,
        "scan-beam-glow",
    ));
    prims.push(stroke_path(
        format!(
            "M {:.1} {beam_y:.1} L {:.1} {beam_y:.1}",
            x0 + 2.0,
            x1 - 2.0
        ),
        accent,
        2.0,
        "scan-beam",
    ));
    VectorGraphicData {
        title: "Scan Viewfinder".into(),
        description: Some(format!("Scanning {:.0}%", p * 100.0)),
        view_box: [0.0, 0.0, w, h],
        primitives: prims,
    }
}

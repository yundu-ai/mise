//! Vector geometry builders for each [`super::GaugeVariant`].

use std::f32::consts::{PI, TAU};

use ironside_core::semantic::VectorPrimitive;
use ironside_core::style::Color;
use ironside_widget::ThemeTokens;

use crate::theme::{mix_color, with_alpha};

use super::CircularGauge;
use super::primitives::{circle, line, polar, polygon, polyline_arc};

impl CircularGauge {
    pub(super) fn build_gradient_arc(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        track: Color,
    ) -> Vec<VectorPrimitive> {
        let sw = (self.size * 0.085).max(5.0);
        let r = c - sw - 2.0;
        let (start, sweep) = (-0.75 * PI, 1.5 * PI);
        let mut out = vec![polyline_arc(
            c,
            r,
            start,
            start + sweep,
            48,
            track,
            sw,
            "track",
        )];
        if self.value > 0.0 {
            let steps = ((48.0 * self.value).ceil() as usize).max(2);
            let fill_sweep = sweep * self.value;
            for i in 0..steps {
                let t0 = i as f32 / steps as f32;
                let t1 = (i + 1) as f32 / steps as f32;
                let col = mix_color(accent, secondary, t0 * self.value + 0.05);
                out.push(line(
                    polar(c, r, start + fill_sweep * t0),
                    polar(c, r, start + fill_sweep * t1),
                    col,
                    sw,
                    "grad-seg",
                ));
            }
            let tip = polar(c, r, start + fill_sweep);
            let tip_col = mix_color(accent, secondary, self.value);
            out.push(circle(
                tip[0],
                tip[1],
                sw * 0.9,
                Some(with_alpha(tip_col, 70)),
                None,
                0.0,
                "tip-halo",
            ));
            out.push(circle(
                tip[0],
                tip[1],
                sw * 0.42,
                Some(Color::white()),
                None,
                0.0,
                "tip-core",
            ));
        }
        out
    }

    pub(super) fn build_dot_ring(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        track: Color,
    ) -> Vec<VectorPrimitive> {
        let count = if self.segments >= 20 {
            self.segments.min(72)
        } else {
            40
        };
        let r = c - self.size * 0.1;
        let dot_r = (self.size * 0.022).max(1.8);
        let mut out = Vec::with_capacity(count + 1);
        for i in 0..count {
            let t = i as f32 / count as f32;
            let [x, y] = polar(c, r, t * TAU);
            let active = t < self.value || self.value >= 1.0;
            let col = if active {
                mix_color(secondary, accent, t)
            } else {
                track
            };
            let pr = if i % (count / 4).max(1) == 0 {
                dot_r * 1.35
            } else {
                dot_r
            };
            out.push(circle(x, y, pr, Some(col), None, 0.0, "dot"));
        }
        if self.value > 0.0 {
            let [x, y] = polar(c, r, self.value * TAU);
            out.push(circle(
                x,
                y,
                dot_r * 2.1,
                None,
                Some(with_alpha(accent, 150)),
                1.5,
                "cursor",
            ));
        }
        out
    }

    pub(super) fn build_open_arc(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        track: Color,
        tokens: ThemeTokens,
    ) -> Vec<VectorPrimitive> {
        let sw = (self.size * 0.075).max(4.5);
        let r = c - sw - 4.0;
        let (start, sweep) = (-2.0 * PI / 3.0, 4.0 * PI / 3.0);
        let mut out = vec![
            circle(
                c,
                c,
                r - sw * 0.9,
                Some(with_alpha(tokens.surface_control, 120)),
                None,
                0.0,
                "face",
            ),
            polyline_arc(c, r, start, start + sweep, 40, track, sw, "track"),
        ];
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let ang = start + sweep * t;
            let col = if t <= self.value { accent } else { track };
            out.push(line(
                polar(c, r - sw * 1.35, ang),
                polar(c, r - sw * 0.85, ang),
                col,
                if i % 5 == 0 { 2.0 } else { 1.1 },
                "tick",
            ));
        }
        if self.value > 0.0 {
            let end = start + sweep * self.value;
            let col = mix_color(accent, secondary, self.value);
            out.push(polyline_arc(c, r, start, end, 36, col, sw, "fill"));
            let tip = polar(c, r, end);
            out.push(circle(
                tip[0],
                tip[1],
                sw * 0.72,
                Some(col),
                Some(Color::white()),
                2.0,
                "knob",
            ));
        }
        out
    }

    pub(super) fn build_orbital_radar(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        track: Color,
    ) -> Vec<VectorPrimitive> {
        let outer = c - 6.0;
        let mut out = vec![
            circle(c, c, outer, None, Some(track), 1.0, "orbit"),
            circle(c, c, outer * 0.68, None, Some(track), 1.0, "orbit"),
            circle(c, c, outer * 0.38, None, Some(track), 1.0, "orbit"),
            line(
                [c - outer, c],
                [c + outer, c],
                with_alpha(track, 110),
                1.0,
                "axis-h",
            ),
            line(
                [c, c - outer],
                [c, c + outer],
                with_alpha(track, 110),
                1.0,
                "axis-v",
            ),
        ];
        let head = self.value * TAU;
        let mut pts = Vec::with_capacity(14);
        pts.push([c, c]);
        for i in 0..=12 {
            pts.push(polar(c, outer, head - 0.65 * (1.0 - i as f32 / 12.0)));
        }
        out.push(polygon(
            pts,
            Some(with_alpha(accent, 52)),
            None,
            0.0,
            "radar-sweep",
        ));
        out.push(line(
            [c, c],
            polar(c, outer, head),
            accent,
            1.8,
            "radar-beam",
        ));
        for (idx, (rf, base_ang, br)) in [
            (0.38, 0.4, 3.0),
            (0.68, 2.1, 3.8),
            (0.68, 4.3, 2.8),
            (1.0, 5.1, 4.2),
        ]
        .into_iter()
        .enumerate()
        {
            let [bx, by] = polar(c, outer * rf, base_ang + self.value * 0.5);
            let col = if idx % 2 == 0 { secondary } else { accent };
            out.push(circle(
                bx,
                by,
                br + 2.5,
                Some(with_alpha(col, 65)),
                None,
                0.0,
                "blip-halo",
            ));
            out.push(circle(bx, by, br, Some(col), None, 0.0, "blip"));
        }
        out
    }

    pub(super) fn build_analog_clock(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        tokens: ThemeTokens,
    ) -> Vec<VectorPrimitive> {
        let r = c - 5.0;
        let (h_deg, m_deg, s_deg) = self.hand_angles;
        let mut out = vec![circle(
            c,
            c,
            r,
            Some(tokens.surface_control),
            Some(with_alpha(tokens.border_normal, 120)),
            1.5,
            "dial",
        )];
        for i in 0..60 {
            let major = i % 5 == 0;
            let ang = (i as f32 / 60.0) * TAU;
            let inner = r - if major { r * 0.14 } else { r * 0.07 };
            let col = if major {
                tokens.text_primary
            } else {
                with_alpha(tokens.text_muted, 130)
            };
            out.push(line(
                polar(c, inner, ang),
                polar(c, r - 2.0, ang),
                col,
                if major { 2.2 } else { 1.0 },
                "tick",
            ));
        }
        let s_rad = s_deg.to_radians();
        out.push(line(
            [c, c],
            polar(c, r * 0.52, h_deg.to_radians()),
            tokens.text_primary,
            4.0,
            "hour-hand",
        ));
        out.push(line(
            [c, c],
            polar(c, r * 0.72, m_deg.to_radians()),
            accent,
            2.6,
            "minute-hand",
        ));
        out.push(line(
            polar(c, r * 0.18, s_rad + PI),
            polar(c, r * 0.82, s_rad),
            secondary,
            1.4,
            "second-hand",
        ));
        out.push(circle(
            c,
            c,
            4.5,
            Some(secondary),
            Some(tokens.surface_panel),
            1.5,
            "pin",
        ));
        out
    }

    pub(super) fn build_compass_ring(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        tokens: ThemeTokens,
    ) -> Vec<VectorPrimitive> {
        let r = c - 5.0;
        let mut out = vec![circle(
            c,
            c,
            r,
            Some(with_alpha(tokens.surface_control, 110)),
            Some(with_alpha(tokens.border_normal, 120)),
            1.5,
            "bezel",
        )];
        for i in 0..72 {
            let cardinal = i % 18 == 0;
            let major = i % 6 == 0;
            let len = if cardinal {
                r * 0.18
            } else if major {
                r * 0.12
            } else {
                r * 0.06
            };
            let col = if i == 0 {
                tokens.status_danger
            } else if cardinal {
                tokens.text_primary
            } else {
                with_alpha(tokens.text_muted, 140)
            };
            let ang = (i as f32 * 5.0).to_radians();
            out.push(line(
                polar(c, r - len, ang),
                polar(c, r - 2.0, ang),
                col,
                if cardinal {
                    2.4
                } else if major {
                    1.4
                } else {
                    0.9
                },
                "deg-tick",
            ));
        }
        let h_rad = self.heading_deg.to_radians();
        let hw = (r * 0.12).max(4.0);
        let (side_l, side_r) = (
            polar(c, hw, h_rad - PI * 0.5),
            polar(c, hw, h_rad + PI * 0.5),
        );
        out.push(polygon(
            vec![polar(c, r * 0.66, h_rad), side_l, side_r],
            Some(tokens.status_danger),
            Some(with_alpha(secondary, 180)),
            0.8,
            "needle-north",
        ));
        out.push(polygon(
            vec![polar(c, r * 0.66, h_rad + PI), side_l, side_r],
            Some(with_alpha(tokens.text_muted, 190)),
            None,
            0.0,
            "needle-south",
        ));
        out.push(circle(
            c,
            c,
            4.0,
            Some(accent),
            Some(Color::white()),
            1.5,
            "pivot",
        ));
        out
    }

    pub(super) fn build_segmented_ring(
        &self,
        c: f32,
        accent: Color,
        secondary: Color,
        track: Color,
    ) -> Vec<VectorPrimitive> {
        let count = self.segments.clamp(2, 48);
        let sw = (self.size * 0.085).max(5.0);
        let r = c - sw - 2.0;
        let span = TAU / count as f32;
        let gap = (span * 0.16).min(0.08);
        let active_f = self.value * count as f32;
        let mut out = vec![circle(
            c,
            c,
            r - sw * 0.95,
            None,
            Some(with_alpha(track, 90)),
            1.0,
            "inner-ring",
        )];
        for i in 0..count {
            let fill_c = mix_color(accent, secondary, i as f32 / (count - 1).max(1) as f32);
            let col = if (i as f32) + 1.0 <= active_f {
                fill_c
            } else if (i as f32) < active_f {
                mix_color(track, fill_c, active_f - i as f32)
            } else {
                track
            };
            out.push(polyline_arc(
                c,
                r,
                i as f32 * span + gap * 0.5,
                (i + 1) as f32 * span - gap * 0.5,
                8,
                col,
                sw,
                "segment",
            ));
        }
        out
    }
}

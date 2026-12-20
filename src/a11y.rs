// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! Mobile touch-target, zero-clipping, APCA contrast, and focus-ring layout
//! invariants shared across `HtmlCoreSkin` and `WireframeSkin`.

use mu_console_theme::a11y::{
    audit_palette, verify_focus_ring, CONSOLE_FOCUS_RING, MIN_MOBILE_INPUT_FONT_PX,
    MIN_MOBILE_TOUCH_TARGET_PX,
};
use mu_console_theme::css::tokens_css;

use crate::{Breakpoint, Frames, Rect};

/// Minimum interactive touch-target edge on mobile viewports (CSS px).
pub const MOBILE_TOUCH_TARGET_MIN_PX: f64 = MIN_MOBILE_TOUCH_TARGET_PX;
/// Minimum form-input font size on mobile viewports (CSS px).
pub const MOBILE_INPUT_FONT_MIN_PX: f64 = MIN_MOBILE_INPUT_FONT_PX;

const EPS: f64 = 0.01;

/// Effective minimum touch-target height for the given layout breakpoint.
#[must_use]
pub const fn effective_min_touch_target_h(bp: Breakpoint) -> f64 {
    match bp {
        Breakpoint::Phone => MOBILE_TOUCH_TARGET_MIN_PX,
        Breakpoint::Wide | Breakpoint::Medium | Breakpoint::CompactLandscape => 36.0,
    }
}

fn rect_inside(inner: &Rect, outer: &Rect) -> bool {
    inner.x >= outer.x - EPS
        && inner.y >= outer.y - EPS
        && inner.right() <= outer.right() + EPS
        && inner.bottom() <= outer.bottom() + EPS
}

/// Audit a solved [`Frames`] tree for zero-clipping and mobile touch-target invariants.
///
/// Returns an empty `Vec` when every layout invariant passes.
#[must_use]
pub fn audit_frame_ergonomics(frames: &Frames) -> Vec<&'static str> {
    let mut violations = Vec::new();
    let canvas = frames.canvas;

    for region in frames.regions() {
        if region.w <= 0.0 || region.h <= 0.0 {
            violations.push("region has non-positive dimensions");
        }
        if !rect_inside(&region, &canvas) {
            violations.push("region clips outside usable canvas");
        }
    }

    if frames.breakpoint == Breakpoint::Phone {
        if frames.top_bar.h + EPS < MOBILE_TOUCH_TARGET_MIN_PX {
            violations.push("mobile top_bar height below 44px touch target");
        }
        if frames.nav.h + EPS < MOBILE_TOUCH_TARGET_MIN_PX {
            violations.push("mobile nav height below 44px touch target");
        }
    }

    for panel in &frames.panels {
        if !rect_inside(&panel.crt, &panel.plate) {
            violations.push("panel CRT clips outside plate");
        }
        let g = &panel.grid;
        if g.text_width() > g.text_area.w + EPS || g.text_height() > g.text_area.h + EPS {
            violations.push("panel text grid clips outside text area");
        }
        if !rect_inside(&g.text_area, &panel.crt) {
            violations.push("panel text area clips outside CRT");
        }
    }

    violations
}

/// Verify all canonical theme APCA token pairs and focus-ring ergonomics pass.
#[must_use]
pub fn audit_theme_ergonomics() -> bool {
    let palette_ok = audit_palette().iter().all(|f| f.pass);
    let focus_ok = verify_focus_ring(CONSOLE_FOCUS_RING);
    palette_ok && focus_ok
}

/// Verify emitted CSS enforces mobile `44x44px` interactive targets and `16px` inputs.
#[must_use]
pub fn audit_css_mobile_invariants() -> bool {
    let css = tokens_css();
    css.contains("min-width:44px;min-height:44px")
        && css.contains("font-size:16px")
        && css.contains("--focus-ring-width:2px")
        && css.contains("prefers-reduced-motion:reduce")
        && css.contains("data-crt-pacing=\"wide\"")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{solve, Area, SafeArea, Viewport};
    use mu_console_theme::metrics::CRT_FONTS;

    #[test]
    fn mobile_and_desktop_frames_pass_ergonomics_audit_across_all_areas_and_fonts() {
        let viewports = [
            Viewport::new(375.0, 667.0),
            Viewport::new(402.0, 720.0),
            Viewport::new(402.0, 874.0),
            Viewport::new(874.0, 402.0),
            Viewport::new(1024.0, 768.0),
            Viewport::new(1512.0, 860.0),
        ];
        for vp in viewports {
            for font in &CRT_FONTS {
                for area in Area::ALL {
                    let frames = solve(vp, SafeArea::ZERO, area, font);
                    let violations = audit_frame_ergonomics(&frames);
                    assert!(
                        violations.is_empty(),
                        "{vp:?} {} {area:?}: {violations:?}",
                        font.family
                    );
                }
            }
        }
    }

    #[test]
    fn detects_undersized_mobile_touch_target() {
        let mut frames = solve(
            Viewport::new(402.0, 720.0),
            SafeArea::ZERO,
            Area::Dashboard,
            &mu_console_theme::metrics::HURMIT,
        );
        frames.top_bar.h = 32.0;
        let violations = audit_frame_ergonomics(&frames);
        assert!(violations.contains(&"mobile top_bar height below 44px touch target"));
    }

    #[test]
    fn theme_apca_focus_ring_and_css_mobile_invariants_pass() {
        assert!(audit_theme_ergonomics());
        assert!(audit_css_mobile_invariants());
        assert!((effective_min_touch_target_h(Breakpoint::Phone) - 44.0).abs() < EPS);
    }
}

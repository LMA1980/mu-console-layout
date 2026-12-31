// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! Zero-overflow / no-scroll tests at every target viewport, for both fonts.

use super::*;
use mu_console_theme::metrics::{CRT_FONTS, HURMIT, OPEN_DYSLEXIC};

const EPS: f64 = 0.01;
const AREAS: [Area; 8] = Area::ALL;

/// Design targets: (width, height, expected breakpoint).
const TARGETS: [(f64, f64, Breakpoint); 6] = [
    (1512.0, 860.0, Breakpoint::Wide),
    (1512.0, 982.0, Breakpoint::Wide),
    (1800.0, 1040.0, Breakpoint::Wide),
    (402.0, 720.0, Breakpoint::Phone),
    (402.0, 778.0, Breakpoint::Phone),
    (874.0, 340.0, Breakpoint::CompactLandscape),
];

fn inside(inner: &Rect, outer: &Rect) -> bool {
    inner.x >= outer.x - EPS
        && inner.y >= outer.y - EPS
        && inner.right() <= outer.right() + EPS
        && inner.bottom() <= outer.bottom() + EPS
}

fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.right() - EPS
        && b.x < a.right() - EPS
        && a.y < b.bottom() - EPS
        && b.y < a.bottom() - EPS
}

fn assert_grid(g: &CrtGrid, screen: &Rect, floor: f64, what: &str) {
    assert!(g.cols >= 1, "{what}: no columns");
    assert!(g.rows >= 1, "{what}: no rows");
    assert!(
        g.font_px >= floor - EPS,
        "{what}: {} px below floor {floor}",
        g.font_px
    );
    assert!(
        g.text_width() <= g.text_area.w + EPS,
        "{what}: text overflows width"
    );
    assert!(
        g.text_height() <= g.text_area.h + EPS,
        "{what}: text overflows height"
    );
    assert!(
        inside(&g.text_area, screen),
        "{what}: text area outside screen"
    );
}

/// The invariants behind "nothing overflows and nothing scrolls".
fn assert_no_overflow(f: &Frames, label: &str) {
    let c = f.canvas;
    let regions = f.regions();
    for r in &regions {
        assert!(r.w > 0.0 && r.h > 0.0, "{label}: empty region {r:?}");
        assert!(inside(r, &c), "{label}: {r:?} outside canvas {c:?}");
    }
    for (i, a) in regions.iter().enumerate() {
        for b in &regions[i + 1..] {
            assert!(!overlap(a, b), "{label}: {a:?} overlaps {b:?}");
        }
    }
    let top = regions.iter().map(|r| r.y).fold(f64::INFINITY, f64::min);
    let bottom = regions.iter().map(Rect::bottom).fold(0.0, f64::max);
    assert!((top - (c.y + MARGIN)).abs() < 0.5, "{label}: top {top}");
    assert!(
        (bottom - (c.bottom() - MARGIN)).abs() < 0.5,
        "{label}: bottom {bottom}"
    );
    let right = regions.iter().map(Rect::right).fold(0.0, f64::max);
    assert!(
        (right - (c.right() - MARGIN)).abs() < 0.5,
        "{label}: right {right}"
    );

    let floor = match f.breakpoint {
        Breakpoint::Wide | Breakpoint::Medium => CRT_FLOOR_DESKTOP_PX,
        Breakpoint::CompactLandscape | Breakpoint::Phone => CRT_FLOOR_PHONE_PX,
    };
    assert_eq!(f.pages, 1, "{label}: single active sub-view page");
    assert_eq!(f.panels.len(), 1, "{label}: single full-canvas panel");
    assert!(
        (f.subview_bar.h - SUBVIEW_BAR_H).abs() < EPS,
        "{label}: subview_bar height"
    );
    for p in &f.panels {
        assert!(p.page < f.pages, "{label}: page out of range");
        assert_eq!(
            p.plate, f.active_canvas,
            "{label}: panel plate matches active_canvas"
        );
        assert!(
            inside(&p.crt, &p.plate),
            "{label}: {:?} CRT outside plate",
            p.kind
        );
        assert_grid(&p.grid, &p.crt, floor, &format!("{label} {:?}", p.kind));
    }
}

#[test]
fn target_viewports_never_overflow() {
    for (w, h, bp) in TARGETS {
        for font in &CRT_FONTS {
            for area in AREAS {
                let f = solve(Viewport::new(w, h), SafeArea::ZERO, area, font);
                let label = format!("{w}x{h} {} {area:?}", font.family);
                assert_eq!(f.breakpoint, bp, "{label}");
                assert_no_overflow(&f, &label);
            }
        }
    }
}

#[test]
fn wide_matches_single_subview_geometry() {
    let f = solve(
        Viewport::new(1512.0, 860.0),
        SafeArea::ZERO,
        Area::Ci,
        &HURMIT,
    );
    assert_eq!(f.nav, Rect::new(6.0, 6.0, 80.0, 848.0));
    assert_eq!(f.top_bar, Rect::new(94.0, 6.0, 1412.0, 48.0));
    assert_eq!(f.subview_bar, Rect::new(94.0, 60.0, 1412.0, 36.0));
    assert_eq!(f.active_canvas, Rect::new(94.0, 102.0, 1412.0, 752.0));
    assert!(f.carousel.is_none());
    assert!(f.rotary.is_none());
    assert_eq!(f.panels.len(), 1);
    assert_eq!(f.panels[0].kind, PanelKind::Trainway);
    assert_eq!(f.panels[0].plate, f.active_canvas);
}

#[test]
fn scorecard_grid_populates_non_overlapping_cards() {
    let f = solve(
        Viewport::new(1512.0, 860.0),
        SafeArea::ZERO,
        Area::Ci,
        &HURMIT,
    );
    let cards = scorecard_cards(f.panels[0].crt, f.breakpoint, 6, &HURMIT);
    assert_eq!(cards.len(), 6);
    for (i, a) in cards.iter().enumerate() {
        assert!(inside(&a.plate, &f.panels[0].crt));
        assert!(inside(&a.ci_crt, &a.plate));
        assert!(inside(&a.cd_crt, &a.plate));
        assert!(!overlap(&a.ci_crt, &a.cd_crt));
        for b in &cards[i + 1..] {
            assert!(!overlap(&a.plate, &b.plate));
        }
    }
}

#[test]
fn font_switch_keeps_the_column_grid() {
    for (w, h, _) in TARGETS {
        let a = solve(Viewport::new(w, h), SafeArea::ZERO, Area::Ci, &HURMIT);
        let b = solve(
            Viewport::new(w, h),
            SafeArea::ZERO,
            Area::Ci,
            &OPEN_DYSLEXIC,
        );
        assert_eq!(
            a.regions(),
            b.regions(),
            "{w}x{h}: frames move with the font"
        );
        for (pa, pb) in a.panels.iter().zip(&b.panels) {
            assert_eq!(pa.grid.rows, pb.grid.rows, "{w}x{h} {:?} rows", pa.kind);
            if !pb.grid.clamped {
                assert_eq!(pa.grid.cols, pb.grid.cols, "{w}x{h} {:?} cols", pa.kind);
                let shrink = pb.grid.font_px / pa.grid.font_px;
                assert!((shrink - 0.618 / 0.732).abs() < 1e-9);
            }
        }
    }
}

#[test]
fn desktop_panels_keep_design_size() {
    let f = solve(
        Viewport::new(1512.0, 860.0),
        SafeArea::ZERO,
        Area::Ci,
        &OPEN_DYSLEXIC,
    );
    for p in &f.panels {
        assert!(!p.grid.clamped, "{:?} clamped at desktop size", p.kind);
        assert!(p.grid.cols >= 80, "{:?} only {} cols", p.kind, p.grid.cols);
        assert!(p.grid.rows >= 24, "{:?} only {} rows", p.kind, p.grid.rows);
    }
}

#[test]
fn phone_layout_and_safe_areas() {
    let f = solve(
        Viewport::new(402.0, 720.0),
        SafeArea::ZERO,
        Area::Ci,
        &HURMIT,
    );
    assert_eq!(f.pages, 1);
    assert!(f.rotary.is_none());
    assert!(f.carousel.is_none());
    assert!((f.nav.h - PHONE_NAV_H).abs() < EPS);
    assert!((f.subview_bar.h - SUBVIEW_BAR_H).abs() < EPS);

    let safe = SafeArea {
        top: 62.0,
        bottom: 34.0,
        ..SafeArea::ZERO
    };
    let pwa = solve(Viewport::new(402.0, 874.0), safe, Area::Ci, &OPEN_DYSLEXIC);
    assert_eq!(pwa.canvas, Rect::new(0.0, 62.0, 402.0, 778.0));
    assert_no_overflow(&pwa, "402x874 safe");

    let side = SafeArea {
        left: 62.0,
        right: 62.0,
        bottom: 21.0,
        ..SafeArea::ZERO
    };
    let land = solve(Viewport::new(874.0, 402.0), side, Area::Cd, &OPEN_DYSLEXIC);
    assert_eq!(land.breakpoint, Breakpoint::CompactLandscape);
    assert_no_overflow(&land, "874x402 safe");
}

#[test]
fn every_area_uses_a_single_full_canvas_panel() {
    for area in AREAS {
        for (w, h, _) in TARGETS {
            let f = solve(Viewport::new(w, h), SafeArea::ZERO, area, &HURMIT);
            assert_eq!(f.pages, 1);
            assert_eq!(f.panels.len(), 1);
            assert_eq!(f.panels[0].kind, PanelKind::for_area(area));
        }
    }
}

#[test]
fn classification_boundaries() {
    assert_eq!(classify(1280.0, 760.0), Breakpoint::Wide);
    assert_eq!(classify(1279.0, 760.0), Breakpoint::Medium);
    assert_eq!(classify(1280.0, 759.0), Breakpoint::Medium);
    assert_eq!(classify(900.0, 700.0), Breakpoint::Medium);
    assert_eq!(classify(874.0, 479.0), Breakpoint::CompactLandscape);
    assert_eq!(classify(519.0, 2000.0), Breakpoint::Phone);
    assert_eq!(classify(520.0, 480.0), Breakpoint::Medium);
}

#[test]
fn sweep_never_overflows() {
    // Every size between a small phone and a large desktop, both fonts.
    let w_step = if cfg!(miri) { 447.0 } else { 37.0 };
    let h_step = if cfg!(miri) { 323.0 } else { 23.0 };
    let mut w = 320.0;
    while w <= 2560.0 {
        let mut h = 300.0;
        while h <= 1600.0 {
            for font in &CRT_FONTS {
                let f = solve(Viewport::new(w, h), SafeArea::ZERO, Area::Ci, font);
                assert_no_overflow(&f, &format!("{w}x{h} {}", font.family));
            }
            h += h_step;
        }
        w += w_step;
    }
}

#[test]
fn solver_is_deterministic() {
    for (w, h, _) in TARGETS {
        let a = solve(Viewport::new(w, h), SafeArea::ZERO, Area::Ci, &HURMIT);
        let b = solve(Viewport::new(w, h), SafeArea::ZERO, Area::Ci, &HURMIT);
        assert_eq!(a, b);
    }
}

#[test]
fn union_of_rects() {
    assert_eq!(union(&[]), Rect::default());
    let u = union(&[
        Rect::new(0.0, 0.0, 10.0, 10.0),
        Rect::new(5.0, -5.0, 10.0, 10.0),
    ]);
    assert_eq!(u, Rect::new(0.0, -5.0, 15.0, 15.0));
}

#[test]
fn visual_viewport_mapping_and_routes() {
    let v = Viewport::from_visual_viewport(201.0, 360.0, 2.0);
    assert_eq!(v, Viewport::new(402.0, 720.0));
    assert_eq!(
        Viewport::from_visual_viewport(402.0, 720.0, f64::NAN),
        Viewport::new(402.0, 720.0)
    );
    assert_eq!(
        Viewport::from_visual_viewport(402.0, 720.0, 0.0),
        Viewport::new(402.0, 720.0)
    );
    let route = mu_console_protocol::Route {
        area: Area::Platform,
        subview: mu_console_protocol::SubView::Platform(
            mu_console_protocol::PlatformSubView::Maintenance,
        ),
        repo: None,
        submodule: None,
        branch: None,
        job: None,
        job_str: None,
        trace_id: None,
        filter: None,
    };
    let f = solve_route(
        Viewport::new(1512.0, 860.0),
        SafeArea::ZERO,
        &route,
        &HURMIT,
    );
    assert_eq!(f.panels[0].kind, PanelKind::Platform);
}

#[test]
fn all_eight_areas_map_to_distinct_panel_kinds() {
    let expected = [
        (Area::Dashboard, PanelKind::Dashboard),
        (Area::Ci, PanelKind::Trainway),
        (Area::Cd, PanelKind::Delivery),
        (Area::AbDeploy, PanelKind::AbDeploy),
        (Area::Repository, PanelKind::Repository),
        (Area::Observability, PanelKind::Observability),
        (Area::ModelRunner, PanelKind::ModelRunner),
        (Area::Platform, PanelKind::Platform),
    ];
    for (idx, (area, kind)) in expected.iter().enumerate() {
        assert_eq!(AREAS[idx], *area);
        assert_eq!(PanelKind::for_area(*area), *kind);
        let route = mu_console_protocol::Route {
            area: *area,
            subview: mu_console_protocol::SubView::default_for(*area),
            repo: None,
            submodule: None,
            branch: None,
            job: None,
            job_str: None,
            trace_id: None,
            filter: None,
        };
        let f = solve_route(
            Viewport::new(1512.0, 860.0),
            SafeArea::ZERO,
            &route,
            &HURMIT,
        );
        assert_eq!(f.panels[0].kind, *kind);
    }
}

#[test]
fn responsive_card_grid_matches_theme_and_collapses_below_460() {
    assert!((CARD_H - 140.0).abs() < EPS);
    assert!((CARD_H_MIN - 116.0).abs() < EPS);
    assert!((CARD_MIN_W - 220.0).abs() < EPS);
    assert!((CARD_TARGET_H - 128.0).abs() < EPS);

    let samples = [
        (300.0, 400.0, 5.0, 1),
        (375.0, 667.0, CARD_GAP, 1),
        (440.0, 800.0, CARD_GAP, 1),
        (459.9, 400.0, 5.0, 1),
        (460.0, 400.0, 5.0, 2),
        (700.0, 400.0, 5.0, 3),
        (960.0, 400.0, 5.0, 4),
        (1200.0, 400.0, 5.0, 5),
        (1500.0, 400.0, 5.0, 6),
        (2560.0, 1080.0, CARD_GAP, 6),
    ];
    for (w, h, gap, expected_cols) in samples {
        let layout_grid = responsive_card_grid(w, h, gap);
        let theme_grid = mu_console_theme::responsive_card_grid(w, h, gap);
        assert_eq!(layout_grid, theme_grid, "parity mismatch for {w}x{h}");
        assert_eq!(layout_grid.0, expected_cols, "cols mismatch for {w}x{h}");
        assert!(layout_grid.1 >= 1);
    }
    assert_eq!(responsive_card_grid(f64::NAN, -10.0, -2.0), (1, 1));
}

#[test]
fn responsive_scorecard_grid_covers_target_viewports() {
    let cases = [
        ("phone", 375.0, 667.0, Breakpoint::Phone, 1),
        ("narrow_resize", 440.0, 800.0, Breakpoint::Phone, 1),
        ("medium", 800.0, 700.0, Breakpoint::Medium, 2),
        ("desktop", 1440.0, 900.0, Breakpoint::Wide, 5),
        ("ultrawide", 2560.0, 1080.0, Breakpoint::Wide, 6),
    ];
    for (name, w, h, expected_bp, expected_cols) in cases {
        for font in &CRT_FONTS {
            let f = solve(Viewport::new(w, h), SafeArea::ZERO, Area::Ci, font);
            let label = format!("{name} {w}x{h} {}", font.family);
            assert_eq!(f.breakpoint, expected_bp, "{label}");
            assert_no_overflow(&f, &label);

            let crt = f.panels[0].crt;
            let (cols, rows) = scorecard_grid_dims(crt, f.breakpoint, font);
            assert_eq!(cols, expected_cols, "{label}: cols");
            assert!(rows >= 1, "{label}: rows");
            let cap = scorecard_page_capacity(crt, f.breakpoint, font);
            assert_eq!(cap, cols * rows, "{label}: capacity");

            let cards = scorecard_cards(crt, f.breakpoint, cap, font);
            assert_eq!(cards.len(), cap, "{label}: card count");
            for (i, a) in cards.iter().enumerate() {
                assert!(inside(&a.plate, &crt), "{label}: card {i} outside crt");
                assert!(
                    a.plate.w >= CARD_MIN_W - EPS,
                    "{label}: card {i} width {} < {CARD_MIN_W}",
                    a.plate.w
                );
                assert!(
                    a.plate.h >= CARD_H_MIN - EPS && a.plate.h <= CARD_H + EPS,
                    "{label}: card {i} height {} out of [{CARD_H_MIN}, {CARD_H}]",
                    a.plate.h
                );
                assert!(inside(&a.ci_crt, &a.plate), "{label}: ci_crt outside");
                assert!(inside(&a.cd_crt, &a.plate), "{label}: cd_crt outside");
                assert!(!overlap(&a.ci_crt, &a.cd_crt), "{label}: twin CRTs overlap");
                assert!(
                    a.ci_grid.cols >= 1 && a.ci_grid.rows >= 1,
                    "{label}: ci_grid empty"
                );
                assert!(
                    a.cd_grid.cols >= 1 && a.cd_grid.rows >= 1,
                    "{label}: cd_grid empty"
                );
                for b in &cards[i + 1..] {
                    assert!(!overlap(&a.plate, &b.plate), "{label}: cards overlap");
                }
            }
        }
    }
    assert!(scorecard_cards(
        Rect::new(0.0, 0.0, 800.0, 600.0),
        Breakpoint::Medium,
        0,
        &HURMIT
    )
    .is_empty());
}

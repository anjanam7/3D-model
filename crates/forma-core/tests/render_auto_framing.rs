use forma_core::primitives::make_box;
use forma_core::render::{render_blueprint_svg_string_with_unit, render_view_png_bytes};
use forma_core::units::Unit;

#[test]
fn auto_framing_matches_across_physical_scales() {
    for view in ["front", "iso"] {
        let png_ref = render_view_png_bytes(&make_box(0.5, 0.5, 0.5, 0), 256, view)
            .expect("render 0.5 m");
        let png_micro = render_view_png_bytes(&make_box(5e-7, 5e-7, 5e-7, 0), 256, view)
            .expect("render 5e-7 m");
        let png_big = render_view_png_bytes(&make_box(500.0, 500.0, 500.0, 0), 256, view)
            .expect("render 500 m");
        assert_eq!(png_micro, png_ref, "{view}: 5e-7 m PNG framing diverged from 0.5 m");
        assert_eq!(png_big, png_ref, "{view}: 500 m PNG framing diverged from 0.5 m");
    }

    let small = make_box(5e-7, 5e-7, 5e-7, 0);
    let svg = render_blueprint_svg_string_with_unit(&small, "micro", Unit::Micrometer)
        .expect("render micro blueprint svg");
    let line_count = svg.matches("<line ").count();
    assert!(line_count >= 12, "SVG blueprint collapsed small cube: {line_count} lines");
}

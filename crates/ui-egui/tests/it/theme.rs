//! Theme preferences stay in sync across both menus, OS changes and saved settings. The mode a
//! frame resolved is read from `ui.state` (filled from the frame's resolved `RootEnv`), the saved
//! choice from the settings the app would write.

use craft::theme::ModeChoice;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::settings::import_json;
use serde_json::json;

use crate::control::{ControlClient, answer, call, new_app, ok, send};

/// An app whose first frame has not run, restored from `settings` when given, on a desktop that
/// says `system`; the control channel is attached.
fn harness_with(settings: Option<&'static str>, system: Option<egui::Theme>, run: bool) -> (Harness<'static, PdfCraftApp>, ControlClient) {
    let (tx, rx) = std::sync::mpsc::channel();
    let mut h = Harness::builder().with_size(egui::vec2(1100.0, 800.0)).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            if let Some(json) = settings {
                app.apply_settings(&import_json(json).0);
            }
            app.attach_control(craft::automation::ControlChannel::new(rx), None);
            app
        }
    });
    os_theme(&mut h, system);
    if run {
        h.run_steps(4);
    }
    (h, tx)
}

/// The desktop reports `theme` as the windowing integration does: the raw input's field, and an
/// `Event::SystemTheme` for a scheme it knows. An integration never reports a known scheme as gone.
fn os_theme(h: &mut Harness<'static, PdfCraftApp>, theme: Option<egui::Theme>) {
    let input = h.input_mut();
    input.system_theme = theme;
    if let Some(theme) = theme {
        input.events.push(egui::Event::SystemTheme(theme));
    }
}

fn harness() -> (Harness<'static, PdfCraftApp>, ControlClient) {
    harness_with(None, Some(egui::Theme::Dark), true)
}

/// The choice the app would save now; a fresh install saves none, which is System.
fn saved_choice(h: &Harness<'static, PdfCraftApp>) -> ModeChoice {
    h.state().settings_snapshot().layout.theme.unwrap_or(ModeChoice::System)
}

/// The preference the app holds (`System`, `Light` or `Dark`) and the mode its last frame resolved
/// (`Light` or `Dark`), as `ui.state` reports them, and the choice the saved settings hold.
fn assert_theme(h: &mut Harness<'static, PdfCraftApp>, c: &ControlClient, preference: &str, mode: &str) {
    let state = ok(h, c, "ui.state", json!({}));
    assert_eq!(state["theme_preference"], preference);
    assert_eq!(state["theme"], mode);
    let choice = match preference {
        "Light" => ModeChoice::Light,
        "Dark" => ModeChoice::Dark,
        _ => ModeChoice::System,
    };
    assert_eq!(saved_choice(h), choice, "the saved choice follows the preference");
}

/// A click on the title bar's theme button cycles Light, Dark, System.
fn click_toolbar(h: &mut Harness<'static, PdfCraftApp>, label: &str) {
    // The button, not the tip that shows while the pointer is still over it from the last click.
    h.get_by_role_and_label(egui::accesskit::Role::Button, &format!("Display theme: {label}")).click();
    h.run_steps(3);
}

fn open_view_menu(h: &mut Harness<'static, PdfCraftApp>) {
    crate::support::open_menu(h, "View");
    assert!(h.query_by_label("Switch light / dark theme").is_none());
    crate::support::menu_row(h, "Display theme").hover();
    h.run_steps(3);
    for choice in ["Use system setting", "Light gray", "Dark gray"] {
        h.get_by_label(choice);
    }
}

/// A fresh install follows the desktop's appearance (#1248): dark on a dark desktop, light where
/// the desktop says nothing; a saved choice still wins.
#[test]
fn a_fresh_install_follows_the_system_theme() {
    let (mut h, c) = harness();
    assert_theme(&mut h, &c, "System", "Dark");
    let (mut quiet, qc) = harness_with(None, None, true);
    assert_theme(&mut quiet, &qc, "System", "Light");
    let (mut saved, sc) = harness_with(Some(r#"{"theme":"Light"}"#), Some(egui::Theme::Dark), true);
    assert_theme(&mut saved, &sc, "Light", "Light");
}

#[test]
fn toolbar_and_view_menu_share_three_state_preferences() {
    let (mut h, c) = harness();
    // Fresh, on a dark desktop: System, shown dark. One click on, explicit light wins even on a
    // dark desktop.
    assert_theme(&mut h, &c, "System", "Dark");
    click_toolbar(&mut h, "Use system setting");
    assert_theme(&mut h, &c, "Light", "Light");
    click_toolbar(&mut h, "Light gray");
    assert_theme(&mut h, &c, "Dark", "Dark");
    click_toolbar(&mut h, "Dark gray");
    assert_theme(&mut h, &c, "System", "Dark");

    open_view_menu(&mut h);
    h.get_by_label("Light gray").click();
    h.run_steps(3);
    assert_theme(&mut h, &c, "Light", "Light");
    click_toolbar(&mut h, "Light gray");
    assert_theme(&mut h, &c, "Dark", "Dark");

    open_view_menu(&mut h);
    h.get_by_label("Use system setting").click();
    h.run_steps(3);
    assert_theme(&mut h, &c, "System", "Dark");
    os_theme(&mut h, Some(egui::Theme::Light));
    h.run_steps(3);
    assert_theme(&mut h, &c, "System", "Light");
    click_toolbar(&mut h, "Use system setting");
    click_toolbar(&mut h, "Light gray");
    // A manual choice exits system mode and survives subsequent OS changes.
    os_theme(&mut h, Some(egui::Theme::Dark));
    h.run_steps(2);
    os_theme(&mut h, Some(egui::Theme::Light));
    h.run_steps(2);
    assert_theme(&mut h, &c, "Dark", "Dark");
}

/// The last release wrote `Light`, `Dark` and `System` capitalised and this one writes them in
/// lower case; both read, and a value that is neither leaves the system choice.
#[test]
fn saved_preferences_restore_with_legacy_light_dark_settings() {
    for (json, preference, mode) in [
        (r#"{"theme":"light"}"#, "Light", "Light"),
        (r#"{"theme":"dark"}"#, "Dark", "Dark"),
        (r#"{"theme":"system"}"#, "System", "Light"),
        (r#"{"theme":"Dark"}"#, "Dark", "Dark"),
        (r#"{"theme":"Light"}"#, "Light", "Light"),
        (r#"{"theme":"System"}"#, "System", "Light"),
        (r#"{"theme":"Purple"}"#, "System", "Light"),
    ] {
        let (mut h, c) = harness_with(Some(json), None, true);
        assert_theme(&mut h, &c, preference, mode);
    }
    // What one app saves, another reads back.
    let (mut h, c) = harness();
    ok(&mut h, &c, "ui.set", json!({"key": "theme", "value": "dark"}));
    let snapshot = h.state().settings_snapshot();
    let (mut restored, rc) = harness_with(None, None, true);
    restored.state_mut().apply_settings(&snapshot);
    restored.run_steps(2);
    assert_theme(&mut restored, &rc, "Dark", "Dark");
}

/// A theme command or option sent before the first frame takes effect on that frame.
#[test]
fn commands_and_options_apply_before_the_first_frame() {
    let (mut h, c) = harness_with(None, None, false);
    let steps = [
        ("ui.command", json!({"id": "view.theme.dark"}), "Dark", "Dark"),
        ("ui.command", json!({"id": "view.theme.system"}), "System", "Light"),
        // The palette/control toggle goes through the same preference.
        ("ui.command", json!({"id": "view.theme"}), "Dark", "Dark"),
        ("ui.command", json!({"id": "view.theme.light"}), "Light", "Light"),
        ("ui.set", json!({"key": "theme", "value": "dark"}), "Dark", "Dark"),
    ];
    let mut waiting = Vec::new();
    for (method, params, ..) in &steps {
        waiting.push(send(&c, method, params.clone()));
        waiting.push(send(&c, "ui.state", json!({})));
    }
    let refused = send(&c, "ui.set", json!({"key": "theme", "value": "purple"}));
    let after = send(&c, "ui.state", json!({}));
    h.step();
    for (pair, (.., preference, mode)) in waiting.chunks(2).zip(&steps) {
        answer(&pair[0]).unwrap();
        let state = answer(&pair[1]).unwrap();
        assert_eq!(state["theme_preference"], *preference);
        assert_eq!(state["theme"], *mode);
    }
    assert!(answer(&refused).unwrap_err().contains("light, dark, or system"));
    assert_eq!(answer(&after).unwrap()["theme_preference"], "Dark");
    // The first frame itself drew with it.
    assert_theme(&mut h, &c, "Dark", "Dark");
}

#[test]
fn restored_system_tracks_native_input_without_rewriting_saved_preference() {
    let (mut h, c) = harness_with(Some(r#"{"theme":"system"}"#), None, true);
    for (input, expected) in
        [(Some(egui::Theme::Dark), "Dark"), (Some(egui::Theme::Light), "Light"), (None, "Light"), (Some(egui::Theme::Dark), "Dark")]
    {
        os_theme(&mut h, input);
        h.run_steps(3);
        assert_theme(&mut h, &c, "System", expected);
    }
    for (manual, expected) in [("light", "Light"), ("dark", "Dark")] {
        ok(&mut h, &c, "ui.set", json!({"key": "theme", "value": manual}));
        for input in [Some(egui::Theme::Dark), Some(egui::Theme::Light), None] {
            os_theme(&mut h, input);
            h.run_steps(3);
            assert_theme(&mut h, &c, expected, expected);
        }
    }
    assert!(call(&mut h, &c, "ui.set", json!({"key": "theme", "value": "purple"})).is_err());
}

/// Preferences ▸ Appearance: manual Light/Dark mode choices stay fixed across OS changes,
/// Sync with system follows the OS both ways, and the Active badge tracks the active mode row.
#[test]
fn preferences_theme_cards_and_use_system_setting_stay_in_sync() {
    use egui::accesskit::Role;
    fn mode_shown(h: &Harness<'static, PdfCraftApp>) -> String {
        h.get_by_role_and_label(Role::ComboBox, "Appearance Mode").value().unwrap_or_default()
    }
    fn pick_mode(h: &mut Harness<'static, PdfCraftApp>, choice: &str) {
        h.get_by_role_and_label(Role::ComboBox, "Appearance Mode").scroll_to_me();
        h.run_steps(2);
        h.get_by_role_and_label(Role::ComboBox, "Appearance Mode").click();
        h.run_steps(3);
        h.get_all_by_label(choice).last().expect("mode option").click();
        h.run_steps(3);
        // Preferences is staged: Apply takes the choice and keeps the window open for the next one.
        h.get_by_label("Apply").click();
        h.run_steps(3);
    }
    let (mut h, c) = harness();
    h.get_by_label("Display theme: Use system setting").click_secondary();
    h.run_steps(4);
    h.get_by_label("Appearance settings…").click();
    h.run_steps(10);
    // A fresh install follows the OS (#1248), which is dark here.
    assert_theme(&mut h, &c, "System", "Dark");
    assert_eq!(mode_shown(&h), "Sync with system");
    assert_eq!(h.query_all_by_label("Active").count(), 1);

    // Choosing Dark locks Dark even though the OS is already dark.
    pick_mode(&mut h, "Dark");
    assert_theme(&mut h, &c, "Dark", "Dark");
    assert_eq!(mode_shown(&h), "Dark");

    // Choosing Light locks Light, and OS changes leave it alone.
    pick_mode(&mut h, "Light");
    os_theme(&mut h, Some(egui::Theme::Light));
    h.run_steps(2);
    os_theme(&mut h, Some(egui::Theme::Dark));
    h.run_steps(2);
    assert_theme(&mut h, &c, "Light", "Light");
    assert_eq!(mode_shown(&h), "Light");

    // Sync with system follows the OS both ways after a manual choice.
    pick_mode(&mut h, "Sync with system");
    assert_theme(&mut h, &c, "System", "Dark");
    assert_eq!(mode_shown(&h), "Sync with system");
    os_theme(&mut h, Some(egui::Theme::Light));
    h.run_steps(3);
    assert_theme(&mut h, &c, "System", "Light");
    // Only the Light row is marked Active while the OS is light.
    assert_eq!(h.query_all_by_label("Active").count(), 1);

    // Choosing Dark leaves system mode again.
    pick_mode(&mut h, "Dark");
    assert_theme(&mut h, &c, "Dark", "Dark");
    assert_eq!(mode_shown(&h), "Dark");
}

/// The opacity `curve` gives an antialiased edge pixel the glyph covers by half.
fn edge_alpha(curve: egui::epaint::FontColorTransferFunction) -> u8 {
    curve.to_atlas_color(egui::Color32::from_white_alpha(128)).a()
}

/// The text options egui's fonts rasterize with after a few frames of an app whose saved mode is
/// `saved`, on a desktop in the other mode.
fn text_options_of(saved: &'static str, system: egui::Theme) -> (Harness<'static, PdfCraftApp>, egui::epaint::text::TextOptions) {
    let (h, _c) = harness_with(Some(saved), Some(system), true);
    let options = h.ctx.fonts(|f| *f.options());
    (h, options)
}

/// Interface text sits on whole pixels at 100 % in both modes, and its edges follow the app's own
/// mode, not the desktop's (#76): dark text on the light theme is a little heavier than egui's
/// linear light curve and never as smeared as its dark one; light text on the dark theme keeps at
/// least the weight of egui's dark curve.
#[test]
fn interface_text_sits_on_whole_pixels_with_the_curve_of_the_app_mode() {
    use egui::epaint::FontColorTransferFunction as Curve;
    let (_h, light) = text_options_of(r#"{"theme":"light"}"#, egui::Theme::Dark);
    assert!(!light.subpixel_binning, "light theme: glyphs land on whole pixels");
    let edge = edge_alpha(light.color_transfer_function);
    assert!(
        edge > edge_alpha(Curve::LIGHT_MODE_DEFAULT),
        "light theme: dark text edges heavier than linear, got {:?}",
        light.color_transfer_function
    );
    assert!(edge < edge_alpha(Curve::DARK_MODE_DEFAULT), "light theme: not the dark theme's heavy curve, got {:?}", light.color_transfer_function);

    let (_h, dark) = text_options_of(r#"{"theme":"dark"}"#, egui::Theme::Light);
    assert!(!dark.subpixel_binning, "dark theme: glyphs land on whole pixels");
    assert!(
        edge_alpha(dark.color_transfer_function) >= edge_alpha(Curve::DARK_MODE_DEFAULT),
        "dark theme: light text keeps the dark curve's weight, got {:?}",
        dark.color_transfer_function
    );
}

/// Changing the theme and the language while the app runs keeps glyphs on whole pixels, each mode
/// gets its own curve back, and a frame that changes nothing keeps the glyph atlas.
#[test]
fn interface_text_options_follow_theme_and_language_changes() {
    let (mut h, c) = harness_with(Some(r#"{"theme":"light"}"#), Some(egui::Theme::Dark), true);
    let options = |h: &mut Harness<'static, PdfCraftApp>, key: &str, value: &str| {
        ok(h, &c, "ui.set", json!({"key": key, "value": value}));
        h.run_steps(3);
        h.ctx.fonts(|f| *f.options())
    };
    let light = options(&mut h, "theme", "light");
    let dark = options(&mut h, "theme", "dark");
    assert!(!light.subpixel_binning && !dark.subpixel_binning);
    assert_ne!(light.color_transfer_function, dark.color_transfer_function);
    if !crate::support::skip_without_catalogs("interface_text_options_follow_theme_and_language_changes (the language step)") {
        assert_eq!(options(&mut h, "language", "de"), dark);
    }
    assert_eq!(options(&mut h, "theme", "light"), light);
    assert_eq!(options(&mut h, "theme", "system"), dark, "the desktop is dark");
    assert_eq!(options(&mut h, "theme", "light"), light);

    // egui drops its laid-out text with the glyph atlas when the options change.
    let laid_out = |h: &Harness<'static, PdfCraftApp>| {
        h.ctx.fonts_mut(|f| f.layout_no_wrap("till".to_owned(), egui::FontId::proportional(13.0), egui::Color32::WHITE))
    };
    let first = laid_out(&h);
    for _ in 0..3 {
        h.step();
        assert!(std::sync::Arc::ptr_eq(&first, &laid_out(&h)), "an unchanged frame keeps the glyph atlas");
    }
    ok(&mut h, &c, "ui.set", json!({"key": "theme", "value": "dark"}));
    let rebuilt = (0..3).any(|_| {
        h.step();
        !std::sync::Arc::ptr_eq(&first, &laid_out(&h))
    });
    assert!(rebuilt, "a new curve rebuilds it");
}

/// The share of thin ink runs across each pixel row (upright strokes cut across, at most 3 pixels
/// wide) whose darkest pixel is nearly solid, for `text` laid out with `options` at 100 %.
fn solid_stem_share(definitions: &egui::FontDefinitions, options: egui::epaint::text::TextOptions, text: &str) -> f32 {
    let mut fonts = egui::epaint::text::Fonts::new(options, definitions.clone());
    let galley = fonts.with_pixels_per_point(1.0).layout_no_wrap(text.to_owned(), egui::FontId::proportional(13.0), egui::Color32::WHITE);
    let atlas = fonts.image();
    let (width, height) = (galley.size().x.ceil() as usize + 4, galley.size().y.ceil() as usize + 4);
    let mut coverage = vec![0u8; width * height];
    for row in &galley.rows {
        for quad in row.visuals.mesh.vertices.chunks_exact(4) {
            // At 100 % a glyph's quad covers its atlas texels one to one.
            let (pos, uv) = (quad[0].pos + row.pos.to_vec2(), quad[0].uv);
            let (w, h) = ((quad[3].uv.x - uv.x) as usize, (quad[3].uv.y - uv.y) as usize);
            for y in 0..h {
                for x in 0..w {
                    let (tx, ty) = (uv.x as usize + x, uv.y as usize + y);
                    let (px, py) = (pos.x.round() as usize + x, pos.y.round() as usize + y);
                    if px < width && py < height {
                        let cell = &mut coverage[py * width + px];
                        *cell = (*cell).max(atlas.pixels[ty * atlas.size[0] + tx].a());
                    }
                }
            }
        }
    }
    let (mut stems, mut solid) = (0, 0);
    for line in coverage.chunks_exact(width) {
        let mut run: Vec<u8> = Vec::new();
        for &alpha in line.iter().chain(std::iter::once(&0)) {
            if alpha > 25 {
                run.push(alpha);
            } else if !run.is_empty() {
                if run.len() <= 3 {
                    stems += 1;
                    solid += usize::from(run.iter().any(|&a| a >= 230));
                }
                run.clear();
            }
        }
    }
    assert!(stems > 0, "the sample draws upright strokes");
    solid as f32 / stems as f32
}

/// With the app's text options, upright strokes of 13-point interface text are more often a solid
/// pixel column than with egui's quarter-pixel glyph positions, which smear a stroke over two
/// grey columns (#76).
#[test]
fn interface_text_stems_are_more_solid_than_with_quarter_pixel_glyphs() {
    for (saved, system) in [(r#"{"theme":"light"}"#, egui::Theme::Dark), (r#"{"theme":"dark"}"#, egui::Theme::Light)] {
        let (h, options) = text_options_of(saved, system);
        let definitions = h.ctx.fonts(|f| f.definitions().clone());
        let text = "Organize pages · Edit text · Fill in illustrated titles";
        let app = solid_stem_share(&definitions, options, text);
        let binned = solid_stem_share(&definitions, egui::epaint::text::TextOptions { subpixel_binning: true, ..options }, text);
        assert!(app > binned, "{saved}: {app} solid with the app's options, {binned} with quarter-pixel glyphs");
    }
}

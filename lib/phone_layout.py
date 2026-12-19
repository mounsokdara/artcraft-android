#!/usr/bin/env python3
"""Gives PhotoCraft a phone layout on Android: a slim app bar, the canvas, a bottom stack of tool
options and a tool strip, panels as bottom sheets and the menus as a full-screen touch menu."""
import sys
from pathlib import Path

ui_dir = Path(sys.argv[1]) / "crates/ui-egui/src"


def replace_once(rel, old, new):
    path = ui_dir / rel
    text = path.read_text(encoding="utf-8")
    if new in text:
        return
    if text.count(old) != 1:
        sys.exit(f"phone layout: anchor not found once in {rel}: {old.strip()}")
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


replace_once(
    "prefs/prefs_ui/appearance.rs",
    "    display_scale(pref, native) / native_scale\n}\n",
    """    #[cfg(target_os = "android")]
    if pref == prefs::UiScale::Auto {
        return phone_zoom(ctx);
    }
    display_scale(pref, native) / native_scale
}

#[cfg(target_os = "android")]
fn phone_zoom(ctx: &egui::Context) -> f32 {
    let monitor = ctx.input(|input| input.viewport().monitor_size);
    let size = monitor.unwrap_or_else(|| ctx.content_rect().size());
    let short_side = size.min_elem() * ctx.zoom_factor();
    if short_side > 0.0 && short_side < 600.0 { (short_side / 340.0).clamp(1.0, 1.25) } else { 1.0 }
}
""",
)

frame = "app/frame.rs"
replace_once(
    frame,
    "        let home = self.home_screen_up();\n",
    """        let home = self.home_screen_up();
        #[cfg(target_os = "android")]
        let phone = crate::phone_ui::active(&ctx);
        #[cfg(not(target_os = "android"))]
        let phone = false;
""",
)
replace_once(frame, ".title_bar_if(menu_bar, ", ".title_bar_if(menu_bar && !phone, ")
replace_once(frame, ".options_bar(options_bar && !home, ", ".options_bar(options_bar && !home && !phone, ")
replace_once(
    frame,
    "let shell_status = status_bar && !home && panels::status_bar::uses_shell_slot(self);",
    "let shell_status = status_bar && !home && !phone && panels::status_bar::uses_shell_slot(self);",
)
replace_once(
    frame,
    "                if home {\n                    canvas::document_area(app, ui);\n                } else {\n",
    """                if phone {
                    #[cfg(target_os = "android")]
                    crate::phone_ui::body(app, ui, home);
                } else if home {
                    canvas::document_area(app, ui);
                } else {
""",
)

# The options bar's right end (Share, Search, workspace switcher) has no room on a phone.
replace_once(
    "panels/options_bar.rs",
    "    bar = bar.trailing(|ui, _| {\n",
    """    #[cfg(target_os = "android")]
    let phone_bar = crate::phone_ui::active(ui.ctx());
    #[cfg(not(target_os = "android"))]
    let phone_bar = false;
    if !phone_bar {
        bar = bar.trailing(|ui, _| {
""",
)
replace_once(
    "panels/options_bar.rs",
    "        right_end(ui, searching, &workspaces, &mut ends);\n    });\n",
    "        right_end(ui, searching, &workspaces, &mut ends);\n    });\n    }\n",
)

# The desktop furniture inside the document area has no place on a phone: the tab strip, the zoom/size
# strip and the scroll bars (the app bar shows the title, pinch and drag move the canvas).
replace_once(
    "canvas/document_area.rs",
    "    let opening = !app.jobs.opens.is_empty();\n",
    """    let opening = !app.jobs.opens.is_empty();
    #[cfg(target_os = "android")]
    let hide_tabs = crate::phone_ui::active(ui.ctx());
    #[cfg(not(target_os = "android"))]
    let hide_tabs = false;
""",
)
replace_once("canvas/document_area.rs", "        if has_tabs {\n            panel = panel.tabs(", "        if has_tabs && !hide_tabs {\n            panel = panel.tabs(")
replace_once(
    "panels/status_bar.rs",
    "    if !normal_body || !app.ui.panels.status_bar || app.home_screen_up() || uses_shell_slot(app) {\n",
    """    #[cfg(target_os = "android")]
    let phone = crate::phone_ui::active(ui.ctx());
    #[cfg(not(target_os = "android"))]
    let phone = false;
    if phone || !normal_body || !app.ui.panels.status_bar || app.home_screen_up() || uses_shell_slot(app) {
""",
)
replace_once(
    "canvas/document_display.rs",
    "    if app.ui.view.hides_chrome() { 0.0 } else { craft::ui::runtime::env::Env::of(ui).tokens.tokens().size.icon.md }",
    "    if app.ui.view.hides_chrome() || phone_without_bars(ui) { 0.0 } else { craft::ui::runtime::env::Env::of(ui).tokens.tokens().size.icon.md }",
)
replace_once(
    "canvas/document_display.rs",
    "    if !app.ui.view.hides_chrome() {\n        let thickness = scroll_bar_thickness(app, ui);",
    "    if !app.ui.view.hides_chrome() && !phone_without_bars(ui) {\n        let thickness = scroll_bar_thickness(app, ui);",
)
display_rs = ui_dir / "canvas/document_display.rs"
display_text = display_rs.read_text(encoding="utf-8")
if "fn phone_without_bars" not in display_text:
    display_rs.write_text(
        display_text
        + """
/// Whether the phone layout runs: it has no scroll bars along the canvas.
fn phone_without_bars(ui: &egui::Ui) -> bool {
    #[cfg(target_os = "android")]
    {
        crate::phone_ui::active(ui.ctx())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = ui;
        false
    }
}
""",
        encoding="utf-8",
    )

lib_rs = ui_dir / "lib.rs"
lib_text = lib_rs.read_text(encoding="utf-8")
if "mod phone_ui;" not in lib_text:
    lib_rs.write_text(lib_text + '\n#[cfg(target_os = "android")]\nmod phone_ui;\n', encoding="utf-8")

(ui_dir / "phone_ui.rs").write_text((Path(__file__).parent / "phone_ui.rs").read_text(encoding="utf-8"), encoding="utf-8")
print("phone layout applied")

#!/usr/bin/env python3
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

replace_once(
    "app/frame.rs",
    "                    crate::panel_docking::show(app, ui, panels_hidden);\n",
    """                    #[cfg(target_os = "android")]
                    let panels_hidden = crate::phone_bar::hides_panels(app, ui) || panels_hidden;
                    crate::panel_docking::show(app, ui, panels_hidden);
""",
)

lib_rs = ui_dir / "lib.rs"
lib_text = lib_rs.read_text(encoding="utf-8")
if "mod phone_bar;" not in lib_text:
    lib_rs.write_text(lib_text + '\n#[cfg(target_os = "android")]\nmod phone_bar;\n', encoding="utf-8")

(ui_dir / "phone_bar.rs").write_text(
    """use crate::PhotocraftApp;
use serde_json::json;

pub(crate) fn hides_panels(app: &mut PhotocraftApp, ui: &mut egui::Ui) -> bool {
    if ui.ctx().content_rect().size().min_elem() >= 600.0 {
        return false;
    }
    let id = egui::Id::new("phone_panels_open");
    let mut open = ui.data(|data| data.get_temp::<bool>(id).unwrap_or(false));
    egui::Panel::bottom("phone_action_bar").resizable(false).exact_size(56.0).show(ui, |ui| {
        ui.columns(4, |columns| {
            let actions = [("Undo", "edit.undo"), ("Redo", "edit.redo"), ("Fit", "view.fitOnScreen")];
            for (column, (label, command)) in columns.iter_mut().zip(actions) {
                let size = egui::vec2(column.available_width(), 48.0);
                if column.add_sized(size, egui::Button::new(label)).clicked()
                    && let Err(error) = app.run(command, json!({}))
                {
                    app.ui.status = error;
                    app.ui.status_error = true;
                }
            }
            if let Some(column) = columns.last_mut() {
                let size = egui::vec2(column.available_width(), 48.0);
                if column.add_sized(size, egui::Button::selectable(open, "Layers")).clicked() {
                    open = !open;
                }
            }
        });
    });
    ui.data_mut(|data| data.insert_temp(id, open));
    !open
}
""",
    encoding="utf-8",
)
print("phone layout applied")

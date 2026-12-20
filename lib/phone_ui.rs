//! The phone layout. Every bar has a fixed size and the sheets and the menu float over the canvas, so the
//! canvas never resizes while the person works: an app bar on top, the canvas, tool options and a tool strip
//! below (a tool rail on the left in landscape).
use crate::PhotocraftApp;
use crate::state::Tool;
use craft::behavior::IconId;
use craft::ui::contract::Show as _;
use craft::ui::display::Icon;
use craft::ui::primitives::IconSpec;
use craft::ui::runtime::env::Env;
use egui::{Align2, Color32, CornerRadius, FontId, Id, Margin, Rect, Sense, Ui, pos2, vec2};
use serde_json::json;

#[derive(Clone, Default)]
struct PhoneState {
    menu: bool,
    sheet: Option<&'static str>,
    sheet_height: f32,
    seen: String,
    seen_at: f64,
}

struct Palette {
    chrome: Color32,
    panel: Color32,
    accent: Color32,
    text: Color32,
    weak: Color32,
    line: Color32,
}

pub(crate) fn active(ctx: &egui::Context) -> bool {
    ctx.content_rect().size().min_elem() < 600.0
}

fn palette(ui: &Ui) -> Palette {
    let env = Env::of(ui);
    let color = &env.tokens.color;
    let px = |value: [u8; 4]| Color32::from_rgba_unmultiplied(value[0], value[1], value[2], value[3]);
    Palette {
        chrome: px(color.surface.chrome.0),
        panel: px(color.surface.panel.0),
        accent: px(color.accent.solid.0),
        text: px(color.text.normal.0),
        weak: px(color.text.muted.0),
        line: px(color.line.divider.0),
    }
}

fn quick_tools() -> [(Tool, &'static str); 14] {
    [
        (Tool::Move, "Move"),
        (Tool::RectMarquee, "Select"),
        (Tool::Lasso, "Lasso"),
        (Tool::QuickSelection, "Smart"),
        (Tool::Crop, "Crop"),
        (Tool::Brush, "Brush"),
        (Tool::Eraser, "Erase"),
        (Tool::Gradient, "Gradient"),
        (Tool::PaintBucket, "Fill"),
        (Tool::Type, "Text"),
        (Tool::Eyedropper, "Pick"),
        (Tool::SpotHealing, "Heal"),
        (Tool::CloneStamp, "Clone"),
        (Tool::Hand, "Pan"),
    ]
}

fn sheet_tabs() -> [(&'static str, &'static str, &'static str); 8] {
    [
        ("tools", "move", "Tools"),
        ("layers", "layers", "Layers"),
        ("adjustments", "contrast", "Adjust"),
        ("properties", "adjustments", "Props"),
        ("color", "palette", "Color"),
        ("brushes", "brush", "Brush"),
        ("history", "clock", "History"),
        ("swatches", "swatch_book", "Swatches"),
    ]
}

/// A tool's name from its variant: `MagicWand` reads "Magic Wand".
fn tool_label(tool: Tool) -> String {
    let name = format!("{tool:?}");
    let mut label = String::new();
    for (index, letter) in name.chars().enumerate() {
        if index > 0 && letter.is_uppercase() {
            label.push(' ');
        }
        label.push(letter);
    }
    label
}

/// One touch target: an icon over a short label, tinted while selected or pressed. True when tapped.
fn tile(ui: &mut Ui, key: &str, size: egui::Vec2, icon: IconId, label: &str, selected: bool, enabled: bool) -> bool {
    let colors = palette(ui);
    let side = Env::of(ui).tokens.tokens().size.icon.md;
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    if selected {
        painter.rect_filled(rect.shrink(3.0), CornerRadius::same(14), colors.accent.gamma_multiply(0.32));
        let mark = Rect::from_center_size(pos2(rect.center().x, rect.bottom() - 4.0), vec2(18.0, 3.0));
        painter.rect_filled(mark, CornerRadius::same(2), colors.accent);
    }
    let labelled = !label.is_empty();
    let icon_y = if labelled { rect.top() + 9.0 + side / 2.0 } else { rect.center().y };
    let icon_rect = Rect::from_center_size(pos2(rect.center().x, icon_y), vec2(side, side));
    ui.scope_builder(egui::UiBuilder::new().max_rect(icon_rect), |ui| {
        if !enabled {
            ui.set_opacity(0.35);
        }
        Icon::new(IconSpec::svg(icon)).show(ui);
    });
    if labelled {
        let ink = if selected { colors.text } else { colors.weak };
        let galley = painter.layout(label.to_owned(), FontId::proportional(10.5), ink, rect.width() - 6.0);
        let at = pos2(rect.center().x - galley.size().x / 2.0, icon_rect.bottom() + 4.0);
        painter.galley(at, galley, ink);
    }
    let response = ui.interact(rect, ui.id().with(key), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && response.is_pointer_button_down_on() && !ui.input(|input| input.pointer.is_decidedly_dragging()) {
        painter.rect_filled(rect.shrink(3.0), CornerRadius::same(14), colors.text.gamma_multiply(0.14));
    }
    enabled && response.clicked()
}

fn run(app: &mut PhotocraftApp, ctx: &egui::Context, command: &str) {
    if let Err(error) = crate::menus::invoke(app, ctx, command, json!({})) {
        app.ui.status = error;
        app.ui.status_error = true;
    }
}

fn load(ctx: &egui::Context) -> PhoneState {
    ctx.data_mut(|data| data.get_temp::<PhoneState>(Id::new("phone_ui_state"))).unwrap_or_default()
}

fn store(ctx: &egui::Context, state: PhoneState) {
    ctx.data_mut(|data| data.insert_temp(Id::new("phone_ui_state"), state));
}

fn toggle_sheet(state: &mut PhoneState, id: &'static str) {
    state.sheet = if state.sheet == Some(id) { None } else { Some(id) };
}

pub(crate) fn body(app: &mut PhotocraftApp, ui: &mut Ui, home: bool) {
    let ctx = ui.ctx().clone();
    let mut state = load(&ctx);
    if (state.menu || state.sheet.is_some()) && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        state.menu = false;
        state.sheet = None;
    }
    let colors = palette(ui);
    let content = ctx.content_rect();
    let wide = content.width() > content.height() * 1.15;
    let bar_frame = || egui::Frame::new().fill(colors.chrome).inner_margin(Margin::symmetric(4, 2));

    if !home {
        if !wide {
            egui::Panel::bottom("phone_tools").resizable(false).exact_size(66.0).frame(bar_frame()).show(ui, |ui| {
                tool_strip(app, ui, &mut state, false);
            });
        }
        egui::Panel::bottom("phone_options").resizable(false).exact_size(50.0).frame(bar_frame()).show(ui, |ui| {
            ui.shrink_clip_rect(ui.max_rect());
            crate::panels::options_bar(app, ui);
        });
    }
    egui::Panel::top("phone_top").resizable(false).exact_size(56.0).frame(bar_frame()).show(ui, |ui| {
        top_bar(app, ui, &mut state, home);
    });
    if !home && wide {
        egui::Panel::left("phone_rail").resizable(false).exact_size(72.0).frame(bar_frame()).show(ui, |ui| {
            tool_strip(app, ui, &mut state, true);
        });
    }
    let canvas = ui.available_rect_before_wrap();
    crate::canvas::document_area(app, ui);

    if !home && let Some(sheet_id) = state.sheet {
        sheet(app, &ctx, &mut state, sheet_id, canvas);
    }
    toast(app, &ctx, &mut state);
    if state.menu {
        menu(app, &ctx, &mut state);
    }
    store(&ctx, state);
}

fn top_bar(app: &mut PhotocraftApp, ui: &mut Ui, state: &mut PhoneState, home: bool) {
    let ctx = ui.ctx().clone();
    let has_doc = app.session.active().is_some();
    let can_undo = crate::menus::is_enabled(app, "edit.undo");
    let can_redo = crate::menus::is_enabled(app, "edit.redo");
    let title = crate::panels::title_bar::title_text(app);
    let ink = palette(ui).text;
    let right = if home { 0.0 } else { 4.0 * 46.0 };
    let title_width = (ui.available_width() - 48.0 - right - 8.0).max(40.0);
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    ui.horizontal_centered(|ui| {
        if tile(ui, "menu", vec2(48.0, 48.0), IconId::new("menu"), "", state.menu, true) {
            state.menu = !state.menu;
        }
        ui.allocate_ui_with_layout(vec2(title_width, 48.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(egui::RichText::new(title).size(16.0).strong().color(ink)).truncate());
        });
        if home {
            return;
        }
        if tile(ui, "undo", vec2(46.0, 48.0), IconId::new("undo"), "", false, can_undo) {
            run(app, &ctx, "edit.undo");
        }
        if tile(ui, "redo", vec2(46.0, 48.0), IconId::new("redo"), "", false, can_redo) {
            run(app, &ctx, "edit.redo");
        }
        if tile(ui, "layers", vec2(46.0, 48.0), IconId::new("layers"), "", state.sheet == Some("layers"), has_doc) {
            toggle_sheet(state, "layers");
        }
        let command = if crate::export_dialog::share_supported() { "file.export.shareJpg" } else { "file.export.quickExportAsPng" };
        if tile(ui, "export", vec2(46.0, 48.0), IconId::new("export"), "", false, has_doc) {
            run(app, &ctx, command);
        }
    });
}

/// Foreground over background colour; tapping it opens the Color sheet.
fn color_chip(app: &PhotocraftApp, ui: &mut Ui, state: &mut PhoneState, size: egui::Vec2) {
    let to_color = |c: [f32; 4]| Color32::from_rgb((c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8);
    let tools = &app.session.tools;
    let line = palette(ui).line;
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    let back = Rect::from_center_size(rect.center() + vec2(8.0, 6.0), vec2(22.0, 22.0));
    painter.rect_filled(back, CornerRadius::same(5), to_color(tools.background));
    painter.rect_stroke(back, CornerRadius::same(5), egui::Stroke::new(1.0, line), egui::StrokeKind::Inside);
    let front = rect.center() - vec2(5.0, 4.0);
    painter.circle_filled(front, 12.0, to_color(tools.foreground));
    painter.circle_stroke(front, 12.0, egui::Stroke::new(1.5, line));
    if ui.interact(rect, ui.id().with("color_chip"), Sense::click()).clicked() {
        toggle_sheet(state, "color");
    }
}

fn tool_tiles(ui: &mut Ui, state: &mut PhoneState, current: Tool, size: egui::Vec2) -> Option<Tool> {
    ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
    let mut picked = None;
    for (tool, label) in quick_tools() {
        if tile(ui, label, size, crate::icons::tool_icon(tool), label, current == tool, true) {
            picked = Some(tool);
        }
    }
    if tile(ui, "all_tools", size, IconId::new("more"), "All", state.sheet == Some("tools"), true) {
        toggle_sheet(state, "tools");
    }
    picked
}

fn tool_strip(app: &mut PhotocraftApp, ui: &mut Ui, state: &mut PhoneState, vertical: bool) {
    let current = crate::tool_memory::selected(app);
    let hidden = egui::scroll_area::ScrollBarVisibility::AlwaysHidden;
    let mut picked = None;
    if vertical {
        ui.vertical(|ui| {
            color_chip(app, ui, state, vec2(64.0, 56.0));
            let room = ui.available_height();
            let scrolled = egui::ScrollArea::vertical().id_salt("phone_tool_rail").scroll_bar_visibility(hidden).max_height(room).show(ui, |ui| {
                ui.vertical(|ui| tool_tiles(ui, state, current, vec2(64.0, 60.0))).inner
            });
            picked = scrolled.inner;
        });
    } else {
        ui.horizontal(|ui| {
            color_chip(app, ui, state, vec2(60.0, 60.0));
            let room = ui.available_width();
            let scrolled = egui::ScrollArea::horizontal().id_salt("phone_tool_strip").scroll_bar_visibility(hidden).max_width(room).show(ui, |ui| {
                ui.horizontal(|ui| tool_tiles(ui, state, current, vec2(60.0, 60.0))).inner
            });
            picked = scrolled.inner;
        });
    }
    if let Some(tool) = picked {
        crate::tool_memory::select(app, tool);
    }
}

/// A bottom sheet floating over the canvas: a drag handle, the panel tabs and the panel itself.
fn sheet(app: &mut PhotocraftApp, ctx: &egui::Context, state: &mut PhoneState, sheet_id: &'static str, canvas: Rect) {
    let limit = (canvas.height() * 0.85).max(240.0);
    if state.sheet_height <= 0.0 {
        state.sheet_height = canvas.height() * 0.5;
    }
    state.sheet_height = state.sheet_height.clamp(220.0, limit);
    let height = state.sheet_height;
    let margin = 6.0;
    let frame_size = vec2(canvas.width(), height);
    let inner_size = frame_size - vec2(2.0 * margin, 2.0 * margin);
    let origin = pos2(canvas.left(), canvas.bottom() - height);
    egui::Area::new(Id::new("phone_sheet")).order(egui::Order::Foreground).fixed_pos(origin).constrain(false).show(ctx, |ui| {
        let colors = palette(ui);
        let frame = egui::Frame::new()
            .fill(colors.panel)
            .stroke(egui::Stroke::new(1.0, colors.line))
            .corner_radius(CornerRadius { nw: 18, ne: 18, sw: 0, se: 0 })
            .inner_margin(Margin::same(margin as i8));
        frame.show(ui, |ui| {
            ui.set_min_size(inner_size);
            ui.set_max_size(inner_size);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (handle, response) = ui.allocate_exact_size(vec2(inner_size.x, 22.0), Sense::drag());
            ui.painter().rect_filled(Rect::from_center_size(handle.center(), vec2(40.0, 4.0)), CornerRadius::same(2), colors.line);
            if response.dragged() {
                state.sheet_height = (height - response.drag_delta().y).clamp(220.0, limit);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let tabs_width = (inner_size.x - 52.0).max(60.0);
                ui.allocate_ui(vec2(tabs_width, 56.0), |ui| {
                    egui::ScrollArea::horizontal().id_salt("phone_sheet_tabs").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for (id, icon, label) in sheet_tabs() {
                                if tile(ui, id, vec2(62.0, 54.0), IconId::new(icon), label, sheet_id == id, true) {
                                    state.sheet = Some(id);
                                }
                            }
                        });
                    });
                });
                if tile(ui, "sheet_close", vec2(48.0, 54.0), IconId::new("chevron_down"), "", false, true) {
                    state.sheet = None;
                }
            });
            let room = vec2(inner_size.x, (inner_size.y - 22.0 - 56.0).max(40.0));
            ui.allocate_ui(room, |ui| {
                ui.shrink_clip_rect(ui.max_rect());
                if sheet_id == "tools" {
                    all_tools(app, ui, room.y);
                } else {
                    crate::panel_docking::body(app, ui, sheet_id);
                }
            });
        });
    });
}

/// Every tool as a grid of tiles, for the ones the quick strip leaves out.
fn all_tools(app: &mut PhotocraftApp, ui: &mut Ui, room: f32) {
    let current = crate::tool_memory::selected(app);
    let columns = ((ui.available_width() / 76.0).floor() as usize).max(3);
    let width = ((ui.available_width() - 4.0 * (columns as f32 - 1.0)) / columns as f32).floor();
    let mut picked = None;
    egui::ScrollArea::vertical().id_salt("phone_all_tools").max_height(room).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for row in Tool::ALL.chunks(columns) {
            ui.horizontal(|ui| {
                for tool in row {
                    let label = tool_label(*tool);
                    if tile(ui, &label, vec2(width, 72.0), crate::icons::tool_icon(*tool), &label, current == *tool, true) {
                        picked = Some(*tool);
                    }
                }
            });
        }
    });
    if let Some(tool) = picked {
        crate::tool_memory::select(app, tool);
    }
}

fn toast(app: &PhotocraftApp, ctx: &egui::Context, state: &mut PhoneState) {
    let now = ctx.input(|input| input.time);
    if app.ui.status != state.seen {
        state.seen = app.ui.status.clone();
        state.seen_at = now;
    }
    if state.seen.is_empty() || now - state.seen_at > 4.0 {
        return;
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(500));
    let failed = app.ui.status_error;
    let message = state.seen.clone();
    let width = ctx.content_rect().width() - 48.0;
    egui::Area::new(Id::new("phone_toast")).order(egui::Order::Tooltip).anchor(Align2::CENTER_TOP, vec2(0.0, 64.0)).interactable(false).show(ctx, |ui| {
        let fill = if failed { Color32::from_rgb(150, 40, 40) } else { Color32::from_rgb(40, 40, 46) };
        egui::Frame::new().fill(fill).corner_radius(CornerRadius::same(16)).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
            ui.set_max_width(width);
            ui.add(egui::Label::new(egui::RichText::new(message).color(Color32::WHITE).size(13.5)));
        });
    });
}

fn menu_sections() -> [(&'static str, Vec<(&'static str, &'static str, &'static str)>); 6] {
    [
        ("File", vec![
            ("new_file", "New", "file.new"),
            ("folder_open", "Open", "file.open"),
            ("save", "Save", "file.save"),
            ("copy", "Save As", "file.saveAs"),
            ("export", "Export", "file.export.exportAs"),
            ("close", "Close", "file.close"),
        ]),
        ("Edit", vec![
            ("undo", "Undo", "edit.undo"),
            ("redo", "Redo", "edit.redo"),
            ("copy", "Copy", "edit.copy"),
            ("new_layer", "Paste", "edit.paste"),
            ("move", "Transform", "edit.freeTransform"),
            ("paint_bucket", "Fill", "edit.fill"),
        ]),
        ("Image", vec![
            ("scaling", "Size", "image.imageSize"),
            ("frame_placeholder", "Canvas", "image.canvasSize"),
            ("crop", "Crop", "image.crop"),
            ("sparkles", "Auto tone", "image.autoTone"),
            ("flip_horizontal", "Flip H", "image.imageRotation.flipCanvasHorizontal"),
            ("flip_vertical", "Flip V", "image.imageRotation.flipCanvasVertical"),
        ]),
        ("Adjust", vec![
            ("adjustment_brightness_contrast", "Bright", "image.adjustments.brightnessContrast"),
            ("adjustment_levels", "Levels", "image.adjustments.levels"),
            ("adjustment_curves", "Curves", "image.adjustments.curves"),
            ("adjustment_hue_saturation", "Hue/Sat", "image.adjustments.hueSaturation"),
            ("adjustment_vibrance", "Vibrance", "image.adjustments.vibrance"),
            ("adjustment_black_white", "B & W", "image.adjustments.blackWhite"),
        ]),
        ("Select", vec![
            ("marquee_rect", "All", "select.all"),
            ("ban", "None", "select.deselect"),
            ("swap_horizontal", "Invert", "select.inverse"),
            ("droplet", "Feather", "select.modify.feather"),
        ]),
        ("Layer", vec![
            ("new_layer", "New", "layer.new.layer"),
            ("copy", "Duplicate", "layer.duplicate"),
            ("trash", "Delete", "layer.delete"),
            ("link_layers", "Merge", "layer.mergeLayers"),
            ("layers", "Flatten", "layer.flattenImage"),
        ]),
    ]
}

fn menu(app: &mut PhotocraftApp, ctx: &egui::Context, state: &mut PhoneState) {
    let screen = ctx.content_rect();
    let sections = menu_sections();
    let flags: Vec<Vec<bool>> = sections.iter().map(|(_, entries)| entries.iter().map(|(_, _, command)| crate::menus::is_enabled(app, command)).collect()).collect();
    let mut chosen: Option<&'static str> = None;
    egui::Area::new(Id::new("phone_menu")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let colors = palette(ui);
        egui::Frame::new().fill(colors.panel).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
            ui.set_min_size(screen.size() - vec2(24.0, 20.0));
            ui.set_max_size(screen.size() - vec2(24.0, 20.0));
            ui.horizontal(|ui| {
                if tile(ui, "menu_close", vec2(48.0, 48.0), IconId::new("close"), "", false, true) {
                    state.menu = false;
                }
                ui.add(egui::Label::new(egui::RichText::new("Menu").size(20.0).strong().color(colors.text)));
            });
            egui::ScrollArea::vertical().id_salt("phone_menu_scroll").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for ((title, entries), enabled) in sections.iter().zip(&flags) {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(*title).size(13.0).strong().color(colors.weak));
                    let columns = 4usize;
                    let width = ((ui.available_width() - 6.0 * (columns as f32 - 1.0)) / columns as f32).floor();
                    for (row, row_enabled) in entries.chunks(columns).zip(enabled.chunks(columns)) {
                        ui.horizontal(|ui| {
                            for ((icon, label, command), on) in row.iter().zip(row_enabled) {
                                if tile(ui, command, vec2(width, 68.0), IconId::new(*icon), label, false, *on) {
                                    chosen = Some(*command);
                                }
                            }
                        });
                    }
                }
                ui.add_space(10.0);
                ui.label(egui::RichText::new("More").size(13.0).strong().color(colors.weak));
                ui.horizontal(|ui| {
                    let width = ((ui.available_width() - 12.0) / 3.0).floor();
                    for (icon, label, command) in [("search", "Find command", "edit.search"), ("settings", "Settings", "edit.preferences.general"), ("info", "About", "help.about")] {
                        if tile(ui, command, vec2(width, 68.0), IconId::new(icon), label, false, true) {
                            chosen = Some(command);
                        }
                    }
                });
                ui.add_space(10.0);
                ui.label(egui::RichText::new("All menus").size(13.0).strong().color(colors.weak));
                egui::ScrollArea::horizontal().id_salt("phone_all_menus").show(ui, |ui| {
                    crate::menus::menu_bar(app, ui);
                });
                ui.add_space(24.0);
            });
        });
    });
    if let Some(command) = chosen {
        state.menu = false;
        run(app, ctx, command);
    }
}

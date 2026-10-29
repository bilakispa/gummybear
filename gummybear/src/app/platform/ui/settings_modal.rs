use egui::{Align, Button, Context, Frame, Id, Label, Layout, Margin, Modal, RichText, Slider, Ui};

use crate::app::{
    constants::{MAX_SCALE, MIN_SCALE},
    dialog::pick_bios,
    AppAction, Settings,
};

#[derive(Default)]
pub struct SettingsModal {
    open: bool,
    draft: Option<Settings>,
}

impl SettingsModal {
    pub fn open(&mut self, settings: &Settings) {
        self.open = true;
        self.draft = Some(settings.clone());
    }

    pub fn close(&mut self) {
        self.open = false;
        self.draft = None;
    }

    pub fn show(&mut self, ctx: &Context, actions: &mut Vec<AppAction>) {
        if !self.open {
            return;
        }

        let Some(draft) = &mut self.draft else {
            return;
        };

        let modal = Modal::new(Id::new("settings_modal")).show(ctx, |ui| {
            ui.set_width(300.0);

            ui.vertical_centered(|ui| {
                ui.heading("Settings");
            });
            ui.add_space(8.0);

            draw_bios_section(ui, draft);

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            draw_display_section(ui, draft);

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            if ui.button("Save").clicked() {
                actions.push(AppAction::SaveSettings(draft.clone()));
                ui.close();
            }
        });

        if modal.should_close() {
            actions.push(AppAction::CloseSettingsModal);
        }
    }
}

fn draw_bios_section(ui: &mut Ui, draft: &mut Settings) {
    let selected_bios = match &draft.bios_path {
        Some(p) => p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| p.display().to_string()),
        None => "(none)".to_string(),
    };

    ui.label(RichText::new("Boot ROM").size(16.0));
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let clear_button_enabled = draft.bios_path.is_some();
            if ui
                .add_enabled(clear_button_enabled, Button::new("🗑"))
                .on_hover_text("Clear")
                .on_disabled_hover_text("Clear")
                .clicked()
            {
                draft.bios_path = None;
            }

            if ui.button("🗁").on_hover_text("Load").clicked() {
                if let Some(path) = pick_bios(&draft.bios_path) {
                    draft.bios_path = Some(path);
                }
            }

            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let mut selected_bios_text = RichText::new(selected_bios).monospace();
                if draft.bios_path.is_none() {
                    selected_bios_text = selected_bios_text.weak();
                }

                Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .inner_margin(Margin::symmetric(6, 2))
                    .corner_radius(3.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());

                        let label = ui.add(Label::new(selected_bios_text).truncate());

                        if let Some(path) = &draft.bios_path {
                            label.on_hover_text(path.display().to_string());
                        }
                    });
            });
        });
    });
}

fn draw_display_section(ui: &mut Ui, draft: &mut Settings) {
    ui.label(RichText::new("Display").size(16.0));
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.label("Scale:");
        ui.add(Slider::new(&mut draft.scale, MIN_SCALE..=MAX_SCALE));
    });
}

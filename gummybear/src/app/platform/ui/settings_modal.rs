use clap::ValueEnum;
use egui::{
    pos2, vec2, Align, Button, Color32, ComboBox, Context, Frame, Grid, Id, Label, Layout, Margin,
    Modal, Rect, RichText, Sense, Slider, Stroke, StrokeKind, Ui,
};
use sdl2::event::Event;

use crate::{
    app::{
        constants::{MAX_SCALE, MIN_SCALE},
        dialog::pick_bios,
        platform::{display::ScreenPalette, input::Binding},
        AppAction, Settings,
    },
    args::PaletteType,
};

#[derive(Default)]
pub struct SettingsModal {
    open: bool,
    draft: Option<Settings>,
    pending_rebind: Option<Binding>,
}

impl SettingsModal {
    pub fn open(&mut self, settings: &Settings) {
        self.open = true;
        self.draft = Some(settings.clone());
        self.pending_rebind = None;
    }

    pub fn close(&mut self) {
        self.open = false;
        self.draft = None;
        self.pending_rebind = None;
    }

    pub fn try_capture_key(&mut self, event: &Event) -> bool {
        let Some(binding) = self.pending_rebind else {
            return false;
        };

        let Some(draft) = &mut self.draft else {
            return false;
        };

        match event {
            Event::KeyDown {
                keycode: Some(keycode),
                repeat: false,
                ..
            } => {
                draft.keybinds.rebind(binding, *keycode);
                self.pending_rebind = None;
                true
            }
            Event::KeyDown { repeat: true, .. } => true,
            _ => false,
        }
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
            section_separator(ui);
            draw_display_section(ui, draft);
            section_separator(ui);
            draw_audio_section(ui, draft);
            section_separator(ui);
            draw_keybinds_section(ui, draft, &mut self.pending_rebind);

            section_separator(ui);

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

fn section_separator(ui: &mut Ui) {
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);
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

    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.label("Palette:");

        ComboBox::from_id_salt("palette_combo")
            .selected_text(format!("{:?}", draft.palette))
            .width(135.0)
            .show_ui(ui, |ui| {
                Grid::new("palette_grid")
                    .num_columns(2)
                    .spacing([8.0, 2.0])
                    .show(ui, |ui| {
                        for palette in PaletteType::value_variants() {
                            let selected = *palette == draft.palette;
                            if ui
                                .selectable_label(selected, format!("{:?}", palette))
                                .clicked()
                            {
                                draft.palette = *palette;
                            }

                            draw_palette_preview(ui, *palette);

                            ui.end_row();
                        }
                    });
            });

        draw_palette_preview(ui, draft.palette);
    });
}

fn draw_palette_preview(ui: &mut Ui, palette: PaletteType) {
    let screen_palette: ScreenPalette = palette.into();

    let cell = 18.0;
    let total_width = cell * 5.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total_width, cell), Sense::hover());

    let mut colors = Vec::with_capacity(5);
    colors.push(screen_palette.off_color);
    colors.extend_from_slice(&screen_palette.colors);

    for (i, &[r, g, b]) in colors.iter().enumerate() {
        let x = rect.min.x + ((i as f32) * cell);
        let y = rect.min.y;
        let cell_rect = Rect::from_min_size(pos2(x, y), vec2(cell, cell));

        ui.painter()
            .rect_filled(cell_rect, 0.0, Color32::from_rgb(r, g, b));
    }

    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, Color32::from_gray(60)),
        StrokeKind::Inside,
    );
}

fn draw_audio_section(ui: &mut Ui, draft: &mut Settings) {
    ui.label(RichText::new("Audio").size(16.0));
    ui.add_space(4.0);

    ui.horizontal(|ui| {
        ui.label("Volume:");

        let volume_enabled = !draft.muted;
        ui.add_enabled_ui(volume_enabled, |ui| {
            ui.add(
                Slider::new(&mut draft.volume, 0.0..=1.0)
                    .show_value(true)
                    .fixed_decimals(2),
            );
        });

        ui.checkbox(&mut draft.muted, "Mute");
    });
}

fn draw_keybinds_section(ui: &mut Ui, draft: &mut Settings, pending_rebind: &mut Option<Binding>) {
    ui.label(RichText::new("Keybinds").size(16.0));
    ui.add_space(4.0);

    Grid::new("keybinds_grid")
        .num_columns(2)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            for binding in Binding::ALL {
                ui.label(binding.label());

                let is_pending = *pending_rebind == Some(binding);
                let button_text = if is_pending {
                    "Press a key…".to_string()
                } else {
                    draft.keybinds.get(binding).name()
                };

                let mut keybind_button = Button::new(RichText::new(button_text).monospace());
                if is_pending {
                    keybind_button = keybind_button.fill(ui.visuals().selection.bg_fill);
                }

                let response = ui.add_sized([140.0, 22.0], keybind_button);

                if response.clicked() {
                    *pending_rebind = if is_pending { None } else { Some(binding) };
                }

                ui.end_row();
            }
        });
}

mod settings_modal;

use egui::{Align, Button, Label, Layout, Panel, RichText};
use egui_sdl2::EguiCanvas;
use sdl2::event::Event;
use std::path::Path;

use super::display::Display;
use crate::app::{
    dialog::pick_rom,
    platform::layout::{STATUS_BAR_HEIGHT, TOOL_BAR_HEIGHT},
    AppAction, AppState,
};
use settings_modal::SettingsModal;

pub struct Ui {
    canvas: EguiCanvas,
    pub settings_modal: SettingsModal,
}

impl Ui {
    pub fn new(display: &Display) -> Self {
        Self {
            canvas: EguiCanvas::new(&display.canvas),
            settings_modal: SettingsModal::default(),
        }
    }

    pub fn on_event(&mut self, display: &Display, event: &Event) {
        if self.settings_modal.try_capture_key(event) {
            return;
        }

        let _ = self.canvas.on_event(&display.canvas, event);
    }

    pub fn update(&mut self, state: &AppState, last_rom: Option<&Path>) -> Vec<AppAction> {
        let mut actions: Vec<AppAction> = Vec::new();

        self.canvas.run_ui(|ui| {
            ui.ctx().set_pixels_per_point(1.0);

            Self::draw_tool_bar(ui, state, last_rom, &mut actions);
            Self::draw_status_bar(ui, state, last_rom);
            Self::draw_main_area(ui, state, last_rom, &mut actions);

            self.settings_modal.show(ui.ctx(), &mut actions);
        });

        actions
    }

    pub fn draw(&mut self, display: &mut Display) {
        self.canvas.paint(&mut display.canvas);
    }

    fn draw_tool_bar(
        ui: &mut egui::Ui,
        state: &AppState,
        last_rom: Option<&Path>,
        actions: &mut Vec<AppAction>,
    ) {
        Panel::top("tool_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(TOOL_BAR_HEIGHT as f32);

                if ui.button("🗁").on_hover_text("Load ROM").clicked() {
                    let last_rom_dir = last_rom.and_then(|p| p.parent());
                    if let Some(path) = pick_rom(last_rom_dir) {
                        actions.push(AppAction::LoadRom(path));
                    }
                }

                let reset_enabled = matches!(state, AppState::Running | AppState::Paused);
                if ui
                    .add_enabled(reset_enabled, Button::new("↻"))
                    .on_hover_text("Reset (F9)")
                    .on_disabled_hover_text("Reset (F9)")
                    .clicked()
                {
                    actions.push(AppAction::Reset);
                }

                ui.separator();

                let start_resume_enabled =
                    *state == AppState::Paused || (*state == AppState::Idle && last_rom.is_some());
                let start_resume_tooltip = if *state == AppState::Idle {
                    "Start"
                } else {
                    "Resume (F8)"
                };

                if ui
                    .add_enabled(start_resume_enabled, Button::new("⏵"))
                    .on_hover_text(start_resume_tooltip)
                    .on_disabled_hover_text(start_resume_tooltip)
                    .clicked()
                {
                    if *state == AppState::Idle {
                        if let Some(rom) = last_rom {
                            actions.push(AppAction::LoadRom(rom.to_path_buf()))
                        }
                    } else {
                        actions.push(AppAction::Resume);
                    }
                }

                let pause_enabled = *state == AppState::Running;
                if ui
                    .add_enabled(pause_enabled, Button::new("⏸"))
                    .on_hover_text("Pause (F8)")
                    .on_disabled_hover_text("Pause (F8)")
                    .clicked()
                {
                    actions.push(AppAction::Pause);
                }

                let stop_enabled = matches!(state, AppState::Running | AppState::Paused);
                if ui
                    .add_enabled(stop_enabled, Button::new("⏹"))
                    .on_hover_text("Stop")
                    .on_disabled_hover_text("Stop")
                    .clicked()
                {
                    actions.push(AppAction::Stop);
                }

                ui.separator();

                if ui.button("⚙").on_hover_text("Settings").clicked() {
                    actions.push(AppAction::OpenSettingsModal);
                }
            })
        });
    }

    fn draw_status_bar(ui: &mut egui::Ui, state: &AppState, last_rom: Option<&Path>) {
        Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(STATUS_BAR_HEIGHT as f32);

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(state.label());

                    let title = match last_rom {
                        Some(rom) => rom
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| rom.display().to_string()),
                        None => "No ROM loaded".to_string(),
                    };

                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(Label::new(title).truncate())
                    });
                });
            });
        });
    }

    fn draw_main_area(
        ui: &mut egui::Ui,
        state: &AppState,
        last_rom: Option<&Path>,
        actions: &mut Vec<AppAction>,
    ) {
        if state == &AppState::Idle {
            Self::draw_idle_screen(ui, last_rom, actions)
        }
    }

    fn draw_idle_screen(ui: &mut egui::Ui, last_rom: Option<&Path>, actions: &mut Vec<AppAction>) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);

                match last_rom {
                    None => {
                        ui.label(RichText::new("No ROM loaded.").size(24.0));
                    }
                    Some(rom) => {
                        let filename = rom
                            .file_name()
                            .map(|name| name.to_string_lossy().into_owned())
                            .unwrap_or_else(|| rom.display().to_string());

                        ui.add(
                            Label::new(RichText::new(format!("Last ROM: {}", filename)).size(24.0))
                                .truncate(),
                        );

                        ui.add_space(10.0);

                        if ui.button(RichText::new("Start").size(18.0)).clicked() {
                            actions.push(AppAction::LoadRom(rom.to_path_buf()));
                        }
                    }
                }

                ui.add_space(30.0);

                if ui.button(RichText::new("Load ROM").size(18.0)).clicked() {
                    let last_rom_dir = last_rom.and_then(|p| p.parent());
                    if let Some(path) = pick_rom(last_rom_dir) {
                        actions.push(AppAction::LoadRom(path));
                    }
                }
            });
        });
    }
}

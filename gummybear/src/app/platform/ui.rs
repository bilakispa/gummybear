use egui::Panel;
use egui_sdl2::EguiCanvas;
use sdl2::event::Event;

use crate::app::{
    dialog,
    platform::layout::{STATUS_BAR_HEIGHT, TOOL_BAR_HEIGHT},
    AppAction, AppState,
};

use super::display::Display;

pub struct Ui {
    canvas: EguiCanvas,
}

impl Ui {
    pub fn new(display: &Display) -> Self {
        Self {
            canvas: EguiCanvas::new(&display.canvas),
        }
    }

    pub fn on_event(&mut self, display: &Display, event: &Event) {
        let _ = self.canvas.on_event(&display.canvas, event);
    }

    pub fn update(&mut self, state: &AppState) -> Vec<AppAction> {
        let mut actions: Vec<AppAction> = Vec::new();

        self.canvas.run_ui(|ui| {
            ui.ctx().set_pixels_per_point(1.0);

            Self::draw_tool_bar(ui, state, &mut actions);
            Self::draw_status_bar(ui, state);
            Self::draw_main_area(ui, state, &mut actions);
        });

        actions
    }

    pub fn draw(&mut self, display: &mut Display) {
        self.canvas.paint(&mut display.canvas);
    }

    fn draw_tool_bar(ui: &mut egui::Ui, state: &AppState, actions: &mut Vec<AppAction>) {
        Panel::top("tool_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(TOOL_BAR_HEIGHT as f32);

                if ui.button("🗁").on_hover_text("Load ROM").clicked() {
                    if let Some(path) = dialog::pick_rom() {
                        actions.push(AppAction::LoadRom(path));
                    }
                }

                let reset_enabled = matches!(state, AppState::Running | AppState::Paused);
                if ui
                    .add_enabled(reset_enabled, egui::Button::new("↻"))
                    .on_hover_text("Reset")
                    .on_disabled_hover_text("Reset")
                    .clicked()
                {
                    actions.push(AppAction::Reset);
                }

                ui.separator();

                let resume_enabled = *state == AppState::Paused;
                if ui
                    .add_enabled(resume_enabled, egui::Button::new("⏵"))
                    .on_hover_text("Resume")
                    .on_disabled_hover_text("Resume")
                    .clicked()
                {
                    actions.push(AppAction::Resume);
                }

                let pause_enabled = *state == AppState::Running;
                if ui
                    .add_enabled(pause_enabled, egui::Button::new("⏸"))
                    .on_hover_text("Pause")
                    .on_disabled_hover_text("Pause")
                    .clicked()
                {
                    actions.push(AppAction::Pause);
                }

                let stop_enabled = matches!(state, AppState::Running | AppState::Paused);
                if ui
                    .add_enabled(stop_enabled, egui::Button::new("⏹"))
                    .on_hover_text("Stop")
                    .on_disabled_hover_text("Stop")
                    .clicked()
                {
                    actions.push(AppAction::Stop);
                }
            })
        });
    }

    fn draw_status_bar(ui: &mut egui::Ui, state: &AppState) {
        let label = format!("{:?}", state);

        Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(STATUS_BAR_HEIGHT as f32);

                ui.label(label);
            });
        });
    }

    fn draw_main_area(ui: &mut egui::Ui, state: &AppState, actions: &mut Vec<AppAction>) {
        if state == &AppState::Idle {
            Self::draw_idle_screen(ui, actions)
        }
    }

    fn draw_idle_screen(ui: &mut egui::Ui, actions: &mut Vec<AppAction>) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(egui::RichText::new("No ROM loaded.").size(24.0));
                ui.add_space(20.0);

                if ui
                    .button(egui::RichText::new("Load ROM").size(18.0))
                    .clicked()
                {
                    if let Some(path) = dialog::pick_rom() {
                        actions.push(AppAction::LoadRom(path));
                    }
                }
            });
        });
    }
}

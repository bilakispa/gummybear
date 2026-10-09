use egui::Panel;
use egui_sdl2::EguiCanvas;
use sdl2::event::Event;

use crate::app::{dialog, AppAction, AppState};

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
        let label = format!("{:?}", state);
        let mut actions: Vec<AppAction> = Vec::new();

        self.canvas.run_ui(|ui| {
            ui.ctx().set_pixels_per_point(1.0);

            Self::draw_menu_bar(ui, &mut actions);
            Self::draw_status_bar(ui, &label);
        });

        actions
    }

    pub fn draw(&mut self, display: &mut Display) {
        self.canvas.paint(&mut display.canvas);
    }

    fn draw_menu_bar(ui: &mut egui::Ui, actions: &mut Vec<AppAction>) {
        Panel::top("menu_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Load ROM").clicked() {
                        if let Some(path) = dialog::pick_rom() {
                            actions.push(AppAction::LoadRom(path));
                        }
                        ui.close();
                    }

                    ui.separator();

                    if ui.button("Quit").clicked() {
                        actions.push(AppAction::Quit);
                        ui.close();
                    }
                })
            })
        });
    }

    fn draw_status_bar(ui: &mut egui::Ui, state: &str) {
        Panel::bottom("status_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(state);
            });
        });
    }
}

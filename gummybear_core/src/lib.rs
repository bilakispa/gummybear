mod apu;
mod boot_rom;
mod cartridge;
mod cpu;
mod dma;
mod instructions;
mod interrupts;
mod joypad;
mod mmu;
mod ppu;
mod serial;
mod timer;
mod utils;

use log::{error, info};

use cpu::{Cpu, CPU_CLOCK_SPEED};
use instructions::step_instruction;
use mmu::Mmu;
use utils::push_to_stack;

pub use apu::{SAMPLE_BUFFER_SIZE, SAMPLE_RATE};
pub use joypad::{ActionButton, DirectionalButton, JoypadButton};
pub use ppu::{
    renderer::{Framebuffer, COLOR_MASK, SCREEN_HEIGHT, SCREEN_WIDTH, TILE_SIZE},
    TILE_MAP_SIZE, TILE_MAP_WIDTH,
};
pub use serial::{SerialDevice, StringDevice};

const FRAME_PER_SECOND: usize = 60;
const CYCLES_PER_FRAME: usize = CPU_CLOCK_SPEED / FRAME_PER_SECOND;

const DMA_STEP_CYCLES: u16 = 4;
const STOP_CYCLES: u16 = 4;
const HALT_CYCLES: u16 = 4;
const INTERRUPT_TRIGGERED_CYCLES: u16 = 20;

const UNUSED_BYTE: u8 = 0xFF;

#[derive(Default)]
pub struct Core {
    cpu: Cpu,
    mmu: Mmu,
}

impl Core {
    pub fn load_boot_rom(&mut self, data: Vec<u8>) {
        match self.mmu.boot_rom.load(&data) {
            Ok(_) => info!("Boot ROM loaded"),
            Err(e) => error!("Failed to load boot ROM: {}", e),
        }
    }

    pub fn skip_boot_rom(&mut self) {
        self.cpu.skip_boot_sequence();
        self.mmu.skip_boot_sequence();
    }

    pub fn load_cartridge(&mut self, data: Vec<u8>, save_data: Option<Vec<u8>>) {
        let save_data_status = if save_data.is_some() {
            "Loaded"
        } else {
            "None"
        };

        match self.mmu.cartridge.load(&data, save_data) {
            Ok(header) => info!(
                "Cartridge loaded: {:?}, Save data: {}",
                header, save_data_status
            ),
            Err(e) => error!("Failed to load cartridge: {}", e),
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<Vec<u8>> {
        self.mmu
            .cartridge
            .take_save_data(force)
            .map(|data| data.to_vec())
    }

    pub fn press_joypad_button(&mut self, button: JoypadButton) {
        self.mmu.joypad.press_button(button);
    }

    pub fn release_joypad_button(&mut self, button: JoypadButton) {
        self.mmu.joypad.release_button(button);
    }

    pub fn is_lcd_enabled(&self) -> bool {
        self.mmu.ppu.lcdc.lcd_enabled
    }

    pub fn background_tile_map(&self) -> [u8; TILE_MAP_SIZE] {
        let mut bg_tile_map = [0u8; TILE_MAP_SIZE];
        bg_tile_map.copy_from_slice(self.mmu.ppu.background_tile_map());
        bg_tile_map
    }

    pub fn background_scroll(&self) -> (u8, u8) {
        let ppu = &self.mmu.ppu;
        (ppu.renderer.scy, ppu.renderer.scx)
    }

    pub fn attach_serial_device(&mut self, device: Box<dyn SerialDevice>) {
        self.mmu.serial.attach_device(device);
    }

    pub fn take_serial_output(&mut self) -> String {
        self.mmu.serial.take_string_output().unwrap_or_default()
    }

    pub fn run_frame(&mut self) -> (Framebuffer, Vec<f32>) {
        let mut cycles_this_frame = 0;

        while cycles_this_frame < CYCLES_PER_FRAME {
            let cpu_cycles = self
                .handle_dma()
                .or_else(|| self.handle_stop())
                .or_else(|| self.handle_halt())
                .or_else(|| self.handle_interrupts())
                .unwrap_or_else(|| step_instruction(&mut self.cpu, &mut self.mmu));

            cycles_this_frame += cpu_cycles as usize;
        }

        (
            self.mmu.ppu.renderer.framebuffer,
            self.mmu.apu.sample_buffer.take_samples(),
        )
    }

    fn handle_dma(&mut self) -> Option<u16> {
        if !self.mmu.dma.active {
            return None;
        }

        self.mmu.step_dma();

        self.mmu.step(DMA_STEP_CYCLES, self.cpu.stopped);

        Some(DMA_STEP_CYCLES)
    }

    fn handle_stop(&mut self) -> Option<u16> {
        if !self.cpu.stopped {
            return None;
        }

        if self.mmu.interrupts.has_pending() {
            self.cpu.stopped = false;
        }

        self.mmu.step(STOP_CYCLES, self.cpu.stopped);

        Some(STOP_CYCLES)
    }

    fn handle_halt(&mut self) -> Option<u16> {
        if !self.cpu.halted {
            return None;
        }

        if self.mmu.interrupts.has_pending() {
            self.cpu.halt_bug = !self.cpu.ime.is_enabled();
            self.cpu.halted = false;
            return None;
        }

        self.mmu.step(HALT_CYCLES, self.cpu.stopped);

        Some(HALT_CYCLES)
    }

    fn handle_interrupts(&mut self) -> Option<u16> {
        if !self.cpu.ime.is_enabled() {
            return None;
        }

        let source = self.mmu.interrupts.take_next()?;

        self.cpu.ime.disable();

        let pc = self.cpu.registers.pc;
        push_to_stack(&mut self.cpu, &mut self.mmu, pc);

        self.cpu.registers.pc = source.address();

        self.mmu.step(INTERRUPT_TRIGGERED_CYCLES, self.cpu.stopped);

        Some(INTERRUPT_TRIGGERED_CYCLES)
    }
}

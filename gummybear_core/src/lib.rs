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
use std::{cell::RefCell, rc::Rc};

use apu::Apu;
use boot_rom::BootRom;
use cartridge::Cartridge;
use cpu::{Cpu, CPU_CLOCK_SPEED};
use dma::Dma;
use instructions::step_instruction;
use interrupts::Interrupts;
use joypad::Joypad;
use mmu::Mmu;
use ppu::Ppu;
use serial::Serial;
use timer::Timer;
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

pub struct Core {
    apu: Rc<RefCell<Apu>>,
    boot_rom: Rc<RefCell<BootRom>>,
    cartridge: Rc<RefCell<Cartridge>>,
    dma: Rc<RefCell<Dma>>,
    interrupts: Rc<RefCell<Interrupts>>,
    joypad: Rc<RefCell<Joypad>>,
    ppu: Rc<RefCell<Ppu>>,
    timer: Rc<RefCell<Timer>>,
    serial: Rc<RefCell<Serial>>,
    cpu: Cpu,
    mmu: Mmu,
}

impl Default for Core {
    fn default() -> Self {
        let apu = Rc::new(RefCell::new(Apu::default()));
        let boot_rom = Rc::new(RefCell::new(BootRom::default()));
        let cartridge = Rc::new(RefCell::new(Cartridge::default()));
        let dma = Rc::new(RefCell::new(Dma::default()));
        let interrupts = Rc::new(RefCell::new(Interrupts::default()));
        let joypad = Rc::new(RefCell::new(Joypad::default()));
        let ppu = Rc::new(RefCell::new(Ppu::default()));
        let timer = Rc::new(RefCell::new(Timer::default()));
        let serial = Rc::new(RefCell::new(Serial::default()));

        Self {
            apu: apu.clone(),
            boot_rom: boot_rom.clone(),
            cartridge: cartridge.clone(),
            dma: dma.clone(),
            interrupts: interrupts.clone(),
            joypad: joypad.clone(),
            ppu: ppu.clone(),
            timer: timer.clone(),
            serial: serial.clone(),
            cpu: Cpu::default(),
            mmu: Mmu::new(
                apu, boot_rom, cartridge, dma, interrupts, joypad, ppu, timer, serial,
            ),
        }
    }
}

impl Core {
    pub fn load_boot_rom(&mut self, data: Vec<u8>) {
        match self.boot_rom.borrow_mut().load(&data) {
            Ok(_) => info!("Boot ROM loaded"),
            Err(e) => error!("Failed to load boot ROM: {}", e),
        }
    }

    pub fn skip_boot_rom(&mut self) {
        self.cpu.skip_boot_sequence();
        self.boot_rom.borrow_mut().skip_boot_sequence();
        self.timer.borrow_mut().skip_boot_sequence();
        self.apu.borrow_mut().skip_boot_sequence();
        self.ppu.borrow_mut().skip_boot_sequence();
        self.interrupts.borrow_mut().skip_boot_sequence();
        self.serial.borrow_mut().skip_boot_sequence();
    }

    pub fn load_cartridge(&mut self, data: Vec<u8>, save_data: Option<Vec<u8>>) {
        let save_data_status = if save_data.is_some() {
            "Loaded"
        } else {
            "None"
        };

        match self.cartridge.borrow_mut().load(&data, save_data) {
            Ok(header) => info!(
                "Cartridge loaded: {:?}, Save data: {}",
                header, save_data_status
            ),
            Err(e) => error!("Failed to load cartridge: {}", e),
        }
    }

    pub fn take_save_data(&mut self, force: bool) -> Option<Vec<u8>> {
        self.cartridge
            .borrow_mut()
            .take_save_data(force)
            .map(|data| data.to_vec())
    }

    pub fn press_joypad_button(&mut self, button: JoypadButton) {
        self.joypad.borrow_mut().press_button(button);
    }

    pub fn release_joypad_button(&mut self, button: JoypadButton) {
        self.joypad.borrow_mut().release_button(button);
    }

    pub fn is_lcd_enabled(&self) -> bool {
        self.ppu.borrow().lcdc.lcd_enabled
    }

    pub fn background_tile_map(&self) -> [u8; TILE_MAP_SIZE] {
        let mut bg_tile_map = [0u8; TILE_MAP_SIZE];
        bg_tile_map.copy_from_slice(self.ppu.borrow().background_tile_map());
        bg_tile_map
    }

    pub fn background_scroll(&self) -> (u8, u8) {
        let ppu = self.ppu.borrow();
        (ppu.renderer.scy, ppu.renderer.scx)
    }

    pub fn attach_serial_device(&mut self, device: Box<dyn SerialDevice>) {
        self.serial.borrow_mut().attach_device(device);
    }

    pub fn take_serial_output(&mut self) -> String {
        self.serial
            .borrow_mut()
            .take_string_output()
            .unwrap_or_default()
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

            let mut interrupts = self.interrupts.borrow_mut();
            let mut ppu = self.ppu.borrow_mut();
            let mut apu = self.apu.borrow_mut();
            let mut timer = self.timer.borrow_mut();
            let mut joypad = self.joypad.borrow_mut();
            let mut serial = self.serial.borrow_mut();
            let mut cartridge = self.cartridge.borrow_mut();

            ppu.step(cpu_cycles);
            apu.step(cpu_cycles);
            serial.step(cpu_cycles);
            cartridge.step(cpu_cycles);

            if !self.cpu.stopped {
                timer.step(cpu_cycles);
            }

            let mut pending_interrupts: u8 = 0;

            pending_interrupts |= ppu.interrupt_queue.flush();
            pending_interrupts |= timer.interrupt_queue.flush();
            pending_interrupts |= joypad.interrupt_queue.flush();
            pending_interrupts |= serial.interrupt_queue.flush();

            interrupts.request(pending_interrupts);

            cycles_this_frame += cpu_cycles as usize;
        }

        (
            self.ppu.borrow().renderer.framebuffer,
            self.apu.borrow_mut().sample_buffer.take_samples(),
        )
    }

    fn handle_dma(&mut self) -> Option<u16> {
        if !self.dma.borrow().active {
            return None;
        }

        self.mmu.step_dma();

        Some(DMA_STEP_CYCLES)
    }

    fn handle_stop(&mut self) -> Option<u16> {
        if !self.cpu.stopped {
            return None;
        }

        if self.interrupts.borrow().has_pending() {
            self.cpu.stopped = false;
        }

        Some(STOP_CYCLES)
    }

    fn handle_halt(&mut self) -> Option<u16> {
        if !self.cpu.halted {
            return None;
        }

        if self.interrupts.borrow().has_pending() {
            self.cpu.halt_bug = !self.cpu.ime.is_enabled();
            self.cpu.halted = false;
            return None;
        }

        Some(HALT_CYCLES)
    }

    fn handle_interrupts(&mut self) -> Option<u16> {
        if !self.cpu.ime.is_enabled() {
            return None;
        }

        let source = self.interrupts.borrow_mut().take_next()?;

        self.cpu.ime.disable();

        let pc = self.cpu.registers.pc;
        push_to_stack(&mut self.cpu, &mut self.mmu, pc);

        self.cpu.registers.pc = source.address();

        Some(INTERRUPT_TRIGGERED_CYCLES)
    }
}

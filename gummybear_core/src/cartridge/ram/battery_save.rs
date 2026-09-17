#[derive(Default)]
pub struct BatterySave {
    dirty: bool,
    save_pending: bool,
}

impl BatterySave {
    pub fn set_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn set_pending(&mut self) {
        if self.dirty {
            self.save_pending = true;
        }
    }

    pub fn take_signal(&mut self) -> bool {
        if !self.save_pending {
            return false;
        }

        self.reset();
        true
    }

    pub fn flush_signal(&mut self) -> bool {
        if !self.save_pending && !self.dirty {
            return false;
        }

        self.reset();
        true
    }

    fn reset(&mut self) {
        self.save_pending = false;
        self.dirty = false;
    }
}

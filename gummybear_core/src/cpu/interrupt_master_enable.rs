pub struct InterruptMasterEnable {
    enabled: bool,
    pending: bool,
}

impl InterruptMasterEnable {
    pub fn new() -> Self {
        Self {
            enabled: false,
            pending: false,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn enable(&mut self) {
        self.enabled = true;
        self.pending = false;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
        self.pending = false;
    }

    pub fn schedule_enable(&mut self) {
        self.enabled = false;
        self.pending = true;
    }

    pub fn process_pending(&mut self) {
        if self.pending {
            self.enabled = true;
            self.pending = false;
        }
    }
}

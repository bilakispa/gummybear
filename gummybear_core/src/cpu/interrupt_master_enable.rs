pub struct InterruptMasterEnable {
    enabled: bool,
    scheduled: bool,
}

impl InterruptMasterEnable {
    pub fn new() -> Self {
        Self {
            enabled: false,
            scheduled: false,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn enable(&mut self) {
        self.enabled = true;
        self.scheduled = false;
    }

    pub fn disable(&mut self) {
        self.enabled = false;
        self.scheduled = false;
    }

    pub fn schedule_enable(&mut self) {
        if !self.scheduled {
            self.scheduled = true;
        }
    }

    pub fn process_scheduled(&mut self) {
        if self.scheduled {
            self.enabled = true;
            self.scheduled = false;
        }
    }
}

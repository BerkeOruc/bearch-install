use crate::steps::Step;

pub struct App {
    pub current_step: Step,
    pub steps: Vec<Step>,
    pub selected_index: usize,
}

impl App {
    pub fn new() -> Self {
        let steps = vec![
            Step::Wifi,
            Step::User,
            Step::Disk,
            Step::Encryption,
            Step::Desktop,
            Step::Install,
            Step::PostInstall,
        ];
        let current_step = Step::Wifi;
        Self {
            current_step,
            steps,
            selected_index: 0,
        }
    }

    pub fn next(&mut self) {
        if self.selected_index < self.steps.len() - 1 {
            self.selected_index += 1;
            self.current_step = self.steps[self.selected_index].clone();
        }
    }

    pub fn previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.current_step = self.steps[self.selected_index].clone();
        }
    }

    pub fn select(&mut self) {
        self.next();
    }

    pub fn back(&mut self) {
        self.previous();
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

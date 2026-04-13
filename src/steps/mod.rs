pub mod desktop;
pub mod disk;
pub mod encrypt;
pub mod install;
pub mod user;
pub mod wifi;

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Wifi,
    User,
    Disk,
    Encryption,
    Desktop,
    Install,
    PostInstall,
}

impl Step {
    pub fn title(&self) -> &'static str {
        match self {
            Step::Wifi => "WiFi Connection",
            Step::User => "User Creation",
            Step::Disk => "Disk Selection",
            Step::Encryption => "Encryption",
            Step::Desktop => "Desktop Selection",
            Step::Install => "Installation",
            Step::PostInstall => "Post-install",
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Step::Wifi => 1,
            Step::User => 2,
            Step::Disk => 3,
            Step::Encryption => 4,
            Step::Desktop => 5,
            Step::Install => 6,
            Step::PostInstall => 7,
        }
    }
}

use self_update::{backends::github::Update, version::bump_is_greater};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES: &str = "https://github.com/AndyRebornn/study-bloom/releases";
pub const WEBSITE: &str = "https://andyrebornn.github.io/study-bloom/";
pub const PRIVACY: &str = "https://andyrebornn.github.io/study-bloom/privacy.html";
pub const STORE_URL: &str = "https://apps.microsoft.com/detail/9NDK6RXNWDM7";

#[cfg(all(target_os = "windows", target_arch = "x86_64"))]
fn target() -> Option<&'static str> {
    Some("x86_64-pc-windows-msvc")
}
#[cfg(target_os = "macos")]
fn target() -> Option<&'static str> {
    Some("universal-apple-darwin")
}
#[cfg(not(any(
    all(target_os = "windows", target_arch = "x86_64"),
    target_os = "macos"
)))]
fn target() -> Option<&'static str> {
    None
}

pub fn can_install() -> bool {
    cfg!(feature = "distribution") && !cfg!(feature = "store") && target().is_some()
}

#[derive(Clone, Debug)]
pub enum State {
    Idle,
    Checking,
    Current,
    Available(String),
    Installing,
    Installed(String),
    Failed(String),
}

pub struct Updater {
    pub state: State,
    sender: Sender<State>,
    receiver: Receiver<State>,
}

fn configured() -> Result<Box<dyn self_update::update::ReleaseUpdate>, String> {
    let target =
        target().ok_or_else(|| "Aktualizácia pre túto platformu nie je dostupná.".to_string())?;
    Update::configure()
        .repo_owner("AndyRebornn")
        .repo_name("study-bloom")
        .target(target)
        .identifier("update")
        .bin_name("study-bloom")
        .current_version(VERSION)
        .no_confirm(true)
        .show_output(false)
        .show_download_progress(false)
        .build()
        .map_err(|e| e.to_string())
}

impl Updater {
    pub fn new(auto_check: bool) -> Self {
        let (sender, receiver) = mpsc::channel();
        let mut updater = Self {
            state: State::Idle,
            sender,
            receiver,
        };
        if auto_check && !cfg!(feature = "store") && target().is_some() {
            updater.check();
        }
        updater
    }

    pub fn check(&mut self) {
        if matches!(self.state, State::Checking | State::Installing) {
            return;
        }
        self.state = State::Checking;
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = (|| {
                let updater = configured()?;
                let release = updater.get_latest_release().map_err(|e| e.to_string())?;
                let newer =
                    bump_is_greater(VERSION, &release.version).map_err(|e| e.to_string())?;
                if !newer {
                    return Ok(State::Current);
                }
                if release
                    .asset_for(&updater.target(), Some("update"))
                    .is_none()
                {
                    return Err("Vydanie ešte nemá balík pre túto platformu.".to_string());
                }
                Ok(State::Available(release.version))
            })();
            let _ = sender.send(result.unwrap_or_else(State::Failed));
        });
    }

    pub fn install(&mut self, version: String) {
        if !can_install() || matches!(self.state, State::Installing) {
            return;
        }
        self.state = State::Installing;
        let sender = self.sender.clone();
        thread::spawn(move || {
            let result = (|| {
                let mut builder = Update::configure();
                builder
                    .repo_owner("AndyRebornn")
                    .repo_name("study-bloom")
                    .target(target().ok_or_else(|| "Nepodporovaná platforma.".to_string())?)
                    .identifier("update")
                    .bin_name("study-bloom")
                    .current_version(VERSION)
                    .target_version_tag(&format!("v{version}"))
                    .no_confirm(true)
                    .show_output(false)
                    .show_download_progress(false);
                let status = builder
                    .build()
                    .map_err(|e| e.to_string())?
                    .update()
                    .map_err(|e| e.to_string())?;
                if status.updated() {
                    Ok(State::Installed(version))
                } else {
                    Ok(State::Current)
                }
            })();
            let _ = sender.send(result.unwrap_or_else(State::Failed));
        });
    }

    pub fn poll(&mut self) {
        while let Ok(state) = self.receiver.try_recv() {
            self.state = state;
        }
    }

    pub fn busy(&self) -> bool {
        matches!(self.state, State::Checking | State::Installing)
    }
}

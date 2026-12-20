// Older installations update the executable in place. Keep their bundled
// shortcut and Finder icons in sync when the installation is writable.
#[cfg(all(
    feature = "distribution",
    any(target_os = "macos", target_os = "windows")
))]
pub fn refresh_installed_icon() {
    use std::{fs, io::Write, path::Path};

    fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let temporary =
            path.with_file_name(format!(".study-bloom-icon-{}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let result = (|| {
            file.write_all(bytes)?;
            drop(file);
            fs::rename(&temporary, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }

    let Ok(executable) = std::env::current_exe() else {
        return;
    };
    #[cfg(target_os = "macos")]
    {
        let Some(macos) = executable.parent() else {
            return;
        };
        let Some(contents) = macos.parent() else {
            return;
        };
        let Some(bundle) = contents.parent() else {
            return;
        };
        if macos.file_name() != Some(std::ffi::OsStr::new("MacOS"))
            || contents.file_name() != Some(std::ffi::OsStr::new("Contents"))
            || bundle.extension() != Some(std::ffi::OsStr::new("app"))
            || !fs::read_to_string(contents.join("Info.plist"))
                .is_ok_and(|plist| plist.contains("io.studybloom.desktop"))
        {
            return;
        }
        let icon = contents.join("Resources/StudyBloom.icns");
        let current = include_bytes!("../assets/study-bloom.icns");
        if fs::read(&icon).is_ok_and(|old| old != current) {
            let _ = replace(&icon, current);
        }
    }
    #[cfg(target_os = "windows")]
    {
        let Some(directory) = executable.parent() else {
            return;
        };
        let icon = directory.join("study-bloom.ico");
        let legacy = include_bytes!("../assets/legacy-study-bloom.ico");
        if fs::read(&icon).is_ok_and(|old| old == legacy) {
            let _ = replace(&icon, include_bytes!("../assets/study-bloom.ico"));
        }
    }
}

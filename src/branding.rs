// In-place updates replace the executable. Keep the installation's
// icons and macOS version information in sync when it is writable.
#[cfg(all(
    feature = "distribution",
    any(target_os = "macos", target_os = "windows")
))]
pub fn refresh_installed_icon() {
    use std::{fs, io::Write, path::Path};

    fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let temporary = path.with_file_name(format!(".study-bloom-{}.tmp", std::process::id()));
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
        let plist_path = contents.join("Info.plist");
        let Ok(mut plist) = fs::read_to_string(&plist_path) else {
            return;
        };
        if macos.file_name() != Some(std::ffi::OsStr::new("MacOS"))
            || contents.file_name() != Some(std::ffi::OsStr::new("Contents"))
            || bundle.extension() != Some(std::ffi::OsStr::new("app"))
            || !plist.contains("io.studybloom.desktop")
        {
            return;
        }
        let icon = contents.join("Resources/StudyBloom.icns");
        let current = include_bytes!("../assets/study-bloom.icns");
        if fs::read(&icon).is_ok_and(|old| old != current) {
            let _ = replace(&icon, current);
        }
        let mut changed = false;
        for key in ["CFBundleShortVersionString", "CFBundleVersion"] {
            let marker = format!("<key>{key}</key><string>");
            if let Some(start) = plist.find(&marker).map(|i| i + marker.len()) {
                if let Some(length) = plist[start..].find("</string>") {
                    if &plist[start..start + length] != crate::updates::VERSION {
                        plist.replace_range(start..start + length, crate::updates::VERSION);
                        changed = true;
                    }
                }
            }
        }
        if changed {
            let _ = replace(&plist_path, plist.as_bytes());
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

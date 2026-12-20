# Study Bloom

The desktop application is written in Rust with eframe and egui. Keep the interface in Slovak and retain the blue visual identity unless the user requests a change.

Keep application data local. The workspace JSON format is used by existing installations, so preserve compatibility when changing the model.

The download site lives in `docs/` and is published through GitHub Pages. Desktop release tags must match the Cargo package version. The updater depends on the names of the update archives produced by `.github/workflows/release.yml`.

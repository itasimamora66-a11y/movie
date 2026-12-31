# MovieBox Desktop — source-preserving Windows port

This is the first executable desktop integration stage based on the supplied MovieBox TV ZIP. The `moviebox/` Rust crate is copied intact from the source archive and referenced directly by the Tauri backend. The GUI has no fabricated media catalogue. It currently exposes the original MovieBox provider self-test.

See `desktop/README.md` for Windows 11 build steps and the explicit remaining porting work. The Android TV Kotlin/Media3 wrapper remains available in the original archive; this project does not claim Android-specific player code runs on Windows.

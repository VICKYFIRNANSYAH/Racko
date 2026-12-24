// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 Muhammad Vicky Firnansyah (VICKYFIRNANSYAH). Additional terms: see NOTICE.

//! Puts the icon and version details into racko.exe.

fn main() {
    println!("cargo:rerun-if-changed=assets/racko.ico");
    #[cfg(windows)]
    if let Err(e) = resources() {
        // a program without an icon still works
        println!("cargo:warning=racko.exe gets no icon: {e}");
    }
}

#[cfg(windows)]
const COPYRIGHT: &str = "Copyright (C) 2026 Muhammad Vicky Firnansyah. GPL-3.0-only";

#[cfg(windows)]
fn resources() -> std::io::Result<()> {
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        return gnu();
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon("assets/racko.ico");
    resource.set("LegalCopyright", COPYRIGHT);
    resource.compile()
}

/// windres chokes on a path with a space in it, so it is run inside the output folder and only
/// ever sees bare names.
#[cfg(windows)]
fn gnu() -> std::io::Result<()> {
    use std::io::Error;
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").map_err(Error::other)?);
    std::fs::copy("assets/racko.ico", out.join("racko.ico"))?;
    let version = std::env::var("CARGO_PKG_VERSION").map_err(Error::other)?;
    let numbers = version.replace('.', ",");
    let rc = format!(
        "1 ICON \"racko.ico\"\n1 VERSIONINFO\nFILEVERSION {numbers},0\nPRODUCTVERSION {numbers},0\nBEGIN\n BLOCK \"StringFileInfo\"\n BEGIN\n  BLOCK \"040904b0\"\n  BEGIN\n   VALUE \"ProductName\", \"Racko\"\n   VALUE \"FileDescription\", \"Racko\"\n   VALUE \"FileVersion\", \"{version}\"\n   VALUE \"ProductVersion\", \"{version}\"\n   VALUE \"LegalCopyright\", \"{COPYRIGHT}\"\n  END\n END\n BLOCK \"VarFileInfo\"\n BEGIN\n  VALUE \"Translation\", 0x409, 1200\n END\nEND\n"
    );
    std::fs::write(out.join("racko.rc"), rc)?;
    let done = std::process::Command::new("windres").current_dir(&out).args(["racko.rc", "-O", "coff", "-o", "racko-res.o"]).status()?;
    if !done.success() {
        return Err(Error::other("windres failed"));
    }
    println!("cargo:rustc-link-arg-bins={}", out.join("racko-res.o").display());
    Ok(())
}

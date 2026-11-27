use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    process::Command,
};

const GAME_EXE: &[u8] = include_bytes!("../../target/release/game.exe");
const LOGO_SVG: &[u8] = include_bytes!("../../assets/branding/the-hollow-below.svg");

fn main() {
    println!("THE HOLLOW BELOW — GAME SETUP\n\nInstalling the game files...");
    let destination = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(default_install_dir);
    if let Err(error) = install(&destination) {
        eprintln!("Setup failed: {error}");
        std::process::exit(1);
    }
    println!(
        "\nInstalled successfully to:\n{}\n\nRun game.exe in that folder to play.",
        destination.display()
    );
    print!("Press Enter to close...");
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);
}

fn default_install_dir() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join("The Hollow Below")
}

fn install(destination: &PathBuf) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    let game_path = destination.join("game.exe");
    fs::write(&game_path, GAME_EXE)?;
    fs::write(destination.join("the-hollow-below.svg"), LOGO_SVG)?;
    create_desktop_shortcut(&game_path, destination);
    Ok(())
}

fn create_desktop_shortcut(game_path: &std::path::Path, destination: &std::path::Path) {
    let Some(profile) = env::var_os("USERPROFILE") else {
        return;
    };
    let shortcut = PathBuf::from(profile)
        .join("Desktop")
        .join("The Hollow Below.lnk");
    let quote = |path: &std::path::Path| path.to_string_lossy().replace('\'', "''");
    let script = format!(
        "$w=New-Object -ComObject WScript.Shell;$s=$w.CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Save()",
        quote(&shortcut),
        quote(game_path),
        quote(destination)
    );
    let _ = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &script,
        ])
        .status();
}

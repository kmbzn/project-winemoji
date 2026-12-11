use clap::Parser;
use std::path::{Path, PathBuf};
#[derive(Parser)]
#[command(
    name = "Winemoji",
    version = "1.0",
    about = "Winemoji - Universal tool for resolving emoji rendering errors in Wine environments"
)]
struct Args {
    #[arg(short, long, required_unless_present = "gui")]
    base: Option<PathBuf>,
    #[arg(short, long)]
    output: Option<PathBuf>,
    #[arg(short, long)]
    emoji: Option<PathBuf>,
    #[arg(long, hide = true)]
    gui: bool,
}
fn main() {
    let args = Args::parse();
    if args.gui {
        gui::run();
        return;
    }
    let base = args.base.unwrap();
    let emoji = args.emoji.unwrap_or_else(|| assets().join("NotoEmoji.ttf"));
    for (label, path) in [("Base", &base), ("Emoji", &emoji)] {
        if !path.exists() {
            eprintln!("Error: {label} font file not found: {}", path.display());
            std::process::exit(1);
        }
    }
    let output = match args.output {
        Some(p) => p,
        None => match output_path(&base) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(2)
            }
        },
    };
    println!(
        "[*] Base Font: {}\n[*] Emoji Font: {}\n[*] Output Font: {}\n[*] Starting build...",
        base.display(),
        emoji.display(),
        output.display()
    );
    if let Err(e) =
        winemoji::processor::build_winemoji(&base, &emoji, &output, |s| println!("  > {s}"))
    {
        eprintln!("[-] Error occurred: {e}");
        std::process::exit(2);
    }
    println!("[+] Build completed successfully!");
}
fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}
fn output_path(base: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mut dir = base
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let c = std::ffi::CString::new(std::os::unix::ffi::OsStrExt::as_bytes(dir.as_os_str()))?;
    if unsafe { libc::access(c.as_ptr(), libc::W_OK) } != 0 {
        dir = PathBuf::from(std::env::var("HOME")?).join(".local/share/fonts");
        std::fs::create_dir_all(&dir)?;
    }
    Ok(dir.join(format!(
        "{}-winemoji.ttf",
        base.file_stem()
            .ok_or("Invalid base font path")?
            .to_string_lossy()
    )))
}
mod gui;

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn release_version() -> String {
    let config =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mako-launcher/tauri.conf.json");
    println!("cargo:rerun-if-changed={}", config.display());
    std::fs::read_to_string(config)
        .ok()
        .and_then(|text| {
            let rest = text.split("\"version\"").nth(1)?;
            let value = rest.split('"').nth(1)?;
            Some(value.to_owned())
        })
        .unwrap_or_else(|| std::env::var("CARGO_PKG_VERSION").unwrap_or_default())
}

/// O nome e o ícone que o Windows mostra para o programa: no Firewall, no Gerenciador de Tarefas e no Explorer.
fn windows_name(version: &str) -> Option<()> {
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR")?);
    let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/zetten.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    let icon = icon.display().to_string().replace('\\', "/");
    let mut numbers = version
        .split(['.', '-', '+'])
        .map(|part| part.parse::<u16>().unwrap_or(0));
    let packed: [u16; 4] = std::array::from_fn(|_| numbers.next().unwrap_or(0));
    let packed = packed.map(|number| number.to_string()).join(",");
    let words = [
        ("CompanyName", "ZETTEN"),
        ("FileDescription", "ZETTEN Client"),
        ("ProductName", "ZETTEN Client"),
        ("InternalName", "zetten-client"),
        ("OriginalFilename", "zetten-client.exe"),
        ("FileVersion", version),
        ("ProductVersion", version),
    ]
    .map(|(key, value)| format!("VALUE \"{key}\", \"{value}\"\n"))
    .concat();
    let script = format!(
        "1 ICON \"{icon}\"\n1 VERSIONINFO\nFILEVERSION {packed}\nPRODUCTVERSION {packed}\nFILETYPE 1\n\
         BEGIN\nBLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"040904b0\"\nBEGIN\n{words}END\nEND\n\
         BLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x409, 1200\nEND\nEND\n"
    );
    let (source, object) = (out.join("zetten.rc"), out.join("zetten.o"));
    std::fs::write(&source, script).ok()?;
    let done = Command::new("windres")
        .args(["-O", "coff", "-i"])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .status()
        .ok()?;
    done.success().then(|| {
        println!("cargo:rustc-link-arg-bins={}", object.display());
    })
}

fn main() {
    let gnu = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "gnu");
    let windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows");
    if windows && !(gnu && windows_name(&release_version()).is_some()) {
        println!("cargo:warning=o jogo vai sair sem o nome e o ícone do ZETTEN no Windows");
    }
    println!("cargo:rustc-env=MAKO_RELEASE_VERSION={}", release_version());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=MAKO_GIT_COMMIT");
    let commit = std::env::var("MAKO_GIT_COMMIT")
        .ok()
        .filter(|commit| !commit.is_empty())
        .or_else(|| git(&["rev-parse", "--short=12", "HEAD"]))
        .unwrap_or_else(|| "unknown".to_owned());
    println!("cargo:rustc-env=MAKO_GIT_COMMIT={commit}");
    if let Some(head) = git(&["rev-parse", "--git-path", "HEAD"]) {
        println!("cargo:rerun-if-changed={head}");
    }
    if let Some(reference) = git(&["symbolic-ref", "-q", "HEAD"])
        && let Some(path) = git(&["rev-parse", "--git-path", &reference])
    {
        println!("cargo:rerun-if-changed={path}");
    }
}

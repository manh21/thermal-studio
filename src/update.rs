//! Stable releases only. The download host is fixed, and the version and both
//! package digests are authenticated together before any archive is extracted.
use super::{State, btn, err, small, spacer};
use ed25519_dalek::{Signature, VerifyingKey};
use rune::{El, Tx, Waker, row};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc,
    time::Duration,
};
use tempfile::TempDir;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/manh21/thermal-studio/releases/latest";
const RELEASES: &str = "https://github.com/manh21/thermal-studio/releases/download";
const MAC: &str = "Thermal-Studio-macOS-arm64.zip";
const WIN: &str = "Thermal-Studio-Windows-x64.zip";
const PUBLIC: &[u8; 44] = include_bytes!("../assets/update-public.der");

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}
fn newer(r: Release) -> Result<Option<Version>, String> {
    if r.draft || r.prerelease {
        return Ok(None);
    }
    let v = Version::parse(r.tag_name.strip_prefix('v').ok_or("Tag tidak valid")?).map_err(err)?;
    Ok(
        (v.pre.is_empty() && v.build.is_empty() && v > Version::parse(CURRENT).unwrap())
            .then_some(v),
    )
}
fn package() -> Result<&'static str, String> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Ok(MAC)
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        Ok(WIN)
    } else {
        Err("Platform ini belum didukung".into())
    }
}
fn authenticated_hash(
    key: &VerifyingKey,
    v: &Version,
    file: &str,
    hashes: &[u8],
    sig: &[u8],
) -> Result<String, String> {
    let mut message = format!("v{v}\n").into_bytes();
    message.extend_from_slice(hashes);
    let signature = Signature::from_slice(sig).map_err(err)?;
    key.verify_strict(&message, &signature)
        .map_err(|_| "Tanda tangan pembaruan tidak sah")?;
    let value = std::str::from_utf8(hashes)
        .map_err(err)?
        .lines()
        .filter_map(|line| line.split_once("  "))
        .find(|(_, name)| *name == file)
        .map(|(hash, _)| hash)
        .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("Checksum paket tidak ditemukan")?;
    Ok(value.to_owned())
}

fn tool(name: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = Command::new(
            PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
                .join("System32")
                .join(format!("{name}.exe")),
        );
        cmd.creation_flags(0x08000000);
        cmd
    }
    #[cfg(not(windows))]
    {
        Command::new(Path::new("/usr/bin").join(name))
    }
}
fn get(url: &str, limit: usize) -> Result<Vec<u8>, String> {
    let tmp = tempfile::tempdir().map_err(err)?;
    let path = tmp.path().join("data");
    let result = tool("curl")
        .args([
            "-q",
            "--silent",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "8",
            "--max-time",
            if limit > 1_000_000 { "180" } else { "20" },
            "--user-agent",
            concat!("Thermal-Studio/", env!("CARGO_PKG_VERSION")),
            "--write-out",
            "%{http_code}",
            "--max-filesize",
        ])
        .arg(limit.to_string())
        .arg("--output")
        .arg(&path)
        .arg(url)
        .output()
        .map_err(err)?;
    if !result.status.success() {
        return Err("Unduhan gagal. Periksa koneksi internet".into());
    }
    match result.stdout.as_slice() {
        b"404" if url == API => return Ok(Vec::new()),
        b"200" => (),
        _ => {
            return Err(format!(
                "GitHub HTTP {}",
                String::from_utf8_lossy(&result.stdout)
            ));
        }
    }
    if fs::metadata(&path).map_err(err)?.len() > limit as u64 {
        return Err("Berkas terlalu besar".into());
    }
    fs::read(path).map_err(err)
}
fn check() -> Result<Stage, String> {
    let data = get(API, 1_000_000)?;
    if data.is_empty() {
        return Ok(Stage::Unpublished);
    }
    match newer(serde_json::from_slice(&data).map_err(err)?)? {
        Some(v) => Ok(Stage::Available(v)),
        None => Ok(Stage::Current),
    }
}

fn download(v: Version) -> Result<Stage, String> {
    let file = package()?;
    let base = format!("{RELEASES}/v{v}");
    let hashes = get(&format!("{base}/SHA256SUMS.txt"), 4096)?;
    let sig = get(&format!("{base}/update.sig"), 64)?;
    let key = VerifyingKey::from_bytes(PUBLIC[12..].try_into().unwrap()).map_err(err)?;
    let hash = authenticated_hash(&key, &v, file, &hashes, &sig)?;
    let bytes = get(&format!("{base}/{file}"), 128 * 1024 * 1024)?;
    verify_package(&bytes, &hash)?;
    let dest = destination()?;
    stage(&dest, v, bytes)
}
fn verify_package(bytes: &[u8], hash: &str) -> Result<(), String> {
    if format!("{:x}", Sha256::digest(bytes)) != hash {
        return Err("Checksum pembaruan tidak cocok".into());
    }
    Ok(())
}
fn stage(dest: &Path, v: Version, bytes: Vec<u8>) -> Result<Stage, String> {
    let dir = tempfile::Builder::new()
        .prefix(".thermal-update-")
        .tempdir_in(dest.parent().ok_or("Lokasi instalasi tidak valid")?)
        .map_err(|_| "Folder aplikasi tidak dapat ditulis")?;
    let path = dir.path().join("package.zip");
    fs::write(&path, bytes).map_err(err)?;
    unpack(&path, dir.path(), &v)?;
    Ok(Stage::Ready(v, dir))
}
fn destination() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(err)?;
    if cfg!(target_os = "macos") {
        return exe
            .ancestors()
            .nth(3)
            .filter(|app| {
                app.extension().is_some_and(|x| x == "app")
                    && exe.ends_with("Contents/MacOS/thermal-studio")
            })
            .map(Path::to_owned)
            .ok_or("Jalankan versi .app untuk memperbarui".into());
    }
    Ok(exe)
}
fn staged(dir: &Path) -> PathBuf {
    dir.join(if cfg!(windows) {
        "Thermal-Studio.exe"
    } else {
        "Thermal Studio.app"
    })
}
fn unpack(zip: &Path, dir: &Path, v: &Version) -> Result<(), String> {
    #[cfg(windows)]
    let result = tool("tar")
        .arg("-xf")
        .arg(zip)
        .arg("-C")
        .arg(dir)
        .arg("Thermal-Studio.exe")
        .output();
    #[cfg(not(windows))]
    let result = tool("ditto").args(["-x", "-k"]).arg(zip).arg(dir).output();
    if !result.map_err(err)?.status.success() || !staged(dir).exists() {
        return Err("Paket tidak dapat diekstrak".into());
    }
    #[cfg(target_os = "macos")]
    {
        let app = staged(dir);
        let plist = tool("plutil")
            .args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"])
            .arg(app.join("Contents/Info.plist"))
            .output()
            .map_err(err)?;
        if !plist.status.success()
            || String::from_utf8_lossy(&plist.stdout).trim() != v.to_string()
            || !tool("codesign")
                .args(["--verify", "--strict"])
                .arg(app)
                .output()
                .map_err(err)?
                .status
                .success()
        {
            return Err("Paket macOS tidak valid".into());
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = v;
    Ok(())
}

// Both paths are on the same filesystem. Keep the old installation until launch succeeds.
fn replace(
    dest: &Path,
    dir: &TempDir,
    launch: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let backup = dir.path().join("previous");
    fs::rename(dest, &backup).map_err(err)?;
    let new = staged(dir.path());
    let result = fs::rename(&new, dest)
        .map_err(err)
        .and_then(|_| launch(dest));
    if let Err(reason) = result {
        if dest.exists() {
            fs::rename(dest, &new).map_err(err)?
        }
        fs::rename(&backup, dest).map_err(err)?;
        return Err(reason);
    }
    Ok(())
}
fn launch(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if !tool("open")
            .arg("-n")
            .arg(path)
            .output()
            .map_err(err)?
            .status
            .success()
        {
            return Err("Gagal memulai versi baru".into());
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Command::new(path).spawn().map_err(err)?;
    }
    Ok(())
}

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    Checking,
    Current,
    Unpublished,
    Available(Version),
    Downloading,
    Ready(Version, TempDir),
    Failed(String),
}
#[derive(Default)]
pub struct Updater {
    stage: Stage,
    wake: Option<Waker>,
    receiver: Option<mpsc::Receiver<Result<Stage, String>>>,
    settings: Option<PathBuf>,
    disabled: bool,
    auto_download: bool,
}
impl Updater {
    fn start(&mut self, version: Option<Version>) {
        if self.receiver.is_some() {
            return;
        }
        let Some(wake) = self.wake.clone() else {
            return;
        };
        let (send, recv) = mpsc::channel();
        self.receiver = Some(recv);
        self.stage = if version.is_some() {
            Stage::Downloading
        } else {
            Stage::Checking
        };
        std::thread::spawn(move || {
            let result = match version {
                Some(v) => download(v),
                None => check(),
            };
            let _ = send.send(result);
            wake();
        });
    }
    fn toggle_download(&mut self) {
        let Some(root) = &self.settings else { return };
        let path = root.join("auto-download");
        let result = if self.auto_download {
            fs::remove_file(path)
        } else {
            fs::write(path, b"on")
        };
        match result {
            Ok(()) => self.auto_download = !self.auto_download,
            Err(e) => self.stage = Stage::Failed(err(e)),
        }
    }
    fn toggle(&mut self) {
        let Some(root) = &self.settings else { return };
        let path = root.join("updates-off");
        let result = if self.disabled {
            fs::remove_file(path)
        } else {
            fs::write(path, b"off")
        };
        match result {
            Ok(()) => self.disabled = !self.disabled,
            Err(e) => self.stage = Stage::Failed(err(e)),
        }
    }
}
pub fn setup(s: &mut State, wake: Waker) {
    let u = &mut s.updater;
    u.wake = Some(wake);
    u.settings = s
        .library
        .root
        .as_ref()
        .and_then(|p| p.parent())
        .map(Path::to_owned);
    if let Some(dir) = &u.settings {
        u.disabled = dir.join("updates-off").exists();
        u.auto_download = dir.join("auto-download").exists();
        let recent = fs::metadata(dir.join("update-check"))
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age < Duration::from_secs(86400));
        if !cfg!(debug_assertions) && !u.disabled && !recent {
            u.start(None)
        }
    }
}
pub fn poll(s: &mut State, _: f64, _: &mut Tx) -> bool {
    let u = &mut s.updater;
    let Some(rx) = &u.receiver else { return false };
    let result = match rx.try_recv() {
        Ok(v) => v,
        Err(mpsc::TryRecvError::Empty) => return false,
        Err(_) => Err("Pemeriksaan terhenti".into()),
    };
    u.receiver = None;
    u.stage = result.unwrap_or_else(Stage::Failed);
    if let Stage::Available(v) = &u.stage
        && u.auto_download
        && !u.disabled
    {
        u.start(Some(v.clone()))
    }
    if matches!(u.stage, Stage::Current | Stage::Unpublished)
        && let Some(dir) = &u.settings
    {
        let _ = fs::write(dir.join("update-check"), b"");
    }
    true
}
fn install(s: &mut State, tx: &mut Tx) {
    if !s.home || s.library.changed {
        return;
    }
    let Stage::Ready(v, dir) = &s.updater.stage else {
        return;
    };
    if rfd::MessageDialog::new()
        .set_title("Perbarui Thermal Studio")
        .set_description(format!("Pasang versi {v} dan mulai ulang sekarang?"))
        .set_buttons(rfd::MessageButtons::OkCancel)
        .show()
        != rfd::MessageDialogResult::Ok
    {
        return;
    }
    let result = destination().and_then(|dest| replace(&dest, dir, launch));
    match result {
        Ok(()) => tx.quit(),
        Err(e) => {
            // Never drop a temporary directory that still holds the previous installation.
            if let Stage::Ready(_, temp) = std::mem::take(&mut s.updater.stage)
                && temp.path().join("previous").exists()
            {
                let path = temp.keep();
                s.updater.stage = Stage::Failed(format!("Salinan pemulihan: {}", path.display()));
                return;
            }
            s.updater.stage = Stage::Failed(e)
        }
    }
}
pub fn bar(s: &State) -> El {
    let u = &s.updater;
    let mut line = row()
        .w_full()
        .h(42.)
        .center_y()
        .gap(10.)
        .child(small(format!("Thermal Studio v{CURRENT}")))
        .child(spacer());
    let check_button = || btn("Cek pembaruan", false, |s| s.updater.start(None));
    match &u.stage {
        Stage::Checking => line = line.child(small("Memeriksa versi…")),
        Stage::Downloading => line = line.child(small("Mengunduh dan memverifikasi…")),
        Stage::Available(v) => {
            let v = v.clone();
            line = line.child(btn(&format!("Unduh v{v}"), true, move |s| {
                s.updater.start(Some(v.clone()))
            }))
        }
        Stage::Ready(v, _) => {
            line = line
                .child(btn(&format!("Pasang v{v} dan mulai ulang"), true, |_| {}).on_press(install))
        }
        stage => {
            let message = match stage {
                Stage::Current => "Versi terbaru",
                Stage::Unpublished => "Belum ada rilis",
                Stage::Failed(msg) => msg.as_str(),
                _ => "",
            };
            line = line
                .child(small(message.chars().take(42).collect::<String>()))
                .child(check_button())
        }
    }
    if !u.disabled {
        line = line.child(btn(
            if u.auto_download {
                "Unduh otomatis: aktif"
            } else {
                "Unduh otomatis: mati"
            },
            false,
            |s| s.updater.toggle_download(),
        ))
    }
    line.child(btn(
        if u.disabled {
            "Cek otomatis: mati"
        } else {
            "Cek otomatis: aktif"
        },
        false,
        |s| s.updater.toggle(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    fn release(tag: &str) -> Release {
        Release {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
        }
    }
    #[test]
    fn only_new_stable_versions() {
        assert!(newer(release("v999.10.1")).unwrap().is_some());
        for tag in ["v0.0.1", "v999.1.0-beta.1", &format!("v{CURRENT}")] {
            assert!(newer(release(tag)).unwrap().is_none())
        }
        assert!(newer(release("v../bad")).is_err());
        assert!(
            newer(Release {
                draft: true,
                ..release("v999.0.0")
            })
            .unwrap()
            .is_none()
        );
        assert!(
            newer(Release {
                prerelease: true,
                ..release("v999.0.0")
            })
            .unwrap()
            .is_none()
        );
    }
    #[test]
    fn signed_checksum_binds_version_platform_and_contents() {
        let secret = SigningKey::from_bytes(&[17; 32]);
        let key = secret.verifying_key();
        let v = Version::new(1, 2, 3);
        let hash = format!("{:x}", Sha256::digest(b"original"));
        let dmg_hash = format!("{:x}", Sha256::digest(b"dmg-installer"));
        let sums = format!("{dmg_hash}  Thermal-Studio-macOS-arm64.dmg\n{hash}  {MAC}\n");
        let sig = secret.sign(format!("v{v}\n{sums}").as_bytes()).to_bytes();
        let actual = authenticated_hash(&key, &v, MAC, sums.as_bytes(), &sig).unwrap();
        verify_package(b"original", &actual).unwrap();
        assert!(verify_package(b"modified", &actual).is_err());
        assert!(authenticated_hash(&key, &v, WIN, sums.as_bytes(), &sig).is_err());
        assert!(
            authenticated_hash(&key, &Version::new(1, 2, 4), MAC, sums.as_bytes(), &sig).is_err()
        );
        assert!(authenticated_hash(&key, &v, MAC, b"altered", &sig).is_err());
        assert!(authenticated_hash(&key, &v, MAC, sums.as_bytes(), &[0; 64]).is_err());
    }
    #[test]
    fn rollback_if_launch_fails() {
        let root = tempfile::tempdir().unwrap();
        let dest = root.path().join("installed");
        let dir = tempfile::tempdir_in(root.path()).unwrap();
        fs::write(&dest, b"old").unwrap();
        fs::write(staged(dir.path()), b"new").unwrap();
        assert!(replace(&dest, &dir, |_| Err("launch failed".into())).is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"old");
        replace(&dest, &dir, |_| Ok(())).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"new");
    }
    #[test]
    fn preferences_survive_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut state = State::default();
        state.library.root = Some(dir.path().join("Documents"));
        setup(&mut state, std::sync::Arc::new(|| {}));
        state.updater.toggle_download();
        state.updater.toggle();
        state.updater = Updater::default();
        setup(&mut state, std::sync::Arc::new(|| {}));
        assert!(state.updater.disabled && state.updater.auto_download);
        assert!(state.updater.receiver.is_none());
    }
    #[test]
    #[ignore = "requires signed local release files"]
    fn local_release() {
        let v = Version::parse(CURRENT).unwrap();
        let key = VerifyingKey::from_bytes(PUBLIC[12..].try_into().unwrap()).unwrap();
        let sig = fs::read("dist/update.sig").unwrap();
        let hashes = fs::read("dist/SHA256SUMS.txt").unwrap();
        for name in [MAC, WIN] {
            let digest = authenticated_hash(&key, &v, name, &hashes, &sig).unwrap();
            let bytes = fs::read(Path::new("dist").join(name)).unwrap();
            verify_package(&bytes, &digest).unwrap();
            if name == package().unwrap() {
                let dir = tempfile::tempdir().unwrap();
                let dest = dir.path().join("old");
                fs::create_dir(&dest).unwrap();
                let Stage::Ready(_, staging) = stage(&dest, v.clone(), bytes).unwrap() else {
                    panic!()
                };
                replace(&dest, &staging, |p| {
                    if p.exists() {
                        Ok(())
                    } else {
                        Err("missing installation".into())
                    }
                })
                .unwrap();
            }
        }
    }
}

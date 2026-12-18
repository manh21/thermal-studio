# Publikasi Thermal Studio

## Pertama kali

Buat repositori GitHub kosong dengan nama thermal-studio. Salin URL dari GitHub dan ganti OWNER pada contoh berikut. Pastikan Actions aktif dan akun atau organisasi mengizinkan workflow membuat rilis.

```sh
git remote add origin https://github.com/OWNER/thermal-studio.git
git push -u origin main
```

Periksa kedua job **Desktop CI and release** di tab Actions. Clone untuk pengembangan menggunakan `git clone --recurse-submodules`. Arsip kode sumber otomatis GitHub tidak memuat isi submodule Rune.

## Kunci pembaruan

Job rilis membutuhkan repository secret **THERMAL_UPDATE_KEY** berisi kunci privat Ed25519 dalam format PEM. Kunci publik yang sesuai tersimpan di `assets/update-public.der`. Simpan cadangan kunci privat di luar repositori. Skrip `scripts/sign-update.sh` memverifikasi hasil dengan kunci publik sebelum mengunggah apa pun. Jangan mengganti kunci publik saja karena aplikasi terdahulu akan menolak rilis yang baru.

Untuk fork independen, ubah URL API dan unduhan di src/update.rs. Buat pasangan kunci sendiri sebelum membagikan build pertama. Gunakan OpenSSL 3, jalur privat di luar repositori, dan target repositori fork saat menyimpan secret. Jangan menimpa kunci produksi.

Tanda tangan melindungi isi persis tag (misalnya `v0.5.0`), satu karakter LF, lalu byte asli SHA256SUMS.txt. Pertahankan nama kedua ZIP. Setelah kedua paket, checksum, dan update.sig tersedia di dist, jalankan `cargo test --locked local_release -- --ignored` untuk memvalidasi keduanya dan menguji pemasangan platform lokal dalam direktori sementara.

## Rilis stabil

1. Sesuaikan versi di Cargo.toml. Jalankan `cargo check` untuk menyelaraskan Cargo.lock dan commit perubahan keduanya. Untuk rilis pertama, versi proyek saat ini sudah tersedia.
2. Jalankan `cargo test --locked`. Push commit ke main dan periksa hasil Actions. Gunakan **Run workflow** untuk mengulang proses build tanpa menerbitkan rilis.
3. Dari commit yang sudah diuji, ganti nomor versi berikut sesuai Cargo.toml. Perintah terakhir memicu publikasi.

```sh
python3 scripts/release.py --check-tag v0.5.0
git tag -a v0.5.0 -m "Thermal Studio v0.5.0"
git push origin v0.5.0
```

Di Windows, gunakan `python` bila perintah `python3` tidak tersedia. Hanya push tag berbentuk vX.Y.Z yang cocok dengan Cargo.toml dapat menerbitkan rilis. Untuk menjaga akses penerbitan, batasi pembuatan tag v* kepada pengelola melalui ruleset repositori.

## Paket

- macOS Apple Silicon menggunakan `scripts/package-macos.sh`, yang menghasilkan installer DMG (`Thermal-Studio-macOS-arm64.dmg` berisi `Thermal Studio.app` dan pintasan `Applications`) serta arsip `Thermal-Studio-macOS-arm64.zip` untuk auto-update. Paket bertanda tangan ad hoc dan belum dinotarisasi.
- Windows x64 menggunakan `cargo build --release --locked`, lalu `python scripts/release.py --windows target/release/thermal-studio.exe`. Paket portabel belum ditandatangani.
- Job publikasi menunggu kedua platform, menguji integritas DMG dan ZIP, membuat SHA256SUMS.txt dan menandatangani versi beserta checksum ke update.sig, lalu mengunggah lima berkas dengan catatan rilis otomatis. Hanya job ini yang mendapat izin menulis konten melalui token bawaan GitHub Actions.

Verifikasi dengan `shasum -a 256 -c SHA256SUMS.txt` di macOS setelah mengunduh kedua ZIP, atau bandingkan hash dari `Get-FileHash .\\Thermal-Studio-Windows-x64.zip -Algorithm SHA256` dengan daftar hash di Windows.

Jika kegagalan sementara terjadi sebelum publikasi, jalankan ulang job yang gagal dari Actions. Jika kode perlu berubah, buat versi baru. Periksa halaman Releases sebelum mengulang publikasi agar tidak menimpa rilis yang sudah ada.

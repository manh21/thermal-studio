# Publikasi Thermal Studio

## Pertama kali

Buat repositori GitHub kosong dengan nama thermal-studio. Salin URL dari GitHub dan ganti OWNER pada contoh berikut. Pastikan Actions aktif dan akun atau organisasi mengizinkan workflow membuat rilis.

```sh
git remote add origin https://github.com/OWNER/thermal-studio.git
git push -u origin main
```

Periksa kedua job **Desktop CI and release** di tab Actions. Clone untuk pengembangan menggunakan `git clone --recurse-submodules`. Arsip kode sumber otomatis GitHub tidak memuat isi submodule Rune.

## Rilis stabil

1. Sesuaikan versi di Cargo.toml. Jalankan `cargo check` untuk menyelaraskan Cargo.lock dan commit perubahan keduanya. Untuk rilis pertama, versi proyek saat ini sudah tersedia.
2. Jalankan `cargo test --locked`. Push commit ke main dan periksa hasil Actions. Gunakan **Run workflow** untuk mengulang proses build tanpa menerbitkan rilis.
3. Dari commit yang sudah diuji, ganti nomor versi berikut sesuai Cargo.toml. Perintah terakhir memicu publikasi.

```sh
python3 scripts/release.py --check-tag v0.2.0
git tag -a v0.2.0 -m "Thermal Studio v0.2.0"
git push origin v0.2.0
```

Di Windows, gunakan `python` bila perintah `python3` tidak tersedia. Hanya push tag berbentuk vX.Y.Z yang cocok dengan Cargo.toml dapat menerbitkan rilis. Untuk menjaga akses penerbitan, batasi pembuatan tag v* kepada pengelola melalui ruleset repositori.

## Paket

- macOS Apple Silicon menggunakan `scripts/package-macos.sh`. Paket bertanda tangan ad hoc dan belum dinotarisasi.
- Windows x64 menggunakan `cargo build --release --locked`, lalu `python scripts/release.py --windows target/release/thermal-studio.exe`. Paket portabel belum ditandatangani.
- Job publikasi menunggu kedua platform, menguji integritas ZIP, membuat SHA256SUMS.txt dan mengunggah tiga berkas dengan catatan rilis otomatis. Hanya job ini yang mendapat izin menulis konten melalui token bawaan GitHub Actions.

Verifikasi dengan `shasum -a 256 -c SHA256SUMS.txt` di macOS setelah mengunduh kedua ZIP, atau bandingkan hash dari `Get-FileHash .\\Thermal-Studio-Windows-x64.zip -Algorithm SHA256` dengan daftar hash di Windows.

Jika kegagalan sementara terjadi sebelum publikasi, jalankan ulang job yang gagal dari Actions. Jika kode perlu berubah, buat versi baru. Periksa halaman Releases sebelum mengulang publikasi agar tidak menimpa rilis yang sudah ada.

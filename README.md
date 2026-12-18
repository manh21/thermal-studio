# Thermal Studio

Editor desktop offline untuk label dan struk thermal. Antarmuka menggunakan Rust dan [Rune](https://github.com/anomalyco/rune). Profil awal mengikuti Xprinter XP-420B 203 dpi, 8 dot/mm. Data tetap lokal.

## Mulai

1. Unduh paket yang sesuai di halaman **Releases**: di macOS Apple Silicon, buka `Thermal-Studio-macOS-arm64.dmg` lalu seret **Thermal Studio** ke folder **Applications**; di Windows x64, ekstrak ZIP lalu jalankan `Thermal-Studio.exe`.
2. Dari **Beranda**, pilih **+ Label** atau **+ Struk** untuk dokumen kosong, atau klik template untuk membuat salinan yang bisa diedit. Tersedia label barang, label tag, dua ukuran struk, resi dengan logo, resi reguler, Shopee, Tokopedia, dan TikTok Shop. Resi marketplace adalah contoh dengan data fiktif. Gunakan resi resmi platform untuk pengiriman sebenarnya.
3. Pilih contoh ukuran di panel kanan. Mengganti contoh akan mengganti isi dokumen aktif. Gunakan Undo jika perlu. Riwayat Undo direset saat berpindah mode.
4. Klik dua kali teks di kertas untuk langsung mengetik. Pilih objek atau namanya di daftar kiri untuk mengubah properti dari panel kanan. Teks turun ke baris berikutnya saat mencapai batas kotak atau tepi kanan kertas. Tambahkan teks, garis, Code 128 ASCII, QR, PNG atau JPEG. Batas gambar di bawah 5 MB dan maksimum 4096 piksel per sisi.
5. Geser elemen untuk mengatur posisi. Seret baris di panel kiri untuk mengubah urutan lapisan atau blok struk. Lepaskan di baris yang ditandai. **Undo** membatalkan perpindahan. Geser latar untuk memindahkan kanvas dan pilih **Pas** untuk memusatkan.
6. Klik **Simpan** untuk menyimpan template JSON, termasuk gambar. **Buka JSON** mengimpor dokumen lama sebagai salinan lokal. Perubahan berikutnya tidak menimpa file asal.

### Membuka pertama kali di macOS (Open Anyway)

Paket macOS menggunakan tanda tangan ad hoc dan belum dinotarisasi Apple, sehingga macOS Gatekeeper dapat menampilkan peringatan *"Apple could not verify "Thermal Studio" is free of malware..."* saat pertama kali dibuka.

1. Klik **Done** pada dialog peringatan tersebut.
2. Buka **System Settings → Privacy & Security**, lalu gulir ke bagian **Security**.
3. Klik **Open Anyway** di samping pesan `"Thermal Studio" was blocked...`, lalu konfirmasi dengan kata sandi atau Touch ID.

Atau hapus atribut karantina lewat Terminal setelah menyeret aplikasi ke `/Applications`:

```sh
xattr -dr com.apple.quarantine "/Applications/Thermal Studio.app"
```

## Kotak teks dan perataan

- Tarik sudut kanan bawah ke samping untuk mengatur lebar kotak atau ke atas dan bawah untuk mengubah ukuran huruf. **Lebar otomatis** mengembalikan batas ke tepi kertas dan teks ke rata kiri. Gunakan **Shift + Enter** untuk membuat baris baru saat mengetik.
- **Rata teks** mengatur posisi teks dalam kotak. **Posisi di kertas** memindahkan seluruh elemen. Pada label, sisakan ruang di bawah teks panjang karena posisi elemen lain tetap. Pada struk, blok berikutnya bergeser otomatis.
- **Snap** aktif secara bawaan. Saat elemen digeser mendekati tepi atau titik tengah kertas atau elemen lain, garis merah muda menunjukkan acuan perataan. Klik **Snap** untuk menonaktifkannya. Posisi disimpan dalam milimeter bulat.

## Resi dengan logo

Pilih **Resi dengan logo** untuk label 100 × 150 mm dengan pengirim, penerima, satu kotak alamat, telepon, nomor pesanan, berat, jasa kirim, dan area logo. Hapus gambar dan nama toko contoh, lalu tambahkan logo PNG atau JPEG melalui **Gambar**. Gunakan data fiktif untuk contoh publik. File JSON menyertakan semua data alamat dan gambar.

## Edit langsung dan mode gambar

- Klik **Teks** untuk langsung mengetik di kertas. Untuk mengubah teks yang sudah ada, klik dua kali pada teks atau pilih layer teks lalu tekan **Enter**. Tekan **Enter** atau klik di luar kotak untuk menyelesaikan pengeditan. **Esc** mengembalikan teks awal. Satu sesi mengetik dapat dibatalkan dengan satu Undo.
- Klik **Gambar** lalu pilih **Hitam putih** untuk dua warna murni atau **Grayscale** untuk mempertahankan gradasi abu-abu. Pilih PNG atau JPEG. Mode masing-masing gambar bisa diganti di panel kanan tanpa mengimpor ulang. Template lama tetap memakai hitam putih.
- Pratinjau, PNG, dan PDF mempertahankan tingkat abu-abu. Pencetakan dan ekspor TSPL menyimulasikan abu-abu dengan pola titik hitam (dithering). Teks dan barcode tetap hitam pekat. JSON menyimpan gambar asli berwarna beserta pilihan mode.

## Pembaruan aplikasi

Mulai versi 0.3.0, build rilis memeriksa [rilis stabil terbaru](https://github.com/manh21/thermal-studio/releases/latest) saat dibuka. Saat aplikasi sudah terbaru atau belum ada rilis, pemeriksaan berikutnya menunggu 24 jam. Periksa kapan saja dengan **Cek pembaruan** di bawah Beranda. Aplikasi tetap bisa dipakai offline.

- **Cek otomatis** aktif secara bawaan dan bisa dimatikan. Pemeriksaan menghubungi GitHub dengan versi aplikasi. Isi dokumen dan informasi printer tidak dikirim.
- **Unduh otomatis** tersedia jika cek otomatis aktif. Opsi ini mati secara bawaan. Klik **Unduh** untuk mengambil paket secara manual.
- Setelah verifikasi tanda tangan Ed25519 dan SHA-256 berhasil, klik **Pasang dan mulai ulang** di Beranda lalu konfirmasi. Aplikasi tidak akan menutup editor secara otomatis. Unduhan sementara dapat perlu diunduh ulang setelah keluar.
- Jalankan aplikasi dari folder yang bisa ditulis, di luar ZIP. macOS memerlukan paket .app Apple Silicon. Windows x64 memerlukan curl.exe dan tar.exe bawaan sistem. Jika pemasangan gagal, gunakan ZIP dari Releases. Dokumen tersimpan terpisah dari aplikasi.

Pengguna versi sebelumnya perlu memasang versi 0.3.0 atau yang lebih baru secara manual satu kali.

## Template Shopee

Pilih Shopee di beranda untuk membuat resi 100 × 150 mm. Edit nomor resi pada layer pertama untuk memperbarui seluruh nomor di tepi dan kedua barcode Code 128. Nomor pesanan terhubung ke baris Pesan. Sesuaikan kolom produk dan alamat secara manual. Untuk desain lama, buat salinan dari galeri agar menggunakan tata letak terbaru.

## Riwayat lokal

Dokumen baru tersimpan otomatis di komputer, termasuk teks alamat, barcode, dan gambar. Buka **Beranda** dan pilih filter **Struk** atau **Label**. Klik baris untuk melanjutkan desain. **Hapus** dengan konfirmasi menghapus salinan lokal dan mempertahankan hasil ekspor. Lokasi data di macOS adalah `~/Library/Application Support/Thermal Studio/Documents` dan di Windows `%LOCALAPPDATA%/Thermal Studio/Documents`. Riwayat tidak disinkronkan antarperangkat.

## Shortcut elemen

Pilih layer di daftar kiri atau klik objek di kanvas. Saat mengedit teks, shortcut mengikuti fungsi kolom teks. Gunakan Cmd di Mac dan Ctrl di Windows.

| Tombol | Fungsi |
| --- | --- |
| Delete / Backspace | Hapus elemen terpilih |
| Panah | Geser 1 mm. Pada struk, atas dan bawah memindahkan satu blok |
| Shift + panah | Geser 5 mm. Urutan struk tetap satu blok per langkah |
| Cmd/Ctrl + C dan V | Salin dan tempel elemen di dalam aplikasi |
| Cmd/Ctrl + D | Duplikat elemen |
| Cmd/Ctrl + Z | Undo |
| Cmd/Ctrl + Shift + Z atau Cmd/Ctrl + Y | Redo |

## Cetak

- **Cetak…** membuka dialog cetak sistem menggunakan driver printer. Pilih ukuran media yang sama dengan desain dan periksa scaling, margin, serta tipe media. Gunakan 100% bila tersedia. Printer lain dapat digunakan melalui driver sistem, dengan raster tetap 8 dot/mm.
- **Cetak USB XP-420B…** di macOS mencari antrean CUPS USB Xprinter XP-420B pertama dan meminta konfirmasi sebelum mengirim satu pekerjaan TSPL mentah. Printer harus terpasang di sistem. Dukungan raw tergantung konfigurasi CUPS. Status dikirim hanya menunjukkan penerimaan oleh antrean.
- **TSPL** mengekspor data biner untuk printer yang kompatibel. Sesuaikan gap dengan celah label fisik. Struk memakai media continuous dengan gap nol. Pastikan kertas sesuai sebelum mencetak.
- **PNG** menghasilkan gambar hitam putih atau grayscale, misalnya 800 × 1200 piksel untuk 100 × 150 mm. **PDF** dan dialog cetak memerlukan kedua sisi minimal 25,4 mm. Elemen yang keluar dari kertas harus disesuaikan sebelum ekspor atau cetak.
- Validasi awal dengan satu lembar. Ukur hasil cetak dan pindai barcode sebelum mencetak banyak salinan. Mode struk memakai teks manual, tanpa perhitungan kasir otomatis.

## Pengembangan

Siapkan Rust stable, Python 3 untuk pengemasan, Git, font Arial reguler dan tebal, serta Xcode Command Line Tools di macOS atau Visual Studio C++ Build Tools di Windows. Rune dipatok ke commit submodule. Aktifkan dukungan path panjang Git jika checkout Windows mengalami batas panjang path.

```sh
git submodule update --init --depth 1
cargo fmt -p thermal-studio --check
cargo test --locked
cargo run --locked
cargo build --release --locked
```

Di macOS, jalankan `scripts/package-macos.sh` untuk membuat installer DMG (`Thermal-Studio-macOS-arm64.dmg`) dan arsip auto-update ZIP bertanda tangan ad hoc di dist. Paket belum dinotarisasi. Di Windows, hasil build lokal berada di target/release/thermal-studio.exe. Workflow GitHub Actions membangun kedua platform pada runner masing-masing.

Untuk merender antarmuka tanpa mengirim pekerjaan cetak gunakan perintah berikut.

```sh
cargo run --locked -- --snap target/home.png
cargo run --locked -- --scene label --snap target/label.png
cargo run --locked -- --scene receipt --snap target/receipt.png
cargo run --locked -- --scene shopee --snap target/shopee.png
```

## Struktur

- src/main.rs mengelola antarmuka Rune, interaksi kanvas dan riwayat.
- src/document.rs mengatur dokumen, tata letak milimeter dan raster.
- src/output.rs menangani PNG, PDF, JSON, TSPL dan pencetakan.
- src/templates.rs berisi desain bawaan dengan data contoh.
- src/home.rs mengelola galeri dan riwayat lokal.
- src/shortcuts.rs menangani perintah keyboard.
- src/update.rs memeriksa rilis, memverifikasi paket, dan memasang pembaruan.

## Pengujian dan rilis

GitHub Actions memeriksa format dan menjalankan tes di macOS serta Windows pada push dan pull request. Push ke branch dan pemicu manual juga menghasilkan ZIP untuk kedua platform. Push tag stabil seperti `v0.4.0` menghasilkan GitHub Release setelah kedua platform lulus. Versi tag wajib sesuai versi di Cargo.toml. Lihat [panduan publikasi](RELEASING.md) untuk langkah awal, verifikasi paket, dan penanganan kegagalan.

Kontribusi kode dan laporan bug dipersilakan. Baca [panduan kontribusi](CONTRIBUTING.md) sebelum mengirim perubahan.

## Lisensi

Kode Thermal Studio menggunakan [Apache License 2.0](LICENSE). Rune menggunakan [MIT](https://github.com/anomalyco/rune/blob/dev/LICENSE). Lisensi aset dan pustaka pihak ketiga mengikuti masing-masing pemilik. Thermal Studio merupakan proyek independen tanpa afiliasi dengan produsen printer maupun marketplace yang disebutkan.

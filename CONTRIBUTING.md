# Kontribusi

Inisialisasi Rune dengan `git submodule update --init --depth 1`. Gunakan versi Rust stable dan ikuti bagian pengembangan di [README](README.md).

Buat branch terpisah untuk setiap perubahan. Sebelum membuka pull request, jalankan perintah berikut dari folder utama.

```sh
cargo fmt -p thermal-studio --check
cargo test --locked
```

Tambahkan tes untuk perubahan perilaku. Untuk template, pastikan seluruh elemen muat pada ukuran cetak yang ditentukan. Jelaskan OS, hasil tes, dan bila relevan model printer, resolusi, ukuran kertas serta metode cetak yang digunakan.

Gunakan data fiktif untuk contoh, laporan bug, dan tangkapan layar. Jangan sertakan alamat, nomor telepon, barcode pelanggan, serial printer atau template pribadi. Simpan berkas pribadi di folder private yang diabaikan Git.

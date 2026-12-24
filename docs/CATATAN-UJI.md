# Catatan uji Racko 0.3.0

Keadaan di Windows per 24 Desember 2026, sebagai bekal sebelum diuji di Linux.

## Lingkungan yang dipakai

- Windows 11, Rust stable (toolchain GNU)
- Drive C: dan D:, sehingga salin dan pindah antar drive ikut teruji

## Yang sudah diuji di Windows

`cargo test` menjalankan 51 tes, semuanya lulus. Di antaranya ada tes di `src/uitest.rs` yang
menjalankan jendela Racko dari dalam: mengklik teks di layar, menyeret, menekan tombol, lalu
memeriksa isi file di disk. Tes ini tidak membuka jendela asli dan tidak menyentuh clipboard atau
pengaturan.

| Bagian | Yang diperiksa |
|---|---|
| Navigasi | klik ganda folder, Backspace, Alt+Kiri/Kanan, ketik alamat |
| Salin, tempel, potong | tidak pernah menimpa (jadi "nama (2)"), Ctrl+Z |
| Ganti nama, folder baru | nama bentrok dan nama tidak sah ditolak, bisa di-undo |
| Hapus | ada konfirmasi, masuk Recycle Bin, Ctrl+Z mengembalikan |
| Seret-lepas | satu drive memindah, Ctrl menyalin, antar drive menyalin, Shift memindah |
| Proses panjang | kartu progres, jeda, lanjut, batal, beberapa proses sekaligus |
| Tutup saat menyalin | bertanya dulu; "Hentikan dan tutup" tidak meninggalkan file setengah jadi |
| Arsip | ZIP dan 7z dibuat, dibuka, disalin keluar, diekstrak; arsip bersandi; RAR dibaca |
| Cari | di folder, di subfolder, pola `*.pdf;*.jpg` |
| Tampilan | urutkan, pilih banyak, grid, tab, tab disematkan, tampilan terbagi, favorit, pohon folder |
| Alat | ukuran folder, peta disk, pratinjau, pembersih developer, sidik jari VirusTotal |
| Pengaturan | tema, bahasa, file tersembunyi |

Dilihat lewat foto jendela asli: tampilan utama, tampilan terbagi, Pengaturan, dan kartu progres.

Installer `Racko-0.3.0-setup.exe` sudah dicoba: pasang tanpa administrator ke folder uji, muncul di
Start Menu dan daftar Apps, aplikasinya jalan dari folder itu, lalu dihapus sampai bersih.
Pengaturan pengguna sengaja tidak ikut dihapus.

## Bug yang ditemukan dan sudah diperbaiki

- Menutup jendela saat menyalin meninggalkan file berukuran penuh tetapi isinya belum lengkap,
  dengan nama asli. Sekarang file ditulis sebagai `.racko-part-…` lalu diberi nama asli setelah utuh,
  dan menutup jendela bertanya dulu.
- Klik kanan di area kosong di bawah daftar file tidak memunculkan menu.
- Ctrl+V tidak melakukan apa-apa kalau Ctrl dilepas lebih dulu daripada V.
- Hapus atau tempel saat proses lain berjalan diabaikan tanpa pesan.
- Jendela bisa lebih tinggi daripada layar, sehingga baris status tertutup taskbar.
- Ada garis tembus pandang 1–2 piksel di antara panel.
- Kompres satu file besar tidak menunjukkan progres dan tidak bisa dijeda.
- Mode `--screenshot` menimpa pengaturan yang tersimpan.

## Belum diuji di Windows

Perlu dicoba dengan tangan:

- menu klik kanan Windows, ikon tray, jalan saat masuk komputer
- salin-tempel dan seret-lepas dengan File Explorer atau program lain (clipboard sistem)
- flashdisk, drive jaringan, dan file OneDrive yang hanya ada di cloud
- membuka halaman VirusTotal di browser

## Yang perlu diperiksa di Linux

Kode terbaru **belum pernah di-compile atau dijalankan di Linux**. CI di GitHub (Ubuntu) baru
memeriksanya setelah perubahan ini di-push.

Persiapan di Ubuntu atau Debian:

```sh
sudo apt-get install -y build-essential libxkbcommon-dev libgl1-mesa-dev libwayland-dev libgtk-3-dev
git clone https://github.com/VICKYFIRNANSYAH/Racko && cd Racko
cargo test
cargo run --release
```

Daftar periksa:

- [ ] `cargo test` lulus. Tes hapus memakai Trash milik desktop; tes antar drive dilewati kalau
      folder proyek dan `/tmp` ada di drive yang sama.
- [ ] Jendela tanpa bingkai bisa digeser, diubah ukurannya, dimaksimalkan (Wayland dan X11)
- [ ] Transparansi, dan tidak ada garis tembus pandang saat 0%
- [ ] Salin file besar: persentase, jeda, batal. Di Linux file disalin per potongan 4 MB
- [ ] Salin-tempel dengan file manager bawaan (Nautilus, Dolphin, Thunar), termasuk Ctrl+V
- [ ] Seret file dari file manager lain ke Racko
- [ ] Hapus lalu Ctrl+Z mengembalikan dari Trash
- [ ] Seret ke drive lain menyalin, bukan memindah
- [ ] Symlink tetap symlink setelah disalin
- [ ] "Jalankan saat masuk komputer" membuat `~/.config/autostart/racko.desktop`

Yang memang tidak ada di Linux: menu klik kanan Windows, ikon tray, status OneDrive, installer.

## Batasan yang diketahui

- Membuka atau menyalin file dari dalam arsip bersandi belum meminta sandi: ekstrak dulu.
- Proses RAR hanya bisa dijeda atau dibatalkan di antara file, tidak di tengah satu file.
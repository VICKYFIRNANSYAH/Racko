# Catatan uji Racko 0.3.0

Keadaan per 25 Desember 2026, setelah rilis v0.3.0.

## Lingkungan yang dipakai

- Windows 11, Rust stable (toolchain GNU)
- Drive C: dan D:, sehingga salin dan pindah antar drive ikut teruji

## Yang sudah diuji di Windows

Di GitHub, `cargo test` lulus di ketiga sistem: Windows 54 tes, Linux 56, macOS 56. Di antaranya ada tes di `src/uitest.rs` yang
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

Installer dari halaman rilis, `Racko-windows-x64-setup.exe`, sudah diunduh, sidik jari SHA-256-nya
cocok dengan yang dicatat GitHub, lalu dicoba: pasang tanpa administrator ke folder uji, muncul di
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

## Linux

Sudah dicoba dengan tangan oleh pemilik proyek. Di GitHub, paket `.deb` terpasang di Ubuntu dan
`.rpm` di Fedora tanpa library yang kurang.

Pasang dari [halaman rilis](https://github.com/VICKYFIRNANSYAH/Racko/releases):

```sh
sudo apt install ./Racko-linux-x86_64.deb    # Debian, Ubuntu, Mint
sudo dnf install ./Racko-linux-x86_64.rpm    # Fedora
```

Daftar periksa untuk versi berikutnya:

- [ ] Jendela tanpa bingkai bisa digeser, diubah ukurannya, dimaksimalkan (Wayland dan X11)
- [ ] Transparansi, dan tidak ada garis tembus pandang saat 0%
- [ ] Salin file besar: persentase, jeda, batal. Di Linux file disalin per potongan 4 MB
- [ ] Salin-tempel dengan file manager bawaan (Nautilus, Dolphin, Thunar), termasuk Ctrl+V
- [ ] Seret file dari file manager lain ke Racko
- [ ] Hapus lalu Ctrl+Z mengembalikan dari Trash
- [ ] Seret ke drive lain menyalin, bukan memindah
- [ ] Symlink tetap symlink setelah disalin
- [ ] "Jalankan saat masuk komputer" membuat `~/.config/autostart/racko.desktop`

Yang memang tidak ada di Linux: menu klik kanan Windows, ikon tray, dan status OneDrive.

## macOS

Lulus tes di GitHub, tetapi jendelanya belum pernah dicoba dengan tangan.

## Batasan yang diketahui

- Membuka atau menyalin file dari dalam arsip bersandi belum meminta sandi: ekstrak dulu.
- Proses RAR hanya bisa dijeda atau dibatalkan di antara file, tidak di tengah satu file.
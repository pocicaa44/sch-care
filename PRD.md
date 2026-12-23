# Product Requirements Document (PRD)
# SCH Care — Sistem Manajemen Pelaporan Sekolah

| Informasi | Nilai |
|---|---|
| Nama produk | SCH Care |
| Jenis produk | Web application |
| Versi dokumen | 1.0 |
| Status | Draft kebutuhan produk — hasil discovery |
| Target pengguna | Warga sekolah, terutama siswa/siswi, serta admin sekolah |
| Platform | Web responsif |
| Cakupan rilis | MVP / Versi 1.0 |

---

## 1. Ringkasan Produk

SCH Care adalah platform web untuk mengelola pelaporan masalah, keluhan, kerusakan fasilitas, dan kondisi lingkungan sekolah. Siswa dapat membuat laporan, menentukan visibilitas laporan, melampirkan bukti, serta memantau proses penanganannya. Admin sekolah menangani laporan, berkomunikasi dengan pelapor, memperbarui status, dan mendokumentasikan penyelesaian. Superadmin mengelola akun dan konfigurasi sistem.

SCH Care menyediakan kanal pelaporan yang terstruktur, transparan, dan dapat diaudit. Feed laporan publik memungkinkan siswa mengetahui masalah yang telah dilaporkan tanpa membuka identitas pelapor atau komunikasi privat.

## 2. Masalah yang Diselesaikan

Belum tersedia platform terpusat untuk:
- Menampung laporan warga sekolah.
- Mengelola dan memantau status tindak lanjut laporan.
- Menyampaikan tanggapan resmi admin kepada pelapor.
- Mendokumentasikan bukti penyelesaian.
- Menyediakan statistik dan riwayat penanganan.
- Menjaga akuntabilitas melalui audit trail.

## 3. Tujuan Produk

1. Menyediakan satu kanal pelaporan sekolah yang mudah diakses melalui web.
2. Memastikan setiap laporan tercatat dan memiliki status penanganan.
3. Memungkinkan admin menindaklanjuti laporan secara terukur.
4. Menjaga privasi identitas pelapor.
5. Memberikan transparansi melalui laporan publik tanpa membuka data internal.
6. Menyediakan statistik, SLA, audit log, dan change history untuk evaluasi.
7. Memusatkan pengelolaan akun dan konfigurasi pada superadmin.

### 3.1 Indikator Keberhasilan

Metrik berikut menjadi indikator yang dapat diukur setelah sistem digunakan:
- Jumlah laporan yang masuk.
- Distribusi laporan berdasarkan status, kategori, lokasi, dan prioritas.
- Persentase laporan selesai.
- Persentase laporan yang diselesaikan sesuai SLA.
- Jumlah laporan overdue.
- Rata-rata waktu dari laporan dibuat hingga mulai ditangani.
- Rata-rata waktu penyelesaian.
- Jumlah laporan duplikat.
- Jumlah laporan yang diajukan keberatan setelah ditolak atau dinyatakan selesai.

Target numerik ditentukan oleh pihak sekolah setelah tersedia data penggunaan awal.

## 4. Pengguna dan Role

SCH Care memiliki tiga role: `student`, `admin`, dan `superadmin`.

### 4.1 Siswa (`student`)

Siswa dapat:
- Login ke aplikasi.
- Membuat laporan.
- Melihat feed laporan publik.
- Melihat laporan private miliknya sendiri.
- Melihat status, prioritas, dan perkembangan laporan miliknya.
- Membalas tanggapan admin dalam ruang komunikasi laporan.
- Mengajukan keberatan atas penyelesaian atau penolakan laporan.
- Menghapus laporan miliknya jika memenuhi ketentuan.
- Menerima notifikasi internal.
- Melihat FAQ dan panduan siswa.

Siswa tidak dapat:
- Melihat identitas pelapor lain.
- Melihat laporan private milik siswa lain.
- Melihat percakapan privat laporan siswa lain.
- Mengubah status atau prioritas laporan.
- Memberikan komentar publik pada feed.
- Mengedit laporan setelah batas waktu atau setelah status tidak lagi `Menunggu`.
- Menghapus laporan sebelum status `Selesai` atau `Ditolak`.

### 4.2 Admin (`admin`)

Semua admin memiliki kewenangan yang sama. Admin dapat:
- Melihat seluruh laporan, termasuk laporan private dan sensitif.
- Melihat identitas pelapor.
- Melihat percakapan dan informasi internal laporan.
- Meninjau laporan.
- Mengubah status dan prioritas laporan.
- Memberikan tanggapan dan meminta informasi tambahan.
- Membalas pesan siswa.
- Menolak laporan dengan alasan wajib.
- Menandai laporan sebagai duplikat dan memilih laporan utama.
- Menyelesaikan laporan dengan bukti foto atau alasan jika bukti foto tidak memungkinkan.
- Melihat statistik dan daftar laporan overdue.
- Melihat FAQ dan panduan admin.

Admin tidak dapat:
- Membuat akun atau mengubah role akun.
- Mereset password akun.
- Mengelola kategori atau lokasi.
- Mengubah pengaturan sistem.
- Mengakses audit log dan change history lengkap khusus superadmin.
- Menghapus laporan siswa melalui dashboard.

### 4.3 Superadmin (`superadmin`)

Superadmin memiliki seluruh akses operasional admin dan kewenangan pengelolaan sistem:
- Membuat akun siswa dan admin.
- Mengubah data akun.
- Mereset password seluruh akun, termasuk admin dan siswa.
- Menonaktifkan dan mengaktifkan kembali akun.
- Mengelola kategori laporan.
- Mengelola lokasi laporan.
- Mengelola konfigurasi sistem.
- Mengelola konten FAQ dan panduan.
- Melihat audit log.
- Melihat change history lengkap.
- Melihat status backup dan hasil pemeriksaan backup.
- Mengakses seluruh laporan, termasuk laporan private dan sensitif.

Superadmin tidak menyediakan fungsi penghapusan laporan secara langsung melalui dashboard. Penghapusan laporan oleh siswa menggunakan soft delete.

## 5. Autentikasi dan Manajemen Akun

### 5.1 Portal Login

- Aplikasi menyediakan satu portal login untuk semua role.
- Pengguna memasukkan username dan password.
- Sistem memvalidasi role akun dan mengarahkan pengguna ke area sesuai role.
- Tidak tersedia registrasi mandiri.
- Semua akun dibuat oleh superadmin.

### 5.2 Data Akun

Data minimum akun:
- `username` — unik.
- `name` — nama lengkap.
- `password_hash` — hash password, bukan password plaintext.
- `role` — `student`, `admin`, atau `superadmin`.
- `is_active` — status aktif akun.
- `must_change_password` — penanda wajib mengganti password awal/reset saat login.
- Timestamp pembuatan dan perubahan.

NIS/NISN, kelas, jurusan, angkatan, email, dan nomor telepon bukan data wajib dalam MVP.

### 5.3 Pembuatan Akun

Superadmin membuat akun dengan mengisi:
- Username.
- Nama lengkap.
- Password awal.
- Role: siswa atau admin.

Akun superadmin awal harus disediakan melalui proses provisioning/instalasi yang aman; superadmin tidak dibuat melalui registrasi publik.

### 5.4 Reset Password

- Superadmin dapat mereset password semua akun.
- Password hasil reset menjadi password sementara/awal.
- Pengguna wajib mengganti password saat login berikutnya.
- Password tidak pernah ditampilkan kembali dalam bentuk plaintext.
- Proses reset dicatat dalam audit log.
- Sistem tidak menyediakan fitur melihat password pengguna.

### 5.5 Penonaktifan Akun

- Superadmin dapat menonaktifkan dan mengaktifkan kembali akun.
- Akun nonaktif tidak dapat login.
- Data laporan dan riwayat akun tetap disimpan.
- Username akun nonaktif tidak dapat digunakan kembali.
- Penonaktifan dan aktivasi kembali dicatat dalam audit log.

## 6. Manajemen Laporan Siswa

### 6.1 Formulir Laporan

Field laporan:
- **Judul** — wajib.
- **Deskripsi** — wajib.
- **Lokasi** — wajib, dipilih dari daftar lokasi aktif.
- **Kategori** — wajib, dipilih dari daftar kategori aktif.
- **Lampiran foto** — opsional, maksimal 5 foto.
- **Visibilitas** — wajib memilih Publik atau Private, kecuali kategori sensitif yang otomatis Private.

Sistem memvalidasi input wajib, panjang input, tipe file, ukuran file, dan jumlah lampiran.

### 6.2 Visibilitas

**Publik**
- Dapat dilihat semua siswa yang login, seluruh admin, dan superadmin.
- Identitas pelapor tidak ditampilkan kepada siswa lain.
- Detail publik tidak boleh memuat percakapan privat atau informasi internal.
- Admin dan superadmin tetap dapat melihat identitas pelapor.

**Private**
- Hanya dapat dilihat siswa pelapor, admin, dan superadmin.
- Tidak muncul pada feed publik.
- Admin dan superadmin dapat melihat identitas pelapor.

### 6.3 Anonimitas

- Identitas pelapor selalu disembunyikan dari siswa lain, termasuk pada laporan publik.
- Admin dan superadmin dapat melihat identitas asli pelapor.
- Identitas tidak boleh bocor melalui feed, detail publik, URL, metadata lampiran, atau respons API yang dapat diakses siswa lain.

### 6.4 Batas Pengeditan

Siswa hanya dapat mengedit laporan jika kedua kondisi berikut terpenuhi:
1. Belum melewati 24 jam sejak laporan dibuat.
2. Status laporan masih `Menunggu`.

Pengeditan otomatis tidak lagi tersedia setelah 24 jam atau segera setelah status berubah dari `Menunggu`. Semua perubahan data laporan dicatat dalam change history dan audit log.

### 6.5 Penghapusan Laporan oleh Siswa

- Siswa hanya dapat menghapus laporan miliknya jika status `Selesai` atau `Ditolak`.
- Penghapusan menggunakan soft delete.
- Laporan yang di-soft-delete tidak lagi tampil pada daftar normal milik siswa.
- Data laporan, riwayat, dan relasi audit tetap dipertahankan.
- Data soft-deleted tetap dipertahankan tanpa batas waktu selama sistem aktif.
- Data soft-deleted tetap dapat digunakan untuk statistik historis sesuai definisi metrik.
- Admin dan superadmin tidak memiliki aksi hapus laporan melalui dashboard.

## 7. Status dan Workflow Laporan

### 7.1 Daftar Status

| Status | Makna |
|---|---|
| `Menunggu` | Laporan baru diterima dan belum ditinjau admin. |
| `Ditinjau` | Admin sedang memeriksa laporan atau laporan sedang dievaluasi setelah keberatan penolakan. |
| `Diproses` | Laporan sedang ditindaklanjuti. |
| `Selesai` | Admin menyatakan masalah telah diselesaikan dan masa keberatan siswa sedang/ telah berjalan. |
| `Ditolak` | Laporan tidak dapat ditindaklanjuti, dengan alasan penolakan wajib. |

Label yang ditampilkan kepada pengguna menggunakan bahasa Indonesia.

### 7.2 Alur Normal

1. Siswa mengirim laporan.
2. Sistem membuat laporan dengan status `Menunggu`.
3. Admin meninjau laporan dan dapat mengubah status menjadi `Ditinjau`.
4. Admin memulai tindak lanjut dengan mengubah status menjadi `Diproses`.
5. Admin dapat memberikan tanggapan atau meminta informasi tambahan.
6. Admin menyelesaikan laporan dengan mengunggah bukti foto atau memberikan alasan jika foto tidak memungkinkan.
7. Status menjadi `Selesai` dan siswa menerima notifikasi.
8. Siswa memiliki waktu 3 × 24 jam untuk mengajukan keberatan.
9. Jika siswa tidak mengajukan keberatan sampai batas waktu, penyelesaian otomatis dianggap terkonfirmasi.
10. Jika siswa mengajukan keberatan, status kembali menjadi `Diproses` dan admin menerima notifikasi.

### 7.3 Penolakan dan Keberatan

- Admin wajib mengisi alasan ketika mengubah status menjadi `Ditolak`.
- Alasan penolakan terlihat oleh siswa pelapor dan tersimpan pada riwayat laporan.
- Siswa dapat mengajukan keberatan terhadap penolakan.
- Keberatan wajib disertai alasan.
- Ketika keberatan diajukan, status kembali menjadi `Ditinjau`.
- Admin menerima notifikasi dan meninjau keberatan.
- Siswa tidak dapat mengedit isi laporan selama proses keberatan.
- Riwayat penolakan dan keberatan tidak dihapus atau ditimpa.

### 7.4 Konfirmasi Penyelesaian

- Saat admin menyelesaikan laporan, status menjadi `Selesai`.
- Siswa menerima notifikasi dan dapat mengonfirmasi atau mengajukan keberatan selama 3 × 24 jam.
- Jika siswa mengajukan keberatan, status kembali menjadi `Diproses`.
- Jika tidak ada keberatan sampai batas waktu, sistem menandai penyelesaian sebagai terkonfirmasi otomatis.
- Peristiwa konfirmasi manual maupun otomatis dicatat dalam riwayat laporan dan audit log.
- Setelah terkonfirmasi, laporan tetap berstatus `Selesai`.
- Jika ditemukan masalah baru setelah laporan selesai terkonfirmasi, siswa membuat laporan baru.

### 7.5 Aturan Transisi

Transisi status harus divalidasi di sisi server. Perubahan status hanya dapat dilakukan oleh role yang berwenang dan harus menghasilkan riwayat status. Transisi yang tidak disebutkan dalam workflow tidak boleh diasumsikan valid; aturan transisi harus diimplementasikan secara eksplisit.

## 8. Komunikasi Laporan

- Komunikasi menggunakan model dua arah terbatas.
- Admin dapat memulai tanggapan atau meminta informasi tambahan.
- Siswa pelapor dapat membalas tanggapan admin.
- Siswa tidak dapat membuat komentar bebas pada feed publik.
- Percakapan hanya dapat dilihat siswa pelapor, admin, dan superadmin.
- Percakapan tetap terhubung dengan laporan dan tersimpan sebagai riwayat.
- Pesan baru menghasilkan notifikasi kepada pihak yang relevan.
- Percakapan tidak ditampilkan pada detail publik laporan.

## 9. Lampiran dan Pengelolaan Gambar

### 9.1 Ketentuan Upload

| Ketentuan | Nilai rekomendasi MVP |
|---|---|
| Jenis file | JPEG, PNG, WEBP |
| Maksimal foto | 5 foto per laporan |
| Batas ukuran file awal | 5 MB per foto |
| Resolusi maksimum pemrosesan | 1920 × 1920 px |
| Format hasil optimasi | WEBP |
| Target ukuran hasil optimasi | sekitar 200–500 KB per foto, bergantung kualitas dan konten |
| Thumbnail | sekitar 300 px |
| Validasi | MIME type dan signature/magic bytes |
| Pemrosesan | Otomatis di server |

Ketentuan yang sama berlaku untuk foto bukti penyelesaian admin. Batas jumlah dan ukuran lampiran harus dapat dikonfigurasi superadmin melalui pengaturan sistem, dalam batas aman yang ditentukan implementasi.

### 9.2 Optimasi Performa dan Keamanan

- Jangan menyimpan file gambar sebagai Base64 di database.
- Simpan file pada file storage/object storage; database menyimpan metadata dan referensi file.
- Buat thumbnail untuk daftar laporan.
- Gunakan lazy loading untuk gambar.
- Gambar resolusi penuh hanya dimuat saat dibutuhkan.
- Validasi tipe dan isi file, bukan hanya ekstensi.
- Normalisasi nama file dan hindari nama file dari pengguna sebagai path penyimpanan.
- Hapus metadata sensitif seperti EXIF/GPS dari salinan publik jika tidak diperlukan.
- Terapkan otorisasi pada pengambilan lampiran private.
- File harus diproses dengan batas sumber daya agar upload tidak mengganggu layanan.

## 10. Kategori dan Lokasi

### 10.1 Kategori

- Kategori wajib dipilih saat membuat laporan.
- Superadmin dapat menambah dan mengubah kategori.
- Kategori yang belum digunakan dapat dihapus.
- Kategori yang sudah digunakan laporan tidak dapat dihapus.
- Kategori yang tidak lagi digunakan dapat dinonaktifkan agar tidak tersedia untuk laporan baru, sementara laporan lama tetap mempertahankan referensi kategori.
- Kategori dapat ditandai sebagai kategori sensitif.
- Kategori digunakan untuk filter dan statistik.

Contoh kategori awal: fasilitas rusak, kebersihan lingkungan, keamanan sekolah, bullying/perundungan, pelayanan sekolah, dan keluhan umum. Daftar final dikelola sekolah melalui superadmin.

### 10.2 Lokasi

- Lokasi wajib dipilih saat membuat laporan.
- Superadmin dapat menambah dan mengubah lokasi.
- Lokasi yang belum pernah digunakan dapat dihapus.
- Lokasi yang sudah digunakan laporan tidak dapat dihapus.
- Lokasi lama dapat dinonaktifkan agar tidak dipilih untuk laporan baru.
- Referensi lokasi pada laporan lama harus tetap utuh.
- Lokasi digunakan untuk filter dan statistik.

Contoh lokasi: gedung, kantin, kamar mandi, perpustakaan, lapangan, ruang kelas, dan area sekolah lainnya.

## 11. Laporan Sensitif

- Superadmin dapat menandai kategori sebagai sensitif.
- Laporan dengan kategori sensitif otomatis memiliki visibilitas Private.
- Siswa tidak dapat mengubah visibilitas laporan sensitif menjadi Publik.
- Laporan sensitif tidak muncul di feed publik.
- Semua admin dan superadmin dapat melihat laporan serta identitas pelapor.
- Siswa lain tidak dapat melihat keberadaan detail atau isi laporan sensitif.
- Percakapan dan lampiran laporan sensitif mengikuti aturan akses private.
- Akses dan tindakan penting terhadap laporan sensitif dicatat dalam audit log.

Kategori sensitif dapat mencakup bullying, kekerasan, pelecehan, intimidasi, atau kategori lain yang ditetapkan sekolah.

## 12. Prioritas dan SLA

### 12.1 Prioritas

Prioritas laporan:
- `Rendah`
- `Sedang`
- `Tinggi`
- `Darurat`

Ketentuan:
- Prioritas awal/default adalah `Sedang`.
- Admin dapat mengubah prioritas.
- Superadmin memiliki kewenangan yang sama.
- Perubahan prioritas dicatat dalam audit log dan change history.
- Prioritas dapat digunakan untuk filter dan pengurutan.
- Laporan `Darurat` ditempatkan pada urutan penanganan tertinggi di dashboard admin.

### 12.2 Target SLA Awal

| Prioritas | Target penyelesaian |
|---|---:|
| Darurat | 24 jam |
| Tinggi | 3 × 24 jam |
| Sedang | 7 × 24 jam |
| Rendah | 14 × 24 jam |

Ketentuan:
- SLA menggunakan jam kalender 24/7.
- SLA awal dihitung sejak laporan dibuat.
- Jika prioritas diubah, tenggat dihitung ulang berdasarkan prioritas baru dan waktu acuan laporan sesuai aturan SLA yang dikonfigurasi.
- Sistem menampilkan waktu tersisa atau status overdue.
- Laporan yang melewati tenggat ditandai `Overdue`.
- Dashboard admin menampilkan laporan yang mendekati dan melewati SLA.
- Statistik memuat kepatuhan SLA.
- Target SLA dapat diubah superadmin melalui System Settings.
- Perubahan konfigurasi SLA dicatat dalam audit log.

## 13. Laporan Duplikat

- Admin dapat menandai laporan sebagai duplikat.
- Admin wajib memilih laporan utama yang menjadi referensi.
- Laporan duplikat tetap tersimpan dan tidak dihapus.
- Relasi laporan duplikat dengan laporan utama harus dapat ditelusuri.
- Pelapor laporan duplikat menerima notifikasi.
- Statistik membedakan laporan utama dan laporan duplikat.
- Penandaan duplikat dan perubahan referensi dicatat dalam audit log/change history.

Penandaan duplikat tidak boleh menghilangkan identitas, riwayat, atau hak akses pelapor terhadap laporan miliknya.

## 14. Feed Publik

Feed publik hanya menampilkan laporan yang:
- Memiliki visibilitas Publik.
- Tidak termasuk kategori sensitif.
- Tidak di-soft-delete.
- Diizinkan untuk ditampilkan menurut aturan akses.

Informasi yang boleh dilihat siswa:
- Judul.
- Deskripsi.
- Kategori.
- Lokasi.
- Foto bukti awal yang aman untuk publik.
- Status.
- Prioritas.
- Tanggal dibuat.
- Riwayat perubahan status yang ditetapkan sebagai informasi publik.

Informasi yang tidak boleh dilihat siswa lain:
- Nama dan username pelapor.
- Percakapan privat.
- Bukti atau catatan internal admin.
- Alasan internal penanganan.
- Data pribadi atau metadata file yang dapat mengidentifikasi pelapor.

Feed publik bersifat informatif, bukan media sosial:
- Tidak ada like.
- Tidak ada komentar publik.
- Tidak ada interaksi antar-siswa pada laporan.
- Tanggapan resmi hanya dilakukan melalui komunikasi laporan antara admin dan pelapor.

## 15. Pencarian, Filter, Sorting, dan Pagination

Daftar laporan menyediakan:
- Pencarian berdasarkan judul dan deskripsi.
- Filter berdasarkan status.
- Filter berdasarkan lokasi.
- Filter berdasarkan kategori.
- Filter berdasarkan tanggal.
- Filter berdasarkan prioritas.
- Filter laporan overdue.
- Filter laporan duplikat.
- Pengurutan terbaru dan terlama.
- Pengurutan berdasarkan prioritas dan tenggat SLA.
- Pagination server-side.

Hasil pencarian dan filter harus tetap menerapkan aturan otorisasi dan visibilitas. Siswa hanya dapat mencari laporan publik dan laporan miliknya sendiri.

## 16. Dashboard dan Statistik

### 16.1 Dashboard Admin

Dashboard admin menyediakan:
1. Total seluruh laporan.
2. Jumlah laporan Menunggu.
3. Jumlah laporan Ditinjau.
4. Jumlah laporan Diproses.
5. Jumlah laporan Selesai.
6. Jumlah laporan Ditolak.
7. Grafik jumlah laporan berdasarkan periode: harian, mingguan, bulanan.
8. Grafik laporan berdasarkan lokasi.
9. Persentase penyelesaian laporan.
10. Daftar laporan terbaru.

Dashboard juga menyediakan informasi operasional:
- Laporan Darurat.
- Laporan mendekati SLA.
- Laporan overdue.
- Laporan duplikat.
- Kepatuhan SLA.

### 16.2 Dashboard Superadmin

Superadmin memiliki statistik operasional admin serta informasi pengelolaan:
- Jumlah akun berdasarkan role dan status aktif.
- Status backup terbaru.
- Ringkasan aktivitas audit yang relevan.
- Statistik kategori dan lokasi.

Statistik harus menghormati definisi soft delete dan laporan duplikat agar angka tidak menyesatkan. Definisi apakah total laporan menghitung laporan duplikat dan soft-deleted harus konsisten serta dijelaskan pada implementasi.

## 17. Notifikasi Internal

SCH Care menggunakan Notification Center di dalam aplikasi. Email dan WhatsApp bukan bagian MVP.

Peristiwa yang menghasilkan notifikasi:
- Laporan berhasil dibuat.
- Status laporan berubah.
- Admin memberikan tanggapan.
- Admin meminta informasi tambahan.
- Laporan dinyatakan selesai.
- Laporan ditolak.
- Laporan ditandai duplikat.
- Keberatan penyelesaian diajukan.
- Keberatan penolakan diajukan.
- Laporan dikembalikan ke proses penanganan.
- Konfirmasi penyelesaian otomatis dilakukan.

Aturan:
- Notifikasi hanya dikirim kepada pengguna yang berhak mengetahui peristiwa tersebut.
- Notifikasi private tidak boleh mengungkap judul atau isi laporan kepada pengguna lain.
- Notifikasi memiliki status telah dibaca/belum dibaca.
- Notifikasi tertaut ke laporan atau halaman terkait.
- Notifikasi tidak menggantikan riwayat laporan maupun audit log.

## 18. Audit Log dan Change History

### 18.1 Audit Log

Audit log mencatat aktivitas penting sistem, antara lain:
- Login penting dan kegagalan login yang relevan untuk keamanan.
- Pembuatan, perubahan, penonaktifan, dan aktivasi akun.
- Reset password.
- Pembuatan dan perubahan laporan.
- Perubahan status dan prioritas.
- Tanggapan admin dan aktivitas komunikasi penting.
- Penyelesaian dan penolakan laporan.
- Pengajuan dan penanganan keberatan.
- Perubahan kategori dan lokasi.
- Perubahan konfigurasi sistem.
- Penandaan laporan duplikat.
- Akses/tindakan penting pada laporan sensitif.
- Proses backup dan hasil pemeriksaan integritas.

Data minimal:
- Aktor/pelaku.
- Jenis aksi.
- Waktu kejadian.
- Objek yang terpengaruh.
- Hasil aksi.
- Metadata relevan yang tidak mengandung rahasia.

Audit log hanya dapat dilihat superadmin. Catatan audit tidak dapat diedit atau dihapus melalui aplikasi.

### 18.2 Change History

Change history menyimpan perubahan data spesifik laporan:
- Nilai sebelum perubahan.
- Nilai sesudah perubahan.
- Aktor.
- Waktu perubahan.
- Jenis perubahan.

Perubahan yang dicatat mencakup judul, deskripsi, lokasi, kategori, visibilitas, status, prioritas, relasi duplikat, dan atribut laporan lain yang relevan.

Akses:
- Siswa dapat melihat riwayat perkembangan laporannya yang relevan.
- Admin dapat melihat riwayat laporan yang ditanganinya/diaksesnya sesuai kewenangan.
- Superadmin dapat melihat change history lengkap.
- Riwayat tidak dapat diedit atau dihapus melalui aplikasi.

Audit log berorientasi pada aktivitas sistem; change history berorientasi pada perubahan nilai data laporan.

## 19. FAQ dan Panduan Penggunaan

Superadmin dapat mengelola konten FAQ dan panduan melalui dashboard.

Konten minimal:
- Panduan penggunaan siswa.
- Panduan penggunaan admin.
- Penjelasan status laporan.
- Penjelasan visibilitas Publik dan Private.
- Penjelasan kategori sensitif.
- Penjelasan mekanisme keberatan.
- FAQ pelaporan.

Pengguna hanya melihat panduan sesuai role dan konten yang dipublikasikan.

## 20. System Settings

Superadmin memiliki halaman pengaturan sistem yang mencakup:
- Nama aplikasi dan informasi sekolah.
- Konfigurasi SLA berdasarkan prioritas.
- Batas ukuran dan jumlah lampiran.
- Pengelolaan kategori.
- Pengelolaan lokasi.
- Pengaturan notifikasi internal.
- Kebijakan keamanan akun yang aman untuk dikonfigurasi.
- Retensi backup.
- Pengelolaan FAQ dan panduan.

Rahasia sistem, kredensial infrastruktur, kunci enkripsi, dan konfigurasi deployment tidak boleh diekspos sebagai pengaturan dashboard biasa. Perubahan pengaturan dicatat dalam audit log.

## 21. Keamanan dan Privasi

Kebijakan minimum:
- Password di-hash menggunakan Argon2id atau bcrypt dengan konfigurasi yang aman.
- Password plaintext tidak disimpan atau ditampilkan.
- Session menggunakan cookie `HttpOnly`, `Secure` pada HTTPS, dan `SameSite` yang sesuai.
- Rate limiting diterapkan pada endpoint login dan endpoint sensitif.
- Setelah 5 kali percobaan login gagal, akun atau mekanisme login dikenai penguncian sementara. Durasi dan strategi pembukaan kembali ditentukan dalam konfigurasi keamanan.
- Pengguna wajib mengganti password awal/reset pada login berikutnya.
- Otorisasi diperiksa di server untuk setiap resource dan aksi.
- Validasi input dan file dilakukan di server.
- Proteksi terhadap CSRF, XSS, SQL injection, IDOR, dan serangan web umum harus diterapkan sesuai konteks arsitektur.
- Data private dan sensitif tidak boleh dapat diakses melalui URL publik tanpa otorisasi.
- Log tidak boleh menyimpan password, token, atau rahasia.
- HTTPS wajib pada deployment produksi.
- Prinsip least privilege diterapkan untuk akses infrastruktur dan database.

## 22. Backup dan Disaster Recovery

Backup dan pemulihan harus berjalan otomatis tanpa intervensi manual dalam operasional normal.

Kebutuhan:
- Backup database terjadwal otomatis.
- Backup file lampiran otomatis.
- Backup disimpan terpisah dari server utama.
- Backup dienkripsi.
- Retensi backup dikelola otomatis.
- Pemeriksaan integritas backup otomatis.
- Sistem mencatat keberhasilan dan kegagalan backup.
- Superadmin dapat melihat status backup.
- Prosedur pemulihan data didokumentasikan dan diuji secara berkala.
- Backup mencakup data dan file yang diperlukan untuk memulihkan konsistensi aplikasi.

Frekuensi, retensi, RPO, dan RTO final harus disesuaikan dengan infrastruktur dan kemampuan operasional saat deployment. Sistem tidak boleh mengklaim backup berhasil sebelum hasilnya diverifikasi.

## 23. Kebutuhan Nonfungsional

### 23.1 Performa

- Pagination dilakukan di server.
- Pencarian dan filter tidak memuat seluruh dataset ke browser.
- Gunakan thumbnail untuk daftar laporan.
- Gunakan lazy loading untuk gambar.
- Pemrosesan gambar dilakukan dengan batas sumber daya.
- Query daftar laporan harus mendukung indeks yang sesuai untuk status, waktu, kategori, lokasi, prioritas, dan relasi pengguna.
- Pekerjaan berat seperti kompresi gambar dan backup sebaiknya tidak memblokir request interaktif.
- Target performa numerik perlu ditetapkan setelah lingkungan deployment dan perkiraan beban diketahui.

### 23.2 Ketersediaan dan Reliabilitas

- Kegagalan satu proses upload tidak boleh merusak data laporan yang sudah tersimpan.
- Perubahan status dan pencatatan riwayat harus konsisten.
- Proses terjadwal seperti SLA, konfirmasi otomatis, dan backup harus dapat dipantau serta aman dari eksekusi ganda.
- Kegagalan job otomatis harus dicatat dan dapat dicoba ulang secara aman.

### 23.3 Aksesibilitas dan Kompatibilitas

- Aplikasi dapat digunakan melalui browser modern.
- Alur utama dapat digunakan pada desktop dan perangkat mobile.
- Form memiliki label, pesan validasi, dan navigasi keyboard yang layak.
- Status tidak boleh dibedakan hanya dengan warna.

### 23.4 Skalabilitas

- Struktur data dan query harus mendukung pertumbuhan laporan dan lampiran.
- File gambar disimpan terpisah dari database relasional.
- Daftar dan statistik menggunakan query terukur; agregasi berat dapat menggunakan strategi caching atau materialisasi bila diperlukan.

## 24. Entitas Data Utama

Daftar konseptual entitas untuk membantu perancangan teknis. Ini bukan ketentuan nama tabel atau skema database final.

| Entitas | Tujuan dan atribut utama |
|---|---|
| User | username, name, password hash, role, active state, password-change flag, timestamps |
| Report | reporter, title, description, location, category, visibility, status, priority, timestamps, deletion marker |
| ReportAttachment | report, storage key, MIME type, file size, dimensions, variant (original/optimized/thumbnail) |
| Location | name, active state, timestamps |
| Category | name, sensitive flag, active state, timestamps |
| ReportMessage | report, sender, message, timestamps |
| ReportStatusHistory | report, previous status, new status, actor, reason, timestamp |
| ReportObjection | report, objection type, reason, actor, timestamp, resolution |
| ReportResolution | report, evidence references, no-photo reason, submitted by, submitted at, confirmation deadline, confirmation state |
| ReportDuplicate | duplicate report, primary report, actor, timestamp |
| Notification | recipient, event, reference, read state, timestamp |
| AuditLog | actor, action, target, metadata, result, timestamp |
| ReportChangeHistory | report, field, before value, after value, actor, timestamp |
| SystemSetting | setting key, value, updated by, timestamps |
| FAQ/Guide | title, content, audience/role, publication state, timestamps |
| BackupRecord | backup type, start/end, result, integrity status, storage reference, timestamp |

Implementasi perlu menjaga referential integrity, pembatasan akses, dan konsistensi riwayat.

## 25. Aturan Bisnis Utama

1. Semua pengguna login melalui satu portal.
2. Tidak ada registrasi publik.
3. Superadmin membuat akun siswa dan admin.
4. Data minimum akun adalah username, nama, dan password.
5. Username harus unik.
6. Identitas pelapor selalu anonim bagi siswa lain.
7. Laporan sensitif otomatis Private.
8. Laporan memerlukan judul, deskripsi, lokasi, dan kategori.
9. Lampiran foto bersifat opsional, maksimal 5.
10. Siswa hanya dapat mengedit dalam 24 jam dan selama status `Menunggu`.
11. Siswa hanya dapat menghapus laporan berstatus `Selesai` atau `Ditolak`.
12. Penghapusan laporan adalah soft delete.
13. Admin dan superadmin tidak dapat menghapus laporan melalui dashboard.
14. Penolakan wajib memiliki alasan.
15. Penyelesaian wajib memiliki foto bukti atau alasan jika foto tidak memungkinkan.
16. Siswa dapat mengajukan keberatan atas penyelesaian dalam 3 × 24 jam.
17. Tanpa keberatan dalam periode tersebut, penyelesaian dikonfirmasi otomatis.
18. Keberatan penyelesaian mengembalikan status ke `Diproses`.
19. Siswa dapat mengajukan keberatan penolakan dengan alasan wajib.
20. Keberatan penolakan mengembalikan status ke `Ditinjau`.
21. Semua admin memiliki kewenangan operasional yang sama.
22. Superadmin memiliki kewenangan manajemen sistem.
23. Kategori dan lokasi yang sudah digunakan tidak dapat dihapus.
24. Prioritas default adalah `Sedang`.
25. SLA awal menggunakan jam kalender 24/7.
26. Laporan duplikat tetap disimpan dan menunjuk laporan utama.
27. Feed publik tidak menyediakan like atau komentar publik.
28. Semua aktivitas penting dan perubahan data tercatat.
29. Data laporan soft-deleted dipertahankan tanpa batas waktu selama sistem aktif.
30. Backup dan recovery berjalan otomatis.

## 26. Acceptance Criteria MVP

MVP dapat dinyatakan memenuhi kebutuhan produk jika setidaknya:

### Authentication dan akun
- [ ] Satu portal login dapat mengarahkan siswa, admin, dan superadmin ke area sesuai role.
- [ ] Registrasi publik tidak tersedia.
- [ ] Superadmin dapat membuat akun siswa dan admin.
- [ ] Username unik divalidasi.
- [ ] Superadmin dapat mereset password semua akun.
- [ ] Pengguna wajib mengganti password awal/reset.
- [ ] Akun nonaktif tidak dapat login.
- [ ] Data laporan tetap ada ketika akun dinonaktifkan.

### Pelaporan
- [ ] Siswa dapat membuat laporan dengan judul, deskripsi, lokasi, kategori, lampiran opsional, dan visibilitas.
- [ ] Kategori sensitif memaksa visibilitas Private.
- [ ] Lampiran divalidasi dan dibatasi maksimal 5 foto.
- [ ] Siswa dapat melihat laporan miliknya.
- [ ] Siswa dapat melihat laporan publik tanpa identitas pelapor.
- [ ] Siswa tidak dapat melihat laporan private milik siswa lain.
- [ ] Siswa hanya dapat mengedit laporan dalam 24 jam saat status Menunggu.
- [ ] Siswa hanya dapat menghapus laporan miliknya saat Selesai atau Ditolak.
- [ ] Penghapusan menggunakan soft delete.

### Penanganan
- [ ] Admin dapat melihat seluruh laporan termasuk private dan sensitif.
- [ ] Admin dapat melihat identitas pelapor.
- [ ] Admin dapat mengubah status dan prioritas.
- [ ] Penolakan tidak dapat dilakukan tanpa alasan.
- [ ] Penyelesaian tidak dapat dilakukan tanpa foto bukti atau alasan tanpa foto.
- [ ] Percakapan dua arah terbatas hanya dapat dilihat pihak yang berwenang.
- [ ] Siswa dapat mengajukan keberatan penyelesaian dalam 3 × 24 jam.
- [ ] Keberatan penyelesaian mengembalikan status ke Diproses.
- [ ] Tanpa keberatan, penyelesaian dikonfirmasi otomatis setelah 3 × 24 jam.
- [ ] Siswa dapat mengajukan keberatan penolakan dengan alasan.
- [ ] Keberatan penolakan mengembalikan status ke Ditinjau.
- [ ] Laporan duplikat menunjuk laporan utama dan tetap tersimpan.

### Operasional
- [ ] Admin dapat mencari, memfilter, mengurutkan, dan melakukan pagination laporan.
- [ ] Dashboard menampilkan statistik yang disepakati.
- [ ] SLA dan overdue dihitung otomatis.
- [ ] Notification Center menampilkan peristiwa yang relevan.
- [ ] Superadmin dapat mengelola kategori dan lokasi sesuai aturan penghapusan.
- [ ] Superadmin dapat mengelola System Settings.
- [ ] Superadmin dapat mengelola FAQ dan panduan.
- [ ] Superadmin dapat melihat Audit Log dan Change History lengkap.
- [ ] Backup database dan lampiran berjalan otomatis serta mencatat hasilnya.

### Keamanan dan privasi
- [ ] Password tidak disimpan dalam plaintext.
- [ ] Otorisasi diterapkan di server untuk semua resource.
- [ ] Siswa tidak dapat mengakses laporan private milik orang lain dengan menebak ID/URL.
- [ ] Identitas pelapor tidak bocor pada feed publik, API publik, atau metadata gambar.
- [ ] File private tidak dapat diakses tanpa otorisasi.
- [ ] Aktivitas penting tercatat dan tidak dapat diubah melalui dashboard.

## 27. Di Luar Cakupan MVP

Fitur berikut tidak menjadi kewajiban rilis MVP:
- Aplikasi mobile native.
- Integrasi WhatsApp.
- Integrasi email.
- AI untuk klasifikasi atau penilaian laporan.
- Peta lokasi interaktif.
- Sistem multi-sekolah.

Fitur di luar cakupan dapat dipertimbangkan untuk versi berikutnya setelah kebutuhan MVP tervalidasi.

## 28. Asumsi dan Hal yang Perlu Dipastikan Saat Implementasi

Dokumen ini menetapkan kebutuhan produk, bukan pilihan teknologi. AI agent atau tim engineering tidak boleh menganggap stack tertentu telah disetujui.

Hal yang masih perlu diputuskan pada tahap desain teknis/deployment:
- Infrastruktur hosting dan storage.
- Target kapasitas pengguna dan volume laporan.
- Target numerik performa dan availability.
- Frekuensi serta retensi backup yang sesuai kapasitas.
- RPO/RTO operasional yang dapat dijamin.
- Durasi penguncian sementara setelah 5 kali login gagal.
- Panjang maksimum judul, deskripsi, dan pesan.
- Aturan transisi status lengkap pada level implementasi.
- Kebijakan akses dan retensi untuk data sensitif sesuai kebijakan sekolah.
- Penanggung jawab operasional untuk tindak lanjut laporan Darurat.

Jika terjadi ambiguitas antara kebutuhan produk dan detail implementasi, pertahankan aturan bisnis dalam PRD ini dan dokumentasikan keputusan teknis secara terpisah. Jangan mengubah kebutuhan inti tanpa persetujuan pemilik produk.

---

**Akhir PRD SCH Care v1.0**

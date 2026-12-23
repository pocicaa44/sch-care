-- Default configuration, catalog, and guidance content aligned with PRD v1.0.
-- Safe to run once on initial setup; does NOT create any default account or password.

INSERT INTO system_settings (setting_key, value_json) VALUES
    ('app_name', '"SCH Care"'::jsonb),
    ('school_name', '"Sekolah"'::jsonb),
    ('sla_hours', '{"darurat": 24, "tinggi": 72, "sedang": 168, "rendah": 336}'::jsonb),
    ('upload_max_photos', '5'::jsonb),
    ('upload_max_file_mb', '5'::jsonb),
    ('resolution_confirm_hours', '72'::jsonb),
    ('edit_window_hours', '24'::jsonb),
    ('notifications_enabled', 'true'::jsonb),
    ('lockout_max_attempts', '5'::jsonb),
    ('lockout_duration_minutes', '15'::jsonb),
    ('backup_retention_days', '30'::jsonb)
ON CONFLICT (setting_key) DO NOTHING;

INSERT INTO categories (name, description, is_sensitive, is_active) VALUES
    ('Fasilitas Rusak', 'Kerusakan meja, kursi, pintu, jendela, listrik, AC, atau sarana sekolah lainnya.', FALSE, TRUE),
    ('Kebersihan Lingkungan', 'Masalah sampah, toilet, drainase, atau kebersihan area sekolah.', FALSE, TRUE),
    ('Keamanan Sekolah', 'Potensi bahaya fisik, pagar rusak, penerangan minim, atau akses tidak aman.', FALSE, TRUE),
    ('Bullying / Perundungan', 'Laporan perundungan, intimidasi, kekerasan, atau pelecehan. Otomatis bersifat Private.', TRUE, TRUE),
    ('Pelayanan Sekolah', 'Keluhan terkait layanan administrasi, kantin, UKS, atau operasional sekolah.', FALSE, TRUE),
    ('Keluhan Umum', 'Laporan lain yang tidak masuk dalam kategori khusus.', FALSE, TRUE)
ON CONFLICT DO NOTHING;

INSERT INTO locations (name, description, is_active) VALUES
    ('Ruang Kelas', 'Seluruh ruang kelas belajar.', TRUE),
    ('Gedung Utama', 'Koridor, tangga, lobi, dan fasilitas umum gedung utama.', TRUE),
    ('Kamar Mandi / Toilet', 'Area toilet siswa dan guru.', TRUE),
    ('Kantin', 'Area makan dan kios kantin.', TRUE),
    ('Perpustakaan', 'Ruang baca dan koleksi buku.', TRUE),
    ('Lapangan', 'Lapangan olahraga dan area upacara.', TRUE),
    ('Laboratorium', 'Lab komputer, IPA, atau praktik lainnya.', TRUE),
    ('Area Parkir', 'Area parkir sepeda dan kendaraan.', TRUE)
ON CONFLICT DO NOTHING;

INSERT INTO faq_guides (kind, audience, title, content, sort_order, is_published) VALUES
    ('guide', 'student', 'Panduan Membuat Laporan',
     'Pilih menu Buat Laporan, isi judul yang jelas, deskripsi masalah, lokasi, dan kategori yang sesuai. Anda dapat melampirkan hingga 5 foto (JPEG, PNG, atau WEBP). Pilih visibilitas Publik agar siswa lain tahu masalah sudah dilaporkan tanpa membuka identitas Anda, atau Private agar hanya Anda dan admin yang dapat melihatnya.',
     10, TRUE),
    ('guide', 'student', 'Arti Status Laporan',
     'Menunggu: laporan baru diterima dan belum ditinjau admin. Ditinjau: admin sedang memeriksa laporan atau mengevaluasi keberatan penolakan. Diproses: laporan sedang ditindaklanjuti atau dibuka kembali setelah keberatan penyelesaian. Selesai: admin menyatakan masalah sudah ditangani dan Anda punya waktu 3 x 24 jam untuk mengonfirmasi atau mengajukan keberatan. Ditolak: laporan tidak dapat ditindaklanjuti disertai alasan wajib.',
     20, TRUE),
    ('faq', 'all', 'Siapa yang bisa melihat identitas pelapor?',
     'Pada laporan Publik, siswa lain hanya melihat judul, deskripsi, kategori, lokasi, foto awal, status, prioritas, dan riwayat status publik. Nama dan username pelapor selalu disembunyikan dari siswa lain. Hanya admin dan superadmin yang dapat melihat identitas pelapor untuk kebutuhan penanganan.',
     30, TRUE),
    ('faq', 'all', 'Apa itu kategori sensitif?',
     'Kategori sensitif (seperti Bullying / Perundungan) otomatis mengatur visibilitas laporan menjadi Private. Laporan tersebut tidak pernah tampil di feed publik, dan lampiran serta percakapannya hanya dapat diakses oleh pelapor, admin, dan superadmin.',
     40, TRUE),
    ('faq', 'student', 'Bagaimana cara mengajukan keberatan?',
     'Jika laporan berstatus Selesai, Anda memiliki waktu 3 x 24 jam sejak penyelesaian dicatat untuk mengonfirmasi atau mengajukan keberatan disertai alasan; keberatan mengembalikan status menjadi Diproses. Jika laporan berstatus Ditolak, Anda dapat mengajukan keberatan dengan alasan wajib sehingga status kembali menjadi Ditinjau.',
     50, TRUE),
    ('faq', 'student', 'Kapan laporan dapat diedit atau dihapus?',
     'Laporan hanya dapat diedit oleh pelapor dalam 24 jam sejak dibuat dan selama statusnya masih Menunggu. Laporan hanya dapat dihapus oleh pelapor (soft delete) setelah berstatus Selesai atau Ditolak. Data dan riwayat tetap tersimpan untuk arsip dan statistik sekolah.',
     60, TRUE),
    ('guide', 'admin', 'Panduan Penanganan Laporan',
     'Prioritaskan laporan berstatus Darurat dan yang mendekati atau melewati tenggat SLA. Gunakan status Ditinjau saat memeriksa laporan, Diproses saat tindak lanjut berjalan, dan kirim tanggapan untuk meminta informasi tambahan. Penolakan wajib mencantumkan alasan. Penyelesaian wajib menyertakan foto bukti atau alasan jika foto tidak memungkinkan.',
     10, TRUE)
ON CONFLICT DO NOTHING;

package app.ramaunimal.mobile.data

/**
 * Data dummy untuk F2 (UI statis).
 *
 * Seluruh isi bersifat FIKTIF — judul, penulis, dan angka unduhan tidak
 * mewakili katalog nyata RAMA dan tidak diambil dari server. Angka pada
 * fixture ini bukan pengukuran; metrik nyata hanya datang dari CI/perangkat
 * (lihat docs/PERFORMANCE.md). F3+ mengganti lapisan ini dengan inti Rust.
 */

data class FixtureItem(
    val id: String,
    val title: String,
    val authors: List<String>,
    val year: Int,
    val subject: String,
    val division: String,
    val abstract: String,
    val downloads: Int,
    val openAccess: Boolean,
)

data class BrowseEntry(
    val label: String,
    val count: Int,
)

data class AuthorEntry(
    val name: String,
    val works: Int,
)

/** Kategori jelajah — mengikuti struktur temuan inspeksi F1 (By Years/Subjects/Divisions/Authors). */
enum class BrowseCategory(
    val key: String,
) {
    Years("years"),
    Subjects("subjects"),
    Divisions("divisions"),
    Authors("authors"),
}

object Fixtures {
    val items: List<FixtureItem> =
        listOf(
            FixtureItem(
                id = "101",
                title = "Pemodelan Curah Hujan Aceh Utara Menggunakan Jaringan Saraf Tiruan",
                authors = listOf("Rahmat Hidayat", "Siti Nurhaliza"),
                year = 2026,
                subject = "Statistika",
                division = "Fakultas Matematika dan Ilmu Pengetahuan Alam",
                abstract =
                    "Penelitian ini memodelkan pola curah hujan bulanan di Aceh Utara " +
                        "dengan jaringan saraf tiruan berlapis tunggal serta membandingkan " +
                        "akurasinya terhadap metode regresi linier sederhana.",
                downloads = 420,
                openAccess = true,
            ),
            FixtureItem(
                id = "102",
                title = "Sistem Rekomendasi Judul Skripsi Berbasis Kesesuaian Minat Mahasiswa",
                authors = listOf("Fauzan Ridwan", "Aisyah Putri"),
                year = 2026,
                subject = "Ilmu Komputer",
                division = "Fakultas Teknik",
                abstract =
                    "Sistem rekomendasi menyaring judul skripsi tersimpan berdasarkan " +
                        "minat mahasiswa, riwayat mata kuliah, dan ketersediaan dosen pembimbing.",
                downloads = 380,
                openAccess = true,
            ),
            FixtureItem(
                id = "103",
                title = "Analisis Keberlanjutan Usaha Mikro Kecil Menengah Pascabencana",
                authors = listOf("Nurlaila Samudra"),
                year = 2025,
                subject = "Ekonomi Pembangunan",
                division = "Fakultas Ekonomi dan Bisnis",
                abstract =
                    "Kajian kualitatif terhadap puluhan usaha mikro pascabencana " +
                        "mengidentifikasi faktor modal, jaringan pasar, dan literasi digital " +
                        "sebagai penentu keberlanjutan usaha.",
                downloads = 310,
                openAccess = true,
            ),
            FixtureItem(
                id = "104",
                title = "Pengaruh Model Pembelajaran Problem Based Terhadap Kemampuan Berpikir Kritis",
                authors = listOf("M. Ilhamsyah", "Cut Rahmawati"),
                year = 2025,
                subject = "Pendidikan",
                division = "Fakultas Keguruan dan Ilmu Pendidikan",
                abstract =
                    "Eksperimen semu dengan kelas kontrol mengukur kemampuan berpikir " +
                        "kritis siswa sekolah menengah setelah penerapan pembelajaran berbasis " +
                        "masalah selama satu semester.",
                downloads = 275,
                openAccess = false,
            ),
            FixtureItem(
                id = "105",
                title = "Deteksi Dini Penyakit Tanaman Padi Metode Pengolahan Citra",
                authors = listOf("Sri Wahyuni", "Tgk. Abdullah Karim"),
                year = 2024,
                subject = "Ilmu Komputer",
                division = "Fakultas Pertanian",
                abstract =
                    "Citra daun padi diambil dengan ponsel lalu diklasifikasi memakai " +
                        "ciri warna dan tekstur; akurasi pengujian mencapai tingkat yang " +
                        "dapat digunakan sebagai panduan petani awal.",
                downloads = 260,
                openAccess = true,
            ),
            FixtureItem(
                id = "106",
                title = "Konversi Energi Gelombang Laut untuk Penerangan Pesisir Terpencil",
                authors = listOf("Yusuf Maulana"),
                year = 2024,
                subject = "Teknik Mesin",
                division = "Fakultas Teknik",
                abstract =
                    "Rancangan bangkitan skala kecil mengubah energi gelombang menjadi " +
                        "listrik untuk lampu pesisir; mencakup analisis beban, efisiensi, " +
                        "dan biaya pemeliharaan lima tahun.",
                downloads = 240,
                openAccess = false,
            ),
            FixtureItem(
                id = "107",
                title = "Literasi Media Digital Remaja dalam Menghadapi Informasi Menyesatkan",
                authors = listOf("Halimatus Sa'diyah"),
                year = 2023,
                subject = "Ilmu Komunikasi",
                division = "Fakultas Ilmu Sosial dan Ilmu Politik",
                abstract =
                    "Survei terhadap remaja kota menilai kebiasaan memverifikasi " +
                        "informasi, sumber berita yang dipercaya, dan kepercayaan diri " +
                        "menghadapi konten menyesatkan.",
                downloads = 210,
                openAccess = true,
            ),
            FixtureItem(
                id = "108",
                title = "Tata Kelola Desa Adat dalam Pelestarian Hutan Gampong",
                authors = listOf("Ibrahim Lamuri", "Khadijah Noor"),
                year = 2023,
                subject = "Antropologi",
                division = "Fakultas Ilmu Sosial dan Ilmu Politik",
                abstract =
                    "Kajian aturan adat gampong sebagai instrumen pelestarian hutan " +
                        "lindung, mencakup sanksi tradisional, musyawarah, dan kerja sama " +
                        "dengan pihak kehutanan.",
                downloads = 195,
                openAccess = true,
            ),
            FixtureItem(
                id = "109",
                title = "Optimasi Rute Armada Distribusi Pangan Antar Kabupaten",
                authors = listOf("Dewi Anggraini", "Rizal Pratama"),
                year = 2022,
                subject = "Matematika Industri",
                division = "Fakultas Matematika dan Ilmu Pengetahuan Alam",
                abstract =
                    "Penjadwalan rute armada dengan batas waktu kirim dan kapasitas " +
                        "muat; hasil perbandingan menunjukkan penghematan waktu tempuh " +
                        "bermakna pada skenario distribusi mingguan.",
                downloads = 175,
                openAccess = false,
            ),
            FixtureItem(
                id = "110",
                title = "Persepsi Masyarakat Terhadap Layanan Kesehatan Berbasis Telemedisin",
                authors = listOf("Masita Wulandari"),
                year = 2022,
                subject = "Kesehatan Masyarakat",
                division = "Fakultas Kedokteran",
                abstract =
                    "Wawancara mendalam menilai kemudahan, kepercayaan, dan " +
                        "keterbatasan jaringan sebagai penentu penerimaan telemedisin " +
                        "di wilayah pedesaan.",
                downloads = 160,
                openAccess = true,
            ),
            FixtureItem(
                id = "111",
                title = "Konservasi Terumbu Buatan Berbasis Komunitas Nelayan",
                authors = listOf("Hasan Basri", "Nurul Fadilah"),
                year = 2021,
                subject = "Biologi Kelautan",
                division = "Fakultas Perikanan dan Kelautan",
                abstract =
                    "Program terumbu buatan dijalankan nelayan dengan pemantauan " +
                        "bulanan; ketersediaan ikan peningkat terukur pada titik pengamatan " +
                        "dibandingkan musim sebelumnya.",
                downloads = 140,
                openAccess = true,
            ),
            FixtureItem(
                id = "112",
                title = "Digitalisasi Arsip Sejarah Daerah Melalui Pemindaian dan Metadata",
                authors = listOf("Zulfikar M. Amin"),
                year = 2021,
                subject = "Ilmu Perpustakaan",
                division = "Fakultas Ilmu Pengetahuan dan Kultur",
                abstract =
                    "Alur kerja pemindaian dokumen daerah disertai skema metadata " +
                        "dan pedoman pencatatan agar arsip dapat dicari lintas koleksi.",
                downloads = 120,
                openAccess = false,
            ),
        )

    fun byId(id: String): FixtureItem? = items.firstOrNull { it.id == id }

    /** Entri jelajah per kategori — diturunkan dari [items] agar konsisten. */
    fun browseEntries(category: BrowseCategory): List<BrowseEntry> =
        when (category) {
            BrowseCategory.Years -> {
                items
                    .groupingBy { it.year }
                    .eachCount()
                    .toList()
                    .sortedByDescending { it.first }
                    .map { (year, count) -> BrowseEntry(label = year.toString(), count = count) }
            }

            BrowseCategory.Subjects -> {
                items
                    .groupingBy { it.subject }
                    .eachCount()
                    .toList()
                    .sortedBy { it.first }
                    .map { (subject, count) -> BrowseEntry(label = subject, count = count) }
            }

            BrowseCategory.Divisions -> {
                items
                    .groupingBy { it.division }
                    .eachCount()
                    .toList()
                    .sortedBy { it.first }
                    .map { (division, count) -> BrowseEntry(label = division, count = count) }
            }

            BrowseCategory.Authors -> {
                items
                    .flatMap { item -> item.authors }
                    .groupingBy { it }
                    .eachCount()
                    .toList()
                    .sortedBy { it.first }
                    .map { (author, count) -> BrowseEntry(label = author, count = count) }
            }
        }

    fun itemsFor(
        category: BrowseCategory,
        entryLabel: String,
    ): List<FixtureItem> =
        when (category) {
            BrowseCategory.Years -> items.filter { it.year.toString() == entryLabel }
            BrowseCategory.Subjects -> items.filter { it.subject == entryLabel }
            BrowseCategory.Divisions -> items.filter { it.division == entryLabel }
            BrowseCategory.Authors -> items.filter { entryLabel in it.authors }
        }

    /** Koleksi terbaru — urut tahun lalu id, untuk bagian Beranda. */
    fun latest(limit: Int = 6): List<FixtureItem> =
        items
            .sortedWith(compareByDescending<FixtureItem> { it.year }.thenBy { it.id })
            .take(limit)

    /** Terpopuler — urut unduhan (angka dummy, bukan pengukuran). */
    fun topDownloaded(limit: Int = 5): List<FixtureItem> =
        items
            .sortedWith(compareByDescending<FixtureItem> { it.downloads }.thenBy { it.id })
            .take(limit)

    /** Penulis teratas — jumlah karya turunan dari fixture. */
    fun topAuthors(limit: Int = 5): List<AuthorEntry> =
        items
            .flatMap { it.authors }
            .groupingBy { it }
            .eachCount()
            .toList()
            .sortedWith(compareByDescending<Pair<String, Int>> { it.second }.thenBy { it.first })
            .take(limit)
            .map { (name, works) -> AuthorEntry(name = name, works = works) }
}

/** Bidang pencarian — mengikuti field formulir temuan inspeksi F1 (02-search). */
enum class SearchField(
    val key: String,
) {
    All("all"),
    Title("title"),
    Author("author"),
    Abstract("abstract"),
}

/** Pencarian fixture murni — diuji sebagai unit JVM. */
fun searchFixtures(
    query: String,
    field: SearchField,
    source: List<FixtureItem> = Fixtures.items,
): List<FixtureItem> {
    val needle = query.trim()
    if (needle.isEmpty()) return emptyList()
    return source.filter { item ->
        when (field) {
            SearchField.All -> {
                item.title.contains(needle, ignoreCase = true) ||
                    item.authors.any { it.contains(needle, ignoreCase = true) } ||
                    item.abstract.contains(needle, ignoreCase = true) ||
                    item.subject.contains(needle, ignoreCase = true)
            }

            SearchField.Title -> {
                item.title.contains(needle, ignoreCase = true)
            }

            SearchField.Author -> {
                item.authors.any { it.contains(needle, ignoreCase = true) }
            }

            SearchField.Abstract -> {
                item.abstract.contains(needle, ignoreCase = true)
            }
        }
    }
}

package app.ramaunimal.core.bridge

import uniffi.rama.BrowseItem
import uniffi.rama.CategoryEntry
import uniffi.rama.HomeFeed
import uniffi.rama.ItemDetail
import uniffi.rama.LoginOutcome
import uniffi.rama.SearchPageF
import uniffi.rama.browseDivisionYears as ffiBrowseDivisionYears
import uniffi.rama.browseHome as ffiBrowseHome
import uniffi.rama.browseIndex as ffiBrowseIndex
import uniffi.rama.browseList as ffiBrowseList
import uniffi.rama.browseYear as ffiBrowseYear
import uniffi.rama.coreVersion as ffiCoreVersion
import uniffi.rama.citeBibtex as ffiCiteBibtex
import uniffi.rama.itemDetail as ffiItemDetail
import uniffi.rama.loginDashboard as ffiLoginDashboard
import uniffi.rama.searchItems as ffiSearchItems
import uniffi.rama.summarizeAbstract as ffiSummarizeAbstract

/**
 * Pintu masuk Kotlin ke inti Rust.
 *
 * Kotlin tidak boleh berisi logika domain; semua data dan aturan bisnis datang
 * dari Rust lewat binding UniFFI yang di-generate. Setiap fungsi jelajah
 * adalah panggilan jaringan sopan (D-017) dan melempar exception turunan
 * UniFFI bila gagal — pemanggil wajib menangkap (tanpa force close, D-029).
 */
object RamaCore {

    /** Versi semantik inti Rust, misalnya "0.1.0". */
    fun coreVersion(): String = ffiCoreVersion()

    /**
     * Login akun RAMA (HTTP Basic) lalu kembalikan struktur dashboard
     * baca-saja (label + href navigasi). Kredensial hanya untuk satu
     * panggilan ini dan tidak pernah disimpan; kegagalan datang sebagai
     * [LoginOutcome.reason] — `"auth" | "network" | "budget" | "internal"`
     * — bukan exception.
     */
    suspend fun loginDashboard(username: String, password: String): LoginOutcome =
        ffiLoginDashboard(username, password)

    /** Beranda nyata: karya terbaru + top unduhan + top penulis. */
    suspend fun browseHome(): HomeFeed = ffiBrowseHome()

    /**
     * Entri indeks kategori jelajah. [category] ∈
     * `"year" | "subjects" | "divisions" | "creators"`.
     */
    suspend fun browseIndex(category: String): List<CategoryEntry> =
        ffiBrowseIndex(category)

    /** Tahun-tahun pada halaman hub divisi (`/view/divisions/<slug>/`). */
    suspend fun browseDivisionYears(pageUrl: String): List<CategoryEntry> =
        ffiBrowseDivisionYears(pageUrl)

    /**
     * Daftar karya pada halaman view — otomatis jatuh ke RSS exportview
     * bila halaman melebihi batas server. [limit] maksimum 500.
     */
    suspend fun browseList(pageUrl: String, limit: UInt): List<BrowseItem> =
        ffiBrowseList(pageUrl, limit)

    /** Semua karya suatu tahun (RSS exportview, jumlah penuh). */
    suspend fun browseYear(year: String): List<BrowseItem> = ffiBrowseYear(year)

    /** Pencarian katalog; [offset] = 0u untuk halaman pertama (20/hal). */
    suspend fun searchItems(query: String, offset: UInt): SearchPageF =
        ffiSearchItems(query, offset)

    /** Detail karya dari JSON export resmi (judul/penulis/berkas unduh). */
    suspend fun itemDetail(id: String): ItemDetail = ffiItemDetail(id)

    /** Ringkasan ekstraktif lokal, deterministik, tanpa jaringan. */
    fun summarizeAbstract(text: String): String = ffiSummarizeAbstract(text)

    /** BibTeX lokal dari metadata karya yang sudah dimuat. */
    fun citeBibtex(
        id: String,
        title: String,
        authors: List<String>,
        date: String,
    ): String = ffiCiteBibtex(id, title, authors, date)
}

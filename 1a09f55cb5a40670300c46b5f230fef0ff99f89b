package app.ramaunimal.mobile.nav

/*
 * Model navigasi murni (tanpa dependensi Android) — F2.
 *
 * Satu tumpukan layar untuk seluruh aplikasi: akar tumpukan selalu salah satu
 * tab tingkat atas; layar yang didorong (pencarian, pengaturan, detail) berada
 * di atasnya. Menekan tab mengatur ulang tumpukan ke akar tab tersebut.
 *
 * Seluruh fungsi dapat diuji sebagai unit JVM biasa (lihat NavModelTest).
 */

/** Kunci layar stabil — juga format simpan untuk `rememberSaveable`. */
object ScreenKey {
    const val HOME = "home"
    const val BROWSE = "browse"
    const val LIBRARY = "library"
    const val ACCOUNT = "account"
    const val SEARCH = "search"
    const val SETTINGS = "settings"
    const val DETAIL_PREFIX = "detail:"

    /** Layar baca PDF (F5) — tanpa berkas (unduh contoh di layar). */
    const val READER = "reader"

    /** Prefiks layar baca dengan berkas hasil unduh (`reader:<path>`). */
    const val READER_PREFIX = "reader:"

    fun detail(id: String): String = DETAIL_PREFIX + id

    /** Layar baca PDF untuk berkas tertentu di perangkat. */
    fun reader(filePath: String): String = READER_PREFIX + filePath
}

/** Tab tingkat atas sesuai urutan NavigationBar. */
enum class Tab(
    val key: String,
) {
    Home(ScreenKey.HOME),
    Browse(ScreenKey.BROWSE),
    Library(ScreenKey.LIBRARY),
    Account(ScreenKey.ACCOUNT),
}

/**
 * Operasi tumpukan navigasi. Representasi tersimpan adalah string satu baris
 * berisi kunci layar yang dipisahkan koma (kunci tidak pernah memuat koma).
 */
object NavModel {
    private const val SEPARATOR = ","

    /** Tumpukan bawaan: tab Beranda. */
    fun initial(): List<String> = listOf(ScreenKey.HOME)

    fun encode(stack: List<String>): String = stack.joinToString(SEPARATOR)

    fun decode(encoded: String): List<String> {
        if (encoded.isEmpty()) return initial()
        val stack = encoded.split(SEPARATOR).filter { it.isNotEmpty() }
        return stack.ifEmpty { initial() }
    }

    /** Tab yang aktif — selalu elemen pertama tumpukan. */
    fun tabOf(stack: List<String>): Tab = Tab.entries.firstOrNull { it.key == stack.firstOrNull() } ?: Tab.Home

    /** Pindah tab: tumpukan diatur ulang ke akar tab tersebut. */
    fun selectTab(
        stack: List<String>,
        tab: Tab,
    ): List<String> = if (stack.size == 1 && stack.first() == tab.key) stack else listOf(tab.key)

    /** Dorong layar baru; kunci yang sudah berada di puncak diabaikan. */
    fun push(
        stack: List<String>,
        key: String,
    ): List<String> = if (stack.lastOrNull() == key) stack else stack + key

    /** Kembali satu langkah; akar tab tidak dapat dibuang. */
    fun pop(stack: List<String>): List<String> = if (stack.size > 1) stack.dropLast(1) else stack

    fun canPop(stack: List<String>): Boolean = stack.size > 1
}

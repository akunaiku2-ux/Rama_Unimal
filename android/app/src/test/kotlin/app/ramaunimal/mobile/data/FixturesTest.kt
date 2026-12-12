package app.ramaunimal.mobile.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Uji fixture & pencarian statis F2 — seluruh data dummy, tanpa jaringan. */
class FixturesTest {

    @Test
    fun idsAreUniqueAndNonBlank() {
        val ids = Fixtures.items.map { it.id }
        assertEquals(ids.toSet().size, ids.size)
        assertTrue(ids.all { it.isNotBlank() })
    }

    @Test
    fun itemsCarryRequiredFields() {
        assertTrue(Fixtures.items.all { it.title.isNotBlank() })
        assertTrue(Fixtures.items.all { it.authors.isNotEmpty() })
        assertTrue(Fixtures.items.all { it.subject.isNotBlank() })
        assertTrue(Fixtures.items.all { it.division.isNotBlank() })
        assertTrue(Fixtures.items.all { it.year in 2000..2100 })
        assertTrue(Fixtures.items.all { it.downloads >= 0 })
    }

    @Test
    fun byIdFindsEveryFixtureAndMissesUnknown() {
        Fixtures.items.forEach { assertNotNull(Fixtures.byId(it.id)) }
        assertEquals(null, Fixtures.byId("tidak-ada"))
    }

    @Test
    fun browseEntriesAreDerivedConsistently() {
        val yearEntries = Fixtures.browseEntries(BrowseCategory.Years)
        assertEquals(Fixtures.items.map { it.year }.distinct().size, yearEntries.size)
        val total = yearEntries.sumOf { it.count }
        assertEquals(Fixtures.items.size, total)
        // Urutan tahun menurun.
        val years = yearEntries.map { it.label.toInt() }
        assertEquals(years.sortedDescending(), years)
    }

    @Test
    fun itemsForMatchesEveryEntry() {
        BrowseCategory.entries.forEach { category ->
            Fixtures.browseEntries(category).forEach { entry ->
                val matched = Fixtures.itemsFor(category, entry.label)
                assertEquals(
                    "entry ${entry.label} pada $category",
                    entry.count,
                    matched.size,
                )
            }
        }
    }

    @Test
    fun topListsRespectLimits() {
        assertTrue(Fixtures.latest().size <= 6)
        assertTrue(Fixtures.topDownloaded().size <= 5)
        assertTrue(Fixtures.topAuthors().size <= 5)
        assertTrue(Fixtures.topDownloaded().isSortedByDescendingDownloads())
    }

    @Test
    fun searchEmptyQueryReturnsNothing() {
        assertTrue(searchFixtures("", SearchField.All).isEmpty())
        assertTrue(searchFixtures("   ", SearchField.Title).isEmpty())
    }

    @Test
    fun searchTitleFieldMatchesOnlyTitle() {
        val results = searchFixtures("Pemodelan", SearchField.Title)
        assertTrue(results.isNotEmpty())
        assertTrue(results.all { it.title.contains("Pemodelan", ignoreCase = true) })

        // Kata yang hanya ada di abstrak (bukan judul mana pun) tidak boleh
        // kena pada penyaring Judul: "regresi" hanya muncul di abstrak 101.
        val abstractOnly = searchFixtures("regresi", SearchField.Title)
        assertTrue(abstractOnly.isEmpty())
        assertTrue(
            Fixtures.items.none { it.title.contains("regresi", ignoreCase = true) },
        )
    }

    @Test
    fun searchAuthorFieldMatchesAuthorNames() {
        val results = searchFixtures("Aisyah", SearchField.Author)
        assertTrue(results.isNotEmpty())
        assertTrue(results.all { item -> item.authors.any { it.contains("Aisyah") } })
    }

    @Test
    fun searchAllCoversSubjectToo() {
        val results = searchFixtures("Ilmu Komputer", SearchField.All)
        assertEquals(2, results.size)
    }

    private fun List<FixtureItem>.isSortedByDescendingDownloads(): Boolean =
        zipWithNext().all { (a, b) -> a.downloads >= b.downloads }
}

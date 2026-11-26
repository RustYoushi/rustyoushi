package org.rustyoushi.extension

import eu.kanade.tachiyomi.source.Source
import eu.kanade.tachiyomi.source.SourceFactory
import eu.kanade.tachiyomi.source.model.FilterList
import eu.kanade.tachiyomi.source.model.MangasPage
import eu.kanade.tachiyomi.source.model.Page
import eu.kanade.tachiyomi.source.model.SChapter
import eu.kanade.tachiyomi.source.model.SManga
import eu.kanade.tachiyomi.source.model.SMangaUpdate
import eu.kanade.tachiyomi.source.online.HttpSource
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okhttp3.Request
import org.json.JSONArray
import org.json.JSONObject
import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneOffset

class RustyoushiFactory : SourceFactory {
    override fun createSources(): List<Source> = buildList {
        val dexLanguages = "all af sq ar az eu bn bg my ca zh-Hans zh-Hant cv hr cs da nl en eo et fil fi fr ka de el he hi hu id it ja jv ko la ms mn ne no fa pl pt-BR pt ro ru sr sk es-419 es sv ta te th tr uk ur vi"
        dexLanguages.split(' ').forEach {
            add(RustSource("mangadex", "MangaDex", "https://mangadex.org", it))
        }
        add(RustSource("mangakakalot", "Mangakakalot", "https://www.mangagoku.com"))
        add(RustSource("manganato", "Manganato", "https://www.manganato.gg"))
        add(RustSource("mangak", "MangaK", "https://mangak.io"))
        listOf("en", "es", "es-419", "fr", "ja", "pt", "pt-BR").forEach {
            add(RustSource("mangafire", "MangaFire", "https://mangafire.to", it))
        }
    }
}

private class RustSource(
    private val key: String,
    sourceName: String,
    override val baseUrl: String,
    override val lang: String = "en",
) : HttpSource() {
    override val name = "$sourceName (rustyoushi)"
    override val supportsLatest = true

    override fun getFilterList() = FilterList()

    private suspend fun fetch(action: String, vararg args: Pair<String, Any>): String =
        withContext(Dispatchers.IO) {
            val request = JSONObject().put("source", key).put("language", lang).put("action", action)
            args.forEach { (name, value) -> request.put(name, value) }
            NativeReader.execute(request.toString())
        }

    override suspend fun getPopularManga(page: Int) = catalog("popular", "page" to page)

    override suspend fun getLatestUpdates(page: Int) = catalog("latest", "page" to page)

    override suspend fun getSearchManga(page: Int, query: String, filters: FilterList) =
        catalog("search", "page" to page, "query" to query)

    private suspend fun catalog(action: String, vararg args: Pair<String, Any>): MangasPage {
        val result = JSONObject(fetch(action, *args))
        val items = result.getJSONArray("items")
        return MangasPage(List(items.length()) { items.getJSONObject(it).manga(false) }, result.getBoolean("has_next"))
    }

    override suspend fun getMangaUpdate(
        manga: SManga,
        chapters: List<SChapter>,
        fetchDetails: Boolean,
        fetchChapters: Boolean,
    ): SMangaUpdate {
        val details = if (fetchDetails) JSONObject(fetch("details", "id" to manga.url)).manga(true) else manga
        val updated = if (fetchChapters) {
            val items = JSONArray(fetch("chapters", "id" to details.url))
            List(items.length()) { index ->
                val item = items.getJSONObject(index)
                SChapter.create().apply {
                    url = item.getString("id")
                    name = item.getString("title")
                    chapter_number = item.optDouble("number", -1.0).toFloat()
                    scanlator = item.text("group")
                    date_upload = item.text("updated_at")?.let(::date) ?: 0L
                }
            }
        } else {
            chapters
        }
        return SMangaUpdate(details, updated)
    }

    override suspend fun getPageList(chapter: SChapter): List<Page> {
        val pages = JSONArray(fetch("pages", "id" to chapter.url))
        return List(pages.length()) { index -> Page(index, getChapterUrl(chapter), pages.getString(index)) }
    }

    override fun getMangaUrl(manga: SManga): String = when (key) {
        "mangadex", "mangafire" -> "$baseUrl/title/${manga.url}"
        "mangak" -> baseUrl + manga.url.substringBefore('#')
        else -> "$baseUrl/manga/${manga.url}"
    }

    override fun getChapterUrl(chapter: SChapter): String = when (key) {
        "mangadex" -> "$baseUrl/chapter/${chapter.url}"
        "mangafire" -> "$baseUrl/title/${chapter.url.substringBefore('/')}"
        "mangak" -> baseUrl + chapter.url
        else -> "$baseUrl/manga/${chapter.url}"
    }

    override fun imageRequest(page: Page): Request = super.imageRequest(page).newBuilder()
        .header("Referer", page.url)
        .build()
}

private fun JSONObject.manga(isInitialized: Boolean) = SManga.create().apply {
    url = getString("id")
    title = getString("title")
    thumbnail_url = text("cover")
    description = text("description")
    author = names("authors")
    artist = names("artists")
    genre = names("genres")
    status = when (text("status")?.lowercase()) {
        "ongoing", "releasing" -> SManga.ONGOING
        "completed", "finished" -> SManga.COMPLETED
        "hiatus", "on_hiatus" -> SManga.ON_HIATUS
        "cancelled", "discontinued" -> SManga.CANCELLED
        else -> SManga.UNKNOWN
    }
    initialized = isInitialized
}

private fun JSONObject.text(key: String): String? = if (isNull(key)) null else getString(key)

private fun JSONObject.names(key: String): String? = getJSONArray(key).let { values ->
    List(values.length(), values::getString).joinToString().ifEmpty { null }
}

private fun date(value: String): Long = runCatching {
    Instant.parse(value).toEpochMilli()
}.getOrElse {
    runCatching { LocalDateTime.parse(value.replace(' ', 'T')).toInstant(ZoneOffset.UTC).toEpochMilli() }
        .getOrDefault(0L)
}

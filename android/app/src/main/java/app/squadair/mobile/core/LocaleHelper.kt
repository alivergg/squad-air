package app.squadair.mobile.core

import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.os.LocaleList
import androidx.core.os.ConfigurationCompat
import java.util.Locale

data class LocaleChoice(
    val tag: String?,
    val nativeName: String,
)

object LocaleHelper {

    private const val PREFS_NAME = "squadair_locale_prefs"
    private const val KEY_APP_LANGUAGE = "app_language"

    val SUPPORTED_LOCALES: List<LocaleChoice> = listOf(
        LocaleChoice(tag = "en", nativeName = "English"),
        LocaleChoice(tag = "ru", nativeName = "Русский"),
        LocaleChoice(tag = "uk", nativeName = "Українська"),
        LocaleChoice(tag = "tr", nativeName = "Türkçe"),
        LocaleChoice(tag = "pt-BR", nativeName = "Português (BR)"),
        LocaleChoice(tag = "ko", nativeName = "한국어"),
        LocaleChoice(tag = "es-419", nativeName = "Español (LATAM)"),
        LocaleChoice(tag = "zh-CN", nativeName = "简体中文"),
        LocaleChoice(tag = "pl", nativeName = "Polski"),
        LocaleChoice(tag = "kk", nativeName = "Қазақша"),
    )

    fun getLocaleChoices(systemDefaultLabel: String): List<LocaleChoice> {
        return listOf(LocaleChoice(tag = null, nativeName = systemDefaultLabel)) + SUPPORTED_LOCALES
    }

    fun getSavedLanguageTag(context: Context): String? {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val raw = prefs.getString(KEY_APP_LANGUAGE, null)?.trim()
        return raw?.takeIf { it.isNotEmpty() }
    }

    fun setLanguage(context: Context, tag: String?) {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val normalized = tag?.trim()?.takeIf { it.isNotEmpty() }
        prefs.edit().apply {
            if (normalized == null) {
                remove(KEY_APP_LANGUAGE)
            } else {
                putString(KEY_APP_LANGUAGE, normalized)
            }
        }.commit()
    }

    fun resolveLocale(tag: String): Locale {
        return when (tag.trim()) {
            "pt-BR", "pt" -> Locale("pt", "BR")
            "zh-CN", "zh" -> Locale.SIMPLIFIED_CHINESE
            "es-419" -> Locale.forLanguageTag("es-419")
            else -> Locale.forLanguageTag(tag.trim())
        }
    }

    fun detectSystemTag(context: Context): String {
        val systemLocale = ConfigurationCompat.getLocales(context.resources.configuration)[0]
            ?: Locale.getDefault()
        val lang = systemLocale.language.lowercase(Locale.ROOT)
        if (lang.isEmpty()) return "en"

        val exactTag = systemLocale.toLanguageTag()
        SUPPORTED_LOCALES.firstOrNull { choice ->
            choice.tag?.equals(exactTag, ignoreCase = true) == true
        }?.tag?.let { return it }

        return SUPPORTED_LOCALES.firstOrNull { choice ->
            val candidate = choice.tag ?: return@firstOrNull false
            val candidateLang = candidate.substringBefore('-').lowercase(Locale.ROOT)
            candidateLang == lang
        }?.tag ?: "en"
    }

    fun getDisplayNameForTag(context: Context, tag: String?): String {
        if (tag.isNullOrBlank()) {
            val detected = detectSystemTag(context)
            return SUPPORTED_LOCALES.firstOrNull { it.tag == detected }?.nativeName ?: "English"
        }
        return SUPPORTED_LOCALES.firstOrNull { it.tag.equals(tag, ignoreCase = true) }?.nativeName
            ?: resolveLocale(tag).getDisplayName(resolveLocale(tag))
    }

    fun wrapContext(base: Context): Context {
        val savedTag = getSavedLanguageTag(base)
        if (savedTag.isNullOrBlank()) {
            return base
        }

        val locale = resolveLocale(savedTag)
        Locale.setDefault(locale)

        val config = Configuration(base.resources.configuration)
        config.setLocale(locale)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            val localeList = LocaleList(locale)
            LocaleList.setDefault(localeList)
            config.setLocales(localeList)
        }
        return base.createConfigurationContext(config)
    }
}

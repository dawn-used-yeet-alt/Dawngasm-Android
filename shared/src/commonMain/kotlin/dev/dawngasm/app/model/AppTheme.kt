package dev.dawngasm.app.model

enum class AppTheme(
    val id: String,
    val label: String,
    val description: String,
) {
    PINK(
        id = "pink",
        label = "Classic Pink",
        description = "Material 3 pink palette following system light and dark mode.",
    ),
    SAIKOU(
        id = "saikou",
        label = "Saikou",
        description = "Charcoal & hot pink with frosted topbars and highlighted tags.",
    );

    companion object {
        val DEFAULT: AppTheme = PINK

        fun fromId(id: String?): AppTheme =
            entries.firstOrNull { it.id == id } ?: DEFAULT
    }
}

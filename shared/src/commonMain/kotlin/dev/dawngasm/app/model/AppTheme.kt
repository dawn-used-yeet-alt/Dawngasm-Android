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
    MIDNIGHT_ROSE(
        id = "midnight_rose",
        label = "Midnight Rose",
        description = "Blue-black & hotpink with frosted topbars and highlighted tags.",
    );

    companion object {
        val DEFAULT: AppTheme = PINK

        fun fromId(id: String?): AppTheme =
            entries.firstOrNull { it.id == id } ?: DEFAULT
    }
}

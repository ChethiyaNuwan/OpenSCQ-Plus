package com.oppzippy.openscq30.ui.deviceselection

private const val BRAND = "soundcore "

/**
 * Guesses the model of a Bluetooth device from the name it reports, such as "soundcore Boom 2 Plus".
 *
 * @param modelNames display names by model, where one name may list several variants separated by "/"
 * @return the model, or null if the name matches none
 */
fun detectModel(bluetoothName: String, modelNames: Map<String, String>): String? {
    val name = bluetoothName.lowercase()
    val start = name.indexOf(BRAND)
    if (start == -1) return null
    val product = name.substring(start + BRAND.length).trim()

    return modelNames.entries
        .flatMap { (model, displayName) ->
            displayName.lowercase().removePrefix(BRAND).split("/").map { Pair(model, it.trim()) }
        }
        .filter { (_, variant) -> product.startsWithWords(variant) }
        // "Liberty 4 NC" must win over "Liberty 4"
        .maxByOrNull { (_, variant) -> variant.length }
        ?.first
}

private fun String.startsWithWords(words: String): Boolean {
    if (words.isEmpty() || !startsWith(words)) return false
    val next = getOrNull(words.length) ?: return true
    return !next.isLetterOrDigit() && next != '+'
}

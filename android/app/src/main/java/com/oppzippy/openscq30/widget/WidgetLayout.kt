package com.oppzippy.openscq30.widget

/** What the quick controls widget shows, depending on how large it has been made */
enum class WidgetLayout {
    /** Only the device and its battery */
    Tiny,

    /** The device and a row of buttons beside it */
    Row,

    /** Name and battery above a row of buttons */
    Medium,

    /** Name and battery above playback buttons and toggles */
    Full,

    /** The battery gauge on the left, with the name and buttons on the right */
    Wide,

    /** A large battery gauge, with buttons below if there is width for them */
    Large,
}

/** Sizes are in dp */
fun widgetLayout(width: Float, height: Float): WidgetLayout = when {
    width < 180f && height < 200f -> WidgetLayout.Tiny
    height < 110f -> WidgetLayout.Row
    width >= 300f && height >= 140f && height < width -> WidgetLayout.Wide
    height >= 270f || width < 180f -> WidgetLayout.Large
    height < 190f -> WidgetLayout.Medium
    else -> WidgetLayout.Full
}

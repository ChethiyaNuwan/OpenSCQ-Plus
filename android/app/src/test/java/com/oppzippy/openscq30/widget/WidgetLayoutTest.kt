package com.oppzippy.openscq30.widget

import org.junit.Assert.assertEquals
import org.junit.Test

class WidgetLayoutTest {
    @Test
    fun layoutGrowsWithTheWidget() {
        assertEquals(WidgetLayout.Tiny, widgetLayout(70f, 70f))
        assertEquals(WidgetLayout.Tiny, widgetLayout(150f, 110f))
        assertEquals(WidgetLayout.Row, widgetLayout(360f, 90f))
        assertEquals(WidgetLayout.Medium, widgetLayout(250f, 160f))
        assertEquals(WidgetLayout.Full, widgetLayout(250f, 230f))
        assertEquals(WidgetLayout.Wide, widgetLayout(360f, 160f))
        assertEquals(WidgetLayout.Wide, widgetLayout(360f, 340f))
        assertEquals(WidgetLayout.Large, widgetLayout(360f, 420f))
        assertEquals(WidgetLayout.Large, widgetLayout(160f, 260f))
    }
}

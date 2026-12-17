package com.oppzippy.openscq30.ui.utils

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally

/** Going back slides the page out to the side, and the one before it slides in next to it */
fun backEnterTransition(): EnterTransition = slideInHorizontally { width -> -width }

fun backExitTransition(): ExitTransition = slideOutHorizontally { width -> width }

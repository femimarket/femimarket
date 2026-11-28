package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.geometry.Offset
import platform.UIKit.UIAccessibilityIsReduceMotionEnabled

@Composable actual fun reduceMotion(): Boolean = UIAccessibilityIsReduceMotionEnabled()

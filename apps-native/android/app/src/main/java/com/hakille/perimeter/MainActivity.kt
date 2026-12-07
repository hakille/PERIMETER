package com.hakille.perimeter

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.hakille.perimeter.ui.theme.PerimeterTheme

/**
 * Point d'entrée Android.
 * Cible : minSdk 26, targetSdk 35. Aucune permission en v0.1.
 */
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            PerimeterTheme {
                PerimeterApp()
            }
        }
    }
}

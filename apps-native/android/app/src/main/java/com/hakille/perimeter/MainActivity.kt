package com.hakille.perimeter

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.hakille.perimeter.ui.theme.PerimeterTheme

/**
 * Point d'entrée Android (v0.6.0).
 * Cible : minSdk 26, targetSdk 35. Caméra simulée ; permissions BLE
 * déclarées dans AndroidManifest.xml (demandées à l'exécution sur Android 12+).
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

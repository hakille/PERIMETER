package com.hakille.perimeter

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.hakille.perimeter.ui.theme.PerimeterTheme

/**
 * Point d'entrée Android.
 * Cible : minSdk 26, targetSdk 35. Caméra simulée ; émission BLE branchée
 * sur le ViewModel, permissions demandées à l'activation (Android 12+).
 * Jamais testé sur téléphone physique (voir pilot-paris/BLE-TEST-PROTOCOL.md).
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

package com.hakille.perimeter

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.lifecycle.viewmodel.compose.viewModel

/**
 * Écran principal Android — même structure que DESIGN.md §6 et que
 * l'écran iOS : état, grand bouton, 4 drapeaux, médecin, caméra
 * simulée, reçu, signal JSON repliable. Material 3 avec langage
 * visuel PERIMETER v0.6 (Obsidian Optical Precision, cibles ≥ 48 dp).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PerimeterApp(viewModel: PerimeterViewModel = viewModel()) {
    var signalExpanded by rememberSaveable { mutableStateOf(false) }

    // Permissions runtime Android 12+ : demandées au moment d'activer,
    // jamais au lancement. Refuser SCAN/CONNECT n'empêche pas d'émettre.
    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions()
    ) { granted -> viewModel.onPermissionResult(granted) }

    fun onMainButton() {
        val needsPermission =
            viewModel.bleState == PerimeterBleManager.State.PermissionMissing
        if (viewModel.isActive && !needsPermission) {
            viewModel.applyActive(false)
        } else {
            val missing = viewModel.missingRuntimePermissions()
            if (missing.isEmpty()) viewModel.applyActive(true)
            else permissionLauncher.launch(missing)
        }
    }

    Scaffold(
        topBar = { TopAppBar(title = { Text("PERIMETER") }) }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .padding(horizontal = 16.dp)
                .verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            // 1. État.
            StatusCard(
                active = viewModel.isAdvertising,
                text = viewModel.statusText,
                problem = viewModel.bleProblemText
            )

            // 1 bis. État radio réel + mode scène.
            BleStatusCard(viewModel)

            // 2. Grand bouton — seule action principale (56 dp).
            Button(
                onClick = { onMainButton() },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(56.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = if (viewModel.isActive)
                        MaterialTheme.colorScheme.error
                    else
                        MaterialTheme.colorScheme.primary
                )
            ) {
                Text(
                    when {
                        viewModel.bleState == PerimeterBleManager.State.PermissionMissing ->
                            "Autoriser et émettre"
                        viewModel.isActive -> "Désactiver PERIMETER"
                        else -> "Activer PERIMETER"
                    },
                    fontWeight = FontWeight.Bold
                )
            }

            // 3. Les 4 drapeaux.
            FlagRow(
                title = "Ne pas enregistrer mon visage",
                subtitle = "no-face — flouter en direct",
                checked = viewModel.noFace,
                onCheckedChange = { viewModel.setFlag("no-face", it) }
            )
            FlagRow(
                title = "Ne pas utiliser ma voix",
                subtitle = "no-voice",
                checked = viewModel.noVoice,
                onCheckedChange = { viewModel.setFlag("no-voice", it) }
            )
            FlagRow(
                title = "Ne pas m'identifier",
                subtitle = "no-identify — pas de reconnaissance faciale",
                checked = viewModel.noIdentify,
                onCheckedChange = { viewModel.setFlag("no-identify", it) }
            )
            FlagRow(
                title = "Ne rien retenir de moi",
                subtitle = "no-retain — rien stocké",
                checked = viewModel.noRetain,
                onCheckedChange = { viewModel.setFlag("no-retain", it) }
            )

            // 4. Exception médecin, 1 h — état actif visuel et accessible distinct.
            OutlinedButton(
                onClick = { viewModel.toggleDoctor() },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp)
                    .semantics {
                        stateDescription = if (viewModel.doctorAllowed) "Autorisé pour 1 heure" else "Inactif"
                    },
                colors = if (viewModel.doctorAllowed) {
                    ButtonDefaults.outlinedButtonColors(
                        containerColor = MaterialTheme.colorScheme.primary.copy(alpha = 0.16f),
                        contentColor = MaterialTheme.colorScheme.primary
                    )
                } else {
                    ButtonDefaults.outlinedButtonColors()
                },
                border = BorderStroke(
                    width = if (viewModel.doctorAllowed) 1.5.dp else 1.dp,
                    color = if (viewModel.doctorAllowed)
                        MaterialTheme.colorScheme.primary
                    else
                        MaterialTheme.colorScheme.outline
                )
            ) {
                Text(
                    if (viewModel.doctorAllowed)
                        "Médecin autorisé (1 h) — appuyer pour révoquer"
                    else
                        "Autoriser le médecin (1 h)",
                    fontWeight = if (viewModel.doctorAllowed) FontWeight.Bold else FontWeight.Medium
                )
            }

            // 5. Vue caméra simulée.
            CameraSimCard(
                isActive = viewModel.isActive,
                noFace = viewModel.noFace,
                sceneProtected = viewModel.sceneProtected
            )

            // 6. Reçu local.
            ReceiptCard(receipt = viewModel.receipt)

            // 7. Signal JSON (repliable et monospace).
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(MaterialTheme.colorScheme.surfaceVariant)
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { signalExpanded = !signalExpanded }
                        .padding(14.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    Text(
                        "Signal JSON envoyé (PERIMETER-1)",
                        style = MaterialTheme.typography.titleSmall,
                        fontWeight = FontWeight.SemiBold
                    )
                    Text(
                        if (signalExpanded) "Masquer" else "Afficher",
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.primary
                    )
                }
                if (signalExpanded) {
                    Text(
                        text = viewModel.signalJson,
                        style = MaterialTheme.typography.bodySmall.copy(
                            fontFamily = FontFamily.Monospace
                        ),
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(start = 14.dp, end = 14.dp, bottom = 14.dp)
                    )
                }
            }

            Spacer(modifier = Modifier.height(16.dp))
        }
    }
}

@Composable
private fun StatusCard(active: Boolean, text: String, problem: String?) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(16.dp)
    ) {
        Text(text, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
        Text(
            problem ?: if (active)
                "Ton téléphone émet le signal PERIMETER : les capteurs proches qui le respectent te floutent."
            else
                "Aucune protection active : les caméras enregistrent.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

/**
 * Une rangée de drapeau : titre français, sous-titre code, Switch natif.
 * Utilise `Modifier.toggleable(role = Role.Switch)` sur la rangée entière
 * avec `Switch(onCheckedChange = null)` pour éviter toute double annonce
 * TalkBack et garantir une cible tactile pleine largeur ≥ 48 dp.
 */
@Composable
private fun FlagRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .toggleable(
                value = checked,
                role = Role.Switch,
                onValueChange = onCheckedChange
            )
            .padding(14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
            Text(title, style = MaterialTheme.typography.bodyLarge)
            Text(
                subtitle,
                style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        Switch(checked = checked, onCheckedChange = null)
    }
}

/**
 * État radio réel : émission confirmée ou raison de l'absence d'émission,
 * identifiant éphémère courant (pour le comparer au scan nRF Connect
 * pendant le test pilote), et présence détectée en mode scène.
 */
@Composable
private fun BleStatusCard(viewModel: PerimeterViewModel) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Text("Signal Bluetooth", style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
        Text(
            when {
                viewModel.isAdvertising ->
                    "Émission en cours (annonce de 31 octets, portée quelques mètres)" +
                        if (viewModel.keepAliveRunning) ", maintien en arrière-plan actif."
                        else ", sans maintien en arrière-plan."
                viewModel.isActive -> "Activé, mais rien n'est émis pour l'instant."
                else -> "Rien n'est émis."
            },
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        if (viewModel.isActive) {
            Text(
                "ID éphémère : ${viewModel.ephemeralId.toString(16).padStart(8, '0')} " +
                    "(tourne toutes les 15 min)",
                style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                color = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
        Text(
            if (viewModel.sceneProtected)
                "Mode scène : un signal PERIMETER « no-face » est présent à proximité — protection par présence active."
            else
                "Mode scène : aucun signal PERIMETER détecté à proximité.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Text(
            "Activer demande la permission « Appareils à proximité » : elle sert " +
                "uniquement à émettre ton signal et à détecter ceux des autres. " +
                "Aucune position n'est lue, rien ne quitte le téléphone.",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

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
import androidx.compose.ui.graphics.Color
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
            // 1. État d'émission (une demande, jamais une garantie).
            StatusCard(
                active = viewModel.isAdvertising,
                text = viewModel.statusText,
                problem = viewModel.bleProblemText
            )

            // 1 bis. Indicateur d'honneur (transparence) : si un signal
            // est détecté à proximité, l'app déclare qu'elle flouterait
            // la scène et pour quel drapeau. Toujours visible.
            HonourIndicatorCard(viewModel)

            // 1 ter. État radio réel.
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

            // 3. Les 4 drapeaux, gradués : l'effet est sur la scène
            // entière (la caméra ne sait pas qui émet), du réversible
            // (no-face) au plus fort (no-retain).
            FlagRow(
                title = "Flouter tous les visages de la scène",
                subtitle = "no-face — en direct, réversible",
                checked = viewModel.noFace,
                onCheckedChange = { viewModel.setFlag("no-face", it) }
            )
            FlagRow(
                title = "Ne pas utiliser les voix de la scène",
                subtitle = "no-voice",
                checked = viewModel.noVoice,
                onCheckedChange = { viewModel.setFlag("no-voice", it) }
            )
            FlagRow(
                title = "N'identifier personne",
                subtitle = "no-identify — absolu, pas de reconnaissance faciale",
                checked = viewModel.noIdentify,
                onCheckedChange = { viewModel.setFlag("no-identify", it) }
            )
            FlagRow(
                title = "Ne rien stocker",
                subtitle = "no-retain — le plus fort : peut empêcher une preuve",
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

            // 6. Reçu local (simulé).
            ReceiptCard(receipt = viewModel.receipt)

            // 6 bis. Ce que ça fait, honnêtement (mode scène + abus assumé).
            DoctrineInfoCard()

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
                "Ton téléphone émet le signal PERIMETER : les capteurs proches " +
                    "qui choisissent de l'honorer floutent la scène — tous les " +
                    "visages, pas seulement le tien. C'est une demande, pas une garantie."
            else
                "Aucun signal émis : les caméras enregistrent normalement.",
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
            "Écoute mode scène : " + when {
                viewModel.sceneFlagsFresh != null ->
                    "signal détecté à proximité (voir l'indicateur d'honneur ci-dessus)."
                !viewModel.isActive ->
                    "inactive — active PERIMETER pour détecter les signaux proches."
                !viewModel.hasScanPermission ->
                    "impossible — permission de scan refusée, aucune détection."
                viewModel.isScanning -> "en cours, aucun signal détecté à proximité."
                else -> "non démarrée pour l'instant."
            },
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

/**
 * Indicateur d'honneur (transparence, doctrine anti-abus §3.4) : quand
 * un signal PERIMETER est détecté à proximité, l'app déclare sobrement
 * qu'elle flouterait la scène et pourquoi — drapeau par drapeau, sans
 * savoir qui émet. Sans signal, elle dit aussi pourquoi (écoute
 * inactive, permission refusée, ou rien détecté). Honnête : la
 * détection entre deux appareils n'est pas encore testée, et c'est dit
 * dans la carte, pas caché.
 */
@Composable
private fun HonourIndicatorCard(viewModel: PerimeterViewModel) {
    val freshFlags = viewModel.sceneFlagsFresh
    val sceneBlurred = viewModel.sceneProtected
    val emerald = Color(0xFF10B981)
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(
                if (freshFlags != null) emerald.copy(alpha = 0.14f)
                else MaterialTheme.colorScheme.surfaceVariant
            )
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Text(
            when {
                sceneBlurred -> "● Honneur PERIMETER — scène floutée"
                freshFlags != null -> "● Signal PERIMETER détecté à proximité"
                else -> "○ Aucun honneur en cours"
            },
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.Bold,
            color = if (freshFlags != null) emerald else Color.Unspecified
        )
        Text(
            when {
                sceneBlurred ->
                    "Un signal « no-face » est présent à proximité : cette app " +
                        "flouterait tous les visages de la scène. Elle ne sait pas " +
                        "qui émet — c'est pour ça que toute la scène est floutée, " +
                        "pas une seule personne."
                freshFlags != null && freshFlags == 0 ->
                    "Un signal PERIMETER sans aucun drapeau est présent : rien " +
                        "n'est demandé, cette app ne flouterait rien."
                freshFlags != null ->
                    "Un signal est présent, mais sans « no-face » : cette app ne " +
                        "flouterait pas la scène. Elle honorerait seulement :"
                !viewModel.isActive ->
                    "Écoute inactive : active PERIMETER pour détecter les signaux " +
                        "proches. Cette app ne floute rien pour l'instant."
                !viewModel.hasScanPermission ->
                    "Écoute impossible : permission de scan refusée, cette app ne " +
                        "peut détecter aucun signal proche."
                viewModel.isScanning ->
                    "Écoute en cours : aucun signal PERIMETER détecté à proximité, " +
                        "cette app ne flouterait rien."
                else ->
                    "Écoute non démarrée pour l'instant : cette app ne floute rien."
            },
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        if (freshFlags != null && freshFlags != 0) {
            viewModel.sceneHonourEffects.forEach { effect ->
                Text(
                    "• $effect",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
        Text(
            "Honnête : branché sur le scan réel, mais la détection entre deux " +
                "appareils n'est pas encore testée.",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

/**
 * Ce que ça fait, honnêtement : mode scène, graduation par drapeau et
 * abus assumé en une phrase sobre (doctrine anti-abus du 2026-12-14).
 * Aucun texte ici ne promet une protection par personne.
 */
@Composable
private fun DoctrineInfoCard() {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Text(
            "Ce que ça fait, honnêtement",
            style = MaterialTheme.typography.titleSmall,
            fontWeight = FontWeight.SemiBold
        )
        Text(
            "PERIMETER est une demande, jamais une contrainte : seuls les " +
                "capteurs qui choisissent d'honorer floutent, et ils floutent " +
                "la scène entière parce qu'ils ne savent pas qui émet. " +
                "Oui, un signal peut flouter une scène entière, y compris des " +
                "personnes consentantes ; c'est le prix d'un refus anonyme, " +
                "et les lieux décident de leur politique.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
        Text(
            "Les drapeaux sont gradués : no-face (flou réversible) n'a pas le " +
                "même poids que no-retain (ne rien stocker, peut empêcher une " +
                "preuve) ; no-identify est absolu. Émettre est gratuit et " +
                "anonyme : aucun compte, personne n'est identifié.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

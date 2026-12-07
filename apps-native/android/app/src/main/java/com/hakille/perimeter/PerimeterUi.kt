package com.hakille.perimeter

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel

/**
 * Écran principal Android — même structure que DESIGN.md §6 et que
 * l'écran iOS : état, grand bouton, 4 drapeaux, médecin, caméra
 * simulée, reçu, signal JSON. Material 3, mais avec le langage
 * visuel PERIMETER (vert protecteur, cartes 12 dp, cibles 44 dp).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PerimeterApp(viewModel: PerimeterViewModel = viewModel()) {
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
                active = viewModel.isActive,
                text = viewModel.statusText
            )

            // 2. Grand bouton — seule action principale (min. 56 dp).
            Button(
                onClick = { viewModel.toggleActive() },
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
                    if (viewModel.isActive) "Désactiver PERIMETER" else "Activer PERIMETER",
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

            // 4. Exception médecin, 1 h.
            OutlinedButton(
                onClick = { viewModel.toggleDoctor() },
                modifier = Modifier
                    .fillMaxWidth()
                    .height(48.dp)
            ) {
                Text("Autoriser le médecin (1 h)")
            }

            // 5. Vue caméra simulée.
            CameraSimCard(
                isActive = viewModel.isActive,
                noFace = viewModel.noFace
            )

            // 6. Reçu local.
            ReceiptCard(receipt = viewModel.receipt)

            // 7. Signal JSON.
            Text(
                text = viewModel.signalJson,
                style = MaterialTheme.typography.bodySmall,
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(12.dp))
                    .background(MaterialTheme.colorScheme.surfaceVariant)
                    .padding(12.dp)
            )

            Spacer(modifier = Modifier.height(16.dp))
        }
    }
}

@Composable
private fun StatusCard(active: Boolean, text: String) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(16.dp)
    ) {
        Text(text, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
        Text(
            if (active) "Les caméras qui te croisent te floutent en direct."
            else "Aucune protection active : les caméras enregistrent.",
            style = MaterialTheme.typography.bodyMedium
        )
    }
}

/** Une rangée de drapeau : titre français, sous-titre code, Switch natif. */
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
            .clip(RoundedCornerShape(12.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(12.dp)
            .semantics { role = Role.Switch; contentDescription = "$title, ${if (checked) "activé" else "désactivé"}" },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Column(modifier = Modifier.weight(1f)) {
            Text(title, style = MaterialTheme.typography.bodyLarge)
            Text(subtitle, style = MaterialTheme.typography.bodySmall)
        }
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

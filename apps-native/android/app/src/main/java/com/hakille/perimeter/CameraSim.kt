package com.hakille.perimeter

import android.os.Build
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.BlurredEdgeTreatment
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

private val EmeraldProtect = Color(0xFF10B981)

/**
 * Vue caméra **simulée** : trois personnes dessinées (Léa, Marc, Sam).
 * Mode scène v1, dit honnêtement : quand un signal `no-face` est émis
 * ou détecté à proximité, une caméra qui honore floute **tous** les
 * visages de la scène — elle ne sait pas qui émet, donc elle ne peut
 * pas flouter une seule personne. Les trois visages sont donc floutés
 * ensemble (flou natif Compose sur Android 12+ / masque opaque de repli
 * sur API 26–30 où `Modifier.blur` est sans effet), bordure émeraude.
 * Aucun visage réel n'est reconnu, aucune photo n'est prise.
 */
@Composable
fun CameraSimCard(isActive: Boolean, noFace: Boolean, sceneProtected: Boolean = false) {
    // Mode scène v1 : un signal PERIMETER « no-face » (émis ici ou
    // détecté à proximité) floute la scène entière, sans identifier qui.
    val sceneBlurred = (isActive && noFace) || sceneProtected
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(14.dp)
            .semantics {
                contentDescription = if (sceneBlurred)
                    "Caméra simulée : tous les visages de la scène sont floutés, " +
                        "parce qu'un signal no-face est présent. La caméra ne sait pas qui émet."
                else
                    "Caméra simulée : tout le monde est visible, aucun signal no-face honoré."
            }
    ) {
        Text(
            "Caméra de l'autre — café (démo simulée)",
            style = MaterialTheme.typography.titleSmall
        )
        Spacer(modifier = Modifier.height(10.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically
        ) {
            SimulatedPerson(name = "Léa", color = Color(0xFF2563EB), blurred = sceneBlurred)
            SimulatedPerson(name = "Marc", color = Color(0xFFDC2626), blurred = sceneBlurred)
            SimulatedPerson(name = "Sam", color = Color(0xFF059669), blurred = sceneBlurred)
        }
        Spacer(modifier = Modifier.height(10.dp))
        Text(
            if (sceneBlurred)
                "Mode scène : tous les visages sont floutés, pas seulement celui de " +
                    "l'émetteur — la caméra ne sait pas qui émet. Démo simulée, " +
                    "aucun visage réel n'est reconnu, aucune photo n'est envoyée."
            else
                "Démo simulée — aucun visage réel n'est reconnu, aucune photo n'est envoyée.",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant
        )
    }
}

@Composable
private fun SimulatedPerson(name: String, color: Color, blurred: Boolean) {
    val supportsRenderEffectBlur = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Box(
            modifier = Modifier
                .size(62.dp)
                .clip(RoundedCornerShape(14.dp))
                .then(
                    if (blurred) {
                        Modifier
                            .border(2.5.dp, EmeraldProtect, RoundedCornerShape(14.dp))
                            .background(EmeraldProtect.copy(alpha = 0.14f))
                    } else {
                        Modifier
                    }
                ),
            contentAlignment = Alignment.Center
        ) {
            Box(
                modifier = Modifier
                    .size(50.dp)
                    .clip(CircleShape)
                    .background(Color(0xFFF2C89B))
                    .then(
                        if (blurred && supportsRenderEffectBlur) {
                            Modifier.blur(radius = 10.dp, edgeTreatment = BlurredEdgeTreatment.Unbounded)
                        } else {
                            Modifier
                        }
                    ),
                contentAlignment = Alignment.Center
            ) {
                // Repli API 26–30 (Android 8–11) : Modifier.blur est un no-op avant API 31.
                // On superpose un masque pixélisé / voile protecteur lisible.
                if (blurred && !supportsRenderEffectBlur) {
                    Box(
                        modifier = Modifier
                            .size(50.dp)
                            .clip(CircleShape)
                            .background(Color(0xFF070A10).copy(alpha = 0.84f)),
                        contentAlignment = Alignment.Center
                    ) {
                        Column(
                            verticalArrangement = Arrangement.spacedBy(3.dp),
                            horizontalAlignment = Alignment.CenterHorizontally
                        ) {
                            Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
                                Box(Modifier.size(8.dp).background(EmeraldProtect.copy(alpha = 0.55f)))
                                Box(Modifier.size(8.dp).background(EmeraldProtect.copy(alpha = 0.28f)))
                                Box(Modifier.size(8.dp).background(EmeraldProtect.copy(alpha = 0.55f)))
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
                                Box(Modifier.size(8.dp).background(EmeraldProtect.copy(alpha = 0.28f)))
                                Box(Modifier.size(8.dp).background(EmeraldProtect.copy(alpha = 0.75f)))
                                Box(Modifier.size(8.dp).background(EmeraldProtect.copy(alpha = 0.28f)))
                            }
                        }
                    }
                }
            }
        }
        Box(
            modifier = Modifier
                .size(width = 64.dp, height = 46.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(color)
        )
        Text(
            if (blurred) "Personne inconnue" else name,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = if (blurred) EmeraldProtect else Color.Unspecified
        )
        if (blurred) {
            // no-face seul ne dit rien du stockage : c'est no-retain qui
            // demande de ne rien stocker. Ne pas confondre les drapeaux.
            Text(
                "flouté — mode scène",
                style = MaterialTheme.typography.labelSmall,
                color = EmeraldProtect
            )
        }
    }
}

/**
 * Reçu local **simulé** (SPEC.md §9) : vues / respectées / stockées.
 * Aucune caméra réelle ne renvoie de reçu à cette app : les chiffres
 * illustrent le format, ils ne prouvent aucun honneur. Un vrai reçu
 * dirait quel drapeau a été honoré, pas un vague « protégé ».
 */
@Composable
fun ReceiptCard(receipt: Triple<Int, Int, Int>) {
    val (seen, honoured, stored) = receipt
    val fullyHonoured = stored == 0 && honoured == seen
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(
                if (fullyHonoured) Color(0xFF06291D) else Color(0xFF3A151A)
            )
            .border(
                1.dp,
                if (fullyHonoured) EmeraldProtect.copy(alpha = 0.45f) else Color(0xFFF87171).copy(alpha = 0.45f),
                RoundedCornerShape(14.dp)
            )
            .padding(14.dp)
            .semantics {
                contentDescription = "Reçu simulé : $seen caméras vues, $honoured ont respecté, $stored stockée."
            }
    ) {
        Text(
            "Reçu (simulé)",
            style = MaterialTheme.typography.titleSmall,
            color = Color.White,
            fontWeight = FontWeight.Bold
        )
        Spacer(modifier = Modifier.height(6.dp))
        ReceiptLine(label = "Caméras vues", value = "$seen")
        ReceiptLine(label = "Ont respecté", value = "$honoured")
        ReceiptLine(label = "Stockées", value = "$stored")
        Spacer(modifier = Modifier.height(6.dp))
        Text(
            if (fullyHonoured)
                "Simulation : aucune caméra réelle ne renvoie de reçu à cette app. " +
                    "Un vrai reçu dirait quel drapeau a été honoré."
            else
                "PERIMETER désactivé : les caméras enregistrent. Reçu simulé, " +
                    "aucune caméra réelle ne répond à cette app.",
            style = MaterialTheme.typography.bodySmall,
            color = Color(0xFFCBD5E1)
        )
    }
}

@Composable
private fun ReceiptLine(label: String, value: String) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(label, color = Color.White)
        Text(value, color = Color.White, fontWeight = FontWeight.Bold)
    }
}

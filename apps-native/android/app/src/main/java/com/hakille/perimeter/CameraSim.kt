package com.hakille.perimeter

import androidx.compose.foundation.background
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

/**
 * Vue caméra **simulée** : trois personnes dessinées (Léa, Marc, Sam).
 * Quand PERIMETER est actif et `no-face` aussi, Léa est floutée en
 * direct (flou natif Compose) avec un cadre vert. Aucun visage réel
 * n'est reconnu, aucune photo n'est prise. Même scène que la démo Web.
 */
@Composable
fun CameraSimCard(isActive: Boolean, noFace: Boolean) {
    val leaBlurred = isActive && noFace
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(MaterialTheme.colorScheme.surfaceVariant)
            .padding(12.dp)
            .semantics {
                contentDescription = if (leaBlurred)
                    "Caméra simulée : Léa est floutée, Marc et Sam sont visibles."
                else
                    "Caméra simulée : tout le monde est visible, aucune protection active."
            }
    ) {
        Text(
            "Caméra de l'autre — café (démo simulée)",
            style = MaterialTheme.typography.titleSmall
        )
        Spacer(modifier = Modifier.height(8.dp))
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceEvenly,
            verticalAlignment = Alignment.CenterVertically
        ) {
            SimulatedPerson(name = "Léa", color = Color(0xFF2563EB), blurred = leaBlurred)
            SimulatedPerson(name = "Marc", color = Color(0xFFDC2626), blurred = false)
            SimulatedPerson(name = "Sam", color = Color(0xFF059669), blurred = false)
        }
        Spacer(modifier = Modifier.height(8.dp))
        Text(
            "Démo simulée — aucun visage réel n'est reconnu, aucune photo n'est envoyée.",
            style = MaterialTheme.typography.bodySmall
        )
    }
}

@Composable
private fun SimulatedPerson(name: String, color: Color, blurred: Boolean) {
    Column(
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(4.dp)
    ) {
        Box(
            modifier = Modifier
                .size(56.dp)
                .clip(CircleShape)
                .background(Color(0xFFF2C89B))
                .then(if (blurred) Modifier.blur(radius = 10.dp, edgeTreatment = BlurredEdgeTreatment.Unbounded) else Modifier),
            contentAlignment = Alignment.Center
        ) {}
        Box(
            modifier = Modifier
                .size(width = 64.dp, height = 48.dp)
                .clip(RoundedCornerShape(10.dp))
                .background(color)
        )
        Text(
            if (blurred) "Personne inconnue" else name,
            style = MaterialTheme.typography.labelLarge,
            fontWeight = FontWeight.Bold,
            color = if (blurred) Color(0xFF16A34A) else Color.Unspecified
        )
        if (blurred) {
            Text(
                "🛡 floutée — rien stocké",
                style = MaterialTheme.typography.labelSmall,
                color = Color(0xFF16A34A)
            )
        }
    }
}

/** Reçu local (SPEC.md §9) : vues / respectées / stockées. */
@Composable
fun ReceiptCard(receipt: Triple<Int, Int, Int>) {
    val (seen, honoured, stored) = receipt
    val fullyHonoured = stored == 0 && honoured == seen
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(
                if (fullyHonoured) Color(0xFF052E1B) else Color(0xFF3F1D1D)
            )
            .padding(12.dp)
            .semantics {
                contentDescription = "$seen caméras vues, $honoured ont respecté, $stored stockée."
            }
    ) {
        Text("Reçu", style = MaterialTheme.typography.titleSmall, color = Color.White)
        ReceiptLine(label = "Caméras vues", value = "$seen")
        ReceiptLine(label = "Ont respecté", value = "$honoured")
        ReceiptLine(label = "Stockées", value = "$stored")
        Text(
            if (fullyHonoured) "Tout a été respecté, rien n'a été stocké."
            else "PERIMETER désactivé : les caméras enregistrent.",
            style = MaterialTheme.typography.bodySmall,
            color = Color(0xFF9FB0CC)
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

import SwiftUI

/// Reçu local (SPEC.md §9) : ce que les caméras ont vu, respecté,
/// stocké. Le reçu ne quitte jamais l'appareil. Vert quand tout est
/// respecté et rien stocké, rouge sinon.
struct ReceiptView: View {
    let receipt: (seen: Int, honoured: Int, stored: Int)

    private var fullyHonoured: Bool {
        receipt.stored == 0 && receipt.honoured == receipt.seen
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Label("Reçu", systemImage: "receipt.fill")
                .font(.subheadline)
                .foregroundStyle(.secondary)
            HStack {
                VStack(alignment: .leading, spacing: 4) {
                    ReceiptLine(label: "Caméras vues", value: "\(receipt.seen)")
                    ReceiptLine(label: "Ont respecté", value: "\(receipt.honoured)")
                    ReceiptLine(label: "Stockées", value: "\(receipt.stored)")
                }
                Spacer()
                Image(systemName: fullyHonoured ? "checkmark.shield.fill" : "exclamationmark.shield.fill")
                    .font(.largeTitle)
                    .foregroundStyle(fullyHonoured ? .green : .red)
                    .accessibilityHidden(true)
            }
            Text(fullyHonoured
                 ? "Tout a été respecté, rien n'a été stocké."
                 : "PERIMETER désactivé : les caméras enregistrent.")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .padding()
        .background(fullyHonoured ? Color.green.opacity(0.12) : Color.red.opacity(0.12))
        .clipShape(RoundedRectangle(cornerRadius: 12))
        .accessibilityLabel(
            "\(receipt.seen) caméras vues, \(receipt.honoured) ont respecté, \(receipt.stored) stockée."
        )
    }
}

private struct ReceiptLine: View {
    let label: String
    let value: String

    var body: some View {
        HStack {
            Text(label).font(.body)
            Spacer()
            Text(value).font(.body.bold())
        }
    }
}

// Multisensory feedback: every important event of the game can be felt. The game
// settings decide whether haptics are on.

#if canImport(UIKit)
import UIKit

@MainActor
public enum KoruHaptics {
    /// Vibrates once when the last command asks for it (`KoruGame.effects`): Rust decides
    /// the moments (a blow taken, a new friend, an evolution, a splash), the same as on the
    /// site and in Unity; the settings decide whether the phone may vibrate at all.
    public static func feel(_ effects: [KoruEffect], enabled: Bool) {
        guard enabled, effects.contains(where: { $0.haptic }) else { return }
        UIImpactFeedbackGenerator(style: .medium).impactOccurred()
    }

    /// Plays the vibration that matches an event of the game, from a list of its own:
    /// `feel(_:enabled:)` follows the moments Rust chooses for every platform.
    @available(*, deprecated, message: "Use feel(_:enabled:) with KoruGame.effects")
    public static func play(_ event: KoruEvent, enabled: Bool) {
        guard enabled, let type = event.event.type else { return }
        switch type {
        case "befriended", "evolved", "quest_completed", "level_up":
            UINotificationFeedbackGenerator().notificationOccurred(.success)
        case "moved", "encounter":
            UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        case "trust", "petted", "found", "gained":
            UIImpactFeedbackGenerator(style: .soft).impactOccurred()
        case "all_tired":
            UINotificationFeedbackGenerator().notificationOccurred(.warning)
        default:
            UISelectionFeedbackGenerator().selectionChanged()
        }
    }
}
#endif

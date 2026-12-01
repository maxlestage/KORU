// Multisensory feedback: every important event of the game can be felt. The game
// settings decide whether haptics are on.

#if canImport(UIKit)
import UIKit

@MainActor
public enum KoruHaptics {
    /// Plays the vibration that matches an event of the game.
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

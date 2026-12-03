// "Read aloud": the device's voice says what happens in the game. The game decides
// what to say (cleaned of pictures), in which language and how fast; this only speaks.

#if canImport(AVFoundation)
import AVFoundation

@MainActor
public enum KoruVoice {
    private static let synthesizer = AVSpeechSynthesizer()
    /// Whether the voice is naming a button (scanning), not telling what happened.
    private static var announcing = false

    /// Says the text of the last command played (`KoruGame.speech`), cutting off what
    /// was still being said. Nothing when the player did not choose "read aloud".
    public static func say(_ speech: KoruSpeech?) {
        guard let speech, !speech.text.isEmpty else { return }
        speak(speech.text, lang: speech.lang, rate: speech.rate)
        announcing = false
    }

    /// Names the button lit while scanning (`KoruAction.spoken`), unless the voice is
    /// still telling what happened. False when it stayed quiet, to try again later.
    @discardableResult
    public static func announce(_ text: String, lang: String, rate: Double) -> Bool {
        guard !text.isEmpty else { return true }
        if synthesizer.isSpeaking && !announcing { return false }
        speak(text, lang: lang, rate: rate)
        announcing = true
        return true
    }

    private static func speak(_ text: String, lang: String, rate: Double) {
        let utterance = AVSpeechUtterance(string: text)
        utterance.voice = AVSpeechSynthesisVoice(language: lang)
        utterance.rate = min(
            AVSpeechUtteranceMaximumSpeechRate,
            AVSpeechUtteranceDefaultSpeechRate * Float(rate)
        )
        _ = synthesizer.stopSpeaking(at: .immediate)
        synthesizer.speak(utterance)
    }
}
#endif

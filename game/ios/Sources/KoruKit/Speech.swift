// "Read aloud": the device's voice says what happens in the game. The game decides
// what to say (cleaned of pictures), in which language and how fast; this only speaks.

#if canImport(AVFoundation)
import AVFoundation

@MainActor
public enum KoruVoice {
    private static let synthesizer = AVSpeechSynthesizer()

    /// Says the text of the last command played (`KoruGame.speech`), cutting off what
    /// was still being said. Nothing when the player did not choose "read aloud".
    public static func say(_ speech: KoruSpeech?) {
        guard let speech, !speech.text.isEmpty else { return }
        let utterance = AVSpeechUtterance(string: speech.text)
        utterance.voice = AVSpeechSynthesisVoice(language: speech.lang)
        utterance.rate = min(
            AVSpeechUtteranceMaximumSpeechRate,
            AVSpeechUtteranceDefaultSpeechRate * Float(speech.rate)
        )
        _ = synthesizer.stopSpeaking(at: .immediate)
        synthesizer.speak(utterance)
    }
}
#endif

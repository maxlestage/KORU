// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
#import <AVFoundation/AVFoundation.h>

static AVSpeechSynthesizer *koruVoice;

extern "C" void KoruSpeak(const char *text, const char *lang, float rate)
{
    if (text == NULL) return;
    if (koruVoice == nil) koruVoice = [[AVSpeechSynthesizer alloc] init];
    AVSpeechUtterance *utterance = [AVSpeechUtterance speechUtteranceWithString:[NSString stringWithUTF8String:text]];
    if (lang != NULL) utterance.voice = [AVSpeechSynthesisVoice voiceWithLanguage:[NSString stringWithUTF8String:lang]];
    utterance.rate = MIN(AVSpeechUtteranceMaximumSpeechRate, AVSpeechUtteranceDefaultSpeechRate * rate);
    [koruVoice stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];
    [koruVoice speakUtterance:utterance];
}

extern "C" bool KoruSpeaking(void)
{
    return koruVoice != nil && koruVoice.speaking;
}

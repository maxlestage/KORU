// The game logic of KORU (Rust, koru-ffi), seen from Swift: typed state, the buttons to
// show, one command per tap, events to animate, and the save to keep on the device.

import Foundation
import KoruFFI

/// Any JSON value: the commands are sent back to the game exactly as it offered them.
public enum JSONValue: Codable, Equatable, Sendable {
    case string(String)
    case number(Double)
    case bool(Bool)
    case object([String: JSONValue])
    case array([JSONValue])
    case null

    public init(from decoder: Decoder) throws {
        let c = try decoder.singleValueContainer()
        if c.decodeNil() { self = .null }
        else if let b = try? c.decode(Bool.self) { self = .bool(b) }
        else if let n = try? c.decode(Double.self) { self = .number(n) }
        else if let s = try? c.decode(String.self) { self = .string(s) }
        else if let a = try? c.decode([JSONValue].self) { self = .array(a) }
        else { self = .object(try c.decode([String: JSONValue].self)) }
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.singleValueContainer()
        switch self {
        case .string(let s): try c.encode(s)
        case .number(let n): try c.encode(n)
        case .bool(let b): try c.encode(b)
        case .object(let o): try c.encode(o)
        case .array(let a): try c.encode(a)
        case .null: try c.encodeNil()
        }
    }

    /// `type` of a command or an event (`"go"`, `"befriended"`…).
    public var type: String? {
        if case .object(let o) = self, case .string(let t)? = o["type"] { return t }
        return nil
    }
}

public struct KoruCreature: Decodable, Equatable, Sendable {
    public let key: String
    public let name: String
    public let stage: Int
    public let level: Int
    public let hp: Int
    public let maxHp: Int
    public let bond: Int
    public let canEvolve: Bool
    /// Its element(s) in words (« Plante »).
    public let element: String?
    /// Experience, and how much the next level needs.
    public let xp: Int?
    public let xpNext: Int?
    /// "male", "female" or "both"; its sign (♂, ♀, ⚥) and its word, to say it in words
    /// too, not only with the sign.
    public let sex: String?
    public let sexSymbol: String?
    public let sexName: String?
    /// Kept out of sight while the player rides or swims.
    public let stowed: Bool?
    /// Its gauges in words, as the voice reads them (a button named `label("listen")`).
    public let spoken: String?
    /// What can be done with it: move it in the order, send it to the refuge, bring it back.
    public let actions: [KoruAction]?
}

/// Something that happens in the world now.
public struct KoruNews: Decodable, Equatable, Sendable {
    /// The key of its land (see `KoruLand.key`).
    public let land: String
    public let title: String
    public let story: String
    /// All of it, for the voice.
    public let spoken: String
    public let goLabel: String?
    public let goJson: String?

    /// The command to send to go and see.
    public var go: JSONValue? {
        goJson.flatMap { try? JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }
    }
}

/// A great land in the notebook of the ten lands.
public struct KoruLand: Decodable, Equatable, Sendable {
    public let key: String
    public let name: String
    public let seen: Bool
    public let calmed: Bool
    /// How far its investigation is: « Étape 2 / 5 », « En paix »…
    public let state: String
    public let story: String
    /// All of it, for the voice.
    public let spoken: String
    /// Its colour, `#rrggbb`.
    public let tint: String
    /// The way there, when there is one: the words of the button, and its command.
    public let goLabel: String?
    public let goJson: String?

    /// The command to send to go there.
    public var go: JSONValue? {
        goJson.flatMap { try? JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }
    }
}

/// A species in the bestiary.
public struct KoruBeast: Decodable, Equatable, Sendable {
    public let key: String
    public let name: String
    public let element: String
    public let story: String
    /// Where it can be met, in one line ("🔎 Où la trouver : la rivière…"), even before
    /// it is seen: the places, the lands, the water, how rare.
    public let habitat: String?
    /// Not a friend yet: the command that walks to where it lives (a button named
    /// `label("seek")`, "🧭 Chercher").
    public let seekJson: String?
    public let seen: Bool
    public let befriended: Bool
    public let owned: Int
    public let stage: Int
    /// Its shelf besides "all": "friends", "seen" or "unknown" (see `KoruState.shelves`).
    public let shelf: String?
    /// Who it is and where it lives, as the voice reads it (a button named
    /// `label("listen")`, "🔊 Écouter", with "read aloud").
    public let spoken: String?

    /// The command to send to go and look for it, when it is not a friend yet.
    public var seek: JSONValue? {
        seekJson.flatMap { try? JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }
    }
}

public struct KoruWild: Decodable, Equatable, Sendable {
    public let key: String
    public let name: String
    public let level: Int
    public let hp: Int
    public let maxHp: Int
    public let trust: Int
    public let resting: Bool
    /// Its sign (♂, ♀, ⚥) and its word.
    public let sexSymbol: String?
    public let sexName: String?
    /// Against Maël: his team in words (« 2 sur 3 »…), instead of the trust to win; empty
    /// otherwise.
    public let rivalTeam: String?
}

/// The story: its title with the chapter (« Les Chroniques de l'Éveil · Acte I · Chapitre 1 / 21 »),
/// what to do next, and what everyone said so far, to read again (`label("story_recap")`).
public struct KoruStory: Decodable, Equatable, Sendable {
    public let title: String
    public let goal: String
    public let recap: [String]
    /// The endings, and what opens each (empty before the third act).
    public let paths: [String]?
}

public struct KoruAction: Decodable, Equatable, Sendable {
    /// The localized label of the button.
    public let label: String
    /// The label as the voice names it while scanning ("read aloud"): no pictures.
    public let spoken: String?
    public let command: JSONValue
    /// Where the thing it is about stands (the creature to meet, the person to talk to):
    /// metres east and north of the player. With `KoruGame.bearing`, the side of the
    /// screen to say after the label (« ⬅️ à gauche »).
    public let hasSpot: Bool?
    public let east: Float?
    public let north: Float?
}

public struct KoruShelf: Decodable, Equatable, Sendable {
    public let key: String
    public let label: String
}

public struct KoruQuest: Decodable, Equatable, Sendable {
    public let title: String
    public let goal: String
}

public struct KoruItem: Decodable, Equatable, Sendable {
    public let name: String
    public let count: Int
}

/// A thing of the bag: its pocket (Berries, Teas, Seeds, in words), what it is for, how
/// many, and a button for each thing it can do now.
public struct KoruBagEntry: Decodable, Equatable, Sendable {
    public let name: String
    public let help: String
    public let pocket: String
    public let count: Int
    /// Its name, how many and what it is for, as the voice reads it (`label("listen")`).
    public let spoken: String?
    public let actions: [KoruAction]
}

/// The little map around the player: `size × size` pixels, RGBA, rows from the top.
public struct KoruMapImage: Equatable, Sendable {
    public let size: Int
    public let rgba: [UInt8]
}

/// A place to go from the map, for a button: what it is, how far, which way (in the
/// game's language), and where, in metres east and north of the player.
public struct KoruMapPlace: Decodable, Equatable, Sendable {
    public let label: String
    public let east: Float
    public let north: Float
}

public struct KoruSettings: Codable, Equatable, Sendable {
    public var hand: String
    public var textSpeed: String
    public var targetScale: Int
    public var haptics: Bool
    public var reduceMotion: Bool
    public var highContrast: Bool
    public var gentle: Bool
    /// Hard mode: stronger opponents, more coins (gentle and hard are never both on).
    public var hard: Bool?
    /// Scanning (switch access): buttons light up in turn, one big button chooses.
    public var scan: Bool?
    public var scanMs: Int?
    /// "Read aloud": the device's voice says what happens (see `KoruVoice`).
    public var readAloud: Bool?
    /// How much scenery the world shows ("Light", "Medium", "Rich").
    public var detail: String?
    /// The player's character, 0 to 249.
    public var character: Int?
    /// "Break reminder": a gentle message after this many minutes of play (0: never). The
    /// app counts the time and shows `label("break_time")`.
    public var breakMin: Int?
    /// "Ignore repeated taps": a second tap on a button of the game sooner than this many
    /// milliseconds is not played (0: every tap plays).
    public var repeatMs: Int?
    /// "Hold duration": a touch on a button of the game only plays when held this many
    /// milliseconds (0: a simple tap plays), so a brush of the hand or a spasm does not.
    public var holdMs: Int?
    /// "Edge marker": a bright band along the "left" or "right" edge of the screen, the
    /// side that tends to be overlooked ("off": none).
    public var edgeMark: String?
    /// "Joystick": "free", "steady" (small involuntary moves ignored, smoother turns) or
    /// "eight" (steady, on eight directions only).
    public var stick: String?

    /// The joystick as the game reads it (the same rule as `Stick::shape` in Rust): x, y
    /// from -1 to 1 (right, up); (0, 0) inside the dead zone; on eight directions, the
    /// nearest one, keeping how far it is pushed.
    public func shapeStick(x: Double, y: Double) -> (x: Double, y: Double) {
        let mode = stick ?? "free"
        let push = (x * x + y * y).squareRoot()
        if push < (mode == "free" ? 0.15 : 0.35) { return (0, 0) }
        guard mode == "eight" else { return (x, y) }
        let step = Double.pi / 4
        let angle = (atan2(y, x) / step).rounded() * step
        let length = min(push, 1)
        return (cos(angle) * length, sin(angle) * length)
    }

    /// Whether a tap on a button of the game plays, `sinceMs` after the last one that
    /// played (the same rule as `Settings::counts_tap` in Rust).
    public func countsTap(sinceMs: Double) -> Bool {
        let repeatMs = Double(self.repeatMs ?? 0)
        return repeatMs == 0 || sinceMs < 0 || sinceMs >= repeatMs
    }

    /// Whether a touch on a button of the game plays, held `heldMs` from finger down to
    /// finger up (the same rule as `Settings::counts_hold` in Rust). Keys and switches
    /// are not touches: they always play.
    public func countsHold(heldMs: Double) -> Bool {
        let holdMs = Double(self.holdMs ?? 0)
        return holdMs == 0 || heldMs >= holdMs
    }
}

/// One choice of a setting: its label, whether it is the current one, and the command
/// that picks it (`KoruGame.play(_:)` takes the choice itself).
public struct KoruSettingChoice: Decodable, Equatable, Sendable {
    public let label: String
    public let selected: Bool
    public let commandJson: String

    /// The command to send to pick this choice.
    public var command: JSONValue? {
        try? JSONDecoder().decode(JSONValue.self, from: Data(commandJson.utf8))
    }
}

/// A setting of the settings screen, as the game words it: its name, a line of help, its
/// choices, and the section it belongs to (a title before the first setting of each).
public struct KoruSettingRow: Decodable, Equatable, Sendable {
    /// `"hand"`, `"edge_mark"`…
    public let key: String
    public let name: String
    public let help: String
    /// The section: `"controls"`, `"comfort"`, `"display"` or `"game"`.
    public let group: String?
    /// Its title in the game's language ("Commandes", "Affichage"…).
    public let groupName: String?
    public let choices: [KoruSettingChoice]
    /// Its name, its value now and what it does, as the voice reads it (a button named
    /// `label("listen")`, with "read aloud"): « Durée d'appui : Tenir 0,3 secondes. … »
    public let spoken: String?
}

/// What the screen shows.
public struct KoruState: Decodable, Equatable, Sendable {
    public let place: String
    public let placeName: String
    /// The land around: « La Clairière des fougères », « Les Terres sauvages »…
    public let zoneName: String?
    public let inBattle: Bool?
    /// The story, chapter by chapter; `storyDone` once the last one is told.
    public let story: KoruStory?
    public let storyDone: Bool?
    /// How long to wait between two lines of text, from the "text speed" setting.
    public let textDelayMs: Int?
    /// It rains: the creatures of the water come out, and bite more at the line. Say it
    /// in words too (`label("raining")`), not only with the picture.
    public let raining: Bool?
    /// A rainbow, just after the shower: the rare creatures show themselves more
    /// (`label("rainbow")`).
    public let rainbow: Bool?
    public let team: [KoruCreature]
    /// Up to seven creatures travel together; the others wait at the refuge.
    public let teamSize: Int?
    public let refuge: [KoruCreature]?
    public let bestiary: [KoruBeast]?
    public let battle: KoruWild?
    public let inventory: [KoruItem]
    /// Coins, earned in battles and quests, spent at the merchants'.
    public let coins: Int?
    /// Arena badges: the champions beaten.
    public let badges: Int?
    /// The badges, one line each, named after their arena ("🏅 L'arène du Feu").
    public let badgeList: [String]?
    /// The favours asked by the people met, one line each: who, where, and what to bring.
    public let favorList: [String]?
    /// The adventure at a glance, one line each: the story, the species befriended, the
    /// places, the quests, the favours, the duels, the badges.
    public let adventure: [String]?
    /// The ten great lands, in order (`label("lands")`).
    public let lands: [KoruLand]?
    /// What happens in the world, the nearest first (`label("news")`).
    public let news: [KoruNews]?
    /// The bag, pocket by pocket.
    public let bag: [KoruBagEntry]?
    public let quest: KoruQuest?
    public let settings: KoruSettings
    /// The settings screen, setting by setting and section by section: every word and
    /// every choice come from the game, as on the website.
    public let settingsScreen: [KoruSettingRow]?
    /// The words of the interface in the game's language; read them with `label(_:)`.
    public let labels: [String: String]?
    public let actions: [KoruAction]
    /// The sides of the screen in words (« ⬆️ devant » … « ↖️ devant à gauche »), in the
    /// order of `KoruGame.bearing`.
    public let bearings: [String]?
    /// The shelves of the bestiary, « Toutes » first: list only the species whose `shelf`
    /// is the chosen key (all of them for "all").
    public let shelves: [KoruShelf]?
    /// What to do now (story, quest, favours) as the voice reads it, for a button named
    /// `label("listen")` by the story.
    public let goalsSpoken: String?
    /// The voice of "read aloud": its language (BCP 47) and pace (1: usual).
    public let speechLang: String?
    public let speechRate: Double?

    /// A word of the interface by the game's key (`"break_time"`, `"story_recap"`…),
    /// whether the decoder kept the keys of the dictionary or turned them to camelCase.
    public func label(_ key: String) -> String? {
        if let word = labels?[key] { return word }
        let parts = key.split(separator: "_")
        let camel = parts.enumerated().map { $0.offset == 0 ? String($0.element) : $0.element.capitalized }.joined()
        return labels?[camel]
    }
}

/// An effect of a command on stage (`koru_view::stage::effects`): a motion of an actor,
/// particles around it, or an attack flying from one to the other; and whether the
/// phone vibrates. The same list drives the site.
public struct KoruEffect: Decodable, Equatable, Sendable {
    /// `ally`, `wild` or `team`.
    public let target: String
    /// A motion of the actor, as a number for `koru_view_pose` (nil: none).
    public let anim: UInt32?
    /// `heart` or `sparkle`, and how many.
    public let particles: String?
    public let count: UInt32
    /// Seconds after the tap, and how long it lasts.
    public let delay: Double
    public let duration: Double
    /// Vibrate the phone (when the player allows it).
    public let haptic: Bool
    /// An attack's projectiles (`leaf`, `drop`, `spark`…) flying from `source`.
    public let projectile: String?
    public let source: String?
    /// Which creature of the team, when the effect is on (or comes from) the ally.
    public let slot: Int
}

/// What the device's voice should say after a command, when the player chose "read
/// aloud": the sentences without pictures, a BCP 47 language and a pace (1: usual).
public struct KoruSpeech: Decodable, Equatable, Sendable {
    public let text: String
    public let lang: String
    public let rate: Double
}

/// Something that happened, with its localized sentence.
public struct KoruEvent: Decodable, Equatable, Sendable {
    public let event: JSONValue
    public let text: String
}

public enum KoruError: Error, Equatable {
    case unreadableSave
    case refused(String)
}

/// A game in progress. Not thread-safe: use it from one actor (the main one).
public final class KoruGame {
    private let handle: OpaquePointer

    /// A new game, or the one in `save`. `language` is `fr`, `en` or `es`.
    public init(seed: UInt64 = UInt64(Date().timeIntervalSince1970), save: String? = nil, language: String = "fr") throws {
        let made: OpaquePointer? = language.withCString { lang in
            if let save {
                return save.withCString { koru_game_new(seed, $0, lang) }
            }
            return koru_game_new(seed, nil, lang)
        }
        guard let made else { throw KoruError.unreadableSave }
        handle = made
    }

    deinit {
        koru_game_free(handle)
    }

    private static var decoder: JSONDecoder {
        let d = JSONDecoder()
        d.keyDecodingStrategy = .convertFromSnakeCase
        return d
    }

    /// Takes a string returned by the library and frees it.
    private static func take(_ pointer: UnsafeMutablePointer<CChar>?) -> String {
        guard let pointer else { return "" }
        defer { koru_string_free(pointer) }
        return String(cString: pointer)
    }

    public func state() throws -> KoruState {
        let json = Self.take(koru_game_state(handle))
        return try Self.decoder.decode(KoruState.self, from: Data(json.utf8))
    }

    private struct Result: Decodable {
        let ok: Bool
        let error: String?
        let events: [KoruEvent]?
        let effects: [KoruEffect]?
        let speak: KoruSpeech?
        let state: KoruState?
    }

    /// What to read aloud after the last command (nil: nothing, or "read aloud" is off).
    public private(set) var speech: KoruSpeech?

    /// What the last command does on stage, as Rust decides it for every platform: the
    /// motions, the particles, the projectiles, and when the phone vibrates
    /// (`KoruHaptics.feel`).
    public private(set) var effects: [KoruEffect] = []

    /// Plays one of the commands offered by `state().actions`.
    @discardableResult
    public func play(_ command: JSONValue) throws -> (events: [KoruEvent], state: KoruState) {
        let data = try JSONEncoder().encode(command)
        let json = String(decoding: data, as: UTF8.self)
        let answer = json.withCString { Self.take(koru_game_apply(handle, $0)) }
        let result = try Self.decoder.decode(Result.self, from: Data(answer.utf8))
        guard result.ok, let events = result.events, let state = result.state else {
            throw KoruError.refused(result.error ?? "unknown")
        }
        speech = result.speak
        effects = result.effects ?? []
        return (events, state)
    }

    /// Picks a choice of the settings screen.
    @discardableResult
    public func play(_ choice: KoruSettingChoice) throws -> (events: [KoruEvent], state: KoruState) {
        guard let command = choice.command else { throw KoruError.refused("unreadable choice") }
        return try play(command)
    }

    /// The whole game, to keep on the device (for example in a file of the app).
    public func save() -> String {
        Self.take(koru_game_save(handle))
    }

    /// The nearest place of each kind on the map, to go there with one press (for those
    /// who cannot aim a touch: the switch, the keyboard, VoiceOver).
    public func mapPlaces(radius: Float = KoruGame.bigMapRadius) -> [KoruMapPlace] {
        let json = Self.take(koru_game_map_places(handle, radius))
        return (try? JSONDecoder().decode([KoruMapPlace].self, from: Data(json.utf8))) ?? []
    }

    /// On which side of the screen the thing of `action` stands, the camera turned by
    /// `turn` degrees (as for the map): the index in `KoruState.bearings`, nil when the
    /// button is about nothing in the world or it is right by the player.
    public static func bearing(of action: KoruAction, turn: Float) -> Int? {
        guard action.hasSpot == true, let east = action.east, let north = action.north else { return nil }
        let b = koru_view_bearing(east, north, turn)
        return b >= 0 ? Int(b) : nil
    }

    /// How far the little map shows, and the big one, in metres.
    public static let mapRadius: Float = 60
    public static let bigMapRadius: Float = 160

    /// The map around the player, turned by `turn` degrees so that the way the camera
    /// looks is up (the same drawing as the website's): the little map, or
    /// with `radius: KoruGame.bigMapRadius` the big one.
    public func mapImage(size: Int = 192, turn: Float = 0, radius: Float = KoruGame.mapRadius) -> KoruMapImage? {
        guard let image = koru_game_map_image(handle, UInt32(clamping: size), turn, radius) else { return nil }
        defer { koru_view_image_free(image) }
        let side = Int(koru_view_image_size(image))
        var pixels = [UInt8](repeating: 0, count: side * side * 4)
        guard pixels.withUnsafeMutableBufferPointer({ koru_view_image_copy(image, $0.baseAddress) }) else { return nil }
        // The library gives the rows from the bottom (as engines upload them): from the
        // top again, as images are drawn on iOS.
        let row = side * 4
        var top = [UInt8](repeating: 0, count: pixels.count)
        for y in 0..<side {
            top[(y * row)..<((y + 1) * row)] = pixels[((side - 1 - y) * row)..<((side - y) * row)]
        }
        return KoruMapImage(size: side, rgba: top)
    }

    @discardableResult
    public func setLanguage(_ code: String) -> Bool {
        code.withCString { koru_game_set_lang(handle, $0) }
    }
}

/// The save on the device: nothing is lost. A save this version cannot read (a newer
/// game, a damaged file) is kept aside instead of being written over, and each save is
/// written in one go: an app closed while it writes never leaves half a game.
public enum KoruSaveFile {
    /// The game saved at `url`, or a new one. An unreadable save is kept aside first, and
    /// where it went comes back with the game.
    public static func open(
        at url: URL,
        seed: UInt64 = UInt64(Date().timeIntervalSince1970),
        language: String = "fr"
    ) throws -> (game: KoruGame, keptAside: URL?) {
        guard let save = try? String(contentsOf: url, encoding: .utf8) else {
            return (try KoruGame(seed: seed, language: language), nil)
        }
        if let game = try? KoruGame(seed: seed, save: save, language: language) {
            return (game, nil)
        }
        let kept = keepAside(save, beside: url)
        return (try KoruGame(seed: seed, language: language), kept)
    }

    /// Writes the game at `url` in one go (beside, then put in place).
    public static func write(_ game: KoruGame, to url: URL) throws {
        try Data(game.save().utf8).write(to: url, options: .atomic)
    }

    /// Keeps an unreadable save beside `url`, under a name of its own
    /// (« koru-save-kept-20261209-102900.json »).
    static func keepAside(_ save: String, beside url: URL) -> URL? {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = TimeZone(identifier: "UTC")
        formatter.dateFormat = "yyyyMMdd-HHmmss"
        let name = "koru-save-kept-\(formatter.string(from: Date())).json"
        let kept = url.deletingLastPathComponent().appendingPathComponent(name)
        do {
            try Data(save.utf8).write(to: kept, options: .atomic)
            return kept
        } catch {
            return nil
        }
    }
}

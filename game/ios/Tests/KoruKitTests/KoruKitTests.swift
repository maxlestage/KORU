import XCTest
@testable import KoruKit

final class KoruKitTests: XCTestCase {
    /// Plays the prologue: one button after the other, up to Mamie Aroha.
    private func playPrologue(_ game: KoruGame) throws {
        for type in ["follow", "choose", "decide", "touch_sign"] {
            let first = try XCTUnwrap(try game.state().actions.first)
            XCTAssertEqual(first.command.type, type)
            try game.play(first.command)
        }
    }

    func testPlaysSavesAndLoads() throws {
        let game = try KoruGame(seed: 7, language: "fr")
        XCTAssertEqual(try game.state().story?.title.hasSuffix("Prologue"), true)
        try playPrologue(game)
        let state = try game.state()
        XCTAssertEqual(state.placeName, "Le campement")
        XCTAssertEqual(state.team.first?.name, "Koruval")
        XCTAssertEqual(state.teamSize, 7)
        XCTAssertEqual(state.bestiary?.count, 151)
        XCTAssertTrue(state.bestiary?.allSatisfy { !$0.key.isEmpty } ?? false)
        XCTAssertEqual(state.refuge?.count, 0)
        // The story: its chapter, what to do, the prologue to read again.
        let story = try XCTUnwrap(state.story)
        XCTAssertTrue(story.title.hasSuffix("Acte I · Chapitre 1 / 21"))
        XCTAssertTrue(story.goal.contains("Mamie Aroha"))
        XCTAssertEqual(story.recap.count, 2)
        XCTAssertEqual(story.paths, [])
        XCTAssertEqual(state.storyDone, false)
        XCTAssertEqual(state.inBattle, false)
        XCTAssertEqual(state.zoneName, "La Clairière des fougères")
        XCTAssertGreaterThan(state.textDelayMs ?? 0, 0)
        // The first friend: its sign and its word.
        XCTAssertFalse(state.team.first?.sexName?.isEmpty ?? true)
        XCTAssertEqual(state.team.first?.xp, 0)
        let go = try XCTUnwrap(state.actions.first { $0.command.type == "go" })
        let (events, after) = try game.play(go.command)
        XCTAssertEqual(after.place, "Meadow")
        XCTAssertTrue(events.contains { $0.text.contains("La prairie") })
        // Walking somewhere shakes nothing; petting the first friend makes it hop among
        // hearts, without a vibration, as Rust decides for every platform.
        XCTAssertFalse(game.effects.contains { $0.haptic })
        let pet = try XCTUnwrap(after.actions.first { $0.command.type == "pet" })
        try game.play(pet.command)
        XCTAssertTrue(game.effects.contains { $0.particles == "heart" && $0.target == "ally" })
        XCTAssertFalse(game.effects.contains { $0.haptic })
        // Nothing to read aloud: the player has not asked for it.
        XCTAssertNil(game.speech)
        XCTAssertEqual(after.settings.readAloud, false)
        // The adventure at a glance, the story first.
        XCTAssertEqual(after.adventure?.count, 9)
        XCTAssertEqual(after.adventure?.first, "📖 Histoire\u{a0}: Acte I · Chapitre 1 / 21")
        // The notebook of the ten lands: the first one seen from the start.
        XCTAssertEqual(after.lands?.count, 10)
        XCTAssertEqual(after.lands?.first?.name, "Le Val des Origines")
        XCTAssertEqual(after.lands?.filter(\.seen).count, 1)
        XCTAssertEqual(after.label("lands"), "Les dix régions")
        // Nothing happens in the world before the first friend.
        XCTAssertEqual(after.news?.count, 0)
        // Every tap plays, until "ignore repeated taps" is on.
        var settings = after.settings
        XCTAssertEqual(settings.repeatMs, 0)
        XCTAssertTrue(settings.countsTap(sinceMs: 10))
        settings.repeatMs = 500
        XCTAssertFalse(settings.countsTap(sinceMs: 10))
        XCTAssertTrue(settings.countsTap(sinceMs: 600))
        // A simple tap plays, until "hold duration" asks for a longer touch.
        XCTAssertEqual(settings.holdMs, 0)
        XCTAssertTrue(settings.countsHold(heldMs: 20))
        settings.holdMs = 300
        XCTAssertFalse(settings.countsHold(heldMs: 120))
        XCTAssertTrue(settings.countsHold(heldMs: 300))
        // No band along an edge until it is asked for.
        XCTAssertEqual(settings.edgeMark, "off")
        // The joystick reads the hand as it is, until "steady" or "eight" is chosen.
        XCTAssertEqual(settings.stick, "free")
        XCTAssertEqual(settings.shapeStick(x: 0.2, y: 0).x, 0.2)
        settings.stick = "steady"
        XCTAssertEqual(settings.shapeStick(x: 0.2, y: 0).x, 0)
        settings.stick = "eight"
        let diagonal = settings.shapeStick(x: 0.9, y: 0.3)
        XCTAssertEqual(diagonal.x, 0.9, accuracy: 0.1)
        XCTAssertEqual(diagonal.y, 0, accuracy: 0.001)
        XCTAssertEqual(after.speechLang, "fr-FR")
        // Every species says where to find it, the unseen ones too.
        // The companion alone is met nowhere else, and says so.
        let habitats = try XCTUnwrap(after.bestiary).map { $0.habitat ?? "" }
        XCTAssertEqual(habitats.count, 151)
        XCTAssertEqual(habitats.filter { $0.hasPrefix("🔎 Où la trouver") }.count, 150)
        XCTAssertEqual(habitats.filter { $0.hasPrefix("🔎 Compagnon unique") }.count, 1)
        // One tap to go and look for one not befriended yet.
        XCTAssertEqual(after.label("seek"), "🧭 Chercher")
        let unknown = try XCTUnwrap(after.bestiary?.first { !$0.befriended })
        XCTAssertEqual(unknown.seek?.type, "seek")
        XCTAssertTrue(after.actions.allSatisfy { !($0.spoken ?? "").isEmpty })
        // A wild creature met: in battle, its sign and its word; no rival's team.
        let explore = try XCTUnwrap(after.actions.first { $0.command.type == "explore" })
        let met = try game.play(explore.command).state
        XCTAssertEqual(met.inBattle, true)
        let wild = try XCTUnwrap(met.battle)
        XCTAssertFalse(wild.sexName?.isEmpty ?? true)
        XCTAssertEqual(wild.rivalTeam, "")

        let saved = game.save()
        let again = try KoruGame(save: saved, language: "es")
        XCTAssertEqual(try again.state().placeName, "La pradera")
        XCTAssertThrowsError(try KoruGame(save: "{oops"))
    }

    func testTheSaveFileKeepsAnUnreadableSaveAside() throws {
        let files = FileManager.default
        let dir = files.temporaryDirectory.appendingPathComponent("koru-\(UUID().uuidString)")
        try files.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? files.removeItem(at: dir) }
        let url = dir.appendingPathComponent("koru-save.json")
        // Nothing saved yet: a new game, nothing kept.
        XCTAssertNil(try KoruSaveFile.open(at: url, seed: 7, language: "fr").keptAside)
        // A damaged save: kept aside as it was, and a new game starts.
        try Data("{oops".utf8).write(to: url)
        let opened = try KoruSaveFile.open(at: url, seed: 7, language: "fr")
        let kept = try XCTUnwrap(opened.keptAside)
        XCTAssertEqual(try String(contentsOf: kept, encoding: .utf8), "{oops")
        XCTAssertEqual(try opened.game.state().placeName, "Le campement")
        // Written in one go, read back.
        try KoruSaveFile.write(opened.game, to: url)
        let back = try KoruSaveFile.open(at: url, seed: 0, language: "es")
        XCTAssertNil(back.keptAside)
        XCTAssertEqual(try back.game.state().placeName, "El campamento")
    }

    func testTheBagAndTheMap() throws {
        let game = try KoruGame(seed: 7, language: "fr")
        try playPrologue(game)
        let bag = try XCTUnwrap(try game.state().bag)
        XCTAssertEqual(bag.first?.pocket, "Baies")
        XCTAssertTrue(bag.allSatisfy { $0.count > 0 && !$0.help.isEmpty })
        let map = try XCTUnwrap(game.mapImage(size: 96, turn: 30))
        XCTAssertEqual(map.size, 96)
        XCTAssertEqual(map.rgba.count, 96 * 96 * 4)
        // Round: clear in the corner, drawn in the middle.
        XCTAssertEqual(map.rgba[3], 0)
        XCTAssertGreaterThan(map.rgba[(48 * 96 + 48) * 4 + 3], 200)
        // The big map: further around, another drawing.
        let big = try XCTUnwrap(game.mapImage(size: 96, turn: 30, radius: KoruGame.bigMapRadius))
        XCTAssertEqual(big.size, 96)
        XCTAssertNotEqual(big.rgba, map.rgba)
        // The places to go, one button each.
        let places = game.mapPlaces()
        XCTAssertGreaterThanOrEqual(places.count, 3)
        XCTAssertTrue(places.allSatisfy { $0.label.contains(" m ") })
        // The side of the screen each button's thing is on, in words.
        let state = try game.state()
        XCTAssertEqual(state.bearings?.count, 8)
        XCTAssertEqual(state.bearings?[6], "⬅️ à gauche")
        // The shelves of the bestiary: the first friend on its own, the others to find.
        XCTAssertEqual(state.shelves?.map(\.key), ["all", "friends", "seen", "unknown"])
        XCTAssertGreaterThanOrEqual(state.bestiary?.filter { $0.shelf == "friends" }.count ?? 0, 1)
        XCTAssertGreaterThan(state.bestiary?.filter { $0.shelf == "unknown" }.count ?? 0, 100)
        XCTAssertEqual(state.bestiary?.first { $0.shelf == "friends" }?.spoken?.hasPrefix("Koruval."), true)
        XCTAssertEqual(state.team.first?.spoken?.hasPrefix("Koruval, niveau "), true)
        XCTAssertEqual(state.goalsSpoken?.contains("Parle à Mamie Aroha"), true)
        let east = KoruAction(label: "", spoken: nil, command: .null, hasSpot: true, east: 10, north: 0)
        XCTAssertEqual(KoruGame.bearing(of: east, turn: 0), 2)
        XCTAssertEqual(KoruGame.bearing(of: east, turn: -90), 0)
    }

    func testTheSettingsScreenSectionBySection() throws {
        let game = try KoruGame(seed: 7, language: "fr")
        let state = try game.state()
        let rows = try XCTUnwrap(state.settingsScreen)
        XCTAssertEqual(rows.count, 17)
        XCTAssertEqual(rows.first?.groupName, "Commandes")
        XCTAssertTrue(rows.allSatisfy { !$0.name.isEmpty && $0.choices.filter(\.selected).count == 1 })
        // Four sections, each once.
        var sections: [String] = []
        for row in rows where sections.last != row.group { sections.append(row.group ?? "") }
        XCTAssertEqual(sections, ["controls", "comfort", "display", "game"])
        // A choice is played as it is offered.
        let edge = try XCTUnwrap(rows.first { $0.key == "edge_mark" })
        XCTAssertEqual(edge.groupName, "Affichage")
        // Each setting as the voice reads it: its name and its value first.
        XCTAssertEqual(edge.spoken?.hasPrefix("Repère sur le bord : Aucun. "), true)
        let after = try game.play(edge.choices[1]).state
        XCTAssertEqual(after.settings.edgeMark, "left")
        // The words of the interface, by the game's keys.
        XCTAssertEqual(after.label("story_recap"), "Relire l'histoire")
        XCTAssertFalse(after.label("break_time")?.isEmpty ?? true)
        XCTAssertNil(after.label("nothing_here"))
    }

    func testRefusesACommandThatDoesNotFit() throws {
        let game = try KoruGame(seed: 1)
        XCTAssertThrowsError(try game.play(.object(["type": .string("fight"), "slot": .number(0)])))
    }
}

import XCTest
@testable import KoruKit

final class KoruKitTests: XCTestCase {
    func testPlaysSavesAndLoads() throws {
        let game = try KoruGame(seed: 7, language: "fr")
        let state = try game.state()
        XCTAssertEqual(state.placeName, "Le campement")
        XCTAssertEqual(state.team.first?.name, "Fernu")
        XCTAssertEqual(state.teamSize, 7)
        XCTAssertEqual(state.bestiary?.count, 493)
        XCTAssertTrue(state.bestiary?.allSatisfy { !$0.key.isEmpty } ?? false)
        XCTAssertEqual(state.refuge?.count, 0)
        let go = try XCTUnwrap(state.actions.first { $0.command.type == "go" })
        let (events, after) = try game.play(go.command)
        XCTAssertEqual(after.place, "Meadow")
        XCTAssertTrue(events.contains { $0.text.contains("La prairie") })
        // Nothing to read aloud: the player has not asked for it.
        XCTAssertNil(game.speech)
        XCTAssertEqual(after.settings.readAloud, false)
        // The adventure at a glance, the story first.
        XCTAssertEqual(after.adventure?.count, 7)
        XCTAssertEqual(after.adventure?.first, "📖 Histoire\u{a0}: Chapitre 1 / 11")
        // Every tap plays, until "ignore repeated taps" is on.
        var settings = after.settings
        XCTAssertEqual(settings.repeatMs, 0)
        XCTAssertTrue(settings.countsTap(sinceMs: 10))
        settings.repeatMs = 500
        XCTAssertFalse(settings.countsTap(sinceMs: 10))
        XCTAssertTrue(settings.countsTap(sinceMs: 600))
        // No band along an edge until it is asked for.
        XCTAssertEqual(settings.edgeMark, "off")
        XCTAssertEqual(after.speechLang, "fr-FR")
        XCTAssertTrue(after.actions.allSatisfy { !($0.spoken ?? "").isEmpty })

        let saved = game.save()
        let again = try KoruGame(save: saved, language: "es")
        XCTAssertEqual(try again.state().placeName, "La pradera")
        XCTAssertThrowsError(try KoruGame(save: "{oops"))
    }

    func testTheBagAndTheMap() throws {
        let game = try KoruGame(seed: 7, language: "fr")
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
    }

    func testRefusesACommandThatDoesNotFit() throws {
        let game = try KoruGame(seed: 1)
        XCTAssertThrowsError(try game.play(.object(["type": .string("fight"), "slot": .number(0)])))
    }
}

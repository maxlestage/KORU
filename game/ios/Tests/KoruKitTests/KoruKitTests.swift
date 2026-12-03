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
        XCTAssertEqual(after.speechLang, "fr-FR")
        XCTAssertTrue(after.actions.allSatisfy { !($0.spoken ?? "").isEmpty })

        let saved = game.save()
        let again = try KoruGame(save: saved, language: "es")
        XCTAssertEqual(try again.state().placeName, "La pradera")
        XCTAssertThrowsError(try KoruGame(save: "{oops"))
    }

    func testRefusesACommandThatDoesNotFit() throws {
        let game = try KoruGame(seed: 1)
        XCTAssertThrowsError(try game.play(.object(["type": .string("fight"), "slot": .number(0)])))
    }
}

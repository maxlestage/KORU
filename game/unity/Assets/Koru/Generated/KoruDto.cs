// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;

namespace Koru
{
    // The shape of the JSON sent by the game (koru-ffi), for JsonUtility.

    [Serializable] public class KoruCreatureDto { public string key; public string name; public int stage; public int level; public int hp; public int max_hp; public int bond; public bool can_evolve; }
    [Serializable] public class KoruWildDto { public string key; public string name; public int level; public int hp; public int max_hp; public int trust; public bool resting; }
    [Serializable] public class KoruActionDto { public string label; public string command_json; }
    [Serializable] public class KoruQuestDto { public string title; public string goal; }
    [Serializable] public class KoruItemDto { public string name; public int count; }
    [Serializable] public class KoruSettingsDto { public string hand; public string text_speed; public int target_scale; public bool haptics; public bool reduce_motion; public bool high_contrast; public bool gentle; }
    [Serializable] public class KoruStateDto { public string place; public string place_name; public string zone_name; public bool in_battle; public KoruCreatureDto[] team; public KoruWildDto battle; public KoruItemDto[] inventory; public KoruQuestDto quest; public KoruSettingsDto settings; public KoruActionDto[] actions; }
    [Serializable] public class KoruEventDto { public string kind; public string text; }
    [Serializable] public class KoruResultDto { public bool ok; public string error; public KoruEventDto[] events; public KoruStateDto state; }
}

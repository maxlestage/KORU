// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;

namespace Koru
{
    // The shape of the JSON sent by the game and its presentation (koru-ffi), for JsonUtility.

    /// What a tap on the world means: commands (JSON strings) to try in order.
    [Serializable] public class KoruTapDto { public string[] list; }
    [Serializable] public class KoruPlaceDto { public string label; public float east; public float north; }
    [Serializable] public class KoruPlacesDto { public KoruPlaceDto[] list; }
    [Serializable] public class KoruCreatureDto { public string spoken; public string key; public string name; public string element; public int stage; public int level; public int hp; public int max_hp; public int bond; public bool can_evolve; public KoruActionDto[] actions; public int xp; public int xp_next; public string sex_name; public bool stowed; }
    [Serializable] public class KoruBeastDto { public string key; public string name; public string element; public string story; public string habitat; public string seek_json; public bool seen; public bool befriended; public int owned; public int stage; public string shelf; public string spoken; }
    [Serializable] public class KoruShelfDto { public string key; public string label; }
    [Serializable] public class KoruChoiceDto { public string label; public bool selected; public string command_json; }
    [Serializable] public class KoruSettingRowDto { public string key; public string name; public string help; public string group; public string group_name; public KoruChoiceDto[] choices; public string spoken; }
    [Serializable] public class KoruLabelsDto { public string creatures; public string team; public string refuge; public string bestiary; public string close; public string seen; public string friend; public string with_you; public string refuge_empty; public string settings; public string scan_choose; public string scan_next; public string raining; public string rainbow; public string xp; public string male; public string female; public string both; public string story_recap; public string listen_again; public string more_actions; public string camera_left; public string camera_right; public string camera_closer; public string camera_further; public string auto_walk; public string map; public string big_map; public string big_map_help; public string stowed; public string coins; public string badges; public string bag; public string bag_empty; public string bag_nothing_now; public string favors; public string break_time; public string break_ok; public string adventure; public string seek; public string shelf_all; public string shelf_friends; public string shelf_seen; public string shelf_unknown; public string shelf_empty; public string listen; }
    [Serializable] public class KoruWildDto { public string key; public string name; public int level; public int hp; public int max_hp; public int trust; public bool resting; public string sex_name; public string rival_team; }
    [Serializable] public class KoruActionDto { public string label; public string spoken; public string command_json; public bool has_spot; public float east; public float north; }
    [Serializable] public class KoruQuestDto { public string title; public string goal; public string[] recap; }
    [Serializable] public class KoruItemDto { public string name; public int count; }
    [Serializable] public class KoruSettingsDto { public string hand; public string text_speed; public int target_scale; public bool haptics; public bool reduce_motion; public bool high_contrast; public bool gentle; public bool hard; public bool scan; public int scan_ms; public bool read_aloud; public int break_min; public int repeat_ms; public int hold_ms; public string edge_mark; }
    [Serializable] public class KoruBagEntryDto { public string spoken; public string name; public string help; public string pocket; public int count; public KoruActionDto[] actions; }
    [Serializable] public class KoruStateDto { public string place; public string place_name; public string zone_name; public bool raining; public bool rainbow; public bool in_battle; public KoruCreatureDto[] team; public KoruCreatureDto[] refuge; public int team_size; public KoruBeastDto[] bestiary; public KoruLabelsDto labels; public KoruSettingRowDto[] settings_screen; public int text_delay_ms; public string speech_lang; public float speech_rate; public KoruWildDto battle; public KoruItemDto[] inventory; public int coins; public int badges; public string[] badge_list; public string[] favor_list; public string[] adventure; public KoruBagEntryDto[] bag; public KoruQuestDto quest; public KoruQuestDto story; public bool story_done; public KoruSettingsDto settings; public KoruActionDto[] actions; public string[] bearings; public KoruShelfDto[] shelves; public string goals_spoken; }
    [Serializable] public class KoruEventDto { public string kind; public string text; }
    [Serializable] public class KoruEffectDto { public string target; public int anim; public string particles; public int count; public float delay; public float duration; public bool haptic; }
    [Serializable] public class KoruSpeakDto { public string text; public string lang; public float rate; }
    [Serializable] public class KoruResultDto { public bool ok; public string error; public KoruEventDto[] events; public KoruEffectDto[] effects; public KoruSpeakDto speak; public KoruStateDto state; }
    [Serializable] public class KoruActorDto { public string role; public string species; public int stage; public float[] position; public float yaw; public float scale; public bool resting; }
    [Serializable] public class KoruCameraDto { public float[] position; public float[] target; public float fov; }
    [Serializable] public class KoruStageDto { public string place; public bool battle; public KoruActorDto[] actors; public KoruCameraDto camera; }
}

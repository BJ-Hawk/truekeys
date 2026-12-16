//! Readable names: categories, and the "one control = every action that belongs to it" table.
//!
//! A control claims raw action words (as written in [native]); every word it claims moves with it.
//! Words no control claims form a control per line ("the rest of this line"), so nothing is ever
//! hidden or lost.
//!
//! Ported from ClearW0lf's truekeys editor (GPL-3.0-or-later, used here under GPL-3.0), updated for
//! the current default truekeys.ini.

/// What a binding is for; it picks the keycap's colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Move,
    Action,
    Combat,
    Vehicle,
    Camera,
    Menu,
    Other,
}

impl Category {
    pub const ALL: [Category; 7] = [Category::Move, Category::Action, Category::Combat, Category::Vehicle, Category::Camera, Category::Menu, Category::Other];

    pub fn name(self) -> &'static str {
        match self {
            Category::Move => "Movement",
            Category::Action => "Actions",
            Category::Combat => "Combat",
            Category::Vehicle => "Vehicle",
            Category::Camera => "Camera and HUD",
            Category::Menu => "Menus and UI",
            Category::Other => "Other",
        }
    }

    /// The colour on the dark theme, as RGB.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Category::Move => [0x5a, 0xa2, 0xf0],
            Category::Action => [0xf0, 0xa8, 0x40],
            Category::Combat => [0xf0, 0x6a, 0x62],
            Category::Vehicle => [0x4c, 0xc2, 0x87],
            Category::Camera => [0x3f, 0xc3, 0xd1],
            Category::Menu => [0xa5, 0x85, 0xf5],
            Category::Other => [0x7d, 0x9c, 0xff],
        }
    }
}

/// A named control: the [native] actions that make one function.
#[derive(Debug)]
pub struct ControlDef {
    pub id: &'static str,
    pub label: &'static str,
    pub cat: Category,
    pub words: &'static [&'static str],
    /// The state that must have a key for it (else a warning).
    pub required: Option<&'static str>,
}

const fn c(id: &'static str, label: &'static str, cat: Category, words: &'static [&'static str], required: Option<&'static str>) -> ControlDef {
    ControlDef { id, label, cat, words, required }
}

use Category::*;

pub static CONTROLS: &[ControlDef] = &[
    // on foot
    c("jump", "Jump", Move, &["JUMP"], Some("foot")),
    c("crouch", "Crouch / dive", Move, &["DUCK", "DIVE"], None),
    c("rest", "Rest", Action, &["DYNAMIC_REST_SCENARIO"], None),
    c("sprint", "Sprint", Move, &["SPRINT", "VEH_PUSHBIKE_SPRINT_ALT"], None),
    c("enter_exit", "Enter / exit vehicle", Vehicle, &["ENTER", "QUICK_SWAP_WEAPON", "PARACHUTE_DETACH", "VEH_EXIT"], Some("foot")),
    c("interact", "Interact / talk / loot", Action, &["CONTEXT", "CONTEXT_Y", "LOOT", "TALK", "INTERACT_LOCKON_Y", "DYNAMIC_SCENARIO"], Some("foot")),
    c("pickup", "Pick up a weapon", Action, &["PICKUP"], None),
    c("cover", "Cover", Action, &["COVER"], None),
    c("reload", "Reload / grab", Combat, &["RELOAD", "MELEE_FIRE", "MELEE_FIRE_HOLD_ON", "MELEE_GRAPPLE", "MELEE_GRAPPLE_HOLD_ON", "MELEE_GRAPPLE_AUTO_GRAB", "MELEE_GRAPPLE_RELEASE"], None),
    c("wheel", "Weapon wheel (hold)", Combat, &["OPEN_WHEEL_MENU", "ID_34B"], None),
    c("throw", "Quick throw", Combat, &["QUICK_THROW", "QUICK_THROW_AIM"], None),
    c("detonate", "Detonate", Combat, &["DETONATE"], None),
    c("ping", "Ping", Camera, &["PING"], None),
    c("phone", "Phone", Menu, &["PHONE"], None),
    c("radar", "Minimap (hold: nearby places)", Camera, &["SELECT_RADAR_MODE", "MAINTAIN_RADAR_MODE", "REVEAL_HUD"], None),
    c("look_behind", "Look behind", Camera, &["LOOK_BEHIND"], None),
    c("map", "Map", Menu, &["MAP"], Some("foot")),
    c("switch_character", "Switch character", Action, &["SWITCH_CHARACTER"], None),
    c(
        "attack",
        "Attack / fire",
        Combat,
        &[
            "ATTACK", "DRAW_WEAPON", "MELEE_ATTACK", "MELEE_ATTACK_HOLD_ON", "MELEE_ATTACK_LIGHT", "MELEE_ATTACK_HEAVY", "MELEE_ATTACK_COMBO", "MELEE_GRAPPLE_ATTACK",
            "MELEE_GRAPPLE_ATTACK_HOLD_ON", "MELEE_GRAPPLE_ATTACK_LIGHT", "MELEE_GRAPPLE_ATTACK_HEAVY", "VEH_ATTACK", "VEH_CAR_ATTACK", "VEH_PASSENGER_ATTACK",
            "VEH_FLY_ATTACK", "VEH_PLANE_ATTACK", "VEH_BOAT_ATTACK", "VEH_ARTICULATED_ARM_ATTACHMENT",
        ],
        Some("foot"),
    ),
    c("aim", "Aim", Combat, &["AIM", "INTERACT_LOCKON", "MELEE_STRAFE", "VEH_AIM", "VEH_CAR_AIM", "VEH_PASSENGER_AIM", "VEH_BOAT_AIM", "VEH_PLANE_AIM"], Some("foot")),
    c("focus", "Focus mode", Combat, &["SPECIAL_ABILITY"], None),
    c("aim_sight", "Aim down the sight", Combat, &["ACCURATE_AIM"], None),
    c("camera_view", "Camera view", Camera, &["NEXT_CAMERA"], None),
    c("shoulder", "Switch shoulder", Combat, &["SWITCH_SHOULDER"], None),
    c("zoom_in", "Scope zoom in", Combat, &["SNIPER_ZOOM_IN_SECONDARY"], None),
    c("zoom_out", "Scope zoom out", Combat, &["SNIPER_ZOOM_OUT_SECONDARY"], None),
    // vehicles
    c("horn", "Horn", Vehicle, &["VEH_HORN"], None),
    c("headlights", "Headlights / shuffle seat / bell", Vehicle, &["VEH_HEADLIGHT_NEXT", "VEH_SHUFFLE", "VEH_PUSHBIKE_BELL"], None),
    c("veh_duck", "Duck in vehicle", Vehicle, &["VEH_DUCK"], None),
    c("handbrake", "Handbrake", Vehicle, &["VEH_HANDBRAKE", "VEH_HANDBRAKE_ALT", "VEH_PUSHBIKE_JUMP"], None),
    c("boost", "Car boost", Vehicle, &["VEH_CAR_BOOST"], None),
    c("boat_accel", "Boat accelerate", Vehicle, &["VEH_BOAT_ACCELERATE", "VEH_OAR_DRIVEN_BOAT_ACCELERATE"], None),
    c("throttle_up", "Aircraft throttle up", Vehicle, &["VEH_FLY_THROTTLE_UP", "VEH_PLANE_THROTTLE_UP"], None),
    c("throttle_down", "Aircraft throttle down", Vehicle, &["VEH_FLY_THROTTLE_DOWN", "VEH_PLANE_THROTTLE_DOWN"], None),
    c("brake", "Brake / reverse", Vehicle, &["VEH_BRAKE", "VEH_CAR_BRAKE", "VEH_BOAT_BRAKE", "VEH_PUSHBIKE_FRONT_BRAKE"], None),
    c("rear_brake", "Bicycle rear brake", Vehicle, &["VEH_PUSHBIKE_REAR_BRAKE"], None),
    c("yaw_left", "Aircraft yaw left", Vehicle, &["VEH_FLY_YAW_LEFT", "VEH_PLANE_YAW_LEFT"], None),
    c("yaw_right", "Aircraft yaw right", Vehicle, &["VEH_FLY_YAW_RIGHT", "VEH_PLANE_YAW_RIGHT"], None),
    c("vertical_flight", "Vertical flight mode", Vehicle, &["VEH_FLY_VERTICAL_FLIGHT_MODE"], None),
    c("target_left", "Select target left", Vehicle, &["VEH_FLY_SELECT_TARGET_LEFT"], None),
    c("target_right", "Select target right", Vehicle, &["VEH_FLY_SELECT_TARGET_RIGHT"], None),
    c("veh_melee", "Vehicle melee / reload", Vehicle, &["VEHICLE_MELEE", "VEH_RELOAD"], None),
    c("lock_on_veh", "Lock on from a vehicle", Vehicle, &["INTERACT_LOCKON_VEH"], None),
    // menus
    c("pause", "Pause", Menu, &["FRONTEND_PAUSE"], Some("menu")),
    c("accept", "Accept", Menu, &["FRONTEND_ACCEPT", "GAME_MENU_ACCEPT", "FRONTEND_RDOWN", "SKIP_CUTSCENE"], Some("menu")),
    c("back", "Back / cancel", Menu, &["FRONTEND_CANCEL", "GAME_MENU_CANCEL", "FRONTEND_RRIGHT"], Some("menu")),
    c("tab_left", "Previous tab", Menu, &["FRONTEND_LB", "GAME_MENU_TAB_LEFT"], None),
    c("tab_right", "Next tab", Menu, &["FRONTEND_RB", "GAME_MENU_TAB_RIGHT"], None),
    c("menu_option", "Option (X)", Menu, &["FRONTEND_X", "FRONTEND_RLEFT", "GAME_MENU_OPTION"], None),
    c("menu_delete", "Delete", Menu, &["FRONTEND_DELETE"], None),
    c("menu_up", "Menu up", Menu, &["GAME_MENU_STICK_UP", "FRONTEND_NAV_UP"], None),
    c("menu_down", "Menu down", Menu, &["GAME_MENU_STICK_DOWN", "FRONTEND_NAV_DOWN"], None),
    c("menu_left", "Menu left", Menu, &["GAME_MENU_STICK_LEFT", "FRONTEND_NAV_LEFT", "SHOP_MENU_STICK_LEFT", "SHOP_MENU_LEFT"], None),
    c("menu_right", "Menu right", Menu, &["GAME_MENU_STICK_RIGHT", "FRONTEND_NAV_RIGHT", "SHOP_MENU_STICK_RIGHT", "SHOP_MENU_RIGHT"], None),
];

/// The control that claims an action word (upper case, no INPUT_).
pub fn control_of_word(word: &str) -> Option<&'static ControlDef> {
    CONTROLS.iter().find(|c| c.words.iter().any(|w| w.eq_ignore_ascii_case(word)))
}

pub fn control_by_id(id: &str) -> Option<&'static ControlDef> {
    CONTROLS.iter().find(|c| c.id == id)
}

/// The readable name and category of a `@GROUP` used in a section.
pub fn group_label(word: &str) -> Option<(&'static str, Category)> {
    Some(match word.to_ascii_uppercase().as_str() {
        "@LS_UP" => ("Move forward", Move),
        "@LS_DOWN" => ("Move backward", Move),
        "@LS_LEFT" => ("Move left", Move),
        "@LS_RIGHT" => ("Move right", Move),
        "@STEER_LEFT" => ("Steer left", Vehicle),
        "@STEER_RIGHT" => ("Steer right", Vehicle),
        "@PITCH_DOWN" => ("Aircraft pitch down", Vehicle),
        "@PITCH_UP" => ("Aircraft pitch up", Vehicle),
        "@ROLL_LEFT" => ("Aircraft roll left", Vehicle),
        "@ROLL_RIGHT" => ("Aircraft roll right", Vehicle),
        "@LEAN_FORWARD" => ("Lean forward", Vehicle),
        "@LEAN_BACK" => ("Lean back", Vehicle),
        "@ACCEPT" => ("Accept", Menu),
        "@BACK" => ("Back", Menu),
        _ => return None,
    })
}

/// Readable names for actions the default's sections use directly (layers such as the weapon
/// wheel, the radio and the pool table), where the plain name reads badly.
pub fn section_action_label(action: &str) -> Option<&'static str> {
    Some(match action {
        "HUD_QUICK_SELECT_PREV_ITEM" => "Previous item in the slot",
        "HUD_QUICK_SELECT_NEXT_ITEM" => "Next item in the slot",
        "HUD_QUICK_SELECT_QUICK_USE_RDOWN" => "Use / equip the hovered item",
        "HUD_QUICK_SELECT_QUICK_USE_PRIMARY" => "Quick use (pills / suppressor / episodes)",
        "HUD_QUICK_SELECT_QUICK_USE_SECONDARY" => "Quick use (adrenaline)",
        "HUD_QUICK_SELECT_NEXT_WHEEL" => "Equipment / items view",
        "HUD_QUICK_SELECT_AUDIO_SELECTION_PREV" => "Previous station",
        "HUD_QUICK_SELECT_AUDIO_SELECTION_NEXT" => "Next station",
        "HUD_QUICK_SELECT_STICK_UP" => "List up",
        "HUD_QUICK_SELECT_STICK_DOWN" => "List down",
        "VEH_SELECT_PREV_WEAPON" | "VEH_FLY_SELECT_PREV_WEAPON" => "Previous vehicle weapon",
        "VEH_SELECT_NEXT_WEAPON" | "VEH_FLY_SELECT_NEXT_WEAPON" => "Next vehicle weapon",
        "VEH_ACCELERATE" | "VEH_CAR_ACCELERATE" => "Accelerate",
        "VEH_PUSHBIKE_PEDAL" | "VEH_PUSHBIKE_PEDAL_ALT" => "Pedal",
        "INTERACT_LOCKON_POS" | "INTERACT_POS" => "Greet / friendly reply",
        "INTERACT_LOCKON_NEG" | "INTERACT_NEG" => "Taunt / unfriendly reply",
        "MELEE_ATTACK" => "Melee attack",
        _ => return None,
    })
}

/// "VEH_PUSHBIKE_FRONT_BRAKE" -> "Pushbike front brake".
pub fn prettify(word: &str) -> String {
    let bare = word.trim_start_matches("INPUT_");
    let bare = bare.split('*').next().unwrap_or(bare);
    if let Some(l) = super::actions::label_of(bare) {
        return l.to_string();
    }
    prettify_raw(word)
}

/// [`prettify`] from the name alone (no catalogue).
pub fn prettify_raw(word: &str) -> String {
    let w = word.strip_prefix("INPUT_").unwrap_or(word);
    let w = w.split('*').next().unwrap_or(w);
    let mut w = w;
    for p in ["VEH_", "FRONTEND_", "GAME_MENU_", "MAP_MENU_", "HUD_QUICK_SELECT_", "RADIAL_MENU_", "MINIGAME_"] {
        if let Some(r) = w.strip_prefix(p) {
            w = r;
            break;
        }
    }
    if let Some(hex) = w.strip_prefix("ID_").filter(|h| !h.is_empty() && h.bytes().all(|c| c.is_ascii_hexdigit())) {
        return format!("Unnamed action {}", hex.to_ascii_uppercase());
    }
    let s = w.to_ascii_lowercase().replace('_', " ");
    let s = s.trim();
    let mut ch = s.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().chain(ch).collect(),
        None => word.to_string(),
    }
}

/// Which kind of state an action belongs to, by its name. None: decided by the [native] block it
/// sits in. Kinds: boat, air, bicycle, vehicle, parachute, lockpick, wheel, menu.
pub fn class_of_word(word: &str) -> Option<&'static str> {
    let w = word.to_ascii_uppercase();
    let w = w.split('*').next().unwrap_or("");
    let any = |ps: &[&str]| ps.iter().any(|p| w.starts_with(p));
    if any(&["VEH_BOAT_", "VEH_OAR_"]) {
        Some("boat")
    } else if any(&["VEH_FLY_", "VEH_PLANE_"]) {
        Some("air")
    } else if any(&["VEH_PUSHBIKE_"]) {
        Some("bicycle")
    } else if any(&["VEH_", "VEHICLE_", "INTERACT_LOCKON_VEH"]) {
        Some("vehicle")
    } else if any(&["PARACHUTE_"]) {
        Some("parachute")
    } else if any(&["LOCKPICK_", "MINIGAME_", "SCRIPT_", "ROBBERY_", "RACE_"]) {
        Some("lockpick")
    } else if any(&["RADIAL_MENU", "HUD_QUICK_SELECT"]) {
        Some("wheel")
    } else if any(&[
        "FRONTEND_", "GAME_MENU_", "MAP_MENU_", "SHOP_", "FEED_", "PHONE_NOTIFICATION", "HUD_CARD", "HUD_STATS", "POI_", "DOCUMENT_", "PROMPT_",
    ]) {
        Some("menu")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_read_well() {
        // From the name alone, and through the action catalogue.
        assert_eq!(prettify_raw("VEH_PUSHBIKE_FRONT_BRAKE"), "Pushbike front brake");
        assert_eq!(prettify_raw("ID_2a6"), "Unnamed action 2A6");
        assert_eq!(prettify_raw("INPUT_MOVE_UD*-1"), "Move ud");
        assert_eq!(prettify("VEH_PUSHBIKE_FRONT_BRAKE"), "Front brake");
        assert!(!prettify("INPUT_MOVE_UD*-1").contains(" ud"), "{}", prettify("MOVE_UD"));
        assert!(!prettify("ID_2A6").starts_with("Unnamed action"));
        assert_eq!(class_of_word("VEH_FLY_YAW_LEFT"), Some("air"));
        assert_eq!(class_of_word("JUMP"), None);
        assert_eq!(control_of_word("dive").map(|c| c.id), Some("crouch"));
        // a word belongs to one control only
        for c in CONTROLS {
            for w in c.words {
                assert_eq!(control_of_word(w).map(|x| x.id), Some(c.id), "{w}");
            }
        }
    }
}

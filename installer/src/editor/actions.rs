//! Every game action the app can offer: the game's action table (data/actions.tsv: index, hash,
//! INPUT_ name, blank when unknown) with a readable label, a category, where it works and what it
//! does (installer/src/editor/actions.tsv, written from truekeys.ini's notes, the repo's research
//! and the same-named GTA V / RDR2 controls).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::labels::{prettify_raw, Category};

#[derive(Clone, Debug)]
pub struct ActionInfo {
    /// Index in the game's action table.
    pub index: u16,
    /// As truekeys.ini writes it: the INPUT_ name without INPUT_, or ID_<HEX> for unnamed ones.
    pub name: String,
    pub label: String,
    pub cat: Category,
    /// Where it works ("foot", "vehicle", "menu", "minigame", ..., or "any").
    pub context: String,
    /// What it does (empty when nothing is known).
    pub purpose: String,
    /// The game's table has a name for it.
    pub named: bool,
    /// The purpose is only a guess from the name (not from the repo or a known control).
    pub guess: bool,
}

static TABLE: &str = include_str!("../../../data/actions.tsv");
static LABELS: &str = include_str!("actions.tsv");

fn category(s: &str) -> Category {
    match s {
        "move" => Category::Move,
        "combat" => Category::Combat,
        "vehicle" => Category::Vehicle,
        "camera" => Category::Camera,
        "menu" => Category::Menu,
        "action" | "minigame" => Category::Action,
        _ => Category::Other,
    }
}

/// Every action: the named ones, then the unnamed ones that have a label.
pub fn all() -> &'static [ActionInfo] {
    static ALL: OnceLock<Vec<ActionInfo>> = OnceLock::new();
    ALL.get_or_init(|| {
        // index	name	label	category	context	purpose	source
        // By table index: a row written as ID_<hex> still belongs to the action once it has a name.
        let mut labels: BTreeMap<u16, (String, Category, String, String, bool)> = BTreeMap::new();
        for line in LABELS.lines().skip(1) {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(index) = f.first().and_then(|i| u16::from_str_radix(i.trim_start_matches("0x"), 16).ok()) else { continue };
            if f.len() >= 6 && !f[1].is_empty() {
                labels.insert(index, (f[2].to_string(), category(f[3]), f[4].to_string(), f[5].to_string(), f.get(6).is_some_and(|s| s.trim() == "guess")));
            }
        }
        let mut out = Vec::new();
        for line in TABLE.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(index) = f.first().and_then(|i| u16::from_str_radix(i.trim_start_matches("0x"), 16).ok()) else { continue };
            let named = f.get(2).is_some_and(|n| !n.trim().is_empty());
            let name = if named { f[2].trim().trim_start_matches("INPUT_").to_string() } else { format!("ID_{index:X}") };
            let known = labels.get(&index).cloned();
            if !named && known.is_none() {
                continue;
            }
            let (label, cat, context, purpose, guess) = known.unwrap_or_else(|| (prettify_raw(&name), Category::Other, "any".into(), String::new(), true));
            out.push(ActionInfo { index, name, label, cat, context, purpose, named, guess });
        }
        out
    })
}

/// An action by the name truekeys.ini uses (with or without INPUT_, any case). `ID_<hex>` finds the
/// action at that index, by its name when it has one now.
pub fn find(name: &str) -> Option<&'static ActionInfo> {
    static BY_NAME: OnceLock<BTreeMap<String, usize>> = OnceLock::new();
    static BY_INDEX: OnceLock<BTreeMap<u16, usize>> = OnceLock::new();
    let map = BY_NAME.get_or_init(|| all().iter().enumerate().map(|(i, a)| (a.name.to_ascii_uppercase(), i)).collect());
    let key = name.trim().trim_start_matches("INPUT_").to_ascii_uppercase();
    if let Some(&i) = map.get(&key) {
        return Some(&all()[i]);
    }
    let index = key.strip_prefix("ID_").and_then(|h| u16::from_str_radix(h, 16).ok())?;
    let by_index = BY_INDEX.get_or_init(|| all().iter().enumerate().map(|(i, a)| (a.index, i)).collect());
    by_index.get(&index).map(|&i| &all()[i])
}

/// The readable label of an action word (`ATTACK`, `ID_2A6`), when the catalogue knows it.
pub fn label_of(name: &str) -> Option<&'static str> {
    find(name).filter(|a| a.named || !a.purpose.is_empty() || !a.label.starts_with("Unnamed")).map(|a| a.label.as_str())
}

/// Actions matching `query` (label, name or purpose; every word must match), the ones that work
/// in one of `contexts` first.
pub fn search(query: &str, contexts: &[&str]) -> Vec<&'static ActionInfo> {
    let words: Vec<String> = query.split_whitespace().map(str::to_ascii_lowercase).collect();
    let mut hits: Vec<(u8, &ActionInfo)> = all()
        .iter()
        .filter(|a| {
            let hay = format!("{} {} {} {}", a.label, a.name, a.purpose, a.context).to_ascii_lowercase();
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .map(|a| {
            let here = contexts.iter().any(|c| a.context.split([',', ' ', '/']).any(|x| x == *c)) || a.context == "any";
            (if here { 0 } else { 1 } + if a.named { 0 } else { 2 }, a)
        })
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.label.cmp(&b.1.label)));
    hits.into_iter().map(|(_, a)| a).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_loads_and_finds_names() {
        assert!(all().len() >= 784);
        assert_eq!(find("INPUT_JUMP").unwrap().name, "JUMP");
        assert_eq!(find("jump").unwrap().index, find("JUMP").unwrap().index);
        assert!(find("NOT_AN_ACTION").is_none());
        // Every named action and the unnamed ones the default uses have a label of their own.
        assert!(all().iter().filter(|a| a.named).all(|a| !a.purpose.is_empty()));
        assert_eq!(find("ID_132").unwrap().name, "VEH_ARTICULATED_ARM_MOVE_UD");
        for w in ["ID_34B", "ID_132", "ID_2A6", "ID_290"] {
            assert!(find(w).is_some_and(|a| !a.label.starts_with("Unnamed action")), "{w}");
        }
        let s = search("accelerate", &["vehicle"]);
        assert!(s.iter().any(|a| a.name == "VEH_ACCELERATE"), "{:?}", s.iter().map(|a| &a.name).collect::<Vec<_>>());
    }
}

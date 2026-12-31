//! The models of the Live Client Data API.
//!
//! The names of the fields match the JSON from Riot. Most fields have a default
//! value that is used if the client does not return them.

use rustc_hash::FxHashMap;

/// The response of `/liveclientdata/allgamedata`.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllGameData {
    /// The data of the local player.
    pub active_player: ActivePlayer,
    /// The players in the game, including bots.
    pub all_players: Vec<Player>,
    /// The events of the game.
    pub events: EventData,
    /// The statistics of the game.
    pub game_data: GameStats,
}

/// The data of the local player.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivePlayer {
    /// The abilities of the player.
    #[serde(default)]
    pub abilities: Option<Abilities>,
    /// The statistics of the champion, by the name that Riot uses.
    #[serde(default)]
    pub champion_stats: FxHashMap<String, f64>,
    /// The current gold of the player.
    #[serde(default)]
    pub current_gold: f64,
    /// The rune page of the player.
    #[serde(default)]
    pub full_runes: Option<FullRunes>,
    /// The level of the champion.
    #[serde(default)]
    pub level: i32,
    /// The Riot ID of the player, if it is returned by the client.
    #[serde(default)]
    pub riot_id: Option<String>,
    /// The name of the player, if it is returned by the client.
    #[serde(default)]
    pub summoner_name: Option<String>,
}

/// The abilities of the local player.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Abilities {
    /// The passive ability.
    #[serde(rename = "Passive")]
    pub passive: Ability,
    /// The Q ability.
    #[serde(rename = "Q")]
    pub q: Ability,
    /// The W ability.
    #[serde(rename = "W")]
    pub w: Ability,
    /// The E ability.
    #[serde(rename = "E")]
    pub e: Ability,
    /// The R ability.
    #[serde(rename = "R")]
    pub r: Ability,
}

/// An ability of a champion.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ability {
    /// The current rank of the ability.
    #[serde(default)]
    pub ability_level: i32,
    /// The name of the ability.
    #[serde(default)]
    pub display_name: String,
    /// The internal ID of the ability.
    #[serde(default)]
    pub id: String,
}

/// The rune page of the local player.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FullRunes {
    /// The runes of the player.
    #[serde(default)]
    pub general_runes: Vec<Rune>,
    /// The keystone.
    pub keystone: Rune,
    /// The primary rune tree.
    pub primary_rune_tree: Rune,
    /// The secondary rune tree.
    pub secondary_rune_tree: Rune,
    /// The stat shards.
    #[serde(default)]
    pub stat_runes: Vec<StatRune>,
}

/// A rune or a rune tree.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rune {
    /// The name of the rune.
    #[serde(default)]
    pub display_name: String,
    /// The ID of the rune.
    #[serde(default)]
    pub id: i64,
    /// The key of the description.
    #[serde(default)]
    pub raw_description: String,
}

/// A stat shard.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatRune {
    /// The ID of the stat shard.
    #[serde(default)]
    pub id: i64,
    /// The key of the description.
    #[serde(default)]
    pub raw_description: String,
}

/// A player in the game.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    /// The name of the champion.
    #[serde(default)]
    pub champion_name: String,
    /// Whether the player is a bot.
    #[serde(default)]
    pub is_bot: bool,
    /// Whether the player is dead.
    #[serde(default)]
    pub is_dead: bool,
    /// The items of the player.
    #[serde(default)]
    pub items: Vec<Item>,
    /// The level of the champion.
    #[serde(default)]
    pub level: i32,
    /// The lane or the role of the player.
    #[serde(default)]
    pub position: String,
    /// The internal name of the champion.
    #[serde(default)]
    pub raw_champion_name: String,
    /// The time until the player respawns in seconds. It is zero if the player
    /// is alive.
    #[serde(default)]
    pub respawn_timer: f64,
    /// The Riot ID of the player, if it is returned by the client.
    #[serde(default)]
    pub riot_id: Option<String>,
    /// The scores of the player.
    pub scores: Scores,
    /// The name of the player, if it is returned by the client.
    #[serde(default)]
    pub summoner_name: Option<String>,
    /// The team of the player, `ORDER` or `CHAOS`.
    #[serde(default)]
    pub team: String,
}

/// An item of a player.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    /// The number of items in the stack.
    #[serde(default)]
    pub count: i32,
    /// The name of the item.
    #[serde(default)]
    pub display_name: String,
    /// The ID of the item.
    #[serde(default)]
    pub item_id: i64,
    /// The price of the item.
    #[serde(default)]
    pub price: i32,
    /// The index of the inventory slot.
    #[serde(default)]
    pub slot: i32,
}

/// The scores of a player.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Scores {
    /// The number of assists.
    #[serde(default)]
    pub assists: i32,
    /// The number of minions and monsters that were killed.
    #[serde(default)]
    pub creep_score: i32,
    /// The number of deaths.
    #[serde(default)]
    pub deaths: i32,
    /// The number of kills.
    #[serde(default)]
    pub kills: i32,
    /// The vision score.
    #[serde(default)]
    pub ward_score: f64,
}

/// The events of the game.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct EventData {
    /// The events in the order that they occurred.
    #[serde(rename = "Events", default)]
    pub events: Vec<Event>,
}

/// An event of the game, such as a kill.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct Event {
    /// The ID of the event.
    #[serde(rename = "EventID", default)]
    pub event_id: i64,
    /// The name of the event, such as `ChampionKill`.
    #[serde(rename = "EventName", default)]
    pub event_name: String,
    /// The time of the event in seconds.
    #[serde(rename = "EventTime", default)]
    pub event_time: f64,
    /// The other fields of the event, such as the names of the players.
    #[serde(flatten)]
    pub extra: FxHashMap<String, serde_json::Value>,
}

/// The statistics of the game.
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStats {
    /// The game mode, such as `CLASSIC`.
    #[serde(default)]
    pub game_mode: String,
    /// The duration of the game in seconds.
    #[serde(default)]
    pub game_time: f64,
    /// The name of the map.
    #[serde(default)]
    pub map_name: String,
    /// The ID of the map.
    #[serde(default)]
    pub map_number: i32,
    /// The terrain of the map.
    #[serde(default)]
    pub map_terrain: String,
}

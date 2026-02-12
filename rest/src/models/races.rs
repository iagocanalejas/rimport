use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapedRace {
    pub name: String,
    pub date: String,
    pub day: i32,
    pub modality: String,
    pub r#type: String, // 'type' is a reserved keyword in Rust
    pub league: Option<String>,
    pub town: Option<String>,
    pub organizer: Option<String>,
    pub sponsor: Option<String>,

    pub normalized_names: Vec<(String, Option<i32>)>,

    pub race_ids: Vec<String>,
    pub url: String,
    pub datasource: String,
    pub gender: Option<String>,
    pub category: Option<String>,

    pub participants: Vec<ScrapedParticipant>,

    pub race_notes: Option<String>,
    pub race_laps: Option<i32>,
    pub race_lanes: Option<i32>,
    pub cancelled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapedParticipant {
    pub gender: String,
    pub category: String,
    pub club_name: String,
    pub lane: Option<i32>,
    pub series: Option<i32>,
    pub laps: Vec<String>,
    pub distance: Option<i32>,
    pub handicap: Option<String>,
    pub retired: bool,
    pub absent: bool,
    pub guest: bool,
    pub participant: String,

    pub penalty: Option<ScrapedPenalty>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScrapedPenalty {
    pub disqualification: bool,
    pub reason: Option<String>,
    pub penalty: i32,
}

use serde::Serialize;

use crate::models::races::ScrapedRace;

#[derive(Serialize)]
pub struct Race {}

pub fn find_race_matches(race: &ScrapedRace) -> Vec<Race> {
    vec![] // TODO: Implement actual matching logic
}

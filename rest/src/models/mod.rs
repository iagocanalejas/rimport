pub mod races;

use serde::Serialize;
use sqlx::PgPool;
use strum::{Display, EnumString};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

#[derive(Serialize, EnumString, Display, Debug, Clone)]
#[strum(serialize_all = "lowercase", ascii_case_insensitive)]
pub enum Datasource {
    Traineras,
    Act,
    Lgt,
    Arc,
    Ete,
}

impl<'de> serde::Deserialize<'de> for Datasource {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        std::str::FromStr::from_str(&s).map_err(serde::de::Error::custom)
    }
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

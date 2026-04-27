use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDraft {
    pub name: String,
    pub track: String,
    pub car: String,
    pub duration_hours: f64,
    pub driver_count: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LiveSnapshot {
    pub session_id: Option<String>,
    pub driver_name: Option<String>,
    pub track: Option<String>,
    pub car: Option<String>,
    pub lap_time: Option<f64>,
    pub sector1: Option<f64>,
    pub sector2: Option<f64>,
    pub sector3: Option<f64>,
    pub fuel_liters: Option<f64>,
    pub fuel_per_lap: Option<f64>,
    pub tyre_wear: Option<f64>,
    pub warnings: Option<i64>,
    pub weather: Option<String>,
    pub strategy_mode: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RaceAlert {
    pub level: String,
    pub title: String,
    pub message: String,
}

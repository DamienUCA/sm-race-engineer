use crate::models::LiveSnapshot;

/// Première version volontairement sûre : retourne un snapshot de démo.
/// Étape suivante : brancher ici la lecture shared memory LMU/rFactor2.
pub fn read_snapshot() -> LiveSnapshot {
    LiveSnapshot {
        session_id: Some("DEMO-LIVE".to_string()),
        driver_name: Some("Pilote local".to_string()),
        track: Some("Monza".to_string()),
        car: Some("Lexus LMGT3".to_string()),
        lap_time: Some(108.420),
        sector1: Some(35.120),
        sector2: Some(37.810),
        sector3: Some(35.490),
        fuel_liters: Some(42.0),
        fuel_per_lap: Some(2.72),
        tyre_wear: Some(31.0),
        warnings: Some(1),
        weather: Some("dry".to_string()),
        strategy_mode: Some("normal".to_string()),
    }
}

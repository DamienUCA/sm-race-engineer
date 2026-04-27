use crate::models::{LiveSnapshot, RaceAlert};

pub fn compute_alerts(snapshot: &LiveSnapshot) -> Vec<RaceAlert> {
    let mut alerts = Vec::new();

    if let Some(fuel_per_lap) = snapshot.fuel_per_lap {
        if fuel_per_lap >= 2.90 {
            alerts.push(critical("Conso élevée", format!("{fuel_per_lap:.2} L/tour : lift ou mode safe recommandé.")));
        } else if fuel_per_lap >= 2.75 {
            alerts.push(warning("Conso à surveiller", format!("{fuel_per_lap:.2} L/tour : proche du seuil haut.")));
        }
    }

    if let Some(tyre_wear) = snapshot.tyre_wear {
        if tyre_wear >= 70.0 {
            alerts.push(critical("Usure pneus critique", format!("{tyre_wear:.0}% : pit ou rythme safe à envisager.")));
        } else if tyre_wear >= 50.0 {
            alerts.push(warning("Usure pneus élevée", format!("{tyre_wear:.0}% : surveiller la chute chrono.")));
        }
    }

    if let Some(warnings) = snapshot.warnings {
        if warnings >= 3 {
            alerts.push(critical("Track limits danger", format!("{warnings} warnings : risque pénalité.")));
        } else if warnings >= 2 {
            alerts.push(warning("Track limits", format!("{warnings} warnings : sécuriser les sorties.")));
        }
    }

    alerts
}

fn warning(title: &str, message: String) -> RaceAlert {
    RaceAlert { level: "warning".into(), title: title.into(), message }
}

fn critical(title: &str, message: String) -> RaceAlert {
    RaceAlert { level: "critical".into(), title: title.into(), message }
}

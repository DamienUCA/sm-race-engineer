# Architecture technique

## Modules

### Frontend

- `src/pages/DashboardLive.tsx` : vue ingénieur live
- `src/pages/LineupBuilder.tsx` : création line-up manuelle + future auto-détection
- `src/pages/DriverAnalysis.tsx` : analyse pilote + agent
- `src/pages/RaceAnalysis.tsx` : analyse post-course
- `src/pages/StrategySimulator.tsx` : simulation 8H
- `src/pages/Settings.tsx` : réglages connecteur LMU

### Backend Rust

- `db` : SQLite + migrations
- `lmu/results_importer.rs` : import fichiers Results
- `lmu/live_connector.rs` : live telemetry/shared memory
- `analysis/live_alerts.rs` : alertes critiques
- `analysis/lift_audio.rs` : signal sonore lift

## Tables principales

- drivers
- events
- sessions
- laps
- pitstops
- track_limits
- setup_feedback
- lift_zones
- analysis_reports

## Principe d'évolution

Le MVP doit d'abord maîtriser l'import post-session, car il permet déjà :

- analyse pilotes
- homogénéisation line-up
- analyse course
- comparaison adversaires
- génération des rapports

Le live shared memory vient ensuite pour :

- dashboard live
- stratégie adaptative
- signal sonore lift

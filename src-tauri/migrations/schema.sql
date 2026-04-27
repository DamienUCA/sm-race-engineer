CREATE TABLE IF NOT EXISTS drivers (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL UNIQUE,
  role TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  track TEXT NOT NULL,
  car TEXT NOT NULL,
  duration_hours REAL NOT NULL,
  driver_count INTEGER NOT NULL,
  notes TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS sessions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  external_session_id TEXT,
  event_id INTEGER,
  track TEXT,
  car TEXT,
  session_type TEXT,
  started_at TEXT,
  source_file TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  FOREIGN KEY(event_id) REFERENCES events(id)
);

CREATE TABLE IF NOT EXISTS laps (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id INTEGER NOT NULL,
  driver_name TEXT NOT NULL,
  lap_number INTEGER NOT NULL,
  lap_time_ms INTEGER,
  sector1_ms INTEGER,
  sector2_ms INTEGER,
  sector3_ms INTEGER,
  fuel_liters REAL,
  tyre_wear REAL,
  position INTEGER,
  is_pit_lap INTEGER NOT NULL DEFAULT 0,
  FOREIGN KEY(session_id) REFERENCES sessions(id)
);

CREATE TABLE IF NOT EXISTS pitstops (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id INTEGER NOT NULL,
  driver_name TEXT NOT NULL,
  lap_number INTEGER,
  pit_time_ms INTEGER,
  stationary_time_ms INTEGER,
  FOREIGN KEY(session_id) REFERENCES sessions(id)
);

CREATE TABLE IF NOT EXISTS track_limits (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id INTEGER NOT NULL,
  driver_name TEXT NOT NULL,
  lap_number INTEGER,
  corner TEXT,
  severity TEXT,
  note TEXT,
  FOREIGN KEY(session_id) REFERENCES sessions(id)
);

CREATE TABLE IF NOT EXISTS setup_feedback (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id INTEGER,
  driver_name TEXT NOT NULL,
  setup_name TEXT,
  understeer_entry INTEGER,
  understeer_mid INTEGER,
  understeer_exit INTEGER,
  oversteer_entry INTEGER,
  oversteer_mid INTEGER,
  oversteer_exit INTEGER,
  braking_stability INTEGER,
  traction INTEGER,
  main_issue TEXT,
  driver_note TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS lift_zones (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  track TEXT NOT NULL,
  corner TEXT NOT NULL,
  start_distance_m REAL,
  duration_ms INTEGER,
  target_speed_kph REAL,
  expected_fuel_saving_l REAL,
  expected_delta_ms INTEGER,
  enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS analysis_reports (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id INTEGER,
  driver_name TEXT,
  strengths TEXT,
  improvements TEXT,
  critical_points TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

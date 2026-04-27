export type StrategyMode = 'push' | 'normal' | 'safe';
export type WeatherState = 'dry' | 'damp' | 'light_rain' | 'heavy_rain';

export interface Driver {
  id: number;
  name: string;
  role?: string;
}

export interface EventDraft {
  name: string;
  track: string;
  car: string;
  durationHours: number;
  driverCount: 2 | 3;
  notes?: string;
}

export interface LiveSnapshot {
  sessionId?: string;
  driverName?: string;
  track?: string;
  car?: string;
  lapTime?: number;
  sector1?: number;
  sector2?: number;
  sector3?: number;
  fuelLiters?: number;
  fuelPerLap?: number;
  tyreWear?: number;
  warnings?: number;
  weather?: WeatherState;
  strategyMode?: StrategyMode;
}

export interface RaceAlert {
  level: 'ok' | 'warning' | 'critical';
  title: string;
  message: string;
}

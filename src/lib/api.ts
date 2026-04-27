import { invoke } from '@tauri-apps/api/core';
import type { EventDraft, LiveSnapshot, RaceAlert } from '../types/domain';

export async function initApp(): Promise<void> {
  return invoke('init_app');
}

export async function createEvent(event: EventDraft): Promise<number> {
  return invoke('create_event', { event });
}

export async function scanLmuResultsFolder(path?: string): Promise<number> {
  return invoke('scan_lmu_results_folder', { path });
}

export async function getLiveSnapshot(): Promise<LiveSnapshot> {
  return invoke('get_live_snapshot');
}

export async function computeLiveAlerts(snapshot: LiveSnapshot): Promise<RaceAlert[]> {
  return invoke('compute_live_alerts', { snapshot });
}

export async function triggerLiftBeep(kind: 'lift' | 'late' | 'perfect'): Promise<void> {
  return invoke('trigger_lift_beep', { kind });
}

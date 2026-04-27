import { useState } from 'react';
import { createEvent } from '../lib/api';
import type { EventDraft } from '../types/domain';

const defaultEvent: EventDraft = {
  name: 'Monza 8H',
  track: 'Monza',
  car: 'Lexus LMGT3',
  durationHours: 8,
  driverCount: 3,
  notes: '',
};

export default function LineupBuilder() {
  const [event, setEvent] = useState<EventDraft>(defaultEvent);
  const [savedId, setSavedId] = useState<number | null>(null);

  async function save() {
    setSavedId(await createEvent(event));
  }

  return (
    <>
      <div className="header">
        <div><h1 className="h1">Création Line-up</h1><div className="muted">Mode manuel conservé + futur auto-remplissage via LMU.</div></div>
        <button className="btn primary" onClick={save}>Créer l’événement</button>
      </div>
      <div className="card">
        <div className="form">
          <label>Nom événement<input value={event.name} onChange={(e) => setEvent({ ...event, name: e.target.value })} /></label>
          <label>Circuit<input value={event.track} onChange={(e) => setEvent({ ...event, track: e.target.value })} /></label>
          <label>Voiture<input value={event.car} onChange={(e) => setEvent({ ...event, car: e.target.value })} /></label>
          <label>Durée course<input type="number" value={event.durationHours} onChange={(e) => setEvent({ ...event, durationHours: Number(e.target.value) })} /></label>
          <label>Nombre pilotes<select value={event.driverCount} onChange={(e) => setEvent({ ...event, driverCount: Number(e.target.value) as 2 | 3 })}><option value={2}>2 pilotes</option><option value={3}>3 pilotes</option></select></label>
          <label>Notes<textarea value={event.notes} onChange={(e) => setEvent({ ...event, notes: e.target.value })} /></label>
        </div>
        {savedId ? <p className="badge ok">Événement créé : #{savedId}</p> : null}
      </div>
    </>
  );
}

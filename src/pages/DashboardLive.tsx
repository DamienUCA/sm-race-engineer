import { useEffect, useState } from 'react';
import { computeLiveAlerts, getLiveSnapshot, triggerLiftBeep } from '../lib/api';
import type { LiveSnapshot, RaceAlert } from '../types/domain';

export default function DashboardLive() {
  const [snapshot, setSnapshot] = useState<LiveSnapshot>({});
  const [alerts, setAlerts] = useState<RaceAlert[]>([]);

  async function refresh() {
    const data = await getLiveSnapshot();
    setSnapshot(data);
    setAlerts(await computeLiveAlerts(data));
  }

  useEffect(() => {
    refresh();
    const id = window.setInterval(refresh, 1000);
    return () => window.clearInterval(id);
  }, []);

  return (
    <>
      <div className="header">
        <div>
          <h1 className="h1">Dashboard Live</h1>
          <div className="muted">Vue ingé course : rythme, conso, météo, alertes et stratégie.</div>
        </div>
        <button className="btn primary" onClick={() => triggerLiftBeep('lift')}>Tester bip lift</button>
      </div>

      <section className="grid grid-3">
        <div className="card"><h2>Pilote</h2><div className="metric">{snapshot.driverName ?? '—'}</div></div>
        <div className="card"><h2>Conso / tour</h2><div className="metric">{snapshot.fuelPerLap?.toFixed(2) ?? '—'} L</div></div>
        <div className="card"><h2>Track limits</h2><div className="metric">{snapshot.warnings ?? 0}</div></div>
      </section>

      <section className="grid grid-2" style={{ marginTop: 16 }}>
        <div className="card">
          <h2>Session</h2>
          <table className="table"><tbody>
            <tr><th>Circuit</th><td>{snapshot.track ?? 'Non détecté'}</td></tr>
            <tr><th>Voiture</th><td>{snapshot.car ?? 'Non détectée'}</td></tr>
            <tr><th>Météo</th><td>{snapshot.weather ?? '—'}</td></tr>
            <tr><th>Mode stratégie</th><td>{snapshot.strategyMode ?? 'normal'}</td></tr>
          </tbody></table>
        </div>
        <div className="card">
          <h2>Alertes</h2>
          <div className="grid">
            {alerts.length === 0 ? <span className="badge ok">Aucune alerte critique</span> : null}
            {alerts.map((a, i) => (
              <div key={i} className={`badge ${a.level === 'critical' ? 'danger' : a.level === 'warning' ? 'warn' : 'ok'}`}>
                <strong>{a.title}</strong> — {a.message}
              </div>
            ))}
          </div>
        </div>
      </section>
    </>
  );
}

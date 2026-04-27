import { useEffect, useState } from 'react';
import { Activity, BarChart3, Flag, Gauge, Radio, Users } from 'lucide-react';
import { initApp } from './lib/api';
import DashboardLive from './pages/DashboardLive';
import LineupBuilder from './pages/LineupBuilder';
import DriverAnalysis from './pages/DriverAnalysis';
import RaceAnalysis from './pages/RaceAnalysis';
import StrategySimulator from './pages/StrategySimulator';
import Settings from './pages/Settings';

type Page = 'live' | 'lineup' | 'drivers' | 'race' | 'strategy' | 'settings';

const pages = [
  { id: 'live', label: 'Dashboard Live', icon: Radio },
  { id: 'lineup', label: 'Line-up', icon: Users },
  { id: 'drivers', label: 'Analyse pilotes', icon: Gauge },
  { id: 'race', label: 'Analyse course', icon: BarChart3 },
  { id: 'strategy', label: 'Simulation 8H', icon: Flag },
  { id: 'settings', label: 'Réglages LMU', icon: Activity },
] as const;

export default function App() {
  const [page, setPage] = useState<Page>('live');
  const [ready, setReady] = useState(false);

  useEffect(() => {
    initApp().finally(() => setReady(true));
  }, []);

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">Sarthe Motorsport</div>
        <div className="subtitle">Race Engineer LMU</div>
        <nav className="nav">
          {pages.map((item) => {
            const Icon = item.icon;
            return (
              <button key={item.id} className={page === item.id ? 'active' : ''} onClick={() => setPage(item.id)}>
                <Icon size={16} /> {item.label}
              </button>
            );
          })}
        </nav>
      </aside>
      <main className="main">
        {!ready ? <div className="card">Initialisation...</div> : null}
        {page === 'live' && <DashboardLive />}
        {page === 'lineup' && <LineupBuilder />}
        {page === 'drivers' && <DriverAnalysis />}
        {page === 'race' && <RaceAnalysis />}
        {page === 'strategy' && <StrategySimulator />}
        {page === 'settings' && <Settings />}
      </main>
    </div>
  );
}

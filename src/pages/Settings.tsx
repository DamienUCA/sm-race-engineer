import { scanLmuResultsFolder } from '../lib/api';

export default function Settings() {
  return <><div className="header"><div><h1 className="h1">Réglages LMU</h1><div className="muted">Connecteur résultats + futur connecteur live shared memory.</div></div><button className="btn primary" onClick={() => scanLmuResultsFolder()}>Scanner Results</button></div><div className="card"><h2>État connecteur</h2><p className="muted">Le chemin sera configurable dans la prochaine étape.</p></div></>;
}

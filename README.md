# Sarthe Motorsport Race Engineer

Application bureau pour Le Mans Ultimate : line-up, homogénéisation, dashboard live, analyse course, simulation 8H, lift & coast audio.

## Stack

- Tauri 2
- React + TypeScript + Vite
- Rust backend local
- SQLite

## Installation dev

Pré-requis :

- Node.js LTS
- Rust stable
- dépendances Tauri Windows

```bash
npm install
npm run tauri dev
```

## Ce qui est déjà inclus

- Shell d'application bureau
- UI dark proche dashboard motorsport
- Navigation : live, line-up, analyse pilotes, analyse course, simulation, réglages
- SQLite + schéma complet de base
- Création manuelle d'événement / line-up
- Commandes Tauri frontend/backend
- Scan initial du dossier Results LMU
- Snapshot live de démonstration
- Alertes conso / pneus / track limits
- Test signal sonore lift

## Prochaines étapes de dev

1. Brancher le parser réel des fichiers Results LMU/XML.
2. Ajouter l'écran d'import et de mapping des pilotes.
3. Remplacer le snapshot de démonstration par le connecteur shared memory.
4. Ajouter l'homogénéisation line-up complète.
5. Ajouter les graphes tours/secteurs/pits.
6. Ajouter l'analyse lift & coast par circuit.
7. Ajouter l'agent d'analyse automatique.
8. Ajouter l'export Excel/Google Sheets.

## Notes importantes

Le connecteur live est volontairement en stub dans cette base. Il faudra le brancher sur les données réellement exposées par LMU sur votre configuration.

Pour accélérer le branchement, importer un vrai fichier résultat LMU dans `docs/samples/` et adapter `src-tauri/src/lmu/results_importer.rs`.

# Échecs féeriques

[English version](README.md)

Une application web pour jouer aux échecs et aux échecs féeriques : le jeu
classique, les pièces exotiques de la littérature féerique, des pièces
chimériques de votre invention aux mouvements et effets inédits, et des
plateaux de 5x5 à 16x16.

- **Moteur de règles** en Rust (`crates/engine`) : notation Betza, génération
  des coups légaux, roque, prise en passant et promotion généralisés à toute
  taille de plateau, effets de pièces, adversaire alpha-bêta. Validé par des
  comptes perft de référence.
- **WebAssembly** (`crates/engine-wasm`) : le moteur tourne dans le navigateur.
- **Interface** en Svelte 5 + TypeScript (`web/`), en français et en anglais.

## Fonctionnalités

| Onglet | Rôle |
|---|---|
| Jouer | Classique, Capablanca (10x8) ou partie personnalisée : taille du plateau, pièces supplémentaires ; à deux ou contre l'ordinateur |
| Inventaire | 23 pièces (Amazone, Noctambule, Sauterelle, Canon, Cheval chinois...) avec leur diagramme de mouvement |
| Laboratoire | Créer une chimère : mouvement Betza + effets (explosive, pétrifiante), aperçu en direct, sauvegarde dans le navigateur |

## Démarrer

Prérequis : Rust stable avec la cible `wasm32-unknown-unknown`, `wasm-pack`, Node 24.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
cd web && npm install && cd ..
make dev        # compile le moteur en WebAssembly et lance Vite
make check      # lint, tests Rust, build wasm, Vitest, build de production
make perft      # perft profonds (mode release)
```

## Définir une pièce

Les mouvements s'écrivent en notation Betza : `N` cavalier, `NN` noctambule,
`QN` amazone, `fmWfceFifmnD` pion, `mRcpR` canon, `gQ` sauterelle. Les effets
sont des règles écrites en Rust, choisies par leur nom. La sémantique exacte
et la feuille de route sont dans [docs/SPEC.md](docs/SPEC.md).

## Méthode

Développement piloté par les tests : chaque règle commence par un test qui
échoue (comptes perft, positions, specs Vitest), puis le minimum de code pour
le faire passer. Le dépôt inclut la configuration Claude Code utilisée
(`CLAUDE.md`, `.claude/`).

## Licence

MIT

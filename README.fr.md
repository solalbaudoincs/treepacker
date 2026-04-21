# treepacker

> **🇬🇧 English version: [README.md](./README.md)**

Code Rust qu'on a écrit pour le
[challenge Kaggle Santa 2025](https://www.kaggle.com/competitions/santa-2025)
— un problème de packing 2D où il faut caser `N` polygones rigides en
forme de sapin dans le plus petit carré englobant axis-aligned possible,
pour tout `N` de `2` à `201`.

On est [Solal Baudoin](https://github.com/solalbaudoincs) et
[Enzo Regna](https://github.com/EnzoRegna). On s'était bien amusés
plus tôt cette année sur un projet combinatoire similaire — le
[solver TSPTW](https://github.com/solalbaudoincs/tsptw) — et on
voulait voir jusqu'où on pouvait aller sur un challenge de packing
avec la même philosophie "on fonce". Ce repo est le résultat : ce
n'est pas une soumission de compétition polie, plutôt un terrain de
jeu où on a essayé différentes approches, avec une GUI live pour
regarder les solveurs tourner.

---

## Sommaire

- [Ce qu'il y a dans le repo](#ce-quil-y-a-dans-le-repo)
- [Build & run](#build--run)
- [Les deux approches](#les-deux-approches)
  - [Heuristique : recuit simulé sur un bandit de voisinages](#heuristique--recuit-simulé-sur-un-bandit-de-voisinages)
  - [Structurée : pavage + CMA-ES + backtracking](#structurée--pavage--cma-es--backtracking)
- [GUI](#gui)
- [Ce qu'on a appris](#ce-quon-a-appris)
- [Organisation du code](#organisation-du-code)

---

## Ce qu'il y a dans le repo

Quatre binaires, chacun porte une stratégie différente. Tous écrivent
leur résultat dans `submission.csv` à la racine.

| Binaire | Rôle |
|---------|------|
| `main` (par défaut `cargo run`) | Boucle de recuit simulé générique avec un bandit sur cinq voisinages. |
| `pave` | Pave toutes les tailles `2..=201` avec un pattern symétrique à deux sapins choisi à la main. |
| `optimize_paving` | Comme `pave`, mais CMA-ES cherche d'abord les `(angle, dy)` du pattern. |
| `backtrack_run` | Solveur par backtracking qui insère / retire des arbres, avec CMA-ES à l'intérieur. |
| `view_submission` | Viewer interactif egui pour un CSV de submission. |

## Build & run

Le projet est 100 % Rust (edition 2024). Avec `cargo` installé :

```sh
# build release (les alias sont définis dans .cargo/config.toml)
cargo rr --bin pave            # = cargo run --release --bin pave
cargo rr --bin optimize_paving
cargo rr --bin backtrack_run
cargo rr --bin view_submission submission.csv

# build dev
cargo run --bin pave
```

Deux features Cargo :

- `gui` (activé par défaut) — active la GUI live egui (`eframe`, `egui`,
  `egui_plot`). Pour du CI / headless, `--no-default-features` suffit.
- `profiling` — branche `coarse-prof`. L'alias `cargo rp`
  (`cargo run --features profiling`) est le raccourci.

## Les deux approches

On a fini avec deux familles de solveurs assez différentes, gardées
toutes les deux parce qu'elles brillent sur des nombres d'arbres
différents.

### Heuristique : recuit simulé sur un bandit de voisinages

Piloté par [`src/main.rs`](src/main.rs). L'idée :

1. Initialiser chaque taille de problème avec `TiledInitializer` —
   un tiling dense axis-aligned qui ignore les collisions au départ.
2. Lancer un recuit simulé par-dessus, où à chaque itération le move
   est tiré dans un **bandit** sur cinq voisinages :
   `MoveRandomTree`, `SlideRandomTree`, `RotateSingleTree`, `SwapTrees`,
   `AffineSqueeze`. Le bandit met à jour le poids de chaque bras à
   partir de l'historique d'améliorations acceptées, donc les moves
   rares mais puissants (squeeze, rotate) ne sont plus noyés par les
   moves pas chers.
3. Le recuit auto-calibre sa température initiale et son cooling rate
   à partir de l'historique de delta-fitness observés
   (cf. [`heuristic/heuristics/simulated_annealing.rs`](src/heuristic/heuristics/simulated_annealing.rs)).

Les autres voisinages du crate (`Physics`, `Gravitate`,
`RotateAllTrees`, `SequenceNeighborhood`, `RandomNeighborhood`) sont
plug-and-play via l'enum `NeighborhoodRegistry`.

### Structurée : pavage + CMA-ES + backtracking

Piloté par `pave` / `optimize_paving` / `backtrack_run`. L'idée :

1. On a remarqué que, pour la plupart des `N`, un layout presque
   optimal est une grille rectangulaire d'un seul **pattern à deux
   sapins** — un droit, un tourné de `180°`, avec un offset
   `(angle, dy)` qui les fait s'imbriquer.
2. `SymTwoTreeLayoutObjective` + `CmaesOptimizer` cherchent le meilleur
   `(angle, dy)`. À partir de ce pattern, `Paving::pave_optimal_square`
   choisit la grille de patterns la plus "carrée" pour chaque `N`.
   C'est ce que fait `optimize_paving`.
3. Pour les nombres d'arbres où un pavage rectangulaire pur laisse du
   vide, `BacktrackingSolver` ajoute des arbres supplémentaires le
   long d'un bord via `IrregularInsertion`, et peut en retirer avec
   `remove_trees`. Le sous-problème d'insertion est résolu par
   CMA-ES sur `ExactSolution` (pénalité d'intersection douce).
4. `HorizontalMultiPatternObjective` ajoute la possibilité de
   découper le carré en plusieurs bandes horizontales, chacune avec
   son propre pattern — utile pour les `N` qui ne sont pas presque
   carrés.

Les autres optimiseurs (`BayesianOptimizer` basé sur `egobox-ego`,
`SimplexOptimizer` basé sur `argmin`, et le `SimulatedAnnealing<P>`
générique) passent tous par le trait `Optimizer<P>` et peuvent
remplacer CMA-ES n'importe où.

## GUI

`--features gui` (activé par défaut) ajoute une vue live egui :

- `cargo rr --bin backtrack_run` ouvre une fenêtre qui streame la
  configuration courante / best et le graphe de score pendant que le
  backtracking tourne dans un thread en arrière-plan.
- `cargo rr --bin view_submission path/vers/submission.csv` permet
  de scroller à la souris entre les 200 problèmes d'une submission
  déjà calculée.

La communication solveur ↔ UI est un simple
`std::sync::mpsc::Sender<LiveMessage>` — le solveur ne sait pas que
l'UI existe, il `send` juste des événements `BestConfig` /
`CurrentConfig` / `UpdateScore`.

## Ce qu'on a appris

Quelques trucs qui nous ont franchement surpris :

- **Un bandit sur les voisinages >> des poids choisis à la main.**
  On a commencé avec des poids manuels sur chaque move du SA et on a
  passé un temps gênant à les tweaker. Poser un bandit UCB-ish
  par-dessus (`heuristic/neighborhood/bandit.rs`) nous a donné les
  poids gratuitement — et ils ne ressemblaient pas du tout à ceux
  qu'on avait mis.
- **L'espace de recherche a besoin de structure.** Le SA générique
  pur décrochait au-delà de `N ~ 30`. En passant à la représentation
  "on pave une grille de patterns à deux arbres", un CMA-ES 2-D sur
  `(angle, dy)` retrouvait de bonnes solutions en quelques secondes.
  Le vrai boulot, c'est la paramétrisation, pas l'optimiseur.
- **Backtracking + solveur continu à l'intérieur, c'est un bon combo.**
  Plutôt qu'une grosse optimisation, on prend des décisions discrètes
  (combien d'arbres à insérer, sur quel bord) et on délègue chaque
  sous-problème continu à CMA-ES. Beaucoup plus facile à raisonner et
  à visualiser.
- **Une GUI live, c'est un debugger.** La majorité des bugs "le SA
  est cassé" qu'on croyait avoir étaient en fait des bugs de
  visualisation, d'initialisation, ou un prédicat de collision qui
  n'était pas invariant par translation (cf. le test de régression
  dans [`tests/collision_motor/christmas_tree.rs`](src/tests/collision_motor/christmas_tree.rs)).
  Regarder le solveur tourner en temps réel a attrapé plus de bugs
  que toutes les assertions qu'on a écrites.
- **Rust, c'est agréable pour ce genre de truc.** La décomposition
  par traits (`Evaluator`, `Initializer`, `Neighborhood`,
  `Optimizer<P>`, `Objective<P>`, `InsertionStrategy`) nous a permis
  de remplacer des morceaux sans tout relire dans notre tête, et le
  CMA-ES parallélisé via `rayon` est venu quasi gratuitement. On
  referait en Rust.

## Organisation du code

```
src/
├── bin/                  # points d'entrée CLI (pave, optimize_paving, backtrack_run, view_submission)
├── collision_motor/      # géométrie ChristmasTree, Configuration, collision via RTree
├── eval/                 # trait Evaluator + Area / Score / Line / Column evaluators
├── heuristic/            # pile heuristique :
│   ├── init/             #   initialiseurs (tiled, greedy, grid, spiral)
│   ├── neighborhood/     #   moves SA + meta-voisinages (bandit/sequence/random)
│   ├── heuristics/       #   SimulatedAnnealing générique sur Configuration
│   └── solver/           #   SimulatedAnnealingSolver, lance les 200 problèmes
├── optimizer/            # pile structurée :
│   ├── init/             #   initialiseurs pattern & exact
│   ├── objectives/       #   Objective<P> : two-tree, multi-pattern, exact solution, …
│   ├── optimizers/       #   CMA-ES, Bayesian (egobox), Simplex (argmin), SA générique
│   ├── insertion/        #   InsertionStrategy : insertion irrégulière / via paving
│   └── backtrack.rs      #   BacktrackingSolver (driver haut niveau)
├── utils/                # Paving (primitive cœur), logger, handler Ctrl-C
├── visualisation/        # plotters (PNG) + GUI egui live
├── submission_io/        # reader/writer CSV au format Kaggle
└── tests/                # tests d'intégration (paving, collision, backtrack)
```

Have fun. :-)

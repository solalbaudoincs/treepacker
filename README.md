# treepacker

> **🇫🇷 Version française : [README.fr.md](./README.fr.md)**

Rust code we wrote for the [Kaggle Santa 2025 challenge](https://www.kaggle.com/competitions/santa-2025)
— a 2D packing problem where you have to fit `N` rigid Christmas-tree
polygons into the smallest possible axis-aligned bounding square, for
every `N` from `2` to `201`.

We are [Solal Baudoin](https://github.com/solalbaudoincs) and
[Enzo Regna](https://github.com/EnzoRegna). We had fun with a similar
combinatorial project earlier this year — the
[TSPTW solver](https://github.com/solalbaudoincs/tsptw) — and wanted
to see how far we could get on a packing challenge with the same
"throw engineering at it" mindset. This repo is the result: not a
polished competition entry, more a playground of approaches we tried,
plus a live GUI to watch the solvers work.

---

## Table of contents

- [What's in the repo](#whats-in-the-repo)
- [Build & run](#build--run)
- [The two approaches](#the-two-approaches)
  - [Heuristic: simulated annealing over a bandit neighborhood](#heuristic-simulated-annealing-over-a-bandit-neighborhood)
  - [Structured: paving + CMA-ES + backtracking](#structured-paving--cma-es--backtracking)
- [GUI](#gui)
- [Lessons learned](#lessons-learned)
- [Repo layout](#repo-layout)

---

## What's in the repo

Four binaries, each driving a different solving strategy. They all
write their result to `submission.csv` at the repo root.

| Binary | What it does |
|--------|--------------|
| `main` (default `cargo run`) | Generic simulated-annealing loop with a bandit over five neighborhoods. |
| `pave` | Pavés every tree count `2..=201` with a hand-tuned symmetric two-tree pattern. |
| `optimize_paving` | Same as `pave`, but first runs CMA-ES to fit the pattern's `(angle, dy)`. |
| `backtrack_run` | Backtracking solver that inserts / removes trees step by step, powered by CMA-ES. |
| `view_submission` | Interactive egui viewer for a submission CSV. |

## Build & run

The project is pure Rust (edition 2024). On a box with `cargo`
installed:

```sh
# release build (the aliases are defined in .cargo/config.toml)
cargo rr --bin pave            # = cargo run --release --bin pave
cargo rr --bin optimize_paving
cargo rr --bin backtrack_run
cargo rr --bin view_submission submission.csv

# development build
cargo run --bin pave
```

Two Cargo features:

- `gui` (default) — enables the egui live view (`eframe`, `egui`, `egui_plot`).
  Turn it off with `--no-default-features` for CI / headless runs.
- `profiling` — wires in `coarse-prof`. The `cargo rp` alias
  (`cargo run --features profiling`) is the convenient entry point.

## The two approaches

We ended up with two fairly different families of solvers, and kept
both because they do well on different tree counts.

### Heuristic: simulated annealing over a bandit neighborhood

Driven by [`src/main.rs`](src/main.rs). The idea:

1. Seed every problem size with a `TiledInitializer` — a dense axis-aligned
   tiling that doesn't care about collisions yet.
2. Run a simulated-annealing loop on top of that, where at each step
   the move is drawn from a **bandit** over five neighborhoods:
   `MoveRandomTree`, `SlideRandomTree`, `RotateSingleTree`, `SwapTrees`,
   `AffineSqueeze`. The bandit updates each arm's weight from the
   accepted-improvement history, so the rare but powerful moves
   (squeeze, rotate) stop being drowned by the cheap ones.
3. The SA itself auto-calibrates its initial temperature and cooling
   rate from the observed delta-fitness history
   (see [`heuristic/heuristics/simulated_annealing.rs`](src/heuristic/heuristics/simulated_annealing.rs)).

Other neighborhoods in the crate (`Physics`, `Gravitate`,
`RotateAllTrees`, `SequenceNeighborhood`, `RandomNeighborhood`) are
plug-and-play via the `NeighborhoodRegistry` enum.

### Structured: paving + CMA-ES + backtracking

Driven by `pave` / `optimize_paving` / `backtrack_run`. The idea:

1. Notice that, for most `N`, a near-optimal layout is a rectangular
   grid of a single **two-tree pattern** — one tree upright, one
   rotated by `180°`, at some `(angle, dy)` offset that makes them
   interlock tightly.
2. `SymTwoTreeLayoutObjective` + `CmaesOptimizer` search for the best
   `(angle, dy)`. Given that pattern, `Paving::pave_optimal_square`
   picks the most "square-like" grid of patterns for each `N`. That's
   `optimize_paving`.
3. For the tree counts where a pure rectangular paving leaves gaps,
   `BacktrackingSolver` iteratively inserts extra trees along a border
   using the `IrregularInsertion` strategy, and optionally removes
   bad trees with `remove_trees`. The insertion sub-problem is solved
   with CMA-ES on `ExactSolution` (a soft intersection penalty).
4. `HorizontalMultiPatternObjective` adds a knob to split the square
   into several horizontal strips, each with its own pattern — useful
   for non-square `N`.

The other optimizers (`BayesianOptimizer` on top of `egobox-ego`,
`SimplexOptimizer` on top of `argmin`, and the generic
`SimulatedAnnealing<P>`) are all behind the `Optimizer<P>` trait and
can be swapped in anywhere CMA-ES is used.

## GUI

`--features gui` (default) enables a live egui view:

- `cargo rr --bin backtrack_run` opens a window that streams the
  current / best configuration and a score graph while the backtrack
  runs in a background thread.
- `cargo rr --bin view_submission path/to/submission.csv` scrubs
  through the 200 problems of a finished submission with a slider.

The communication between solver and UI is a plain
`std::sync::mpsc::Sender<LiveMessage>` — the solver doesn't know the
UI exists, it just `send`s `BestConfig` / `CurrentConfig` /
`UpdateScore` events.

## Lessons learned

A few things that genuinely surprised us along the way:

- **Bandits over neighborhoods >> hand-tuned weights.** We started
  with manual weights on each SA move and spent an embarrassing
  amount of time tweaking them. Dropping a simple UCB-ish bandit on
  top (`heuristic/neighborhood/bandit.rs`) gave us the weights for
  free, and the weights it picked were *not* the ones we had set.
- **The search space wants structure.** Pure generic SA was not
  competitive beyond `N ~ 30`. The moment we switched to the
  "pave a grid of two-tree patterns" representation, a 2-D CMA-ES
  on `(angle, dy)` recovered good solutions in seconds. The real
  work is choosing the right parametrisation, not the optimiser.
- **Backtracking + a continuous inner solver is a good combo.**
  Rather than one big optimisation, we do discrete insert/remove
  decisions (how many trees to place on which border) and delegate
  each continuous sub-problem to CMA-ES. It made the search easier to
  reason about and much easier to visualise.
- **A live GUI is a debugger.** Most of the "the SA is broken" bugs
  we thought we had turned out to be visualisation bugs, initialisation
  bugs, or a collision predicate that wasn't translation-invariant
  (cf. the regression test in
  [`tests/collision_motor/christmas_tree.rs`](src/tests/collision_motor/christmas_tree.rs)).
  Watching the solver run in real time caught more bugs than any
  assert we wrote.
- **Rust is a nice language for this.** The trait-based decomposition
  (`Evaluator`, `Initializer`, `Neighborhood`, `Optimizer<P>`,
  `Objective<P>`, `InsertionStrategy`) let us swap pieces without
  re-running a Python typechecker in our heads, and `rayon`-parallel
  CMA-ES was almost free. We'd do it in Rust again.

## Repo layout

```
src/
├── bin/                  # CLI entry points (pave, optimize_paving, backtrack_run, view_submission)
├── collision_motor/      # ChristmasTree geometry, Configuration, RTree-based collision
├── eval/                 # Evaluator trait + Area / Score / Line / Column evaluators
├── heuristic/            # The heuristic solver stack:
│   ├── init/             #   initialisers (tiled, greedy, grid, spiral)
│   ├── neighborhood/     #   SA moves + bandit/sequence/random meta-neighborhoods
│   ├── heuristics/       #   generic SimulatedAnnealing over Configuration
│   └── solver/           #   SimulatedAnnealingSolver, driving all 200 problems
├── optimizer/            # The structured solver stack:
│   ├── init/             #   pattern & exact initialisers
│   ├── objectives/       #   Objective<P>: two-tree, multi-pattern, exact solution, …
│   ├── optimizers/       #   CMA-ES, Bayesian (egobox), Simplex (argmin), generic SA
│   ├── insertion/        #   InsertionStrategy: irregular / paving-based insert
│   └── backtrack.rs      #   BacktrackingSolver (the top-level driver)
├── utils/                # Paving (the core rectangle-packing primitive), logger, Ctrl-C
├── visualisation/        # plotters (PNG) + egui live GUI
├── submission_io/        # CSV reader/writer matching the Kaggle format
└── tests/                # integration tests (paving, collision, backtrack)
```

Have fun. :-)

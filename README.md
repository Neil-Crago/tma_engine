# TMA Engine

[![Crates.io](https://img.shields.io/crates/v/tma_engine.svg)](https://crates.io/crates/tma_engine)
[![Docs.rs](https://docs.rs/tma_engine/badge.svg)](https://docs.rs/tma_engine)
[![CI](https://github.com/Neil-Crago/tma_engine/actions/workflows/rust.yml/badge.svg)](https://github.com/Neil-Crago/tma_engine/actions/workflows/rust.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

A modern Rust toolkit for composing affine transforms, building iterated function systems, and generating fractal point sets for rendering and experimentation.

`TMA` stands for Transformation, Matrix, Affine. The crate models a 2D affine map as:

$$
T(v) = A v + c
$$

This makes it straightforward to construct procedural fractals, simulate chaos-game iteration, and compose transformations of arbitrary complexity.

## Architectural approach

The library is intentionally structured as a small, compositional system with three distinct layers:

- `TMA` handles the local affine update rule itself.
- `IFS` handles how those local rules are selected and weighted over repeated iteration.
- `Renderer` is a separate projection layer for visualization, not the core of the mathematics.

This separation is important. It keeps the engine useful for topology-aware, branching, and generative systems where the point is not necessarily to render a pretty image, but to define a compact set of local rules that produce global structure under iteration. In other words, the crate is designed as a reusable generative substrate for self-similar systems rather than as a one-off fractal drawing tool.

## Features

- Clear 2D affine model with matrix and translation components.
- Operator overloads for composition and point application.
- Support for weighted IFS construction with automatic probability normalization.
- Convenience constructors for scaling, rotation, translation, and shear.
- Built-in image rendering for generated fractal point sets.
- Deterministic RNG injection for reproducible experiments and tests.

## Installation

```toml
[dependencies]
tma_engine = "0.3.0"
```

## Quick example

```rust
use tma_engine::{Point, TMA};

fn main() {
    let scale_half = TMA::from_scale(0.5);
    let rotate_90_deg = TMA::from_rotation(std::f64::consts::FRAC_PI_2);
    let translate_up = TMA::from_translation(0.0, 1.0);

    let composite = translate_up * rotate_90_deg * scale_half;
    let point: Point = [2.0, 0.0];

    let transformed = composite * point;
    println!("{:?}", transformed);
    assert_eq!(transformed, [0.0, 2.0]);
}
```

## Building an IFS

```rust
use tma_engine::geometry::{IFS, TMA};

fn main() {
    let triangle = vec![
        TMA::new([[0.5, 0.0], [0.0, 0.5]], [0.0, 0.0]).with_probability(1.0 / 3.0),
        TMA::new([[0.5, 0.0], [0.0, 0.5]], [0.5, 0.0]).with_probability(1.0 / 3.0),
        TMA::new([[0.5, 0.0], [0.0, 0.5]], [0.25, 0.5]).with_probability(1.0 / 3.0),
    ];

    let ifs = IFS::new(triangle).expect("valid IFS");
    let points = ifs.run_chaos_game(10_000, 100);
    println!("generated {} points", points.len());
}
```

## Example programs

The repository includes a few runnable examples, including visual and structural demonstrations:

```bash
cargo run --example vascular_branching
cargo run --example network_flow
cargo run --example topology_analysis
cargo run --manifest-path examples/genfracs/Cargo.toml
```

The final command runs the separate Sierpinski triangle and Barnsley fern
rendering examples.

The project also invites more general use cases, such as:

- recursive branching models
- vascular-like growth systems
- flow-network and routing patterns
- stochastic network generation
- topological template simulation using repeated affine updates
- non-image fractal analysis and sampling

## Research-oriented use cases

This crate is particularly well suited to forms of recursive geometry that are not best understood as images but as transformation rules on a structured space. Examples include:

- branching morphogenesis and vascular patterns
- recursive transport networks
- hierarchical routing or flow layouts
- procedural generation of self-similar topological templates
- stochastic systems where topology matters more than pixel output

The key idea is that repeated affine updates can act as a compact algebraic language for generating large-scale structure from small local rules. In this framing, the library is less about drawing fractals and more about describing the generative logic behind them.

## Research roadmap

A useful way to think about the architecture is in terms of problem classes:

- `TMA` as a local rule for growth, deformation, or transformation.
- `IFS` as a stochastic or weighted choice process over rules.
- `Renderer` as one optional view of the generated structure.

This translates well into real tasks such as:

- vascular or tree-like branching models
- recursive flow networks and routing heuristics
- topological templates for self-similar structures
- procedural generation of hierarchical systems
- coarse-grained simulation of network growth and adaptation

The crate is therefore best understood as a compact geometric substrate for recursive structure generation, with rendering as only one possible downstream interpretation.

## Oriented topology and non-visual analysis

`BranchNetwork` remains a rooted-tree generator. Its `to_oriented_graph` method
projects that structure into an `OrientedGraph`, where edges have explicit
orientation and values on vertices and edges can be treated as cochains.

The graph layer provides:

- signed vertex-edge incidence;
- boundary and coboundary operators;
- connected-component and cycle-rank invariants;
- combinatorial graph Laplacians;
- conductance-weighted graph Laplacians.

Typical non-visual analysis looks like this:

```rust
use tma_engine::geometry::{BranchNetwork, IFS, TMA};

let ifs = IFS::new(vec![
    TMA::from_translation(1.0, 0.0).with_probability(0.6),
    TMA::from_translation(-1.0, 0.0).with_probability(0.4),
])
.expect("valid IFS");

let mut network = BranchNetwork::new([0.0, 0.0]);
network.grow_from_ifs(&ifs, &mut rand::thread_rng(), 2);

let graph = network.to_oriented_graph().expect("valid generated graph");
let unit_edge_cochain = vec![1.0; graph.edge_count()];
let signed_degree = graph.boundary(&unit_edge_cochain).expect("matching dimensions");
let constant_potential = vec![1.0; graph.vertex_count()];
let laplacian = graph
    .laplacian(&constant_potential)
    .expect("matching dimensions");

assert_eq!(graph.connected_components(), 1);
assert_eq!(graph.cycle_rank(), 0);
assert_eq!(signed_degree.iter().sum::<f64>(), 0.0);
assert!(laplacian.iter().all(|value| value.abs() < f64::EPSILON));
```

This example demonstrates a property of the incidence structure rather than
testing how the generated points look. `flow` and `capacity` stored by
`BranchNetwork` are generation metadata; they are not automatically treated as
conductances or conserved transport.

Run the deterministic version with:

```bash
cargo run --example topology_analysis
```

## The role of affine geometry and Hodge operators

A `TMA` supplies geometric local rules, while `OrientedGraph` records which
cells exist and how they are incident. The weighted Laplacian introduces a
metric choice through explicit edge conductances.

This separation matters because an affine matrix alone does not define a Hodge
star. A full discrete Hodge operator also requires a cell complex, orientation,
and compatible primal/dual inner products. The present graph layer is the
algebraic foundation for that work; it does not claim that affine
transformations are themselves topological invariants.

## Non-visual fractals

The useful questions for recursively generated systems are often structural:

- Does growth change the number of connected components?
- How does the first cycle-space dimension grow?
- Is an edge cochain divergence-free?
- Which vertex potentials satisfy a weighted Laplace equation?
- How do scaling rules affect lengths, conductances, and response?

Images remain an optional projection of that generated structure, not its only
meaning.

## Author

Neil Crago

## License

This project is licensed under the MIT or Apache-2.0 licenses, at your option.
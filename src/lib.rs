/// Affine iteration, oriented graph topology, and optional rendering.
///
/// Geometry can generate points and recursive branch structures. The topology
/// module operates on incidence relations independently of a visual
/// representation.
pub mod geometry;
pub mod render;
pub mod topology;

pub use geometry::{IFS, Point, TMA};
pub use render::Renderer;
pub use topology::{OrientedEdge, OrientedGraph, TopologyError};

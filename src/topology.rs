/// Finite, oriented graph structures and their discrete differential operators.
///
/// Vertices, edges, and cochains are represented without committing to a
/// particular geometric embedding. Geometry can be attached by constructing a
/// graph from a generated structure or by storing values alongside it.
use std::fmt;

/// An oriented edge from `source` to `target`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrientedEdge {
    pub source: usize,
    pub target: usize,
}

impl OrientedEdge {
    /// Creates an oriented edge.
    pub fn new(source: usize, target: usize) -> Self {
        Self { source, target }
    }
}

/// An error produced by an invalid graph operation.
#[derive(Debug, Clone, PartialEq)]
pub enum TopologyError {
    /// An edge references a vertex not contained by the graph.
    InvalidVertex { vertex: usize, vertex_count: usize },
    /// A cochain does not have one value for each required cell.
    DimensionMismatch { expected: usize, actual: usize },
    /// An edge conductance cannot define a positive semidefinite Laplacian.
    InvalidConductance { edge: usize, value: f64 },
}

impl fmt::Display for TopologyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidVertex {
                vertex,
                vertex_count,
            } => write!(
                f,
                "vertex {vertex} is outside a graph containing {vertex_count} vertices."
            ),
            Self::DimensionMismatch { expected, actual } => {
                write!(
                    f,
                    "expected a cochain of length {expected}, received {actual}."
                )
            }
            Self::InvalidConductance { edge, value } => write!(
                f,
                "edge {edge} has invalid conductance {value}; conductance must be finite and non-negative."
            ),
        }
    }
}

impl std::error::Error for TopologyError {}

/// A finite directed multigraph with an explicit orientation on every edge.
///
/// Parallel edges and self-loops are allowed. The orientation is algebraic:
/// reversing an edge reverses the corresponding column of the incidence
/// matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct OrientedGraph {
    vertex_count: usize,
    edges: Vec<OrientedEdge>,
}

impl OrientedGraph {
    /// Creates an edgeless graph with `vertex_count` isolated vertices.
    pub fn with_vertices(vertex_count: usize) -> Self {
        Self {
            vertex_count,
            edges: Vec::new(),
        }
    }

    /// Adds an isolated vertex and returns its index.
    pub fn add_vertex(&mut self) -> usize {
        let index = self.vertex_count;
        self.vertex_count += 1;
        index
    }

    /// Adds an edge after validating both endpoint indices.
    pub fn add_edge(&mut self, source: usize, target: usize) -> Result<usize, TopologyError> {
        self.validate_vertex(source)?;
        self.validate_vertex(target)?;

        let index = self.edges.len();
        self.edges.push(OrientedEdge::new(source, target));
        Ok(index)
    }

    /// Returns the number of vertices.
    pub fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// Returns the number of oriented edges.
    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// Returns the oriented edge list.
    pub fn edges(&self) -> &[OrientedEdge] {
        &self.edges
    }

    /// Returns the signed vertex-edge incidence matrix in row-major order.
    ///
    /// For an edge `source -> target`, the source entry is `-1` and the target
    /// entry is `+1`. A self-loop contributes zero to both incidence entries.
    pub fn incidence_matrix(&self) -> Vec<Vec<f64>> {
        let mut matrix = vec![vec![0.0; self.edges.len()]; self.vertex_count];
        for (edge_index, edge) in self.edges.iter().enumerate() {
            matrix[edge.source][edge_index] -= 1.0;
            matrix[edge.target][edge_index] += 1.0;
        }
        matrix
    }

    /// Applies the graph boundary operator to an edge cochain.
    pub fn boundary(&self, edge_cochain: &[f64]) -> Result<Vec<f64>, TopologyError> {
        self.validate_dimension(edge_cochain.len(), self.edges.len())?;

        let mut vertex_cochain = vec![0.0; self.vertex_count];
        for (edge, &value) in self.edges.iter().zip(edge_cochain) {
            vertex_cochain[edge.source] -= value;
            vertex_cochain[edge.target] += value;
        }
        Ok(vertex_cochain)
    }

    /// Applies the coboundary operator to a vertex cochain.
    pub fn coboundary(&self, vertex_cochain: &[f64]) -> Result<Vec<f64>, TopologyError> {
        self.validate_dimension(vertex_cochain.len(), self.vertex_count)?;

        Ok(self
            .edges
            .iter()
            .map(|edge| vertex_cochain[edge.target] - vertex_cochain[edge.source])
            .collect())
    }

    /// Applies the combinatorial graph Laplacian to a vertex cochain.
    pub fn laplacian(&self, vertex_cochain: &[f64]) -> Result<Vec<f64>, TopologyError> {
        let edge_cochain = self.coboundary(vertex_cochain)?;
        self.boundary(&edge_cochain)
    }

    /// Applies a conductance-weighted graph Laplacian to a vertex cochain.
    ///
    /// This is `B C B^T`, where `B` is the incidence matrix and `C` is the
    /// diagonal matrix of non-negative edge conductances. It is the first
    /// metric-dependent operator supplied by the crate and is positive
    /// semidefinite.
    pub fn weighted_laplacian(
        &self,
        vertex_cochain: &[f64],
        conductances: &[f64],
    ) -> Result<Vec<f64>, TopologyError> {
        self.validate_dimension(vertex_cochain.len(), self.vertex_count)?;
        self.validate_dimension(conductances.len(), self.edges.len())?;
        self.validate_conductances(conductances)?;

        let edge_cochain = self
            .coboundary(vertex_cochain)?
            .into_iter()
            .zip(conductances)
            .map(|(potential_difference, conductance)| potential_difference * conductance)
            .collect::<Vec<_>>();
        self.boundary(&edge_cochain)
    }

    /// Returns `B C B^T`, the conductance-weighted Laplacian matrix.
    pub fn weighted_laplacian_matrix(
        &self,
        conductances: &[f64],
    ) -> Result<Vec<Vec<f64>>, TopologyError> {
        self.validate_dimension(conductances.len(), self.edges.len())?;
        self.validate_conductances(conductances)?;

        let mut matrix = vec![vec![0.0; self.vertex_count]; self.vertex_count];
        for (edge, conductance) in self.edges.iter().zip(conductances) {
            matrix[edge.source][edge.source] += conductance;
            matrix[edge.target][edge.target] += conductance;
            matrix[edge.source][edge.target] -= conductance;
            matrix[edge.target][edge.source] -= conductance;
        }
        Ok(matrix)
    }

    /// Returns the number of weakly connected components.
    pub fn connected_components(&self) -> usize {
        if self.vertex_count == 0 {
            return 0;
        }

        let mut parents = (0..self.vertex_count).collect::<Vec<_>>();
        let mut ranks = vec![0u8; self.vertex_count];

        for edge in &self.edges {
            union(&mut parents, &mut ranks, edge.source, edge.target);
        }

        (0..self.vertex_count)
            .filter(|&vertex| find(&mut parents, vertex) == vertex)
            .count()
    }

    /// Returns the dimension of the first cycle space.
    ///
    /// For a finite graph this is `E - V + C`, including multigraph edges and
    /// self-loops in the count.
    pub fn cycle_rank(&self) -> usize {
        self.edges
            .len()
            .saturating_add(self.connected_components())
            .saturating_sub(self.vertex_count)
    }

    fn validate_vertex(&self, vertex: usize) -> Result<(), TopologyError> {
        if vertex < self.vertex_count {
            Ok(())
        } else {
            Err(TopologyError::InvalidVertex {
                vertex,
                vertex_count: self.vertex_count,
            })
        }
    }

    fn validate_dimension(&self, actual: usize, expected: usize) -> Result<(), TopologyError> {
        if actual == expected {
            Ok(())
        } else {
            Err(TopologyError::DimensionMismatch { expected, actual })
        }
    }

    fn validate_conductances(&self, conductances: &[f64]) -> Result<(), TopologyError> {
        for (edge, &conductance) in conductances.iter().enumerate() {
            if !conductance.is_finite() || conductance < 0.0 {
                return Err(TopologyError::InvalidConductance {
                    edge,
                    value: conductance,
                });
            }
        }
        Ok(())
    }
}

fn find(parents: &mut [usize], vertex: usize) -> usize {
    let parent = parents[vertex];
    if parent != vertex {
        parents[vertex] = find(parents, parent);
    }
    parents[vertex]
}

fn union(parents: &mut [usize], ranks: &mut [u8], left: usize, right: usize) {
    let mut left_root = find(parents, left);
    let mut right_root = find(parents, right);
    if left_root == right_root {
        return;
    }

    if ranks[left_root] < ranks[right_root] {
        std::mem::swap(&mut left_root, &mut right_root);
    }
    parents[right_root] = left_root;
    if ranks[left_root] == ranks[right_root] {
        ranks[left_root] += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle() -> OrientedGraph {
        let mut graph = OrientedGraph::with_vertices(3);
        graph.add_edge(0, 1).expect("valid edge");
        graph.add_edge(1, 2).expect("valid edge");
        graph.add_edge(2, 0).expect("valid edge");
        graph
    }

    #[test]
    fn incidence_boundary_and_coboundary_are_transposes() {
        let graph = triangle();

        assert_eq!(
            graph.incidence_matrix(),
            vec![
                vec![-1.0, 0.0, 1.0],
                vec![1.0, -1.0, 0.0],
                vec![0.0, 1.0, -1.0],
            ]
        );
        assert_eq!(graph.boundary(&[2.0, 3.0, 5.0]), Ok(vec![3.0, -1.0, -2.0]));
        assert_eq!(graph.coboundary(&[2.0, 3.0, 5.0]), Ok(vec![1.0, 2.0, -3.0]));
    }

    #[test]
    fn laplacian_annihilates_constant_potentials() {
        let graph = triangle();
        assert_eq!(graph.laplacian(&[4.0, 4.0, 4.0]), Ok(vec![0.0; 3]));
    }

    #[test]
    fn weighted_laplacian_uses_edge_conductance() {
        let graph = triangle();

        assert_eq!(
            graph.weighted_laplacian(&[1.0, 0.0, 0.0], &[2.0, 3.0, 5.0]),
            Ok(vec![7.0, -2.0, -5.0])
        );
        assert_eq!(
            graph.weighted_laplacian_matrix(&[2.0, 3.0, 5.0]),
            Ok(vec![
                vec![7.0, -2.0, -5.0],
                vec![-2.0, 5.0, -3.0],
                vec![-5.0, -3.0, 8.0],
            ])
        );
    }

    #[test]
    fn reports_components_and_cycles_for_multigraphs() {
        let mut graph = OrientedGraph::with_vertices(5);
        graph.add_edge(0, 1).expect("valid edge");
        graph.add_edge(0, 1).expect("valid parallel edge");
        graph.add_edge(2, 3).expect("valid edge");
        graph.add_edge(3, 3).expect("valid self-loop");

        assert_eq!(graph.connected_components(), 3);
        assert_eq!(graph.cycle_rank(), 2);
    }

    #[test]
    fn rejects_invalid_cell_indices_and_dimensions() {
        let mut graph = OrientedGraph::with_vertices(2);
        assert_eq!(
            graph.add_edge(0, 2),
            Err(TopologyError::InvalidVertex {
                vertex: 2,
                vertex_count: 2,
            })
        );
        assert_eq!(graph.boundary(&[]), Ok(vec![0.0, 0.0]));
        assert_eq!(
            graph.coboundary(&[1.0]),
            Err(TopologyError::DimensionMismatch {
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn rejects_invalid_conductance_explicitly() {
        let graph = triangle();
        let result = graph.weighted_laplacian(&[0.0; 3], &[1.0, f64::NAN, 1.0]);

        assert!(matches!(
            result,
            Err(TopologyError::InvalidConductance { edge: 1, value }) if value.is_nan()
        ));
    }
}

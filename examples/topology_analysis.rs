use rand::{SeedableRng, rngs::StdRng};
use tma_engine::geometry::{BranchNetwork, IFS, TMA};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ifs = IFS::new(vec![
        TMA::new([[0.83, 0.0], [0.0, 0.83]], [0.0, 0.12]).with_probability(0.55),
        TMA::new([[0.77, 0.18], [-0.18, 0.77]], [0.12, 0.16]).with_probability(0.22),
        TMA::new([[0.77, -0.18], [0.18, 0.77]], [-0.12, 0.16]).with_probability(0.23),
    ])?;

    let mut rng = StdRng::seed_from_u64(7);
    let mut branches = BranchNetwork::new([0.0, 0.0]);
    branches.grow_from_ifs(&ifs, &mut rng, 4);
    let graph = branches.to_oriented_graph()?;

    let unit_edge_cochain = vec![1.0; graph.edge_count()];
    let signed_degree = graph.boundary(&unit_edge_cochain)?;
    let mut conductances = Vec::with_capacity(graph.edge_count());
    for edge in branches.edges() {
        let node = &branches.nodes()[edge.to];
        conductances.push(node.capacity / node.depth.max(1) as f64);
    }

    let mut potential = vec![0.0; graph.vertex_count()];
    potential[graph.edges()[0].source] = 1.0;
    let weighted_response = graph.weighted_laplacian(&potential, &conductances)?;

    println!("Affine-generated topology");
    println!("  vertices: {}", graph.vertex_count());
    println!("  edges: {}", graph.edge_count());
    println!("  components: {}", graph.connected_components());
    println!("  cycle rank: {}", graph.cycle_rank());
    println!(
        "  signed-degree range: [{:.4}, {:.4}]",
        signed_degree.iter().copied().fold(f64::INFINITY, f64::min),
        signed_degree
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max)
    );
    println!(
        "  weighted response sum: {:.12}",
        weighted_response.iter().sum::<f64>()
    );

    Ok(())
}

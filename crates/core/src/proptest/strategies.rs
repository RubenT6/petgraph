use alloc::vec::Vec;

use proptest::prelude::*;

use crate::graph::{DirectedGraph, EditableGraph, UndirectedGraph};

/// Strategy to generate random (directed) graphs
///
/// The maximum number of edges will be the minimum of `max_edges` and `max_nodes^2`
///
/// # Panics
/// If either adding a node or edge to the graph initialized using `graph_constructor` yields an
/// error
pub fn directed_graph_strategy<
    G: DirectedGraph + EditableGraph<OwnedNodeData = N, OwnedEdgeData = E> + core::fmt::Debug,
    N: Arbitrary + Clone,
    E: Arbitrary + Clone,
>(
    max_nodes: usize,
    max_edges: usize,
    graph_constructor: impl Fn() -> G,
) -> impl Strategy<Value = G> {
    directed_graph_strategy_inner(
        prop::collection::vec(any::<N>(), 0..=max_nodes),
        prop::collection::vec(any::<E>(), 0..=max_edges),
        graph_constructor,
    )
    .prop_map(|(graph, _nodes, _edges)| graph)
}

/// Strategy to generate random (directed) graphs with nodes in `node_weights`
///
/// The maximum number of edges will be the minimum of `max_edges` and `node_weights.len()^2`
///
/// # Panics
/// If either adding a node or edge to the graph initialized using `graph_constructor` yields an
/// error
pub fn directed_graph_strategy_nodes<
    G: DirectedGraph + EditableGraph<OwnedNodeData = N, OwnedEdgeData = E> + core::fmt::Debug,
    N: Arbitrary + Clone,
    E: Arbitrary + Clone,
>(
    node_weights: Vec<N>,
    max_edges: usize,
    graph_constructor: impl Fn() -> G,
) -> impl Strategy<Value = G> {
    directed_graph_strategy_inner(
        Just(node_weights),
        prop::collection::vec(any::<E>(), 0..=max_edges),
        graph_constructor,
    )
    .prop_map(|(graph, _nodes, _edges)| graph)
}

/// Strategy to generate random (directed) graphs with edges in `edge_weights`
///
/// The maximum number of edges will be the minimum of `edge_weights.len()` and `max_nodes^2`
///
/// # Panics
/// If either adding a node or edge to the graph initialized using `graph_constructor` yields an
/// error
pub fn directed_graph_strategy_edges<
    G: DirectedGraph + EditableGraph<OwnedNodeData = N, OwnedEdgeData = E> + core::fmt::Debug,
    N: Arbitrary + Clone,
    E: Arbitrary + Clone,
>(
    max_nodes: usize,
    edge_weights: Vec<E>,
    graph_constructor: impl Fn() -> G,
) -> impl Strategy<Value = G> {
    directed_graph_strategy_inner(
        prop::collection::vec(any::<N>(), 0..=max_nodes),
        Just(edge_weights),
        graph_constructor,
    )
    .prop_map(|(graph, _nodes, _edges)| graph)
}

/// Strategy to generate random (directed) graphs with nodes in `node_weights` and
/// edges in `edge_weights`
///
/// The maximum number of nodes will be the minimum of `edge_weights.len()` and
/// `node_weights.len()^2`
///
/// # Panics
/// If either adding a node or edge to the graph initialized using `graph_constructor` yields an
/// error
pub fn directed_graph_strategy_nodes_edges<
    G: DirectedGraph + EditableGraph<OwnedNodeData = N, OwnedEdgeData = E> + core::fmt::Debug,
    N: Arbitrary + Clone,
    E: Arbitrary + Clone,
>(
    node_weights: Vec<N>,
    edge_weights: Vec<E>,
    graph_constructor: impl Fn() -> G,
) -> impl Strategy<Value = G> {
    directed_graph_strategy_inner(Just(node_weights), Just(edge_weights), graph_constructor)
        .prop_map(|(graph, _nodes, _edges)| graph)
}

/// Strategy to generate random (directed) graphs
///
/// # Panics
/// If either adding a node or edge to the graph initialized using `graph_constructor` yields an
/// error
pub fn directed_graph_strategy_inner<
    G: DirectedGraph + EditableGraph<OwnedNodeData = N, OwnedEdgeData = E> + core::fmt::Debug,
    N: Arbitrary + Clone,
    E: Arbitrary + Clone,
    NStrat: Strategy<Value = Vec<N>>,
    EStrat: Strategy<Value = Vec<E>>,
>(
    nodes: NStrat,
    edges: EStrat,
    graph_constructor: impl Fn() -> G,
) -> impl Strategy<Value = (G, Vec<N>, Vec<E>)> {
    (nodes, edges)
        .prop_flat_map(move |(node_weights, edge_weights)| {
            let num_nodes = node_weights.len();

            let mut node_pairs = Vec::new();
            for n1 in 0..num_nodes {
                for n2 in 0..num_nodes {
                    node_pairs.push((Just(n1), Just(n2)));
                }
            }

            (
                Just(node_weights),
                node_pairs.prop_shuffle(),
                Just(edge_weights),
            )
        })
        .prop_map(move |(node_weights, node_pairs, edge_weights)| {
            let mut graph = graph_constructor();
            let mut node_ids = Vec::with_capacity(node_weights.len());
            for weight in &node_weights {
                let node = graph.add_node(weight.clone()).unwrap();
                node_ids.push(node);
            }
            let max_edges = core::cmp::min(edge_weights.len(), node_pairs.len());

            for (i, &(source_idx, target_idx)) in node_pairs.iter().take(max_edges).enumerate() {
                let source = node_ids[source_idx];
                let target = node_ids[target_idx];
                let edge_weight = edge_weights[i].clone();
                let _unused = graph.add_edge(source, target, edge_weight).unwrap();
            }

            (graph, node_weights, edge_weights)
        })
}

/// Strategy to generate random (undirected) graphs
///
/// # Panics
/// If either adding a node or edge to the graph initialized using `graph_constructor` yields an
/// error
pub fn undirected_graph_strategy<
    G: UndirectedGraph + EditableGraph<OwnedNodeData = N, OwnedEdgeData = E> + core::fmt::Debug,
    N: Arbitrary + Clone,
    E: Arbitrary + Clone,
>(
    max_nodes: usize,
    max_edges: usize,
    graph_constructor: impl Fn() -> G,
) -> impl Strategy<Value = G> {
    prop::collection::vec(any::<N>(), 0..max_nodes)
        .prop_flat_map(move |node_weights| {
            let num_nodes = node_weights.len();

            let mut node_pairs = Vec::new();
            for n1 in 0..num_nodes {
                for n2 in 0..num_nodes {
                    node_pairs.push((Just(n1), Just(n2)));
                }
            }

            let max_edges = core::cmp::min(max_edges, node_pairs.len());

            (
                Just(node_weights),
                node_pairs.prop_shuffle(),
                0..=max_edges,
                prop::collection::vec(any::<E>(), max_edges),
            )
        })
        .prop_map(
            move |(node_weights, node_pairs, edge_count, edge_weights)| {
                let mut graph = graph_constructor();
                let mut node_ids = Vec::with_capacity(node_weights.len());
                for weight in node_weights {
                    let node = graph.add_node(weight).unwrap();
                    node_ids.push(node);
                }

                for (i, &(source_idx, target_idx)) in node_pairs.iter().take(edge_count).enumerate()
                {
                    let source = node_ids[source_idx];
                    let target = node_ids[target_idx];
                    let edge_weight = edge_weights[i].clone();
                    let _unused = graph.add_edge(source, target, edge_weight).unwrap();
                }

                graph
            },
        )
}

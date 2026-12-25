use crate::node::{Approach, ImbalancedNode, Movement, Node, NodeId, Volume};
use crate::utdf::Utdf;
use serde::{Deserialize, Serialize};
use std::borrow::Borrow;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Network<'a> {
    #[serde(borrow = "'a")]
    pub nodes: Vec<Node<'a>>,
}

impl<'a> Network<'a> {
    pub fn new(utdf: &'a Utdf) -> Self {
        let mut network = Network { nodes: vec![] };

        for node_no in utdf.get_nodes() {
            let node = Node::new(node_no, utdf);
            network.nodes.push(node);
        }

        network
    }

    pub fn find_node<N: Borrow<NodeId>>(&self, node_id_to_match: N) -> &Node<'a> {
        self.nodes
            .iter()
            .find(|n| &n.id == node_id_to_match.borrow())
            .unwrap()
    }

    fn find_node_mut<N: Borrow<NodeId>>(&mut self, node_id_to_match: N) -> &mut Node<'a> {
        let matched_position = self
            .nodes
            .iter()
            .position(|n| &n.id == node_id_to_match.borrow())
            .unwrap();

        self.nodes.get_mut(matched_position).unwrap()
    }

    pub fn get_approach_inflow(&self, node: &Node, approach: &Approach) -> Volume {
        let mut v = Volume(0.0);

        let (adj_node, adj_movements) = node.inflow_schema.get(approach).unwrap();

        let adj_node = self.find_node(adj_node);

        for adj_movement in adj_movements {
            let adj_approach = adj_movement.get_approach();

            let adj_volume = adj_node
                .outflow_schema
                .get(&adj_approach)
                .unwrap()
                .get(adj_movement)
                .unwrap();

            v = v + adj_volume;
        }

        v
    }

    pub fn get_approach_balance(&self, node: &Node, approach: &Approach) -> Volume {
        let inflow = self.get_approach_inflow(node, approach);
        let outflow = node.get_approach_outflow(approach);

        outflow - inflow
    }

    fn get_smallest_imbalance(network: &Network<'a>) -> ImbalancedNode<'a> {
        let mut imb_node = ImbalancedNode {
            id: NodeId(0),
            approach: Approach(""),
            imbalance: Volume(0.0),
        };

        for node in &network.nodes {
            for approach in node.inflow_schema.keys() {
                let imbalance = network.get_approach_balance(node, approach);

                if imbalance.abs() == Volume(0.0) {
                    continue;
                }

                if imb_node.imbalance == Volume(0.0) {
                    imb_node = ImbalancedNode {
                        id: node.id,
                        approach: *approach,
                        imbalance,
                    };
                } else {
                    if imbalance.abs() < imb_node.imbalance.abs() {
                        imb_node = ImbalancedNode {
                            id: node.id,
                            approach: *approach,
                            imbalance,
                        };
                    }
                }
            }
        }
        imb_node
    }

    pub fn get_inflow_movements<'b>(
        network: &'b Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b Volume> {
        let (adj_node_id_inflow, adj_movements_inflow) = network
            .find_node(imb_node.id)
            .inflow_schema
            .get(&imb_node.approach)
            .unwrap();

        let adj_node = network.find_node(adj_node_id_inflow);

        let mut inflow_movements = HashMap::new();

        for adj_movement_inflow in adj_movements_inflow {
            let movements_to_amend = adj_node
                .outflow_schema
                .get(&adj_movement_inflow.get_approach())
                .unwrap();

            let inflow_movement = movements_to_amend
                .keys()
                .find(|m| **m == *adj_movement_inflow)
                .unwrap();

            let inflow_volume = movements_to_amend.get(inflow_movement).unwrap();

            inflow_movements.insert(inflow_movement, inflow_volume);
        }
        inflow_movements
    }

    pub fn get_inflow_movements_mut<'b>(
        network: &'b mut Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b mut Volume> {
        let (adj_node_id_inflow, adj_movements_inflow) = network
            .find_node(imb_node.id)
            .inflow_schema
            .get(&imb_node.approach)
            .unwrap();

        let (adj_node_id_inflow, adj_movements_inflow) =
            (*adj_node_id_inflow, adj_movements_inflow.clone());

        let adj_node = network.find_node_mut(adj_node_id_inflow);

        let mut inflow_movements = HashMap::new();

        for movements_to_amend in adj_node.outflow_schema.values_mut() {
            for (movement_to_amend, volume_to_amend) in movements_to_amend {
                if adj_movements_inflow.contains(movement_to_amend) {
                    inflow_movements.insert(movement_to_amend, volume_to_amend);
                }
            }
        }

        inflow_movements
    }

    pub fn get_outflow_movements<'b>(
        network: &'b Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b Volume> {
        let node = network.find_node(imb_node.id);
        let movements = node.outflow_schema.get(&imb_node.approach).unwrap();

        let mut outflow_movements = HashMap::new();

        for (movement, volume) in movements {
            outflow_movements.insert(movement, volume);
        }

        outflow_movements
    }

    pub fn get_outflow_movements_mut<'b>(
        network: &'b mut Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b mut Volume> {
        let node = network.find_node_mut(imb_node.id);
        let movements = node.outflow_schema.get_mut(&imb_node.approach).unwrap();

        let mut outflow_movements = HashMap::new();

        for (movement, volume) in movements.iter_mut() {
            outflow_movements.insert(movement, volume);
        }

        outflow_movements
    }

    pub fn get_balanced_network(&self) -> Self {
        let mut network_balanced = self.clone();

        '_loop: {
            // Imitating python for..else syntax with this labeled loop.
            for _ in 1..10_000 {
                let imb_node = Self::get_smallest_imbalance(&network_balanced);

                if imb_node.imbalance == Volume(0.0) {
                    break '_loop;
                }

                let (movements_mut, movements_initial) = if imb_node.imbalance > Volume(0.0) {
                    (
                        Self::get_inflow_movements_mut(&mut network_balanced, &imb_node),
                        Self::get_inflow_movements(self, &imb_node),
                    )
                } else {
                    (
                        Self::get_outflow_movements_mut(&mut network_balanced, &imb_node),
                        Self::get_outflow_movements(self, &imb_node),
                    )
                };

                let mut volume_to_sum;
                let mut summed_volume = Volume(0.0);

                let volume_total_initial: Volume = movements_initial.values().sum();

                if volume_total_initial == Volume(0.0) {
                    if imb_node.imbalance > Volume(0.0) {
                        let (inflow_n, inflow_m) = self
                            .find_node(imb_node.id)
                            .inflow_schema
                            .get(&imb_node.approach)
                            .unwrap();

                        let inflow_m: Vec<_> = inflow_m.iter().map(|x| x.0).collect();

                        panic!(
                            "\nThe program works by scaling up already placed volumes. If all movements of \x1b[1;36minflow\x1b[0m have \x1b[1;31mZero\x1b[0m volumes, the program would fail. Approach \x1b[1;36m{}\x1b[0m of \x1b[1;36mNode {}\x1b[0m cannot be balanced because all incoming volumes from Movements \x1b[1;31m{:?}\x1b[0m of \x1b[1;31mNode {}\x1b[0m are \x1b[1;31mZero\x1b[0m. Provide initial volumes from the field or by engineering judgement.\n",
                            imb_node.approach,
                            i64::from(imb_node.id),
                            inflow_m,
                            inflow_n.0
                        );
                    } else {
                        panic!(
                            "\nThe program works by scaling up already placed volumes. If all movements of \x1b[1;36moutflow\x1b[0m have \x1b[1;31mZero\x1b[0m volumes, the program would fail. Approach \x1b[1;36m{}\x1b[0m of \x1b[1;36mNode {}\x1b[0m cannot be balanced because all outgoing volumes are \x1b[1;31mZero\x1b[0m. Provide initial volumes from the field or by engineering judgement.\n",
                            imb_node.approach,
                            i64::from(imb_node.id),
                        );
                    }
                }

                let move_count = movements_initial.len();

                let mut movements_mut_sorted: Vec<_> = movements_mut.into_iter().collect();
                movements_mut_sorted.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap());

                for (idx, (m_mut, v_mut)) in movements_mut_sorted.into_iter().enumerate() {
                    let v = movements_initial.get(m_mut).unwrap();

                    let imbalance = imb_node.imbalance.abs();

                    if idx + 1 != move_count {
                        volume_to_sum = (imbalance * *v / volume_total_initial).round();
                        summed_volume = summed_volume + volume_to_sum;
                    } else {
                        volume_to_sum = imbalance - summed_volume;
                    }

                    *v_mut = *v_mut + volume_to_sum;
                }
            }

            panic!(
"
The balancing algorithm completed 10,000 iterations but \x1b[1;31mno solution\x1b[0m was reached. Possible reasons-
1. The network is \x1b[1;31mpoorly\x1b[0m connected.
2. Multiple movements belonging to the same inflow or outflow group might have \x1b[1;31mequal\x1b[0m volumes.
"
            )
        }

        network_balanced
    }
}

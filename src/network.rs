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

    pub fn find_node(&self, node_id_to_match: impl Borrow<NodeId>) -> &Node<'a> {
        self.nodes
            .iter()
            .find(|n| &n.id == node_id_to_match.borrow())
            .unwrap()
    }

    fn find_node_mut(&mut self, node_id_to_match: impl Borrow<NodeId>) -> &mut Node<'a> {
        let matched_position = self
            .nodes
            .iter()
            .position(|n| &n.id == node_id_to_match.borrow())
            .unwrap();

        self.nodes.get_mut(matched_position).unwrap()
    }

    pub fn get_approach_inflow(&self, node: &Node, app: &Approach) -> Volume {
        let mut v = Volume(0.0);

        let (adj_node, adj_movs) = node.inflow_schema.get(app).unwrap();

        let adj_node = self.find_node(adj_node);

        for adj_mov in adj_movs {
            let adj_app = adj_mov.get_approach();

            let adj_vol = adj_node
                .outflow_schema
                .get(&adj_app)
                .unwrap()
                .get(adj_mov)
                .unwrap();

            v = v + adj_vol;
        }

        v
    }

    pub fn get_approach_balance(&self, node: &Node, app: &Approach) -> Volume {
        let inflow = self.get_approach_inflow(node, app);
        let outflow = node.get_approach_outflow(app);

        outflow - inflow
    }

    fn get_smallest_imbalance(network: &Network<'a>) -> ImbalancedNode<'a> {
        let mut imb_node = ImbalancedNode {
            id: NodeId(0),
            app: Approach(""),
            imbalance: Volume(0.0),
        };

        for node in &network.nodes {
            for app in node.inflow_schema.keys() {
                let imbalance = network.get_approach_balance(node, app);

                if imbalance.abs() == Volume(0.0) {
                    continue;
                }

                if imb_node.imbalance == Volume(0.0) {
                    imb_node = ImbalancedNode {
                        id: node.id,
                        app: *app,
                        imbalance,
                    };
                } else {
                    if imbalance.abs() < imb_node.imbalance.abs() {
                        imb_node = ImbalancedNode {
                            id: node.id,
                            app: *app,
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
        let (adj_node_id_inflow, adj_movs_inflow) = network
            .find_node(imb_node.id)
            .inflow_schema
            .get(&imb_node.app)
            .unwrap();

        let adj_node = network.find_node(adj_node_id_inflow);

        let mut inflow_movs = HashMap::new();

        for adj_mov_inflow in adj_movs_inflow {
            let movs_to_amend = adj_node
                .outflow_schema
                .get(&adj_mov_inflow.get_approach())
                .unwrap();

            let inflow_mov = movs_to_amend
                .keys()
                .find(|m| **m == *adj_mov_inflow)
                .unwrap();

            let inflow_vol = movs_to_amend.get(inflow_mov).unwrap();

            inflow_movs.insert(inflow_mov, inflow_vol);
        }
        inflow_movs
    }

    pub fn get_inflow_movements_mut<'b>(
        network: &'b mut Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b mut Volume> {
        let (adj_node_id_inflow, adj_movs_inflow) = network
            .find_node(imb_node.id)
            .inflow_schema
            .get(&imb_node.app)
            .unwrap();

        let (adj_node_id_inflow, adj_movs_inflow) = (*adj_node_id_inflow, adj_movs_inflow.clone());

        let adj_node = network.find_node_mut(adj_node_id_inflow);

        let mut inflow_movs = HashMap::new();

        for movs_to_amend in adj_node.outflow_schema.values_mut() {
            for (mov_to_amend, vol_to_amend) in movs_to_amend {
                if adj_movs_inflow.contains(mov_to_amend) {
                    inflow_movs.insert(mov_to_amend, vol_to_amend);
                }
            }
        }

        inflow_movs
    }

    pub fn get_outflow_movements<'b>(
        network: &'b Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b Volume> {
        let node = network.find_node(imb_node.id);
        let movs = node.outflow_schema.get(&imb_node.app).unwrap();

        let mut outflow_movs = HashMap::new();

        for (mov, vol) in movs {
            outflow_movs.insert(mov, vol);
        }

        outflow_movs
    }

    pub fn get_outflow_movements_mut<'b>(
        network: &'b mut Network<'a>,
        imb_node: &ImbalancedNode<'a>,
    ) -> HashMap<&'b Movement<'a>, &'b mut Volume> {
        let node = network.find_node_mut(imb_node.id);
        let movs = node.outflow_schema.get_mut(&imb_node.app).unwrap();

        let mut outflow_movs = HashMap::new();

        for (mov, vol) in movs.iter_mut() {
            outflow_movs.insert(mov, vol);
        }

        outflow_movs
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

                let (movs_mut, movs_initial) = if imb_node.imbalance > Volume(0.0) {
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

                let mut vol_to_sum;
                let mut summed_vol = Volume(0.0);

                let vol_total_initial: Volume = movs_initial.values().sum();

                if vol_total_initial == Volume(0.0) {
                    if imb_node.imbalance > Volume(0.0) {
                        let (inflow_n, inflow_m) = self
                            .find_node(imb_node.id)
                            .inflow_schema
                            .get(&imb_node.app)
                            .unwrap();

                        let inflow_m: Vec<_> = inflow_m.iter().map(|x| x.0).collect();

                        panic!(
                            "\nThe program works by scaling up already placed volumes. If all movements of \x1b[1;36minflow\x1b[0m have \x1b[1;31mZero\x1b[0m volumes, the program would fail. Approach \x1b[1;36m{}\x1b[0m of \x1b[1;36mNode {}\x1b[0m cannot be balanced because all incoming volumes from Movements \x1b[1;31m{:?}\x1b[0m of \x1b[1;31mNode {}\x1b[0m are \x1b[1;31mZero\x1b[0m. Provide initial volumes from the field or by engineering judgement.\n",
                            imb_node.app,
                            u64::from(imb_node.id),
                            inflow_m,
                            inflow_n.0
                        );
                    } else {
                        panic!(
                            "\nThe program works by scaling up already placed volumes. If all movements of \x1b[1;36moutflow\x1b[0m have \x1b[1;31mZero\x1b[0m volumes, the program would fail. Approach \x1b[1;36m{}\x1b[0m of \x1b[1;36mNode {}\x1b[0m cannot be balanced because all outgoing volumes are \x1b[1;31mZero\x1b[0m. Provide initial volumes from the field or by engineering judgement.\n",
                            imb_node.app,
                            u64::from(imb_node.id),
                        );
                    }
                }

                let move_count = movs_initial.len();

                let mut movs_mut_sorted: Vec<_> = movs_mut.into_iter().collect();
                movs_mut_sorted.sort_by(|x, y| x.1.partial_cmp(&y.1).unwrap());

                for (idx, (mov_mut, vol_mut)) in movs_mut_sorted.into_iter().enumerate() {
                    let v = movs_initial.get(mov_mut).unwrap();

                    let imbalance = imb_node.imbalance.abs();

                    if idx + 1 != move_count {
                        vol_to_sum = (imbalance * *v / vol_total_initial).round();
                        summed_vol = summed_vol + vol_to_sum;
                    } else {
                        vol_to_sum = imbalance - summed_vol;
                    }

                    *vol_mut = *vol_mut + vol_to_sum;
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

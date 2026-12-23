use crate::node::{Approach, Movement, NodeId, Volume};
use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Error, Formatter};
use std::num::{ParseFloatError, ParseIntError};
use std::ops::{Index, RangeFrom};

// CELL
#[derive(Clone, Debug)]
struct Cell<'a>(&'a str);

impl<'a> Display for Cell<'a> {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
        let v = self.0;

        write!(f, "{v}")
    }
}

// ROW
#[derive(Clone, Debug)]
struct Row<'a>(Vec<Cell<'a>>);

impl<'a> Row<'a> {
    fn first(&self) -> Option<&Cell<'a>> {
        self.0.first()
    }

    // fn get(&self, index: usize) -> Option<&Cell<'a>> {
    //     self.0.get(index)
    // }

    fn iter(&'a self) -> std::slice::Iter<'a, Cell<'a>> {
        self.0.iter()
    }
}

impl<'a> Index<usize> for Row<'a> {
    type Output = Cell<'a>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

impl<'a> Index<RangeFrom<usize>> for Row<'a> {
    type Output = [Cell<'a>];

    fn index(&self, index: RangeFrom<usize>) -> &Self::Output {
        &self.0[index]
    }
}

impl<'a> IntoIterator for Row<'a> {
    type Item = Cell<'a>;
    type IntoIter = <Vec<Cell<'a>> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

// TABLE
#[derive(Clone, Debug)]
struct Table<'a>(Vec<Row<'a>>);

impl<'a> Table<'a> {
    fn first(&self) -> Option<&Row<'a>> {
        self.0.first()
    }

    // fn get(&self, index: usize) -> Option<&Row<'a>> {
    //     self.0.get(index)
    // }

    fn iter(&'a self) -> std::slice::Iter<'a, Row<'a>> {
        self.0.iter()
    }

    fn get_row_pos(&self, predicate: impl Fn(&Row) -> bool) -> Option<usize> {
        for (row_index, row) in self.iter().enumerate() {
            if predicate(row) {
                return Some(row_index);
            }
        }

        None
    }

    fn get_col_pos(&self, col_head: &str) -> Option<usize> {
        let header = self.first().unwrap();

        for (col_index, col) in header.iter().enumerate() {
            if col.0.to_lowercase() == col_head.to_lowercase() {
                return Some(col_index);
            }
        }

        None
    }

    fn get_att_value(
        &'a self,
        row_predicate: impl Fn(&Row) -> bool,
        column_head: &str,
    ) -> Option<&'a Cell<'a>> {
        let row_pos = self.get_row_pos(row_predicate)?;
        let col_pos = self.get_col_pos(column_head)?;

        Some(&self[row_pos][col_pos])
    }
}

impl<'a> Index<usize> for Table<'a> {
    type Output = Row<'a>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

#[derive(Clone, Debug)]
pub struct Utdf<'a> {
    node_table: Table<'a>,
    link_table: Table<'a>,
    lane_table: Table<'a>,
}

impl<'a> Utdf<'a> {
    pub fn new(text: &'a str) -> Utdf<'a> {
        let utdf_chunks = Utdf::get_utdf_sections_as_chunks(text);
        let utdf_array = Utdf::get_section_chunks_as_tuple(utdf_chunks);

        Utdf {
            node_table: utdf_array[1].clone(),
            link_table: utdf_array[2].clone(),
            lane_table: utdf_array[3].clone(),
        }
    }

    fn get_utdf_sections_as_chunks(text: &'a str) -> Vec<&'a str> {
        let headers = [
            "[Network]\r\nNetwork Settings\r\n",
            "[Nodes]\r\nNode Data\r\n",
            "[Links]\r\nLink Data\r\n",
            "[Lanes]\r\nLane Group Data\r\n",
            "[Timeplans]\r\nTiming Plan Settings\r\n",
            "[Phases]\r\nPhasing Data\r\n",
        ];

        let mut header_indices = [0, 0, 0, 0, 0, 0, text.len()];
        let mut header_lens = [0; 6];

        for (pos, header) in headers.iter().enumerate() {
            let idx = text.find(header).unwrap();
            header_indices[pos] = idx;

            let len = header.len();
            header_lens[pos] = len;
        }

        let walkback = "\r\n".len();

        let mut csv_chunks = vec![""];

        for p in 0..6 {
            let chunk = &text[header_indices[p] + header_lens[p]..header_indices[p + 1] - walkback];
            csv_chunks.push(chunk);
        }

        // First element is "". Ignore first element when looping over.
        csv_chunks
    }

    fn get_section_chunks_as_tuple(chunks: Vec<&'a str>) -> Vec<Table<'a>> {
        let mut utdf_as_vec = vec![];

        // Ignoring first element of chunks with &chunks[1..] as it is "" and should be ignored.
        for chunk in &chunks[1..] {
            let lines = chunk.lines();

            let mut chunk_vec = vec![];

            for line in lines {
                let values: Vec<&str> = line.split(",").collect();

                let mut owned_values = vec![];
                for value in values {
                    owned_values.push(Cell(value));
                }

                chunk_vec.push(Row(owned_values));
            }
            utdf_as_vec.push(Table(chunk_vec))
        }

        // First element is "". Consider this when indexing.
        utdf_as_vec
    }

    pub fn get_node_outflow_schema<N: Borrow<i64>>(
        &'a self,
        node: N,
    ) -> HashMap<Approach<'a>, HashMap<Movement<'a>, Volume>> {
        let mut schema = HashMap::new();

        // Get Volume row index of INTID x
        let row_index = self.lane_table.get_row_pos(|row| {
            row.first().unwrap().0.to_lowercase() == "volume"
                && row[1].0.to_lowercase() == node.borrow().to_string().to_lowercase()
        });
        if row_index.is_none() {
            return schema;
        }

        let header_cells = self.lane_table.first().unwrap();
        for (col_index, header_cell) in header_cells.iter().enumerate() {
            let column = &header_cell.0;

            if ["recordname", "intid"].contains(&column.to_lowercase().as_str()) {
                continue;
            }

            let movement = *column;
            let approach = &column[0..2];

            let volume = self.lane_table[row_index.unwrap()][col_index].0;

            let volume: Result<f64, ParseFloatError> = volume.parse();
            if volume.is_err() {
                continue;
            }

            let approach = Approach(approach);
            let movement = Movement(movement);
            let volume = Volume(volume.unwrap());

            schema.entry(approach).or_insert(HashMap::new());
            schema.get_mut(&approach).unwrap().insert(movement, volume);
        }

        schema
    }

    pub fn get_node_inflow_schema<N: Borrow<i64>>(
        &'a self,
        node: N,
    ) -> HashMap<Approach<'a>, (NodeId, Vec<Movement<'a>>)> {
        let node = node.borrow();

        let mut schema = HashMap::new();

        // Get Volume row index of INTID x
        let row_index = self.lane_table.get_row_pos(|row| {
            row.first().unwrap().0.to_lowercase() == "up node"
                && row[1].0.to_lowercase() == node.to_string().to_lowercase()
        });
        if row_index.is_none() {
            return schema;
        }

        //--------------------

        let header_cells = self.lane_table.first().unwrap();
        for (col_index, header_cell) in header_cells.iter().enumerate() {
            let column = &header_cell.0;

            if ["recordname", "intid"].contains(&column.to_lowercase().as_str()) {
                continue;
            }

            let approach = &column[0..2];

            let up_node = &self.lane_table[row_index.unwrap()][col_index].0;

            let up_node: Result<i64, ParseIntError> = up_node.parse();
            if up_node.is_err() {
                continue;
            }

            // Check if the approach has any lanes. If not, then ignore the approach.
            let lane_count = self.link_table.get_att_value(
                |row| {
                    row.first().unwrap().0.to_lowercase() == "lanes"
                        && row[1].0.to_lowercase() == node.to_string().to_lowercase()
                },
                approach,
            );
            if lane_count.is_none() {
                panic!("Cell could not be found for row 'lanes' and column {approach}.")
            }

            let lane_count: Result<i64, ParseIntError> = lane_count.unwrap().0.parse();
            if let Err(e) = lane_count {
                panic!(
                    "Error {e} was found while parsing lane_count for approach {approach} of node {node}."
                )
            };

            if lane_count.unwrap() == 0 {
                continue;
            }
            //  //

            let approach = Approach(approach);
            let up_node = up_node.unwrap();

            let mut focus_node = up_node;
            let mut node_downstream_of_focus = *node;

            if self.is_auxiliary_node(focus_node)
                && let Some(i) =
                    self.find_upstream_primary_node(node_downstream_of_focus, focus_node)
            {
                (node_downstream_of_focus, focus_node) = i;
            }

            //------------------

            let mut movements = vec![];

            let row_index = self.lane_table.get_row_pos(|row| {
                row.first().unwrap().0.to_lowercase() == "dest node"
                    && row[1].0.to_lowercase() == focus_node.to_string().to_lowercase()
            });
            if row_index.is_none() {
                continue;
            }

            let header_cells = self.lane_table.first().unwrap();
            for (col_index, header_cell) in header_cells.iter().enumerate() {
                let column = &header_cell.0;

                if ["recordname", "intid"].contains(&column.to_lowercase().as_str()) {
                    continue;
                }

                let movement = *column;

                let dest_node = &self.lane_table[row_index.unwrap()][col_index].0;

                let dest_node: Result<i64, ParseIntError> = dest_node.parse();
                if dest_node.is_err() {
                    continue;
                }

                if dest_node.unwrap() != node_downstream_of_focus {
                    continue;
                }

                let movement = Movement(movement);
                movements.push(movement);
            }

            schema
                .entry(approach)
                .or_insert((NodeId(focus_node), movements));
        }
        schema
    }

    pub fn get_adjacent_nodes<N: Borrow<i64>>(&self, node: N) -> HashSet<NodeId> {
        let node = node.borrow();
        // Get Upstream Node row index of INTID x

        let mut up_nodes = HashSet::new();

        let row_index = self.link_table.get_row_pos(|row| {
            row.first().unwrap().0.to_lowercase() == "up id"
                && row[1].0.to_lowercase() == node.to_string().to_lowercase()
        });
        if row_index.is_none() {
            return up_nodes;
        }

        let header_cells = self.link_table.first().unwrap();
        for (col_index, header_cell) in header_cells.iter().enumerate() {
            let column = &header_cell.0;

            if ["recordname", "intid"].contains(&column.to_lowercase().as_str()) {
                continue;
            }

            let up_node = &self.link_table[row_index.unwrap()][col_index].0;

            let up_node: Result<i64, ParseIntError> = up_node.parse();
            if up_node.is_err() {
                continue;
            }

            up_nodes.insert(NodeId(up_node.unwrap()));
        }
        up_nodes
    }

    pub fn get_x<N: Borrow<i64>>(&self, node_id: N) -> i64 {
        self.node_table
            .get_att_value(
                |row| {
                    row.first().unwrap().0.to_lowercase()
                        == node_id.borrow().to_string().to_lowercase()
                },
                "x",
            )
            .unwrap()
            .0
            .parse()
            .unwrap()
    }

    pub fn get_y<N: Borrow<i64>>(&self, node_id: N) -> i64 {
        self.node_table
            .get_att_value(
                |row| {
                    row.first().unwrap().0.to_lowercase()
                        == node_id.borrow().to_string().to_lowercase()
                },
                "y",
            )
            .unwrap()
            .0
            .parse()
            .unwrap()
    }

    fn is_auxiliary_node<N: Borrow<i64>>(&self, id: N) -> bool {
        let row_index = self.lane_table.get_row_pos(|row| {
            row.first().unwrap().0.to_lowercase() == "up node"
                && row[1].0.to_lowercase() == id.borrow().to_string().to_lowercase()
        });

        row_index.is_none()
    }

    fn find_upstream_primary_node<N: Borrow<i64>>(
        &self,
        node_downstream_of_focus: N,
        focus_node: N,
    ) -> Option<(i64, i64)> {
        let mut focus_node = *focus_node.borrow();
        let mut node_downstream_of_focus = *node_downstream_of_focus.borrow();

        'outer: loop {
            let adj_nodes: HashSet<_> = self
                .get_adjacent_nodes(focus_node)
                .iter()
                .map(|x| x.0)
                .collect();

            // Assumption: Nodes that are auxiliary will not have more the 2 connected nodes.
            assert!(adj_nodes.len() <= 2);

            for adj_node in adj_nodes {
                if adj_node.borrow() == node_downstream_of_focus.borrow() {
                    continue;
                }

                node_downstream_of_focus = focus_node;
                focus_node = adj_node;

                if self.is_auxiliary_node(focus_node) {
                    continue 'outer;
                } else {
                    return Some((node_downstream_of_focus, focus_node));
                }
            }

            return None;
        }
    }

    pub fn get_nodes(&self) -> Vec<i64> {
        let mut nodes = vec![];

        for row in self.node_table.iter() {
            let node: Result<i64, ParseIntError> = row.first().unwrap().0.parse();
            match node {
                Ok(i) => nodes.push(i),
                Err(_) => continue,
            }
        }

        nodes
    }

    pub fn write_volume<P: Borrow<std::path::PathBuf>>(
        network: crate::network::Network,
        csv_write_path: P,
    ) {
        let mut table = vec![vec![String::from("INTID")]];
        let mut m_pos = HashMap::new();

        for node in &network.nodes {
            table.push(vec![node.id.0.to_string()]);
        }

        for node in network.nodes {
            let id = node.id.0.to_string();

            for (_, movements) in node.outflow_schema {
                for (movement, volume) in movements {
                    let m = movement.0.to_owned();
                    let v = volume.0.to_string();

                    if !m_pos.contains_key(&m) {
                        table.first_mut().unwrap().push(m.clone());
                        m_pos.insert(m.clone(), table.first().unwrap().len() - 1);

                        for item in &mut table[1..] {
                            item.push(String::from(""));
                        }
                    }

                    let item = table.iter_mut().find(|x| x[0] == id).unwrap();
                    let pos = *m_pos.get(&m).unwrap();
                    item[pos] = v;
                }
            }
        }

        let mut text_to_write = String::from("Turning Movement Count\n60 Minute Counts\n");

        for row in table {
            let line = row.join(",") + "\n";
            text_to_write += line.as_str();
        }

        std::fs::write(csv_write_path.borrow(), text_to_write).unwrap();
    }
}

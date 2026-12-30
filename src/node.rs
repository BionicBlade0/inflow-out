use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt::{Display, Error, Formatter};
use std::iter::{Iterator, Sum};
use std::ops::{Add, Div, Mul, Sub};

////// APPROACH //////
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Approach<'a>(pub &'a str);

impl<'a> Display for Approach<'a> {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
        let v = self.0;

        write!(f, "{v}")
    }
}

impl<'a> From<Approach<'a>> for String {
    fn from(value: Approach) -> Self {
        value.0.to_string()
    }
}

impl<'a> From<Approach<'a>> for &'a str {
    fn from(value: Approach<'a>) -> Self {
        value.0
    }
}

////// MOVEMENT //////
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct Movement<'b>(pub &'b str);

impl<'a> Movement<'a> {
    pub fn get_approach(&self) -> Approach<'a> {
        Approach(&self.0[0..2])
    }
}

impl<'a> From<Movement<'a>> for &'a str {
    fn from(value: Movement<'a>) -> Self {
        value.0
    }
}

impl<'a> Display for Movement<'a> {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
        write!(f, "{}", self.0)
    }
}

////// VOLUME //////
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, PartialOrd, Serialize)]
pub struct Volume(pub f64);

impl Volume {
    pub fn abs(&self) -> Self {
        Volume(self.0.abs())
    }

    pub fn round(&self) -> Self {
        Volume(self.0.round())
    }
}

impl Display for Volume {
    fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
        write!(f, "{}", self.0)
    }
}

impl From<Volume> for f64 {
    fn from(value: Volume) -> f64 {
        value.0
    }
}

impl From<&Volume> for f64 {
    fn from(value: &Volume) -> f64 {
        value.0
    }
}

impl Add<Self> for Volume {
    // Balance + Balance
    type Output = Volume;

    fn add(self, rhs: Self) -> Self::Output {
        Volume(self.0 + rhs.0)
    }
}

impl Add<Self> for &Volume {
    // &Balance + &Balance
    type Output = Volume;

    fn add(self, rhs: Self) -> Self::Output {
        Volume(self.0 + rhs.0)
    }
}

impl Add<&Self> for Volume {
    // Balance + &Balance
    type Output = Volume;

    fn add(self, rhs: &Self) -> Self::Output {
        Volume(self.0 + rhs.0)
    }
}

impl Add<Volume> for &Volume {
    // &Balance + Balance
    type Output = Volume;

    fn add(self, rhs: Volume) -> Self::Output {
        Volume(self.0 + rhs.0)
    }
}

impl Sub<Self> for Volume {
    // Balance - Balance
    type Output = Volume;

    fn sub(self, rhs: Self) -> Self::Output {
        Volume(self.0 - rhs.0)
    }
}

impl Sub<Self> for &Volume {
    // &Balance - &Balance
    type Output = Volume;

    fn sub(self, rhs: Self) -> Self::Output {
        Volume(self.0 - rhs.0)
    }
}

impl Sub<&Self> for Volume {
    // Balance - &Balance
    type Output = Volume;

    fn sub(self, rhs: &Self) -> Self::Output {
        Volume(self.0 - rhs.0)
    }
}

impl Sub<Volume> for &Volume {
    // &Balance - Balance
    type Output = Volume;

    fn sub(self, rhs: Volume) -> Self::Output {
        Volume(self.0 - rhs.0)
    }
}

impl Mul<Self> for Volume {
    // Balance * Balance
    type Output = Volume;

    fn mul(self, rhs: Self) -> Self::Output {
        Volume(self.0 * rhs.0)
    }
}

impl Mul<Self> for &Volume {
    // &Balance * &Balance
    type Output = Volume;

    fn mul(self, rhs: Self) -> Self::Output {
        Volume(self.0 * rhs.0)
    }
}

impl Mul<&Self> for Volume {
    // Balance * &Balance
    type Output = Volume;

    fn mul(self, rhs: &Self) -> Self::Output {
        Volume(self.0 * rhs.0)
    }
}

impl Mul<Volume> for &Volume {
    // &Balance * Balance
    type Output = Volume;

    fn mul(self, rhs: Volume) -> Self::Output {
        Volume(self.0 * rhs.0)
    }
}

impl Div<Self> for Volume {
    // Balance / Balance
    type Output = Volume;

    fn div(self, rhs: Self) -> Self::Output {
        Volume(self.0 / rhs.0)
    }
}

impl Div<Self> for &Volume {
    // &Balance/+ &Balance
    type Output = Volume;

    fn div(self, rhs: Self) -> Self::Output {
        Volume(self.0 / rhs.0)
    }
}

impl Div<&Self> for Volume {
    // Balance / &Balance
    type Output = Volume;

    fn div(self, rhs: &Self) -> Self::Output {
        Volume(self.0 / rhs.0)
    }
}

impl Div<Volume> for &Volume {
    // &Balance/+ Balance
    type Output = Volume;

    fn div(self, rhs: Volume) -> Self::Output {
        Volume(self.0 / rhs.0)
    }
}

impl<'a> Sum<&'a Self> for Volume {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = &'a Self>,
    {
        let mut total = 0.0;

        for item in iter {
            total += item.0;
        }

        Volume(total)
    }
}

impl<'a> Sum<&'a &'a Self> for Volume {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = &'a &'a Self>,
    {
        let mut total = 0.0;

        for item in iter {
            total += item.0;
        }

        Volume(total)
    }
}

////// NODE ID //////
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
pub struct NodeId(pub u64);

impl NodeId {
    pub fn new(item: u64) -> Self {
        NodeId(item)
    }
}

impl From<NodeId> for u64 {
    fn from(value: NodeId) -> u64 {
        value.0
    }
}

impl From<&NodeId> for u64 {
    fn from(value: &NodeId) -> u64 {
        value.0
    }
}

pub struct ImbalancedNode<'a> {
    pub id: NodeId,
    pub approach: Approach<'a>,
    pub imbalance: Volume,
}

////// NODE //////
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Node<'a> {
    pub id: NodeId,
    pub adjacent_nodes: HashSet<NodeId>,
    #[serde(borrow = "'a")]
    pub inflow_schema: HashMap<Approach<'a>, (NodeId, Vec<Movement<'a>>)>,
    pub outflow_schema: HashMap<Approach<'a>, HashMap<Movement<'a>, Volume>>,
    pub x: i64,
    pub y: i64,
}

impl<'a> Node<'a> {
    pub fn new(node_id: u64, utdf: &'a crate::utdf::Utdf) -> Self {
        Node {
            id: NodeId(node_id),
            adjacent_nodes: utdf.get_adjacent_nodes(node_id),
            inflow_schema: utdf.get_node_inflow_schema(node_id),
            outflow_schema: utdf.get_node_outflow_schema(node_id),
            x: utdf.get_x(node_id),
            y: utdf.get_y(node_id),
        }
    }

    pub fn get_approach_outflow(&self, approach: &Approach) -> Volume {
        let movements = self.outflow_schema.get(approach).unwrap();

        movements.values().sum()
    }
}

// pub struct DisplayNode<'a, 'b>(pub &'b Vec<Node<'a>>);

// impl<'a, 'b> Display for DisplayNode<'a, 'b> {
//     fn fmt(&self, f: &mut Formatter) -> Result<(), Error> {
//         let v = self.0;

//         write!(f, "{:#?}", v)
//     }
// }

#[derive(Debug)]
pub struct DisplayNode<'a> {
    pub id: u64,
    pub adjacent_nodes: HashSet<u64>,
    pub inflow_schema: HashMap<&'a str, (u64, Vec<&'a str>)>,
    pub outflow_schema: HashMap<&'a str, HashMap<&'a str, f64>>,
    pub x: i64,
    pub y: i64,
}

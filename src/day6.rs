use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

/// Return the rings; a contiguous stretch of nodes a specific distane from the end
pub fn rings(nodes: &HashMap<u32, HashSet<u32>>) -> Vec<HashSet<u32>> {
    let mut unprocessed = nodes.clone();
    let mut processed: HashSet<u32> = HashSet::new();
    let mut segs: Vec<HashSet<u32>> = Vec::new();
    while unprocessed.len() > 0 {
        let seg: HashSet<u32> = unprocessed
            .iter()
            .filter_map(|(k, v)| {
                // unprocessed nodes connected to k
                let unprocessed_nodes: Vec<_> = v
                    .iter()
                    .filter(|node| unprocessed.contains_key(node))
                    .collect();
                if unprocessed_nodes.len() <= 3 {
                    Some(k.clone())
                } else {
                    None
                }
            })
            .collect();
        seg.iter().for_each(|x| {
            unprocessed.remove(&x);
            processed.insert(*x);
        });
        segs.push(seg);
    }
    segs
}

pub fn day6() {
    let s = read_to_string("input/day6.txt").unwrap();
    // map from node to their connections
    let mut nodes: HashMap<u32, HashSet<u32>> = HashMap::new();
    s.trim().lines().for_each(|x| {
        let (k, vs) = x.split_once("-").unwrap();
        let node: u32 = k.parse().unwrap();
        let connections: HashSet<u32> = vs.split(",").map(|v| v.parse().unwrap()).collect();
        assert!(!connections.contains(&node));
        connections.iter().for_each(|val| match nodes.entry(*val) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().insert(node);
            }
            Entry::Vacant(entry) => {
                entry.insert([node].into());
            }
        });
        match nodes.entry(node) {
            Entry::Occupied(mut entry) => {
                entry.get_mut().extend(connections);
            }
            Entry::Vacant(entry) => {
                entry.insert(connections);
            }
        }
    });
    let r = rings(&nodes);
    println!("{:?}", r[r.len() - 1]);
}

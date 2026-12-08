//! A small network. Node indices 0..n are data nodes; index n is the requester.
use crate::units::Millis;

#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    /// One-way latency.
    pub latency: Millis,
}

#[derive(Clone, Debug)]
pub struct Graph {
    pub nodes: usize,
    pub links: Vec<Link>,
}

impl Graph {
    pub fn requester(&self) -> usize {
        self.nodes
    }

    /// One-way latency from the requester to every data node over surviving links, by
    /// Dijkstra on the whole graph. `up[i]` says whether `links[i]` is working.
    pub fn mesh_latency(&self, up: &[bool]) -> Vec<Option<Millis>> {
        assert_eq!(up.len(), self.links.len());
        let total = self.nodes + 1;
        let mut dist = vec![f64::INFINITY; total];
        let mut done = vec![false; total];
        dist[self.requester()] = 0.0;
        for _ in 0..total {
            let mut u = usize::MAX;
            for v in 0..total {
                if !done[v] && dist[v].is_finite() && (u == usize::MAX || dist[v] < dist[u]) {
                    u = v;
                }
            }
            if u == usize::MAX {
                break;
            }
            done[u] = true;
            for (l, ok) in self.links.iter().zip(up) {
                if !ok {
                    continue;
                }
                let w = if l.a == u { l.b } else if l.b == u { l.a } else { continue };
                let d = dist[u] + l.latency.0;
                if d < dist[w] {
                    dist[w] = d;
                }
            }
        }
        (0..self.nodes).map(|i| dist[i].is_finite().then_some(Millis(dist[i]))).collect()
    }

    /// One-way latency over the direct requester link only.
    pub fn direct_latency(&self, up: &[bool]) -> Vec<Option<Millis>> {
        assert_eq!(up.len(), self.links.len());
        let r = self.requester();
        (0..self.nodes)
            .map(|i| {
                self.links
                    .iter()
                    .zip(up)
                    .find(|(l, _)| (l.a == r && l.b == i) || (l.b == r && l.a == i))
                    .and_then(|(l, ok)| ok.then_some(l.latency))
            })
            .collect()
    }
}



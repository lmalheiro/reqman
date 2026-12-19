//! The layered layout: cycles opened, layers by the longest path, an order
//! with few crossings, and coordinates that keep edges straight.

use crate::{Cubic, Edge, Layout, Node, Point, Size, Spacing, pack};
use std::collections::BTreeMap;

/// Lays a graph out. `previous` gives the height at which an earlier layout
/// put each node, where it had one, so that what stays in view stays in
/// order; it may be empty.
pub fn layered(nodes: &[Node], edges: &[Edge], previous: &[Option<f64>], spacing: &Spacing) -> Layout {
    let n = nodes.len();
    let mut out = Layout {
        nodes: vec![Point::default(); n],
        layers: vec![0; n],
        edges: vec![Vec::new(); edges.len()],
        width: 0.0,
        height: 0.0,
    };
    if n == 0 {
        return out;
    }

    // An edge that need not set layers does where nothing else joins its
    // ends. It closes no cycle then.
    let mut sets = Sets::new(n);
    let mut layering: Vec<bool> = edges.iter().map(|e| e.layered && e.from != e.to).collect();
    for (e, &l) in edges.iter().zip(&layering) {
        if l {
            sets.join(e.from, e.to);
        }
    }
    for (e, l) in edges.iter().zip(layering.iter_mut()) {
        if !*l && sets.join(e.from, e.to) {
            *l = true;
        }
    }
    let mut pieces: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for v in 0..n {
        pieces.entry(sets.find(v)).or_default().push(v);
    }
    let mut pieces: Vec<Vec<usize>> = pieces.into_values().collect();
    pieces.sort_by_key(|p| (std::cmp::Reverse(p.len()), p[0]));
    let alone: Vec<usize> = pieces.iter().filter(|p| p.len() == 1).map(|p| p[0]).collect();
    pieces.retain(|p| p.len() > 1);

    let mut local = vec![usize::MAX; n];
    let laid: Vec<Piece> = pieces
        .iter()
        .map(|members| {
            for (i, &v) in members.iter().enumerate() {
                local[v] = i;
            }
            let own: Vec<(usize, Edge)> = edges
                .iter()
                .enumerate()
                .filter(|(i, e)| layering[*i] && members.binary_search(&e.from).is_ok())
                .map(|(i, e)| (i, Edge { from: local[e.from], to: local[e.to], ..*e }))
                .collect();
            let sizes: Vec<Node> = members.iter().map(|&v| nodes[v]).collect();
            let before: Vec<Option<f64>> = members.iter().map(|&v| previous.get(v).copied().flatten()).collect();
            piece(&sizes, &own, &before, spacing)
        })
        .collect();

    // The pieces side by side, then the nodes that nothing joins, in a grid.
    let mut boxes: Vec<Size> = laid.iter().map(|p| p.size).collect();
    let widest = boxes.iter().map(|b| b.w).fold(0.0, f64::max);
    let grid = Grid::new(&alone, nodes, widest, spacing);
    if !alone.is_empty() {
        boxes.push(grid.size);
    }
    let placed = pack(&boxes, spacing.piece, spacing.aspect);
    for (p, (members, &(x, y))) in laid.into_iter().zip(pieces.iter().zip(&placed.at)) {
        for (i, &v) in members.iter().enumerate() {
            out.nodes[v] = Point::new(p.nodes[i].x + x, p.nodes[i].y + y);
            out.layers[v] = p.layers[i];
        }
        for (e, mut route) in p.routes {
            for q in route.iter_mut().flatten() {
                q.x += x;
                q.y += y;
            }
            out.edges[e] = route;
        }
    }
    if let (false, Some(&(x, y))) = (alone.is_empty(), placed.at.last()) {
        for (&v, at) in alone.iter().zip(&grid.at) {
            out.nodes[v] = Point::new(at.x + x, at.y + y);
        }
    }
    for (i, e) in edges.iter().enumerate() {
        if !layering[i] && e.from != e.to {
            let end = |v: usize| (out.nodes[v], nodes[v].size);
            out.edges[i] = vec![direct(end(e.from), end(e.to), spacing)];
        }
    }
    out.width = placed.width;
    out.height = placed.height;
    out
}

/// Disjoint sets.
struct Sets(Vec<usize>);

impl Sets {
    fn new(n: usize) -> Sets {
        Sets((0..n).collect())
    }

    fn find(&mut self, v: usize) -> usize {
        let mut root = v;
        while self.0[root] != root {
            root = self.0[root];
        }
        let mut v = v;
        while self.0[v] != root {
            v = std::mem::replace(&mut self.0[v], root);
        }
        root
    }

    /// Whether the two were apart.
    fn join(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a.max(b)] = a.min(b);
        a != b
    }
}

struct Grid {
    at: Vec<Point>,
    size: Size,
}

impl Grid {
    fn new(alone: &[usize], nodes: &[Node], widest: f64, spacing: &Spacing) -> Grid {
        let w = alone.iter().map(|&v| nodes[v].size.w).fold(0.0, f64::max);
        let h = alone.iter().map(|&v| nodes[v].size.h).fold(0.0, f64::max);
        let gap = spacing.node * 1.5;
        let square = ((alone.len() as f64 * (h + gap) * spacing.aspect / (w + gap).max(1.0)).sqrt()).ceil();
        let fits = ((widest + gap) / (w + gap).max(1.0)).floor();
        let columns = (square.max(fits) as usize).clamp(1, alone.len().max(1));
        let at = (0..alone.len())
            .map(|i| {
                let (c, r) = (i % columns, i / columns);
                Point::new(c as f64 * (w + gap) + w / 2.0, r as f64 * (h + gap) + h / 2.0)
            })
            .collect();
        let rows = alone.len().div_ceil(columns);
        Grid { at, size: Size { w: columns as f64 * (w + gap) - gap, h: (rows as f64 * (h + gap) - gap).max(0.0) } }
    }
}

/// A connected piece, laid out from its own origin.
struct Piece {
    nodes: Vec<Point>,
    layers: Vec<usize>,
    /// Each edge's number, with its curves.
    routes: Vec<(usize, Vec<Cubic>)>,
    size: Size,
}

/// The vertices of a piece: its nodes, then the points where edges cross a
/// layer.
struct Graph {
    layer: Vec<usize>,
    height: Vec<f64>,
    /// How many vertices are nodes.
    nodes: usize,
    /// The neighbours on the layer before and on the layer after, with the
    /// number of edges that run between the two.
    left: Vec<Vec<(usize, f64)>>,
    right: Vec<Vec<(usize, f64)>>,
}

impl Graph {
    fn link(&mut self, right: usize, left: usize) {
        for (list, other) in [(&mut self.left[right], left), (&mut self.right[left], right)] {
            match list.iter_mut().find(|(v, _)| *v == other) {
                Some((_, w)) => *w += 1.0,
                None => list.push((other, 1.0)),
            }
        }
    }

    fn gap(&self, a: usize, b: usize, spacing: &Spacing) -> f64 {
        let points = usize::from(a >= self.nodes) + usize::from(b >= self.nodes);
        (self.height[a] + self.height[b]) / 2.0 + spacing.node * [1.0, 0.8, 0.5][points]
    }

    /// How strongly two linked vertices pull each other: a way that crosses
    /// layers should be straight.
    fn pull(&self, a: usize, b: usize, weight: f64) -> f64 {
        weight * [1.0, 2.0, 8.0][usize::from(a >= self.nodes) + usize::from(b >= self.nodes)]
    }
}

fn piece(nodes: &[Node], edges: &[(usize, Edge)], previous: &[Option<f64>], spacing: &Spacing) -> Piece {
    let n = nodes.len();
    let reversed = open_cycles(n, edges);
    // Each edge from its later end to its earlier one.
    let ends: Vec<(usize, usize)> =
        edges.iter().zip(&reversed).map(|((_, e), &r)| if r { (e.to, e.from) } else { (e.from, e.to) }).collect();
    let layers = layer(nodes, &ends);
    let depth = layers.iter().max().map(|m| m + 1).unwrap_or(1);

    let mut g = Graph {
        layer: layers.clone(),
        height: nodes.iter().map(|x| x.size.h).collect(),
        nodes: n,
        left: vec![Vec::new(); n],
        right: vec![Vec::new(); n],
    };
    // The way of each edge, from its later end to its earlier one. Edges of
    // one group to one target share the points where they cross a layer.
    let mut shared: BTreeMap<(usize, u32, bool, usize), usize> = BTreeMap::new();
    let mut ways: Vec<Vec<usize>> = Vec::with_capacity(edges.len());
    for (((_, e), &r), &(from, to)) in edges.iter().zip(&reversed).zip(&ends) {
        let mut way = vec![from];
        for l in (layers[to] + 1..layers[from]).rev() {
            let key = (if r { from } else { to }, e.group, r, l);
            let v = *shared.entry(key).or_insert_with(|| {
                g.layer.push(l);
                g.height.push(4.0);
                g.left.push(Vec::new());
                g.right.push(Vec::new());
                g.layer.len() - 1
            });
            way.push(v);
        }
        way.push(to);
        for w in way.windows(2) {
            g.link(w[0], w[1]);
        }
        ways.push(way);
    }

    let mut order = first_order(&g, depth, previous);
    reduce_crossings(&g, &mut order);
    let y = heights(&g, &order, spacing);

    // Columns: as wide as their widest node, further apart where the edges
    // between them climb far.
    let mut width = vec![0.0f64; depth];
    for (v, node) in nodes.iter().enumerate() {
        width[layers[v]] = width[layers[v]].max(node.size.w);
    }
    let mut x = vec![0.0; depth];
    let mut at = 0.0;
    for k in 0..depth {
        x[k] = at + width[k] / 2.0;
        let climbs: Vec<f64> = order[k]
            .iter()
            .flat_map(|&v| g.right[v].iter().map(move |&(u, _)| (v, u)))
            .map(|(v, u)| (y[v] - y[u]).abs())
            .collect();
        let mean = climbs.iter().sum::<f64>() / climbs.len().max(1) as f64;
        at += width[k] + spacing.layer + (mean * 0.12).min(spacing.layer);
    }
    let top = order.iter().flatten().map(|&v| y[v] - g.height[v] / 2.0).fold(f64::MAX, f64::min);
    let bottom = order.iter().flatten().map(|&v| y[v] + g.height[v] / 2.0).fold(f64::MIN, f64::max);
    let centre = |v: usize| Point::new(x[g.layer[v]], y[v] - top);

    // Where edges leave and reach a node's border: one port for each next
    // point of their ways, in the order of those points.
    let port = |v: usize, next: usize, side: &[(usize, f64)]| -> f64 {
        if v >= n {
            return y[v] - top;
        }
        let mut ys: Vec<(f64, usize)> = side.iter().map(|&(u, _)| (y[u], u)).collect();
        ys.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let i = ys.iter().position(|&(_, u)| u == next).unwrap_or(0) as f64;
        let room = (nodes[v].size.h - 16.0).max(0.0);
        let step = if ys.len() > 1 { (room / (ys.len() - 1) as f64).min(11.0) } else { 0.0 };
        y[v] - top + (i - (ys.len() - 1) as f64 / 2.0) * step
    };
    // Edges of one group reach their target at one port, whichever layer
    // point or node they come from.
    let mut arrivals: BTreeMap<(usize, u32, bool), Vec<f64>> = BTreeMap::new();
    for ((((_, e), &r), way), &(_, to)) in edges.iter().zip(&reversed).zip(&ways).zip(&ends) {
        let last = way[way.len() - 2];
        arrivals.entry((to, e.group, r)).or_default().push(y[last]);
    }
    let arrival = |to: usize, group: u32, r: bool| -> f64 {
        let mut groups: Vec<(f64, u32, bool)> = arrivals
            .range((to, 0, false)..=(to, u32::MAX, true))
            .map(|(&(_, g, r), ys)| (ys.iter().sum::<f64>() / ys.len() as f64, g, r))
            .collect();
        groups.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let i = groups.iter().position(|&(_, g, q)| (g, q) == (group, r)).unwrap_or(0) as f64;
        // Far enough apart for the names of the groups to stand beside them.
        let step = 17.0f64.min((nodes[to].size.h - 16.0).max(0.0) / groups.len().max(2) as f64);
        y[to] - top + (i - (groups.len() - 1) as f64 / 2.0) * step
    };
    let routes = edges
        .iter()
        .zip(&reversed)
        .zip(&ways)
        .map(|(((number, e), &r), way)| {
            let (from, to) = (way[0], way[way.len() - 1]);
            let mut points =
                vec![Point::new(centre(from).x - nodes[from].size.w / 2.0, port(from, way[1], &g.left[from]))];
            for &v in &way[1..way.len() - 1] {
                let (c, half) = (centre(v), width[g.layer[v]] / 2.0);
                points.push(Point::new(c.x + half, c.y));
                points.push(Point::new(c.x - half, c.y));
            }
            points.push(Point::new(centre(to).x + nodes[to].size.w / 2.0, arrival(to, e.group, r)));
            let mut route: Vec<Cubic> = points
                .windows(2)
                .map(|p| {
                    let half = (p[0].x - p[1].x) / 2.0;
                    [p[0], Point::new(p[0].x - half, p[0].y), Point::new(p[1].x + half, p[1].y), p[1]]
                })
                .collect();
            if r {
                route.reverse();
                for c in &mut route {
                    c.reverse();
                }
            }
            (*number, route)
        })
        .collect();
    Piece {
        nodes: (0..n).map(centre).collect(),
        layers,
        routes,
        size: Size { w: x[depth - 1] + width[depth - 1] / 2.0, h: bottom - top },
    }
}

/// For each edge, whether it closes a cycle, and is turned for the layout.
fn open_cycles(n: usize, edges: &[(usize, Edge)]) -> Vec<bool> {
    let mut out_of: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, (_, e)) in edges.iter().enumerate() {
        out_of[e.from].push(i);
    }
    let mut reversed = vec![false; edges.len()];
    // 0: not seen, 1: on the way from the start, 2: done.
    let mut colour = vec![0u8; n];
    for start in 0..n {
        if colour[start] != 0 {
            continue;
        }
        colour[start] = 1;
        let mut stack = vec![(start, 0usize)];
        while let Some((v, next)) = stack.last_mut() {
            match out_of[*v].get(*next) {
                Some(&i) => {
                    *next += 1;
                    let to = edges[i].1.to;
                    match colour[to] {
                        0 => {
                            colour[to] = 1;
                            stack.push((to, 0));
                        }
                        1 => reversed[i] = true,
                        _ => {}
                    }
                }
                None => {
                    colour[*v] = 2;
                    stack.pop();
                }
            }
        }
    }
    reversed
}

/// The layer of each node: the longest path from it to a node that targets
/// none. Then each node that more edges reach than leave moves next to its
/// sources, unless it belongs on the first layer.
fn layer(nodes: &[Node], ends: &[(usize, usize)]) -> Vec<usize> {
    let n = nodes.len();
    let mut targets: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut sources: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(from, to) in ends {
        targets[from].push(to);
        sources[to].push(from);
    }
    let mut waiting: Vec<usize> = targets.iter().map(Vec::len).collect();
    let mut done: Vec<usize> = (0..n).filter(|&v| waiting[v] == 0).collect();
    let mut layer = vec![0; n];
    let mut i = 0;
    while i < done.len() {
        let v = done[i];
        i += 1;
        for &s in &sources[v] {
            layer[s] = layer[s].max(layer[v] + 1);
            waiting[s] -= 1;
            if waiting[s] == 0 {
                done.push(s);
            }
        }
    }
    for &v in done.iter().rev() {
        if nodes[v].first && targets[v].is_empty() {
            continue;
        }
        if let Some(nearest) = sources[v].iter().map(|&s| layer[s]).min() {
            if sources[v].len() > targets[v].len() {
                layer[v] = nearest - 1;
            }
        }
    }
    // No empty layer stays at the start.
    let first = layer.iter().copied().min().unwrap_or(0);
    layer.iter().map(|l| l - first).collect()
}

/// The order to start from: that of the earlier layout where there is one,
/// and otherwise that of a walk from the first layer along the sources.
fn first_order(g: &Graph, depth: usize, previous: &[Option<f64>]) -> Vec<Vec<usize>> {
    let all = g.layer.len();
    let mut rank: Vec<f64> = vec![f64::MAX; all];
    if previous.iter().any(Option::is_some) {
        for (v, p) in previous.iter().enumerate() {
            if let Some(y) = p {
                rank[v] = *y;
            }
        }
        // The others go next to what they are linked to.
        for _ in 0..depth + 2 {
            for v in 0..all {
                if v < g.nodes && previous[v].is_some() {
                    continue;
                }
                let near: Vec<f64> =
                    g.left[v].iter().chain(&g.right[v]).map(|&(u, _)| rank[u]).filter(|r| *r < f64::MAX).collect();
                if !near.is_empty() {
                    rank[v] = near.iter().sum::<f64>() / near.len() as f64;
                }
            }
        }
    } else {
        let mut starts: Vec<usize> = (0..all).collect();
        starts.sort_by_key(|&v| (g.layer[v], v));
        let mut next = 0.0;
        for start in starts {
            let mut stack = vec![start];
            while let Some(v) = stack.pop() {
                if rank[v] < f64::MAX {
                    continue;
                }
                rank[v] = next;
                next += 1.0;
                stack.extend(g.right[v].iter().rev().map(|&(u, _)| u));
            }
        }
    }
    let mut order = vec![Vec::new(); depth];
    for v in 0..all {
        order[g.layer[v]].push(v);
    }
    for l in &mut order {
        l.sort_by(|&a, &b| rank[a].total_cmp(&rank[b]).then(a.cmp(&b)));
    }
    order
}

/// The places of the vertices in their layers.
fn places(g: &Graph, order: &[Vec<usize>]) -> Vec<usize> {
    let mut place = vec![0; g.layer.len()];
    for l in order {
        for (i, &v) in l.iter().enumerate() {
            place[v] = i;
        }
    }
    place
}

/// How many pairs of edges cross.
fn crossings(g: &Graph, order: &[Vec<usize>]) -> usize {
    let place = places(g, order);
    let mut total = 0;
    for l in &order[..order.len().saturating_sub(1)] {
        // The inversions of the far ends, in the order of the near ones.
        let mut far: Vec<usize> = Vec::new();
        for &v in l {
            let mut ends: Vec<usize> = g.right[v].iter().map(|&(u, _)| place[u]).collect();
            ends.sort_unstable();
            far.extend(ends);
        }
        total += inversions(&mut far);
    }
    total
}

fn inversions(a: &mut [usize]) -> usize {
    if a.len() < 2 {
        return 0;
    }
    let mid = a.len() / 2;
    let mut count = inversions(&mut a[..mid]) + inversions(&mut a[mid..]);
    let mut merged = Vec::with_capacity(a.len());
    let (mut i, mut j) = (0, mid);
    while i < mid && j < a.len() {
        if a[i] <= a[j] {
            merged.push(a[i]);
            i += 1;
        } else {
            count += mid - i;
            merged.push(a[j]);
            j += 1;
        }
    }
    merged.extend_from_slice(&a[i..mid]);
    merged.extend_from_slice(&a[j..]);
    a.copy_from_slice(&merged);
    count
}

/// Orders each layer by the mean place of its neighbours, sweeping one way
/// and the other a fixed number of times, then exchanges neighbours while
/// that removes crossings. The best order seen stays.
fn reduce_crossings(g: &Graph, order: &mut Vec<Vec<usize>>) {
    const SWEEPS: usize = 16;
    let mut best = crossings(g, order);
    let mut current = order.clone();
    for sweep in 0..SWEEPS {
        if best == 0 {
            return;
        }
        let depth = current.len();
        // Places as heights about the middle of each layer, which compare
        // between layers of different lengths.
        let mut y = vec![0.0; g.layer.len()];
        let settle = |l: &[usize], y: &mut Vec<f64>| {
            for (i, &v) in l.iter().enumerate() {
                y[v] = i as f64 - (l.len() - 1) as f64 / 2.0;
            }
        };
        for l in &current {
            settle(l, &mut y);
        }
        let forward = sweep % 2 == 0;
        for step in 1..depth {
            let k = if forward { step } else { depth - 1 - step };
            let side = if forward { &g.left } else { &g.right };
            let mean: Vec<f64> = current[k]
                .iter()
                .map(|&v| {
                    let total: f64 = side[v].iter().map(|&(_, w)| w).sum();
                    if total == 0.0 { y[v] } else { side[v].iter().map(|&(u, w)| y[u] * w).sum::<f64>() / total }
                })
                .collect();
            let mut sorted: Vec<usize> = (0..current[k].len()).collect();
            sorted.sort_by(|&a, &b| mean[a].total_cmp(&mean[b]).then(a.cmp(&b)));
            current[k] = sorted.iter().map(|&i| current[k][i]).collect();
            settle(&current[k], &mut y);
        }
        let now = crossings(g, &current);
        if now < best {
            best = now;
            *order = current.clone();
        }
    }
    exchange(g, order);
}

fn exchange(g: &Graph, order: &mut [Vec<usize>]) {
    let mut place = places(g, order);
    // How many edges of `a` and `b` cross with `a` before `b`, less how many
    // with `b` before `a`.
    let gain = |a: usize, b: usize, place: &[usize]| -> i64 {
        let mut d = 0i64;
        for side in [&g.left, &g.right] {
            for &(u, _) in &side[a] {
                for &(w, _) in &side[b] {
                    d += (place[u] as i64 - place[w] as i64).signum();
                }
            }
        }
        d
    };
    for _ in 0..12 {
        let mut moved = false;
        for l in order.iter_mut() {
            for i in 1..l.len() {
                if gain(l[i - 1], l[i], &place) > 0 {
                    l.swap(i - 1, i);
                    place[l[i - 1]] = i - 1;
                    place[l[i]] = i;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

/// The height of each vertex: each layer keeps its order and its distances,
/// and comes as near as they allow to the mean of its neighbours.
fn heights(g: &Graph, order: &[Vec<usize>], spacing: &Spacing) -> Vec<f64> {
    let mut y = vec![0.0; g.layer.len()];
    for l in order {
        let mut at = 0.0;
        for (i, &v) in l.iter().enumerate() {
            if i > 0 {
                at += g.gap(l[i - 1], v, spacing);
            }
            y[v] = at;
        }
        let middle = at / 2.0;
        for &v in l {
            y[v] -= middle;
        }
    }
    const ROUNDS: usize = 60;
    for round in 0..ROUNDS {
        let depth = order.len();
        for step in 0..depth {
            let k = if round % 2 == 0 { step } else { depth - 1 - step };
            let l = &order[k];
            // The first rounds follow one side, so that the whole unfolds.
            // The later ones put a node in the middle of its sources, and
            // let its targets pull it a little.
            let (left, right) = match (round < 8, round % 2 == 0) {
                (true, true) => (1.0, 0.0),
                (true, false) => (0.0, 1.0),
                (false, _) => (0.15, 1.0),
            };
            let mut want = Vec::with_capacity(l.len());
            let mut weight = Vec::with_capacity(l.len());
            for &v in l {
                let (mut sum, mut total) = (0.0, 0.0);
                for (side, share) in [(&g.left, left), (&g.right, right)] {
                    for &(u, w) in &side[v] {
                        // A way across layers stays straight on both sides.
                        let across = v >= g.nodes || u >= g.nodes;
                        let p = g.pull(v, u, w) * if across && round >= 8 { 1.0 } else { share };
                        sum += y[u] * p;
                        total += p;
                    }
                }
                if total == 0.0 {
                    want.push(y[v]);
                    weight.push(0.01);
                } else {
                    want.push(sum / total);
                    weight.push(total);
                }
            }
            settle(g, l, &want, &weight, spacing, &mut y);
        }
    }
    y
}

/// Puts a layer as near to the heights it wants as its order and distances
/// allow: the least sum of weighted squares, by pooling the neighbours that
/// would overlap.
fn settle(g: &Graph, l: &[usize], want: &[f64], weight: &[f64], spacing: &Spacing, y: &mut [f64]) {
    let mut offset = Vec::with_capacity(l.len());
    let mut at = 0.0;
    for (i, &v) in l.iter().enumerate() {
        if i > 0 {
            at += g.gap(l[i - 1], v, spacing);
        }
        offset.push(at);
    }
    // Blocks of vertices that touch: their mean, weight and length.
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for i in 0..l.len() {
        let mut block = (want[i] - offset[i], weight[i], 1);
        while let Some(&(mean, w, len)) = blocks.last() {
            if mean <= block.0 {
                break;
            }
            block = ((mean * w + block.0 * block.1) / (w + block.1), w + block.1, len + block.2);
            blocks.pop();
        }
        blocks.push(block);
    }
    let mut i = 0;
    for (mean, _, len) in blocks {
        for _ in 0..len {
            y[l[i]] = mean + offset[i];
            i += 1;
        }
    }
}

/// The curve of an edge that the layers did not count on.
fn direct(from: (Point, Size), to: (Point, Size), spacing: &Spacing) -> Cubic {
    let ((a, s), (b, t)) = (from, to);
    let reach = (s.w + t.w) / 2.0;
    if (a.x - b.x).abs() < reach {
        // One above the other: a bow on the right.
        let out = a.x + s.w / 2.0;
        let back = b.x + t.w / 2.0;
        let bow = (spacing.layer * 0.4 + (a.y - b.y).abs() * 0.08).min(spacing.layer * 0.9);
        let far = out.max(back) + bow;
        return [Point::new(out, a.y), Point::new(far, a.y), Point::new(far, b.y), Point::new(back, b.y)];
    }
    let side = if a.x > b.x { -1.0 } else { 1.0 };
    let start = Point::new(a.x + side * s.w / 2.0, a.y);
    let end = Point::new(b.x - side * t.w / 2.0, b.y);
    let half = ((end.x - start.x).abs() / 2.0).max(30.0);
    [start, Point::new(start.x + side * half, start.y), Point::new(end.x - side * half, end.y), end]
}

#[cfg(test)]
mod tests {
    // IMP-TEST.LAYOUT-01: satisfy TC-VIEW.LAYOUT-01 partial: step 1, natively; a node that nothing joins to the first layer but that is no need stands next to its sources, and a trace sets no layer

    use super::*;

    const CARD: Size = Size { w: 200.0, h: 50.0 };

    fn graph(n: usize, edges: &[(usize, usize)]) -> (Vec<Node>, Vec<Edge>) {
        let nodes = (0..n).map(|i| Node { size: CARD, first: i == 0 }).collect();
        let edges = edges.iter().map(|&(from, to)| Edge { from, to, group: 0, layered: true }).collect();
        (nodes, edges)
    }

    fn lay(n: usize, edges: &[(usize, usize)]) -> Layout {
        let (nodes, edges) = graph(n, edges);
        check(&nodes, &edges, &[])
    }

    /// Lays out, and checks what every layout keeps.
    fn check(nodes: &[Node], edges: &[Edge], previous: &[Option<f64>]) -> Layout {
        let s = Spacing::default();
        let l = layered(nodes, edges, previous, &s);
        assert_eq!(l, layered(nodes, edges, previous, &s), "the same graph, the same layout");
        for i in 0..nodes.len() {
            let (p, a) = (l.nodes[i], nodes[i].size);
            assert!(p.x - a.w / 2.0 > -0.01 && p.x + a.w / 2.0 < l.width + 0.01, "{i} outside {l:?}");
            assert!(p.y - a.h / 2.0 > -0.01 && p.y + a.h / 2.0 < l.height + 0.01, "{i} outside");
            for (j, (q, b)) in l.nodes.iter().zip(nodes).enumerate().take(i) {
                let b = b.size;
                let apart = (p.x - q.x).abs() >= (a.w + b.w) / 2.0 || (p.y - q.y).abs() >= (a.h + b.h) / 2.0 + 1.0;
                assert!(apart, "{i} over {j}");
            }
        }
        for (e, route) in edges.iter().zip(&l.edges) {
            if e.from == e.to {
                continue;
            }
            let (start, end) = (route[0][0], route[route.len() - 1][3]);
            for (at, v) in [(start, e.from), (end, e.to)] {
                let (c, size) = (l.nodes[v], nodes[v].size);
                assert!(((at.x - c.x).abs() - size.w / 2.0).abs() < 0.01, "{at:?} off the border of {v}");
                assert!((at.y - c.y).abs() <= size.h / 2.0, "{at:?} off the border of {v}");
            }
            for w in route.windows(2) {
                assert_eq!(w[0][3], w[1][0], "a way in one piece");
            }
        }
        l
    }

    #[test]
    fn layers_follow_the_longest_path() {
        // 3 -> 2 -> 1 -> 0, and 3 -> 0 across two layers.
        let l = lay(4, &[(1, 0), (2, 1), (3, 2), (3, 0)]);
        assert_eq!(l.layers, vec![0, 1, 2, 3]);
        assert!(l.nodes[3].x > l.nodes[0].x);
        assert_eq!(l.edges[3].len(), 5);
    }

    #[test]
    fn a_decision_stands_next_to_what_uses_it() {
        // 4 targets nothing, and only 3, deep in the graph, points at it.
        let l = lay(5, &[(1, 0), (2, 1), (3, 2), (3, 4)]);
        assert_eq!(l.layers[4], 2);
        // A stakeholder's need stays on the first layer.
        let (mut nodes, edges) = graph(5, &[(1, 0), (2, 1), (3, 2), (3, 4)]);
        nodes[4].first = true;
        assert_eq!(check(&nodes, &edges, &[]).layers[4], 0);
    }

    #[test]
    fn cycles_are_drawn_too() {
        let l = lay(3, &[(0, 1), (1, 2), (2, 0)]);
        let mut seen = l.layers.clone();
        seen.sort();
        assert_eq!(seen, vec![0, 1, 2]);
        lay(2, &[(0, 1), (1, 0), (0, 0)]);
    }

    #[test]
    fn a_tree_has_no_crossings_and_its_parents_stand_in_the_middle() {
        // Written so that the order given crosses.
        let edges = [(1, 0), (2, 0), (3, 2), (4, 1), (5, 2), (6, 1)];
        let (nodes, e) = graph(7, &edges);
        let l = check(&nodes, &e, &[]);
        let side = |a: usize, b: usize| l.nodes[a].y < l.nodes[b].y;
        assert_eq!(side(1, 2), side(4, 3));
        assert_eq!(side(1, 2), side(6, 5));
        assert!((l.nodes[0].y - (l.nodes[1].y + l.nodes[2].y) / 2.0).abs() < 1.0);
        assert!((l.nodes[1].y - (l.nodes[4].y + l.nodes[6].y) / 2.0).abs() < 8.0);
    }

    #[test]
    fn an_earlier_layout_keeps_its_order() {
        let (nodes, edges) = graph(5, &[(1, 0), (2, 0), (3, 0), (4, 0)]);
        let l = check(&nodes, &edges, &[]);
        let turned: Vec<Option<f64>> = l.nodes.iter().map(|p| Some(-p.y)).collect();
        let again = check(&nodes, &edges, &turned);
        for (a, b) in [(1, 2), (2, 3), (3, 4)] {
            assert_eq!(l.nodes[a].y < l.nodes[b].y, again.nodes[a].y > again.nodes[b].y);
        }
    }

    #[test]
    fn traces_join_what_nothing_else_does() {
        let (nodes, mut edges) = graph(6, &[(1, 0), (2, 0), (2, 1), (3, 2)]);
        edges[2].layered = false;
        edges[3].layered = false;
        let l = check(&nodes, &edges, &[]);
        // 2 -> 1 stays on one layer; 3 -> 2 is all that 3 has.
        assert_eq!(l.layers[1], l.layers[2]);
        assert_eq!(l.layers[3], 2);
        // 4 and 5 stand alone.
        assert!(l.nodes[4] != l.nodes[5]);
        assert_eq!(layered(&[], &[], &[], &Spacing::default()), Layout::default());
    }

    #[test]
    fn a_large_graph_takes_a_moment() {
        // As large as reqman's own specification, with a fixed pattern.
        let mut edges = Vec::new();
        for v in 1..600usize {
            edges.push((v, v * 7 % 11 * v / 13 % v));
            if v % 3 == 0 {
                edges.push((v, v / 2));
            }
        }
        let (nodes, edges) = graph(600, &edges);
        check(&nodes, &edges, &[]);
    }
}

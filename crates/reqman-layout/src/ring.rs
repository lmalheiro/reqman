//! Nodes around a rectangle, those with the most links between them side by
//! side. The middle is left to the links.

use crate::{Point, Size};

/// The centre of each of `n` nodes of one size, around a rectangle. `links`
/// gives the weight of the link between two nodes. The order starts from the
/// nodes' own, and exchanges them while that brings linked nodes nearer. The
/// rectangle has as many nodes on each side as shows them the largest in a
/// window of proportion `aspect`.
pub fn ring(n: usize, links: &[(usize, usize, f64)], size: Size, gap: f64, aspect: f64) -> Vec<Point> {
    let order = order(n, links);
    let mut out = vec![Point::default(); n];
    for (&node, at) in order.iter().zip(around(n, size, gap, aspect.max(0.1))) {
        out[node] = at;
    }
    out
}

/// The nodes in their order around the ring.
fn order(n: usize, links: &[(usize, usize, f64)]) -> Vec<usize> {
    let mut weight = vec![vec![0.0; n]; n];
    for &(a, b, w) in links {
        if a != b && a < n && b < n {
            weight[a][b] += w;
            weight[b][a] += w;
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    let far = |i: usize, j: usize| {
        let d = i.abs_diff(j);
        d.min(n - d) as f64
    };
    let pull = |order: &[usize], at: usize, node: usize, skip: usize| -> f64 {
        order
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != at && *k != skip)
            .map(|(k, &other)| weight[node][other] * far(at, k))
            .sum()
    };
    for _ in 0..4 * n {
        let mut best = (-1e-9, 0, 0);
        for i in 0..n {
            for j in i + 1..n {
                let before = pull(&order, i, order[i], j) + pull(&order, j, order[j], i);
                let after = pull(&order, i, order[j], j) + pull(&order, j, order[i], i);
                if after - before < best.0 {
                    best = (after - before, i, j);
                }
            }
        }
        if best.0 >= -1e-9 {
            break;
        }
        order.swap(best.1, best.2);
    }
    order
}

/// `n` places around a rectangle, clockwise from its top left corner.
fn around(n: usize, size: Size, gap: f64, aspect: f64) -> Vec<Point> {
    // How many stand at the top, at the right, at the bottom and at the left.
    // The corners belong to the top and the bottom.
    let sides = |top: usize| {
        let bottom = top.min(n - top);
        let rest = n - top - bottom;
        [top, rest.div_ceil(2), bottom, rest / 2]
    };
    let least = |[top, right, bottom, _]: [usize; 4]| {
        let long = |k: usize, one: f64, gap: f64| k as f64 * one + k.saturating_sub(1) as f64 * gap;
        let wide = long(top, size.w, gap);
        let high = long(right + if bottom > 0 { 2 } else { 1 }, size.h, gap);
        // The links between two rows need more room than a gap.
        Size { w: wide, h: if bottom > 0 { high.max(3.0 * size.h + gap) } else { high } }
    };
    // In one row or one column, a link would pass behind the nodes between
    // its ends.
    let tops = if n > 2 { 2..n } else { 1..n + 1 };
    let Some(best) = tops.map(sides).min_by(|a, b| {
        let (a, b) = (least(*a), least(*b));
        (a.w / aspect).max(a.h).total_cmp(&(b.w / aspect).max(b.h))
    }) else {
        return Vec::new();
    };
    // What the window leaves at one side goes between the nodes.
    let Size { mut w, mut h } = least(best);
    if w < h * aspect {
        w = (h * aspect).min(w * 1.5);
    } else {
        h = (w / aspect).min(h * 1.5);
    }
    let (across, down) = (w - size.w, h - size.h);
    let [top, right, bottom, left] = best;
    let along = |k: usize, of: usize| if of > 1 { k as f64 / (of - 1) as f64 } else { 0.5 };
    let inner = |k: usize, of: usize| (k + 1) as f64 / (of + 1) as f64;
    let mut out = Vec::with_capacity(n);
    out.extend((0..top).map(|k| Point::new(across * along(k, top), 0.0)));
    out.extend((0..right).map(|k| Point::new(across, down * inner(k, right))));
    out.extend((0..bottom).map(|k| Point::new(across * (1.0 - along(k, bottom)), down)));
    out.extend((0..left).map(|k| Point::new(0.0, down * (1.0 - inner(k, left)))));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size { w: 150.0, h: 64.0 };

    #[test]
    fn linked_nodes_stand_side_by_side() {
        let links = [(0, 5, 10.0), (5, 3, 10.0), (3, 0, 1.0), (1, 2, 8.0)];
        let order = order(8, &links);
        let beside = |a: usize, b: usize| {
            let at = |n: usize| order.iter().position(|&o| o == n).unwrap();
            let d = at(a).abs_diff(at(b));
            d == 1 || d == 7
        };
        assert!(beside(0, 5) && beside(5, 3) && beside(1, 2), "{order:?}");
        assert_eq!(ring(8, &links, SIZE, 40.0, 1.6), ring(8, &links, SIZE, 40.0, 1.6));
    }

    #[test]
    fn nodes_stand_apart_and_fill_the_window() {
        for n in 1..40 {
            for aspect in [0.6, 1.1, 1.8, 2.4] {
                let p = ring(n, &[], SIZE, 24.0, aspect);
                assert_eq!(p.len(), n);
                for i in 0..n {
                    for j in 0..i {
                        let (dx, dy) = ((p[i].x - p[j].x).abs(), (p[i].y - p[j].y).abs());
                        assert!(dx >= SIZE.w + 23.9 || dy >= SIZE.h + 23.9, "{i} over {j} of {n}");
                    }
                }
                let wide = p.iter().map(|p| p.x).fold(0.0, f64::max) + SIZE.w;
                let high = p.iter().map(|p| p.y).fold(0.0, f64::max) + SIZE.h;
                if n > 7 {
                    let shape = wide / high / aspect;
                    assert!((0.7..1.45).contains(&shape), "{n} in {aspect}: {wide} by {high}");
                }
            }
        }
        assert!(ring(0, &[], SIZE, 24.0, 1.0).is_empty());
    }
}

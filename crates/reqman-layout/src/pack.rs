//! Separate pieces, side by side.

use crate::Size;

/// Where a piece was put: its top left corner.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Placed {
    pub at: Vec<(f64, f64)>,
    pub width: f64,
    pub height: f64,
}

/// Puts boxes on shelves, in their order, so that the whole comes near to
/// `aspect`, its width over its height. The boxes of a shelf are aligned at
/// their tops.
pub fn pack(boxes: &[Size], gap: f64, aspect: f64) -> Placed {
    if boxes.is_empty() {
        return Placed::default();
    }
    let widest = boxes.iter().map(|b| b.w).fold(0.0, f64::max);
    let whole: f64 = boxes.iter().map(|b| b.w + gap).sum::<f64>() - gap;
    let shelves = |limit: f64| {
        let mut out = Placed::default();
        let (mut x, mut y, mut tallest) = (0.0, 0.0, 0.0f64);
        for b in boxes {
            if x > 0.0 && x + b.w > limit + 1e-6 {
                y += tallest + gap;
                x = 0.0;
                tallest = 0.0;
            }
            out.at.push((x, y));
            out.width = out.width.max(x + b.w);
            x += b.w + gap;
            tallest = tallest.max(b.h);
            out.height = y + tallest;
        }
        out
    };
    // The limits worth trying are the widths at which a shelf ends.
    let mut best: Option<(f64, Placed)> = None;
    for (i, _) in boxes.iter().enumerate() {
        let mut x = 0.0;
        for b in &boxes[i..] {
            x += b.w;
            let limit = x.max(widest);
            if limit <= whole + 1e-6 {
                let p = shelves(limit);
                // The zoom at which the whole fits a window of that shape.
                let cost = (p.width / aspect).max(p.height);
                if best.as_ref().is_none_or(|(c, _)| cost < *c - 1e-6) {
                    best = Some((cost, p));
                }
            }
            x += gap;
        }
    }
    best.map(|(_, p)| p).unwrap_or_else(|| shelves(whole))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_keep_apart_and_fill_the_shape() {
        let boxes: Vec<Size> =
            (0..16).map(|i| Size { w: 100.0 + i as f64 * 7.0, h: 60.0 + (i % 5) as f64 * 20.0 }).collect();
        let p = pack(&boxes, 10.0, 1.5);
        for i in 0..boxes.len() {
            for j in 0..i {
                let ((ax, ay), (bx, by)) = (p.at[i], p.at[j]);
                let apart =
                    ax + boxes[i].w <= bx || bx + boxes[j].w <= ax || ay + boxes[i].h <= by || by + boxes[j].h <= ay;
                assert!(apart, "{i} over {j}");
            }
        }
        let shape = p.width / p.height;
        assert!((0.8..2.8).contains(&shape), "{shape}");
        assert_eq!(pack(&boxes[..1], 10.0, 1.5).at, vec![(0.0, 0.0)]);
        assert_eq!(pack(&[], 10.0, 1.5), Placed::default());
    }
}

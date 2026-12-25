use super::*;

/// Every loop closes: each segment starts where the one before it ended.
#[test]
fn loops_close() {
    for s in SIZES {
        let mut loops: Vec<&[Bulge]> = vec![s.outer];
        loops.extend(s.voids.iter().copied());
        for l in loops {
            assert!(l.len() >= 3, "{}: a loop needs at least three segments", s.key);
            for (i, seg) in l.iter().enumerate() {
                let next = &l[(i + 1) % l.len()];
                let gap = ((seg.x2 - next.x1).powi(2) + (seg.y2 - next.y1).powi(2)).sqrt();
                assert!(gap < 1e-6, "{}: segment {i} ends {gap} mm from the next one", s.key);
            }
        }
    }
}

/// The loops' bounding box is the size's outline: `w` by `h`, centred on the origin.
#[test]
fn outlines_match_their_sizes() {
    for s in SIZES {
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for seg in s.outer {
            for (x, y) in [(seg.x1, seg.y1), (seg.x2, seg.y2)] {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
        assert!((x1 - x0 - s.w).abs() < 0.05, "{}: {:.3} mm wide, the table says {}", s.key, x1 - x0, s.w);
        assert!((y1 - y0 - s.h).abs() < 0.05, "{}: {:.3} mm high, the table says {}", s.key, y1 - y0, s.h);
        assert!(((x0 + x1) / 2.0).abs() < 0.05 && ((y0 + y1) / 2.0).abs() < 0.05, "{}: not centred on the origin", s.key);
    }
}

/// The region's area is the table's, which is what a member's mass is worked out from.
#[test]
fn areas_match_the_table() {
    for s in SIZES {
        let a = crate::frame::section(&region(s)).area;
        assert!((a - s.area).abs() / s.area < 0.01, "{}: area {a:.2} mm², the table says {:.2}", s.key, s.area);
    }
}

/// Every size is found by its key and by its size name, and a wall that is not there is not
/// silently the nearest one.
#[test]
fn finds_sizes_by_name() {
    assert_eq!(find("3030-1.8mm").map(|s| s.key), Some("3030-1.8mm"));
    assert_eq!(find("EU 30x30x1.8").map(|s| s.key), Some("3030-1.8mm"));
    assert_eq!(find("eu 30x30x2").map(|s| s.key), Some("3030-2.0mm"));
    assert_eq!(find("EU 20X20X1.5").map(|s| s.key), Some("2020-1.5mm"));
    assert!(find("EU 30x30x9.9").is_none());
    assert!(find("EU 99x99x2").is_none());
}

/// The 30 mm series keeps its two walls apart: same outline, different section.
#[test]
fn walls_are_not_confused() {
    let thin = find("EU 30x30x1.8").expect("the 1.8 wall");
    let thick = find("EU 30x30x2").expect("the 2.0 wall");
    assert_ne!(thin.key, thick.key);
    assert!(thick.area > thin.area);
}

/// A dialog's label reads `Alu <short> x <long> x <wall to one decimal>`: the short side first,
/// so the 60x30 size reads `30x60`, and 2 mm of wall is written `2.0`, not `2`.
#[test]
fn dialog_labels_read_the_short_side_first() {
    for s in SIZES {
        let rest = s.kind_label.strip_prefix("Alu ").unwrap_or_else(|| panic!("{}: label {:?} does not start with `Alu `", s.key, s.kind_label));
        let parts: Vec<&str> = rest.split('x').collect();
        assert_eq!(parts.len(), 3, "{}: label {:?} is not short x long x wall", s.key, s.kind_label);
        let number = |t: &str| t.parse::<f64>().unwrap_or_else(|_| panic!("{}: {:?} in {:?} is not a number", s.key, t, s.kind_label));
        let (short, long, wall) = (number(parts[0]), number(parts[1]), number(parts[2]));
        assert!(short <= long, "{}: label {:?} puts the long side first", s.key, s.kind_label);
        assert!(
            (short - s.w.min(s.h)).abs() < 1e-9 && (long - s.w.max(s.h)).abs() < 1e-9,
            "{}: label {:?} does not read the {}x{} outline",
            s.key,
            s.kind_label,
            s.w,
            s.h
        );
        assert_eq!(parts[2], format!("{wall:.1}"), "{}: wall {:?} in {:?} is not to one decimal", s.key, parts[2], s.kind_label);
        assert!((wall - s.wall).abs() < 1e-9, "{}: label {:?} does not read the {} wall", s.key, s.kind_label, s.wall);
    }
}

/// The labels read in the order a dialog lists them: by short side, then long side, then wall.
#[test]
fn dialog_labels_sort_the_way_a_user_looks() {
    let order: Vec<(f64, f64, f64)> = SIZES.iter().map(|s| (s.w.min(s.h), s.w.max(s.h), s.wall)).collect();
    let mut sorted = order.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("sizes are finite"));
    assert_eq!(order, sorted, "SIZES is not in the order its labels read");
}

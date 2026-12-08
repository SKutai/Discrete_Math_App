//! Independent review of the div-grid data source (`divides`): grid range, extremes, brute force.
use area_foundations::engine::defs::*;

#[test]
fn grid_range_brute_force() {
    for b in -6i64..=6 {
        for a in -12i64..=12 {
            let got = divides(b, a);
            if b == 0 {
                assert_eq!(got, Divides::Undefined);
                continue;
            }
            let n = (-30i128..=30).find(|n| i128::from(b) * n == i128::from(a));
            match (got, n) {
                (Divides::Yes { n: g }, Some(w)) => assert_eq!(g, w, "b={b} a={a}"),
                (Divides::No { below, above }, None) => {
                    let m = i128::from(b).abs();
                    assert!(
                        below < i128::from(a) && i128::from(a) < above,
                        "b={b} a={a}"
                    );
                    assert_eq!(below % m, 0);
                    assert_eq!(above - below, m);
                }
                other => panic!("b={b} a={a}: {other:?}"),
            }
        }
    }
}

#[test]
fn extremes_do_not_panic() {
    for &b in &[i64::MIN, -1, 1, 2, i64::MAX] {
        for &a in &[i64::MIN, -1, 0, 1, i64::MAX] {
            let _ = divides(b, a);
        }
    }
    assert_eq!(
        divides(-1, i64::MIN),
        Divides::Yes {
            n: -(i64::MIN as i128)
        }
    );
    assert_eq!(divides(i64::MIN, i64::MIN), Divides::Yes { n: 1 });
    assert_eq!(divides(7, 0), Divides::Yes { n: 0 });
    assert_eq!(divides(0, 0), Divides::Undefined);
}

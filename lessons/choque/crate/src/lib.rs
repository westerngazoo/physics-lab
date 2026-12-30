//! Choque de dos carritos en una recta.
//!
//! Dos leyes: el momento total se conserva y la velocidad de separación es
//! `e` veces la de acercamiento (Newton). De ahí las dos velocidades finales.

use lessons_common::{Prims, Readouts};

/// ¿Se alcanzan? El carrito 1 va a la izquierda del 2.
pub fn chocan(u1: f64, u2: f64) -> bool {
    u1 > u2
}

/// Velocidades después; sin choque, las mismas.
pub fn despues(m1: f64, u1: f64, m2: f64, u2: f64, e: f64) -> (f64, f64) {
    if !chocan(u1, u2) {
        return (u1, u2);
    }
    let (p, m) = (m1 * u1 + m2 * u2, m1 + m2);
    ((p + m2 * e * (u2 - u1)) / m, (p + m1 * e * (u1 - u2)) / m)
}

pub fn cinetica(m1: f64, v1: f64, m2: f64, v2: f64) -> f64 {
    0.5 * m1 * v1 * v1 + 0.5 * m2 * v2 * v2
}

/// Params: m1, u1, m2, u2, e, t (s; el choque ocurre en t = 0).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (m1, u1, m2, u2, e, t) = (p[0], p[1], p[2], p[3], p[4], p[5]);
    let (v1, v2) = despues(m1, u1, m2, u2, e);
    let (antes, ahora) = (cinetica(m1, u1, m2, u2), cinetica(m1, v1, m2, v2));
    let (l1, l2) = (0.25 + 0.04 * m1, 0.25 + 0.04 * m2);
    let (w1, w2) = if t < 0.0 { (u1, u2) } else { (v1, v2) };
    let (x1, x2) = (-l1 + w1 * t, l2 + w2 * t);

    out.view(0);
    out.segment(-8.0, 0.0, 8.0, 0.0, 0);
    for (x, l, w, st, et) in [(x1, l1, w1, 1, 0), (x2, l2, w2, 2, 1)] {
        out.polyline(
            [(x - l, 0.0), (x - l, 2.0 * l), (x + l, 2.0 * l), (x + l, 0.0)],
            st,
        );
        out.label(x, l, et, st);
        if w.abs() > 1e-9 {
            out.arrow(x, 2.0 * l + 0.3, x + 0.35 * w, 2.0 * l + 0.3, 3);
        }
    }

    read.set(0, v1);
    read.set(1, v2);
    read.set(2, m1 * v1 + m2 * v2);
    read.set(3, antes);
    read.set(4, ahora);
    read.set(5, if antes > 0.0 { 100.0 * (antes - ahora) / antes } else { 0.0 });
    read.set(6, (m1 * u1 + m2 * u2) / (m1 + m2));
    read.set(7, if chocan(u1, u2) { 1.0 } else { 0.0 });
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_el_momento_se_conserva_con_cualquier_e() {
        for e in [0.0, 0.3, 0.5, 1.0] {
            let (v1, v2) = despues(2.0, 4.0, 5.0, -1.0, e);
            assert!((2.0 * v1 + 5.0 * v2 - (8.0 - 5.0)).abs() < 1e-12);
            assert!((v2 - v1 - e * 5.0).abs() < 1e-12);
        }
    }

    #[test]
    fn p2_elastico_conserva_la_energia_y_con_masas_iguales_intercambia() {
        let (v1, v2) = despues(2.0, 3.0, 2.0, 0.0, 1.0);
        assert!(v1.abs() < 1e-12 && (v2 - 3.0).abs() < 1e-12);
        assert!((cinetica(2.0, v1, 2.0, v2) - cinetica(2.0, 3.0, 2.0, 0.0)).abs() < 1e-12);
    }

    #[test]
    fn p3_si_no_se_acercan_no_hay_choque() {
        assert_eq!(despues(1.0, -1.0, 1.0, 1.0, 1.0), (-1.0, 1.0));
    }
}

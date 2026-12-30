//! Masa en un resorte, sin fricción: `x = A·cos(ωt)`, `ω = √(k/m)`.

use lessons_common::{Prims, Readouts};
use std::f64::consts::TAU;

pub const T_MAX: f64 = 8.0;

/// `(ω, periodo)`.
pub fn ritmo(m: f64, k: f64) -> (f64, f64) {
    let w = (k / m).sqrt();
    (w, TAU / w)
}

/// `(x, v)` al soltarla desde `a` en t = 0.
pub fn estado(a: f64, w: f64, t: f64) -> (f64, f64) {
    (a * (w * t).cos(), -a * w * (w * t).sin())
}

/// Params: m, k, A, t.
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (m, k, a, t) = (p[0], p[1], p[2], p[3]);
    let (w, periodo) = ritmo(m, k);
    let (x, v) = estado(a, w, t);

    // el resorte, desde la pared hasta la masa
    out.view(0);
    out.segment(-3.6, -0.5, -3.6, 0.9, 0);
    out.segment(-3.6, 0.0, 3.0, 0.0, 0);
    out.segment(0.0, -0.3, 0.0, -0.05, 0);
    out.label(0.0, -0.5, 0, 0);
    let fin = x - 0.35;
    out.polyline(
        (0..=28).map(|i| {
            let s = f64::from(i) / 28.0;
            let y = if i == 0 || i == 28 { 0.35 } else if i % 2 == 0 { 0.15 } else { 0.55 };
            (-3.6 + s * (fin + 3.6), y)
        }),
        2,
    );
    out.polyline([(x - 0.35, 0.0), (x - 0.35, 0.7), (x + 0.35, 0.7), (x + 0.35, 0.0)], 1);
    out.label(x, 0.35, 1, 1);
    if v.abs() > 1e-6 {
        out.arrow(x, 0.95, x + 0.15 * v, 0.95, 3);
    }

    out.view(1);
    out.segment(0.0, 0.0, T_MAX, 0.0, 0);
    out.segment(0.0, -2.2, 0.0, 2.2, 0);
    out.label(T_MAX - 0.3, -0.25, 2, 0);
    out.curve(0.0, T_MAX, 240, 1, |s| (s, estado(a, w, s).0));
    out.point(t, x, 3);
    if periodo <= T_MAX {
        out.segment(0.0, 2.1, periodo, 2.1, 3);
        out.label(periodo / 2.0, 1.85, 3, 3);
    }

    read.set(0, periodo);
    read.set(1, w);
    read.set(2, x);
    read.set(3, v);
    read.set(4, 0.5 * m * v * v);
    read.set(5, 0.5 * k * x * x);
    read.set(6, 0.5 * k * a * a);
    read.set(7, a * w);
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o1_la_energia_total_no_cambia() {
        let (w, _) = ritmo(2.0, 18.0);
        for i in 0..50 {
            let (x, v) = estado(1.5, w, f64::from(i) * 0.17);
            assert!((v * v + 9.0 * x * x - 9.0 * 2.25).abs() < 1e-9);
        }
    }

    #[test]
    fn o2_el_periodo_no_depende_de_la_amplitud_y_crece_con_raiz_de_la_masa() {
        assert!((ritmo(4.0, 16.0).1 - 2.0 * ritmo(1.0, 16.0).1).abs() < 1e-12);
    }
}

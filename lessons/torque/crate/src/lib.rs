//! El torque es un bivector: `τ = r ∧ F`.
//!
//! El área del paralelogramo de `r` y `F` dice cuánto gira la fuerza, y su
//! orientación, hacia dónde. La parte de `F` a lo largo de `r` (`r·F`) no
//! gira nada; el brazo de palanca es `|τ|/|F|`. Calculado con garust.

use garust::Vga2;
use lessons_common::{Prims, Readouts};

fn vector(len: f64, theta: f64) -> Vga2 {
    Vga2::basis(1) * (len * theta.cos()) + Vga2::basis(2) * (len * theta.sin())
}

/// `(r·F, coeficiente de e12 en r∧F)`.
pub fn productos(r: f64, tr: f64, f: f64, tf: f64) -> (f64, f64) {
    let p = vector(r, tr) * vector(f, tf);
    (p.coeffs[0], p.coeffs[3])
}

/// Params: |r|, θr, |F|, θF (radianes).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (r, tr, f, tf) = (p[0], p[1], p[2], p[3]);
    let (dot, tau) = productos(r, tr, f, tf);
    let (rx, ry) = (r * tr.cos(), r * tr.sin());
    let esc = 0.3; // metros de dibujo por newton
    let (fx, fy) = (f * tf.cos() * esc, f * tf.sin() * esc);

    out.view(0);
    out.point(0.0, 0.0, 0);
    out.label(-0.3, -0.3, 0, 0);
    // la línea de acción de F, y el brazo: la perpendicular desde el eje
    let (ux, uy) = (tf.cos(), tf.sin());
    out.segment(rx - 5.0 * ux, ry - 5.0 * uy, rx + 5.0 * ux, ry + 5.0 * uy, 0);
    let t = -(rx * ux + ry * uy);
    out.segment(0.0, 0.0, rx + t * ux, ry + t * uy, 4);
    let st = if tau >= 0.0 { 3 } else { 4 };
    for i in 1..10 {
        let k = f64::from(i) / 10.0;
        out.segment(k * rx, k * ry, k * rx + fx, k * ry + fy, st);
    }
    out.polyline([(0.0, 0.0), (rx, ry), (rx + fx, ry + fy), (fx, fy), (0.0, 0.0)], st);
    out.arrow(0.0, 0.0, rx, ry, 1);
    out.arrow(rx, ry, rx + fx, ry + fy, 2);
    out.label(rx * 0.5, ry * 0.5 + 0.25, 1, 1);
    out.label(rx + fx * 1.12, ry + fy * 1.12, 2, 2);
    if tau.abs() > 1e-9 {
        let s = tau.signum();
        out.curve(0.0, 1.0, 24, st, |u| {
            let a = tr + s * u * 1.6;
            (0.55 * a.cos(), 0.55 * a.sin())
        });
        let (a0, a1) = (tr + s * 1.3, tr + s * 1.6);
        out.arrow(0.55 * a0.cos(), 0.55 * a0.sin(), 0.55 * a1.cos(), 0.55 * a1.sin(), st);
    }

    read.set(0, tau);
    read.set(1, if f > 0.0 { tau.abs() / f } else { 0.0 });
    read.set(2, if r > 0.0 { tau.abs() / r } else { 0.0 });
    read.set(3, if r > 0.0 { dot / r } else { 0.0 });
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn t1_perpendicular_da_r_por_f() {
        assert!((productos(2.0, 0.0, 6.0, PI / 2.0).1 - 12.0).abs() < 1e-12);
        assert!((productos(2.0, 0.0, 6.0, -PI / 2.0).1 + 12.0).abs() < 1e-12);
    }

    #[test]
    fn t2_una_fuerza_a_lo_largo_del_brazo_no_gira() {
        for t in [0.0, 0.7, 2.0] {
            assert!(productos(2.0, t, 6.0, t).1.abs() < 1e-12);
        }
    }

    #[test]
    fn t3_deslizar_la_fuerza_sobre_su_linea_no_cambia_el_torque() {
        // r + k·F̂ tiene el mismo r ∧ F
        let f = vector(6.0, 0.9);
        let r = vector(2.0, 0.2);
        let r2 = r + vector(3.0, 0.9);
        assert!(((r * f).coeffs[3] - (r2 * f).coeffs[3]).abs() < 1e-12);
    }
}

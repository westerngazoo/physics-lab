//! Dos vectores y el área que barren: el bivector `a ∧ b`.
//!
//! El producto geométrico de garust da de una sola vez las dos mitades:
//! `ab = a·b + a∧b`. La parte escalar mide cuánto apuntan juntos; la parte
//! `e12` es el área orientada del paralelogramo, con signo según el sentido
//! de giro de `a` hacia `b`. Todo es forma cerrada.

use garust::Vga2;
use lessons_common::{Prims, Readouts};

/// El vector de largo `len` y ángulo `theta` (radianes) desde `e1`.
fn vector(len: f64, theta: f64) -> Vga2 {
    Vga2::basis(1) * (len * theta.cos()) + Vga2::basis(2) * (len * theta.sin())
}

/// `(a·b, coeficiente de e12 en a∧b)`, leídos del producto geométrico.
pub fn productos(a: f64, ta: f64, b: f64, tb: f64) -> (f64, f64) {
    let ab = vector(a, ta) * vector(b, tb);
    (ab.coeffs[0], ab.coeffs[3])
}

/// Params (orden del manifiesto): |a|, θa, |b|, θb (radianes).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (la, ta, lb, tb) = (p[0], p[1], p[2], p[3]);
    let (dot, wedge) = productos(la, ta, lb, tb);
    let (ax, ay) = (la * ta.cos(), la * ta.sin());
    let (bx, by) = (lb * tb.cos(), lb * tb.sin());

    out.view(0);
    out.segment(-6.2, 0.0, 6.2, 0.0, 0);
    out.segment(0.0, -6.2, 0.0, 6.2, 0);
    // el paralelogramo de a ∧ b: su relleno son franjas paralelas a `b`
    let st = if wedge >= 0.0 { 3 } else { 4 };
    for i in 1..12 {
        let k = f64::from(i) / 12.0;
        out.segment(k * ax, k * ay, k * ax + bx, k * ay + by, st);
    }
    out.polyline([(0.0, 0.0), (ax, ay), (ax + bx, ay + by), (bx, by), (0.0, 0.0)], st);
    out.arrow(0.0, 0.0, ax, ay, 1);
    out.arrow(0.0, 0.0, bx, by, 2);
    out.label(ax * 1.1, ay * 1.1, 0, 1);
    out.label(bx * 1.1, by * 1.1, 1, 2);

    // el sentido de giro, de a hacia b por el camino corto
    let delta = wedge.atan2(dot);
    if wedge.abs() > 1e-9 {
        let r = 0.45 * la.min(lb);
        out.curve(0.0, 1.0, 24, st, |u| {
            let t = ta + u * delta;
            (r * t.cos(), r * t.sin())
        });
        let end = ta + delta;
        let back = ta + delta * 0.82;
        out.arrow(r * back.cos(), r * back.sin(), r * end.cos(), r * end.sin(), st);
    }

    read.set(0, dot);
    read.set(1, wedge);
    read.set(2, wedge.abs());
    read.set(3, delta.to_degrees());
    read.set(4, dot * dot + wedge * wedge);
    read.set(5, la * la * lb * lb);
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn angulos() -> impl Iterator<Item = f64> {
        (0..48).map(|i| f64::from(i) * TAU / 48.0)
    }

    #[test]
    fn b1_cambiar_el_orden_cambia_el_signo_del_area() {
        for tb in angulos() {
            let (d1, w1) = productos(2.0, 0.3, 1.5, tb);
            let (d2, w2) = productos(1.5, tb, 2.0, 0.3);
            assert!((w1 + w2).abs() < 1e-12 && (d1 - d2).abs() < 1e-12);
        }
    }

    #[test]
    fn b2_vectores_paralelos_no_barren_area() {
        for t in angulos() {
            assert!(productos(2.0, t, 3.0, t).1.abs() < 1e-12);
            assert!(productos(2.0, t, 3.0, t + TAU / 2.0).1.abs() < 1e-12);
        }
    }

    #[test]
    fn b3_el_area_es_base_por_altura() {
        for tb in angulos() {
            let (_, w) = productos(2.0, 0.0, 3.0, tb);
            assert!((w - 2.0 * 3.0 * tb.sin()).abs() < 1e-12);
        }
    }

    #[test]
    fn b4_identidad_de_lagrange() {
        for tb in angulos() {
            let (d, w) = productos(2.5, 0.7, 1.3, tb);
            assert!((d * d + w * w - (2.5f64 * 1.3).powi(2)).abs() < 1e-10);
        }
    }
}

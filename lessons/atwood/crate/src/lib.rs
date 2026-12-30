//! La máquina de Atwood: dos masas colgando de una polea ideal.
//!
//! Segunda ley para cada masa: `T − m1·g = m1·a` y `m2·g − T = m2·a`. De
//! ahí `a = (m2 − m1)·g/(m1 + m2)`, positiva si baja la masa 2.

use lessons_common::{Prims, Readouts};

/// `(aceleración, tensión)`.
pub fn atwood(m1: f64, m2: f64, g: f64) -> (f64, f64) {
    let a = (m2 - m1) * g / (m1 + m2);
    (a, m1 * (g + a))
}

/// Params: m1, m2, g, t (segundos, para animar).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (m1, m2, g, t) = (p[0], p[1], p[2], p[3]);
    let (a, tension) = atwood(m1, m2, g);
    // recorrido visible: se detiene a 1,4 m del punto de partida
    let s = (0.5 * a * t * t).clamp(-1.4, 1.4);
    let (y1, y2) = (2.4 + s, 2.4 - s);

    out.view(0);
    out.curve(0.0, std::f64::consts::PI, 24, 0, |u| (0.9 * u.cos(), 4.6 + 0.9 * u.sin()));
    out.segment(-0.9, 4.6, -0.9, y1, 0);
    out.segment(0.9, 4.6, 0.9, y2, 0);
    // una sola escala para las cuatro flechas: el mayor peso mide 1,4 m
    let fuerza = 1.4 / (m1.max(m2) * g);
    for (x, y, m, et) in [(-0.9, y1, m1, 0), (0.9, y2, m2, 1)] {
        let l = 0.18 + 0.03 * m;
        out.polyline(
            [(x - l, y), (x + l, y), (x + l, y - 2.0 * l), (x - l, y - 2.0 * l), (x - l, y)],
            1,
        );
        out.label(x + x.signum() * (l + 0.4), y - l, et, 1);
        let c = y - l;
        out.arrow(x, c, x, c - m * g * fuerza, 3); // peso
        out.arrow(x, y, x, y + tension * fuerza, 2); // tensión
    }

    read.set(0, a);
    read.set(1, tension);
    read.set(2, m1 * g);
    read.set(3, m2 * g);
    read.set(4, (m2 - m1) * g);
    read.set(5, m1 + m2);
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a1_masas_iguales_no_aceleran() {
        let (a, t) = atwood(3.0, 3.0, 9.81);
        assert_eq!(a, 0.0);
        assert!((t - 3.0 * 9.81).abs() < 1e-12);
    }

    #[test]
    fn a2_las_dos_ecuaciones_de_newton_se_cumplen() {
        for (m1, m2) in [(1.0, 3.0), (5.0, 2.0), (0.5, 10.0)] {
            let (a, t) = atwood(m1, m2, 9.81);
            assert!((t - m1 * 9.81 - m1 * a).abs() < 1e-9);
            assert!((m2 * 9.81 - t - m2 * a).abs() < 1e-9);
        }
    }

    #[test]
    fn a3_la_tension_queda_entre_los_dos_pesos() {
        let (_, t) = atwood(1.0, 3.0, 9.81);
        assert!(t > 9.81 && t < 3.0 * 9.81);
    }
}

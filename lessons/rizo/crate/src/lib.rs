//! Una bola sin fricción baja una rampa desde la altura `h` y entra en un
//! rizo de radio `R`.
//!
//! La energía fija la rapidez en cada punto: `v² = 2g(H − y)`. La fuerza de
//! la pista, por unidad de peso, en el ángulo φ medido desde abajo, es
//! `N/mg = 2h/R − 2 + 3·cos φ`; la bola se despega donde se anula. De ahí la
//! altura mínima `5R/2` (Halliday y Resnick, cap. 8). La bola es puntual:
//! sin rodadura.

use lessons_common::{Prims, Readouts};
use std::f64::consts::PI;

pub const G: f64 = 9.81;

/// Fuerza normal sobre peso en el ángulo `phi` del rizo.
pub fn normal(h: f64, r: f64, phi: f64) -> f64 {
    2.0 * h / r - 2.0 + 3.0 * phi.cos()
}

/// Hasta qué ángulo del rizo llega sobre la pista: π o más es la cima.
/// `2π` si completa la vuelta.
pub fn alcance(h: f64, r: f64) -> f64 {
    if h >= 2.5 * r {
        2.0 * PI
    } else if h <= r {
        // se detiene (v = 0) antes de despegarse, y regresa
        (1.0 - h / r).clamp(-1.0, 1.0).acos()
    } else {
        ((2.0 - 2.0 * h / r) / 3.0).clamp(-1.0, 1.0).acos()
    }
}

/// Params: h, R, masa, posición en el rizo (radianes).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (h, r, m, pos) = (p[0], p[1], p[2], p[3]);
    let fin = alcance(h, r);
    let phi = pos.min(fin);
    let (x, y) = (r * phi.sin(), r * (1.0 - phi.cos()));
    let e = m * G * h;
    let u = m * G * y;
    let k = e - u;

    out.view(0);
    out.segment(-8.0, 0.0, 4.0, 0.0, 0);
    // la rampa: de la altura h hasta el pie del rizo, con pendiente nula abajo
    out.curve(0.0, 1.0, 40, 0, |s| (-7.0 * (1.0 - s), h * (1.0 - s) * (1.0 - s)));
    out.curve(0.0, 2.0 * PI, 72, 0, |a| (r * a.sin(), r * (1.0 - a.cos())));
    out.segment(-8.0, h, 4.0, h, 3);
    out.label(2.8, h + 0.15, 0, 3);
    out.curve(0.0, phi.max(1e-6), 48, 2, |a| (r * a.sin(), r * (1.0 - a.cos())));
    out.point(x, y, 1);
    out.point(-7.0, h, 2);

    // barras de energía: cinética, potencial y total
    out.view(1);
    out.segment(0.0, 0.0, 4.0, 0.0, 0);
    let top = e.max(1e-9);
    for (i, val, st, et) in [(0.0, k, 1, 1), (1.0, u, 2, 2), (2.0, e, 3, 3)] {
        let x0 = 0.3 + i * 1.25;
        let alto = (val / top).max(0.0);
        out.polyline(
            [(x0, 0.0), (x0, alto), (x0 + 0.8, alto), (x0 + 0.8, 0.0)],
            st,
        );
        out.label(x0 + 0.4, -0.1, et, st);
    }

    read.set(0, 2.5 * r);
    read.set(1, (2.0 * G * (h - y)).max(0.0).sqrt());
    read.set(2, k);
    read.set(3, u);
    read.set(4, e);
    read.set(5, normal(h, r, PI)); // en la cima; negativa: no llega
    read.set(6, if h >= 2.5 * r { 1.0 } else { 0.0 });
    read.set(7, fin.min(PI).to_degrees());
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e1_a_cinco_medios_de_radio_la_cima_queda_justo_sin_normal() {
        for r in [0.5, 1.0, 3.0] {
            assert!(normal(2.5 * r, r, PI).abs() < 1e-12);
            assert_eq!(alcance(2.5 * r, r), 2.0 * PI);
            assert!(alcance(2.49 * r, r) < PI);
        }
    }

    #[test]
    fn e2_entre_r_y_cinco_medios_se_despega_donde_la_normal_muere() {
        let f = alcance(4.0, 2.0);
        assert!(normal(4.0, 2.0, f).abs() < 1e-12);
        assert!(f > PI / 2.0 && f < PI);
    }

    #[test]
    fn e3_abajo_de_r_se_detiene_a_su_altura_de_partida() {
        let f = alcance(1.0, 2.0);
        assert!((2.0 * (1.0 - f.cos()) - 1.0).abs() < 1e-12);
    }
}

//! Movimiento en una recta con aceleración constante: x(t) y v(t).
//!
//! Todo es forma cerrada. Las gráficas se dibujan normalizadas a su mayor
//! valor (el número va escrito), para que caigan siempre dentro de la vista.

use lessons_common::{Prims, Readouts};

/// Duración de la ventana dibujada, en segundos.
pub const T_MAX: f64 = 6.0;

/// Posición y velocidad en el instante `t`.
pub fn estado(x0: f64, v0: f64, a: f64, t: f64) -> (f64, f64) {
    (x0 + v0 * t + 0.5 * a * t * t, v0 + a * t)
}

/// Camino recorrido (no desplazamiento) entre 0 y `t`.
pub fn camino(v0: f64, a: f64, t: f64) -> f64 {
    let d = |t: f64| v0 * t + 0.5 * a * t * t;
    let giro = -v0 / a;
    if a != 0.0 && giro > 0.0 && giro < t {
        d(giro).abs() + (d(t) - d(giro)).abs()
    } else {
        d(t).abs()
    }
}

/// Instante posterior a 0 en que vuelve a x0; NaN si nunca vuelve.
pub fn regreso(v0: f64, a: f64) -> f64 {
    let t = -2.0 * v0 / a;
    if t.is_finite() && t > 0.0 {
        t
    } else {
        f64::NAN
    }
}

/// Params: x0, v0, a, t.
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (x0, v0, a, t) = (p[0], p[1], p[2], p[3]);
    let (x, v) = estado(x0, v0, a, t);
    let escala = |f: &dyn Fn(f64) -> f64| {
        (0..=120)
            .map(|i| f(T_MAX * f64::from(i) / 120.0).abs())
            .fold(1.0_f64, f64::max)
    };
    let mx = escala(&|s| estado(x0, v0, a, s).0);
    let mv = escala(&|s| estado(x0, v0, a, s).1);

    // la pista: el carrito sobre la recta, a la escala de la gráfica x
    out.view(0);
    out.segment(-1.05, 0.0, 1.05, 0.0, 0);
    out.segment(0.0, -0.05, 0.0, 0.05, 0);
    out.label(0.0, -0.1, 0, 0);
    out.point(x0 / mx, 0.0, 0);
    out.point(x / mx, 0.0, 1);
    let largo = 0.35 * v / mv;
    if largo.abs() > 1e-3 {
        out.arrow(x / mx, 0.08, x / mx + largo, 0.08, 2);
        out.label(x / mx + largo, 0.15, 2, 2);
    }

    for (vista, max, idx) in [(1, mx, 1), (2, mv, 2)] {
        out.view(vista);
        out.segment(0.0, 0.0, T_MAX, 0.0, 0);
        out.segment(0.0, -1.1, 0.0, 1.1, 0);
        out.numero(0.45, 0.88, max, 1, 0);
        out.label(T_MAX - 0.2, -0.12, 3, 0);
        let f = |s: f64| {
            let (x, v) = estado(x0, v0, a, s);
            (s, if idx == 1 { x } else { v } / max)
        };
        if idx == 2 {
            // el área bajo v(t) hasta t es el desplazamiento
            for i in 0..=40 {
                let s = t * f64::from(i) / 40.0;
                out.segment(s, 0.0, s, f(s).1, 3);
            }
        }
        out.curve(0.0, T_MAX, 120, if idx == 1 { 1 } else { 2 }, f);
        let (s, y) = f(t);
        out.point(s, y, idx);
    }

    read.set(0, x);
    read.set(1, v);
    read.set(2, x - x0);
    read.set(3, if t > 0.0 { (x - x0) / t } else { v0 });
    read.set(4, camino(v0, a, t));
    read.set(5, regreso(v0, a));
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k1_la_velocidad_es_la_pendiente_de_x() {
        let h = 1e-6;
        for t in [0.5, 1.0, 3.7] {
            let p = (estado(1.0, 4.0, -2.0, t + h).0 - estado(1.0, 4.0, -2.0, t - h).0) / (2.0 * h);
            assert!((p - estado(1.0, 4.0, -2.0, t).1).abs() < 1e-6);
        }
    }

    #[test]
    fn k2_la_velocidad_media_es_el_promedio_de_los_extremos() {
        let (x, v) = estado(0.0, 3.0, 1.5, 4.0);
        assert!((x / 4.0 - (3.0 + v) / 2.0).abs() < 1e-12);
    }

    #[test]
    fn k3_con_v0_4_y_a_menos_2_vuelve_a_los_4_segundos() {
        assert_eq!(regreso(4.0, -2.0), 4.0);
        assert!(estado(0.0, 4.0, -2.0, 4.0).0.abs() < 1e-12);
        assert!((camino(4.0, -2.0, 4.0) - 8.0).abs() < 1e-12);
        assert!(regreso(4.0, 2.0).is_nan() && regreso(4.0, 0.0).is_nan());
    }
}

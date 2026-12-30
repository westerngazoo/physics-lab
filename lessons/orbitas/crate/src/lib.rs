//! La órbita según con qué rapidez se lanza, en unidades con `GM = 1`.
//!
//! Lanzado a distancia `r0` perpendicular al radio con `k` veces la rapidez
//! circular, la trayectoria es la cónica `r = p/(1 + s·cos φ)` con
//! `p = r0·k²` y `s = k² − 1` (Goldstein, cap. 3). Si `k < 1` el punto de
//! lanzamiento es el apoapsis.

use lessons_common::{Prims, Readouts};
use std::f64::consts::TAU;

/// Radio a `phi` radianes del lanzamiento; None donde la curva no existe.
pub fn radio(r0: f64, k: f64, phi: f64) -> Option<f64> {
    let d = 1.0 + (k * k - 1.0) * phi.cos();
    (d > 1e-9).then_some(r0 * k * k / d)
}

/// Semieje mayor; None si no está ligada (`k ≥ √2`).
pub fn semieje(r0: f64, k: f64) -> Option<f64> {
    let d = 2.0 - k * k;
    (d > 1e-9).then_some(r0 / d)
}

/// Params: r0, k, φ (radianes).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (r0, k, phi) = (p[0], p[1], p[2]);
    let a = semieje(r0, k);
    let s = k * k - 1.0;
    // el apoapsis o el punto de partida más lejano; infinito si escapa
    let lejos = a.map_or(f64::NAN, |a| a * (1.0 + s.abs()));
    let cerca = r0.min(r0 * k * k / (1.0 - s).max(1e-9));

    out.view(0);
    out.point(0.0, 0.0, 3);
    out.label(0.0, -0.35, 0, 3);
    out.curve(0.0, TAU, 72, 0, |a| (r0 * a.cos(), r0 * a.sin()));
    // la trayectoria, por tramos: solo lo que cabe en la vista
    let mut previo: Option<(f64, f64)> = None;
    for i in 0..=360 {
        let t = TAU * f64::from(i) / 360.0;
        let q = radio(r0, k, t)
            .filter(|r| *r <= 4.3)
            .map(|r| (r * t.cos(), r * t.sin()));
        if let (Some(u), Some(v)) = (previo, q) {
            out.segment(u.0, u.1, v.0, v.1, 1);
        }
        previo = q;
    }
    out.arrow(r0, 0.0, r0, 0.9 * k / r0.sqrt(), 2);
    let aqui = radio(r0, k, phi).filter(|r| *r <= 4.3);
    if let Some(r) = aqui {
        out.segment(0.0, 0.0, r * phi.cos(), r * phi.sin(), 2);
        out.point(r * phi.cos(), r * phi.sin(), 1);
    }

    let rp = radio(r0, k, phi).unwrap_or(f64::NAN);
    read.set(0, s.abs());
    read.set(1, a.map_or(f64::NAN, |a| TAU * a.powf(1.5)));
    read.set(2, a.unwrap_or(f64::NAN));
    read.set(3, lejos);
    read.set(4, cerca);
    // vis-viva: v² = 2/r − 1/a, y 1/a = (2 − k²)/r0
    read.set(5, (2.0 / rp - (2.0 - k * k) / r0).max(0.0).sqrt());
    read.set(6, if a.is_some() { 1.0 } else { 0.0 });
    read.set(7, rp);
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn g1_con_la_rapidez_circular_es_un_circulo() {
        for i in 0..36 {
            assert!((radio(1.5, 1.0, f64::from(i) * 0.3).unwrap() - 1.5).abs() < 1e-12);
        }
    }

    #[test]
    fn g2_con_raiz_de_dos_escapa() {
        assert!(semieje(1.0, 2.0_f64.sqrt()).is_none());
        assert!(semieje(1.0, 1.4).is_some());
    }

    #[test]
    fn g3_el_apoapsis_de_k_raiz_de_tres_medios_es_tres_r0() {
        let k = 1.5_f64.sqrt();
        assert!((radio(1.0, k, std::f64::consts::PI).unwrap() - 3.0).abs() < 1e-12);
    }

    #[test]
    fn g4_tercera_ley_de_kepler() {
        let t = |r: f64| TAU * semieje(r, 1.0).unwrap().powf(1.5);
        assert!((t(2.0) / t(1.0) - 2.0_f64.powf(1.5)).abs() < 1e-12);
    }
}

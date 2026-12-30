//! Giro uniforme con un rotor: `r(t) = R r₀ R~`, `R = cos(θ/2) − e12·sen(θ/2)`.
//!
//! El bivector `ω e12` dice el plano del giro y su rapidez. El rotor lleva la
//! mitad del ángulo, y por eso tras una vuelta vale `−1` y el vector, que lo
//! usa dos veces, ya regresó (Hestenes, *New Foundations*, cap. 5).

use garust::Vga2;
use lessons_common::{Prims, Readouts};

/// El rotor de un giro de `theta` radianes en sentido antihorario.
pub fn rotor(theta: f64) -> Vga2 {
    Vga2::basis(0) * (theta / 2.0).cos() - Vga2::basis(3) * (theta / 2.0).sin()
}

/// La posición en `t` de un punto a distancia `r`, que parte del eje x.
pub fn posicion(r: f64, omega: f64, t: f64) -> (f64, f64) {
    let v = rotor(omega * t).sandwich(&(Vga2::basis(1) * r));
    (v.coeffs[1], v.coeffs[2])
}

/// Params: r, ω (rad/s), t (s).
fn draw(p: &[f64], out: &mut Prims, read: &mut Readouts) {
    let (r, omega, t) = (p[0], p[1], p[2]);
    let theta = omega * t;
    let (x, y) = posicion(r, omega, t);
    let rot = rotor(theta);

    out.view(0);
    out.segment(-3.6, 0.0, 3.6, 0.0, 0);
    out.segment(0.0, -3.6, 0.0, 3.6, 0);
    out.curve(0.0, std::f64::consts::TAU, 72, 0, |a| (r * a.cos(), r * a.sin()));
    out.arrow(0.0, 0.0, r, 0.0, 0);
    out.arrow(0.0, 0.0, x, y, 1);
    out.label(x * 1.15, y * 1.15, 0, 1);
    // velocidad (tangente) y aceleración (hacia el centro), a escala
    out.arrow(x, y, x - 0.15 * omega * y, y + 0.15 * omega * x, 2);
    out.arrow(x, y, x * (1.0 - 0.025 * omega * omega), y * (1.0 - 0.025 * omega * omega), 4);
    out.point(x, y, 1);

    // el rotor como punto del círculo unidad de la parte par: (escalar, e12)
    out.view(1);
    out.segment(-1.3, 0.0, 1.3, 0.0, 0);
    out.segment(0.0, -1.3, 0.0, 1.3, 0);
    out.curve(0.0, std::f64::consts::TAU, 72, 0, |a| (a.cos(), a.sin()));
    out.arrow(0.0, 0.0, rot.coeffs[0], rot.coeffs[3], 3);
    out.label(1.05, 0.12, 1, 0);
    out.label(0.18, 1.12, 2, 0);

    read.set(0, theta.to_degrees());
    read.set(1, rot.coeffs[0]);
    read.set(2, rot.coeffs[3]);
    read.set(3, omega.abs() * r);
    read.set(4, omega * omega * r);
    read.set(5, x);
    read.set(6, y);
}

lessons_common::lesson!(draw);

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn r1_el_rotor_gira_el_vector_el_angulo_entero() {
        for t in [0.0, 0.4, 1.3, 2.9] {
            let (x, y) = posicion(2.0, 1.7, t);
            assert!((x - 2.0 * (1.7 * t).cos()).abs() < 1e-12);
            assert!((y - 2.0 * (1.7 * t).sin()).abs() < 1e-12);
        }
    }

    #[test]
    fn r2_una_vuelta_deja_el_rotor_en_menos_uno_y_el_vector_en_su_sitio() {
        assert!((rotor(TAU).coeffs[0] + 1.0).abs() < 1e-12);
        let v = rotor(TAU).sandwich(&Vga2::basis(1));
        assert!((v.coeffs[1] - 1.0).abs() < 1e-12);
    }
}

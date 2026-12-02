# Proposal: a reusable balance checker («verificador de equilibrio»)

- **From:** physics-lab (`mecanica`), 2026-12-02
- **For:** the owner's decision, before anything is built
- **Asked by the owner (2026-12-02):** «revisa el centro de masa, crea un
  modelo para poner un peso o barra que podamos reutilizar; sería como un tipo
  verificador dinámico que podríamos hasta poner en el app si queda bien».
- **Touches:** a new module `mecanica/src/equilibrio.rs`, a new oracle file in
  `oraculos/`, a new Python check `checks/equilibrio.py`. No existing module
  changes behaviour in the first slice.
- **Status:** proposal. Nothing here is implemented. The API below is a
  sketch of types and signatures, not code to copy.

## 1. Problem and goal

Every model that stands a person on the floor answers the same question in
its own way: *where does the floor push?* Three answers live in the code
today (§2), each written inline, each with its own idea of where the foot
is. The answer moves the joint moments a lot: in «¿Prensa o sentadilla?»
the squat's knee moment changes by about 18 N·m for every centimetre the
support moves along the foot (§5).

**Goal:** one small, pure module that, given a body, a posture and the loads
on it, says

1. where the centre of mass of the whole system (body + loads) is;
2. how far it is from the heel and from the toe;
3. where the floor actually pushes (the **centre of pressure**, CoP) when
   the system is accelerating, not only when it is still;
4. whether the CoP stays on the foot through a whole repetition, and if not,
   when and over which edge it leaves;
5. and, run backwards, which posture (or bar offset) puts the CoP at a
   chosen point of the foot: the bisection `cadera.rs` already does, made
   general.

**What it is not:**

- No muscle forces, no activation, no "which muscle does it". It produces
  the joint moment, which is what the rest of `mecanica` produces; dividing
  it between muscles stays indeterminate (RFC-002 §7.3).
- Not a forward simulation. It never integrates equations of motion: the
  motion is an input, and the checker reports what the floor must do to
  produce it.
- Sagittal, 2D, point masses. Segment rotational inertia is left out in the
  first slice (open question Q4).
- **Quasi-static by default.** The dynamic part is computed only when the
  caller gives a timed path. A rep path drawn for a reel is not a timed
  path; its tempo is an assumption and must be said as one.

## 2. What the centre-of-mass review found

The owner asked for a review of the centre of mass first. What the code does
today:

| where | who balances what | foot / mid-foot | body model |
|---|---|---|---|
| `mecanica::sentadilla` | the **bar** over mid-foot (bar only, no body) | ankle fixed at (−0.04, 0.09) m from mid-foot, any stature | none |
| `mecanica::cadera::Rumano` | body COM over mid-foot (shank angle by bisection); bar on the mid-foot line, so body + bar too | mid-foot 0.046 H ahead of the ankle (a 0.152 H foot starting 0.030 H behind it, stated as an assumption) | segment by segment (`pesos`, private): feet, shanks, thighs, pelvis, trunk 0.56 from L5/S1, head, arms |
| fbf motor `prensa_sentadilla.rs` (rotorf-sico) | body + bar COM over mid-foot (bar offset by bisection) | the ankle of `mecanica::sentadilla`: 4 cm behind mid-foot | HAT lumped (0.678 of mass at 0.626 of hip → shoulder), thighs, shanks, feet at mid-foot |
| SPEC-0045 §2.6.1 (the app, as cited in `sargentai-r0045-medidas.md`) | system COM | ankle at x = −0.26 × foot length from mid-foot | its own (`fitai_core::biomech`) |

Findings:

- **Three foot geometries.** For a 1.75 m person the ankle sits 4.0 cm,
  8.1 cm (0.046 H) or 6.9 cm (0.26 × 0.152 H) behind mid-foot depending on
  the file. Mid-foot is also only defined as "half the foot". None of the
  three is cited. This matters more than it looks: it sets where the heel
  and toe are, so it sets the margins this checker reports (Q1).
- **Two body models for the same body.** `cadera.rs` places trunk, pelvis,
  head and arms separately (so the arms can follow the hands); the fbf
  motor lumps them as Winter's HAT. Both are Winter, and they should agree
  closely for an upright trunk, but nothing tests that they do. The checker
  should own one placement and both callers should use it (Q2).
- **The segment placement is private.** `cadera::pesos` is the only
  function that turns a `Persona` and joint points into weighted points, and
  it is private to one exercise. The motor re-derives its own.
- **Panics on reachable paths (pre-existing, not changed here).**
  `Rumano::con` asserts that the arms reach, `Rumano::postura` asserts the
  bisection bracket, `HipThrust::con_flexion` calls `expect`.
  `Sentadilla::postura` silently clamps the `asin` argument at ±0.99. The new
  module returns errors instead (§6); moving the old ones onto it is a later,
  separate change.

## 3. Inputs

- **A `Persona`** (`maquina_humana`): stature and mass; segment masses and
  centre-of-mass fractions from Winter, as now.
- **A sagittal posture:** the joint points ankle, knee, hip, shoulder, and
  optionally the hands (the arms hang from the shoulder to the hands; with
  no hands given they hang straight down). The head follows the trunk line,
  as `cadera::Postura::cabeza` already does. `x` points to the toes, `y` up,
  metres, the same frame as every module in `mecanica`.
- **Loads:** any number of point loads, each a mass and a point: a barbell
  (on the back or in the hands), one dumbbell, a pair. In the sagittal plane
  a bar and a pair of dumbbells at the same point are the same thing, so the
  type does not distinguish them; a pair is entered as its total mass. In
  this slice every load is carried by the upper body (back or hands), which
  is true of every standing lift in the repo.
- **The base of support:** the heel and toe positions on the floor, from the
  foot length (Winter 0.152 H, or the person's measured `largo_pie` from the
  `medidas-sentadilla/1` file) and the convention chosen in Q1 for where the
  ankle sits along it.
- **For the dynamic part only:** the same system sampled over time at a
  fixed step, or positions with their accelerations given directly when the
  path is closed-form.

## 4. Outputs

1. **The system COM**, (x, y), and the total mass.
2. **The margin** of a point on the floor to each edge: `al_talon = x − talón`,
   `a_la_punta = punta − x`. Both positive means inside; a negative margin
   says by how much it is outside and over which edge.
3. **The centre of pressure with accelerations.** For point masses, taking
   moments about the floor point under the CoP:

   ```
   F_y   = Σ mᵢ (g + ÿᵢ)                      (floor pushes up)
   F_x   = Σ mᵢ ẍᵢ                            (friction the floor must supply)
   CoP_x = Σ mᵢ (xᵢ (g + ÿᵢ) − yᵢ ẍᵢ) / F_y
   ```

   With every acceleration zero this is the COM's x, exactly: the static
   case is a special case, not a second code path. `F_y ≤ 0` means the feet
   leave the floor, which is an error, not a CoP (§6). `F_x` is reported
   because it is free and because a CoP outside the foot is not the only way
   to lose a rep; nothing judges it in this slice.
4. **The same sum about any point gives a joint moment.** The moment the
   extensors of a joint must supply is the sum above over the masses
   *above* that joint, taken about the joint instead of the floor:
   `M = Σ_above mᵢ ((xᵢ − x_j)(g + ÿᵢ) − (yᵢ − y_j) ẍᵢ)`. This is the top-down
   count `cadera.rs` already does statically, and the test that it equals the
   bottom-up count through the floor reaction (as `dos_cuentas_para_la_cadera_del_rumano`
   does) carries over. One kernel, two uses.
5. **Over a repetition:** the CoP, both margins, `F_y` and `F_x` at each
   sample, and the first sample where the CoP leaves the base, if any, with
   the edge and the overshoot. Accelerations come by central differences
   from the sampled positions (second-order one-sided at the two ends), or
   from the caller when the path is closed-form. A measured path is noisy
   and must be smoothed before it is differentiated; that is the caller's
   job and is said in the contract.
6. **Solve mode.** Given a one-parameter family of systems (a bar offset, a
   shank angle, a torso angle: whatever the exercise varies), a target point
   on the foot and a bracket, return the parameter that puts the static CoP
   on the target, by bisection. This is `Rumano::postura` and the motor's
   `postura(k)` with the target as an input instead of a hard-coded
   mid-foot, and with an error instead of a panic when the bracket does not
   change sign.

## 5. First use: the squat, as a band

The open question in «¿Prensa o sentadilla?»: the reel modelled the squat
with the **COM of bar + body over mid-foot** (hip 445 N·m, knee 242 N·m, both
legs, 100 kg, 1.75 m, 80 kg). The alternative is the **bar over mid-foot**
(377 / 310 N·m), which puts the system COM 3.9 cm behind mid-foot. The
physics reviewer found the knee moves about 18 N·m per cm of where the
support falls. Both points fall on the foot, so physics alone does not pick
one: **where the lifter loads the foot picks it**. In a still posture the
CoP *is* the COM's projection, so choosing the CoP is choosing the torso
angle, and the moments follow.

So the checker's first job is to turn that one number into a band: hip and
knee moments as a function of where the CoP sits along the foot. Recomputed
for this proposal with the fbf motor's model (its ankle, shank 25°, HAT lump,
bar offset solved for each CoP) in an independent throw-away script, not in
`mecanica`; the implementation must reproduce them:

| CoP from mid-foot (cm) | bar from mid-foot (cm) | torso (°) | hip (N·m) | knee (N·m) |
|---|---|---|---|---|
| −6.0 | −2.9 | 30.8 | 339 | 348 |
| −3.9 (bar over mid-foot) | 0.0 | 34.6 | 377 | 310 |
| −2.0 | +2.5 | 38.2 | 410 | 277 |
| **0.0 (COM over mid-foot, the reel)** | +5.2 | 42.2 | **445** | **242** |
| +2.0 | +7.9 | 46.5 | 481 | 206 |

Modelled, not measured. The relation is close to linear over this range:
moving the CoP 1 cm toward the toes adds about 18 N·m at the hip and takes
about 18 N·m from the knee (17.6 between the two conventions), which is the
reviewer's figure.

**Proposed use:**

- **Reels:** keep one number on screen, and say the support point as an
  assumption («con el apoyo en el medio del pie»); the README of the reel
  carries the band between the two conventions (hip 377–445, knee
  242–310 N·m) and the slope. A reel that is *about* foot loading can show
  the band itself.
- **The app:** a «dónde cargas el pie» control (talón ↔ punta) that moves
  the CoP inside the base and redraws the moments. Its default and range are
  Q3.

## 6. API sketch

Types and signatures only, in `mecanica::equilibrio`, Spanish names as in
the rest of the crate. No trait: there is one implementor of everything
here, and `DESIGN.md` §7 rule 1 says that makes it a function. A closed
enum names the segments so a joint moment knows which masses are above it.

```rust
use crate::maquina_humana::Persona;
use crate::palanca::Punto;

/// What a point mass belongs to. Closed: a joint moment sums what is above.
pub enum Segmento { Pie, Tibia, Femur, Pelvis, Tronco, Cabeza, Brazos, Carga }

/// A point mass in the sagittal plane: kg and where it is.
pub struct Masa { pub kg: f64, pub punto: Punto, pub segmento: Segmento }

/// A load carried by the upper body: a bar, a dumbbell, a pair (total kg).
pub struct Carga { pub kg: f64, pub punto: Punto }

/// The joint points of one posture. `manos: None` = arms hang straight down.
pub struct Articulaciones {
    pub tobillo: Punto, pub rodilla: Punto, pub cadera: Punto,
    pub hombro: Punto, pub manos: Option<Punto>,
}

/// Heel and toe x on the floor. Invariant: talon < punta, both finite.
pub struct Base { talon: f64, punta: f64 }
impl Base {
    pub fn nueva(talon: f64, punta: f64) -> Result<Base, ErrorEquilibrio>;
    /// From a foot length and the Q1 convention for where the ankle sits.
    pub fn del_pie(tobillo_x: f64, largo_pie: f64) -> Result<Base, ErrorEquilibrio>;
    pub fn margen(&self, x: f64) -> Margen;
}

/// Signed distances to each edge; negative = outside, over that edge.
pub struct Margen { pub al_talon: f64, pub a_la_punta: f64 }

/// Body (Winter, segment by segment) plus loads, at one instant.
/// Invariant: every mass finite and ≥ 0, total > 0.
pub struct Sistema { masas: Vec<Masa> }
impl Sistema {
    pub fn nuevo(p: &Persona, a: &Articulaciones, cargas: &[Carga]) -> Result<Sistema, ErrorEquilibrio>;
    /// Any point masses: the oracle's cases, or a caller's own body model.
    pub fn de_masas(masas: Vec<Masa>) -> Result<Sistema, ErrorEquilibrio>;
    pub fn masas(&self) -> &[Masa];
    pub fn masa_total(&self) -> f64;
    pub fn centro(&self) -> Punto;
}

/// One instant with accelerations (m/s², one per mass, same order).
/// `None` = quasi-static.
pub struct Reaccion { pub cop_x: f64, pub fuerza_y: f64, pub fuerza_x: f64 }
pub fn reaccion(s: &Sistema, aceleraciones: Option<&[Punto]>) -> Result<Reaccion, ErrorEquilibrio>;

/// Moment the extensors of `j` must supply (N·m, both legs; positive =
/// asks extension, as in `cadera.rs`). Sums the masses above `j`.
pub enum Articulacion { Tobillo, Rodilla, Cadera }
pub fn momento(s: &Sistema, a: &Articulaciones, j: Articulacion,
               aceleraciones: Option<&[Punto]>) -> Result<f64, ErrorEquilibrio>;

/// A timed repetition: systems sampled every `dt` seconds (≥ 3 samples,
/// same masses in the same order in every sample).
pub struct Muestra { pub t: f64, pub reaccion: Reaccion, pub margen: Margen }
pub struct Salida { pub t: f64, pub borde: Borde, pub cuanto: f64 }
pub enum Borde { Talon, Punta }
pub struct Recorrido { pub muestras: Vec<Muestra>, pub salida: Option<Salida> }
pub fn recorrer(sistemas: &[Sistema], dt: f64, base: &Base) -> Result<Recorrido, ErrorEquilibrio>;

/// Solve mode: the parameter in `rango` whose static CoP falls on `meta_x`.
pub fn resolver(familia: impl Fn(f64) -> Result<Sistema, ErrorEquilibrio>,
                meta_x: f64, rango: (f64, f64)) -> Result<f64, ErrorEquilibrio>;

/// Every way a caller can hand in something the model cannot answer.
pub enum ErrorEquilibrio {
    NoFinito { campo: &'static str },
    MasaNegativa { kg: f64 },
    SinMasa,
    BaseInvertida { talon: f64, punta: f64 },
    AceleracionesDesparejas { masas: usize, aceleraciones: usize },
    PocasMuestras { n: usize },
    PasoInvalido { dt: f64 },
    MuestrasDesparejas { indice: usize },
    Despegue { indice: usize, fuerza_y: f64 },
    SinCruce { meta_x: f64, rango: (f64, f64) },
}
```

No `unwrap`, `expect`, `assert!` or silent clamp on any path a caller can
reach; each fallible function documents its errors, as `maquina_humana::codo`
does. The module adds no dependency: it is arithmetic on `f64` (the existing
`garust` dependency of `mecanica` stays where it is, for the limb solves).

## 7. Verification

Following `ENGINEERING.md` §8 (L1 `cargo test`, L1a clippy, L2 `checks/`),
and the `oraculos` rule: the expected side is a literal with the arithmetic
next to it, never a function of the engine.

**Unit tests (L1, in `equilibrio.rs`):** each public function used right and
rejected (every `ErrorEquilibrio` variant reached by one test); the
top-down and bottom-up joint moments equal through the floor reaction; the
segment-by-segment placement reproduces `cadera::Rumano`'s balance, and
`Sistema::de_masas` with the motor's HAT-lumped masses reproduces its fondo
(bar +5.2 cm, torso 42.2°, 445 / 242 N·m), both to 1e-9; solve mode
reproduces both bisections; a sampled quadratic path
(`x = ½ a t²`) gives `a` by central differences up to rounding.

**Oracle (`oraculos/`, literals only):**

| case | input | expected, by hand |
|---|---|---|
| one point mass | 10 kg at (0.3, 1.0) | COM x = 0.3; static CoP = 0.3 |
| symmetric load | any body, plus 10 kg at x_c − 0.2 and 10 kg at x_c + 0.2 | COM x unchanged (Σ m·dx = 10·(−0.2) + 10·0.2 = 0) |
| static = projection | every posture of a sweep, no accelerations | CoP x = COM x, to 1e-12 |
| horizontal acceleration | 1 kg at (0, 1.0), ẍ = 0.981 m/s² | CoP = 0 − 1.0 · 0.981 / 9.81 = **−0.1 m**; F_x = 0.981 N |
| vertical acceleration, one mass | 1 kg at (0.2, 1.0), ÿ = 9.81 | CoP = 0.2 (vertical alone does not move one mass's CoP); F_y = 19.62 N |
| vertical acceleration, two masses | 1 kg at x = 0 with ÿ = 9.81; 1 kg at x = 0.3, still | CoP = (0 · 19.62 + 0.3 · 9.81) / 29.43 = **0.1 m** |
| free fall | 1 kg, ÿ = −9.81 | `Despegue` (F_y = 0) |
| the squat, by hand | the motor's fondo | the arithmetic already written in `los_momentos_contra_aritmetica_de_mano` (0.3388 m, 0.2120 m, 0.0899 m, …) → 445 / 242 N·m |

**Independent check (L2, `checks/equilibrio.py`, added to `checks/run.py`):**
the §5 band rebuilt in Python from the geometry, without the crate: the two
conventions (377 / 310 and 445 / 242 N·m), the 3.9 cm, and the slope.

## 8. Consumers

1. **fbf's motor in rotorf-sico,** by path, as it already uses
   `mecanica` (`fbf/motor/Cargo.toml`: `mecanica = { path = "../../../physics-lab/mecanica" }`).
   `prensa_sentadilla::centro_de_masa` and `postura` become calls into the
   checker; the published numbers must not move (a test pins 445 / 242 and
   the 5.2 cm). That is a separate change in rotorf-sico, after this one.
2. **Later, fitAI's app** («dónde cargas el pie»). Where the shared physics
   model lives for fitAI is **an open owner decision**, not this proposal's.
   What exists: `fitai-core` has its own `biomech` module (`anthro`,
   `segments`, `squat`, and `kernel`, the only module that imports garust,
   per its ADR 0001), and it pins garust by git revision; `mecanica` depends
   on garust by a relative path, so it cannot be a git dependency of fitAI
   as it stands. The options:
   - **(a)** fitAI depends on `mecanica` (by git revision). Needs `mecanica`
     to stop depending on garust by path first. One implementation; but
     fitAI then takes physics-lab's teaching model, which SPEC-0045 §2.2
     keeps out of the product.
   - **(b)** the anatomy-free part (point masses → COM, CoP, moment about a
     point) goes into garust (`garust-physics`), which both already depend
     on; the Winter placement stays in each repo. Fits "garust has no idea a
     gym exists". Two placements of the body remain.
   - **(c)** fitAI implements its own in `fitai_core::biomech`, and a shared
     fixture pins both to the same numbers (the pattern of P6 in
     `sargentai-r0045-medidas.md`). Two implementations, kept honest by
     the fixture.
   - **(d)** a new small crate with only the checker, no dependencies,
     consumed by both by git revision.

## 9. Open questions for the owner

- **Q1. Where the ankle sits on the foot.** Three conventions today (§2),
  none cited. *Recommendation:* one constant in `maquina_humana`, with a
  citation found before it is used (Winter's tables give foot length 0.152 H
  but, as far as this review found, not the ankle's position along it), and
  the measured foot length overriding the table when the person gave it.
  Until then, the checker takes the heel and toe as inputs and every caller
  says which convention it used.
- **Q2. One body model.** Segment by segment (`cadera.rs`) or Winter's HAT
  lump (the fbf motor)? *Recommendation:* segment by segment in the checker,
  because the arms must follow the hands for dumbbells; a test shows how far
  it is from the HAT lump in the squat, and the motor switches only if its
  numbers hold.
- **Q3. The app control's default and range.** *Recommendation:* default at
  mid-foot (the reel's 445 / 242), range the whole base, with the two named
  conventions marked on the control. No "functional" inner limit of the
  foot until there is a source for one.
- **Q4. Segment rotational inertia.** The dynamic CoP leaves out
  `Σ Iᵢ θ̈ᵢ`. *Recommendation:* leave it out of the first slice and say so;
  add it (Winter's radii of gyration) only if a timed rep shows the
  point-mass CoP and a measured one disagree.
- **Q5. Timed paths for reels.** The reels' rep paths are drawings.
  *Recommendation:* reels use the static checker only, unless a reel is
  about acceleration, and then its tempo goes on screen or in the caption as
  an assumption.
- **Q6. Where fitAI's copy lives** (§8, options a–d). *Recommendation:* none
  in this proposal; it is the owner's call, and it can wait until the
  checker has been used in the reels. Nothing in the first slice depends on
  the answer: the module is plain `f64` arithmetic and moves cleanly to any
  of the four.
- **Q7. Scope of the first slice.** *Recommendation:* static COM, margins,
  joint moments, solve mode and the §5 band first (what the squat question
  needs); the timed repetition (`recorrer`) second, each with its tests and
  oracle cases.

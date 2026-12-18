//! Curvas de animacao: dizem como um valor vai de 0 a 1 no tempo. Sem motor grafico, para o runtime
//! (tween, linha do tempo, camera, luz) e para a previa do editor usarem a mesma conta.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

/// How the value moves from start to end. `in` speeds up, `out` slows down, `in_out` does both.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    /// Constant speed
    Linear,
    /// Smooth at the start and end (default)
    #[default]
    Smooth,
    /// Starts slow and speeds up
    In,
    /// Starts fast and slows down
    Out,
    /// Speeds up and slows down, stronger than smooth
    InOut,
    /// Like in, stronger
    CubicIn,
    /// Like out, stronger
    CubicOut,
    /// Like in_out, stronger
    CubicInOut,
    /// Pulls back a little before going
    BackIn,
    /// Goes a little past the end and comes back
    Back,
    /// Pulls back before and goes past the end
    BackInOut,
    /// Spring at the start
    ElasticIn,
    /// Spring at the end: overshoots and wobbles until it stops
    Elastic,
    /// Bounces at the start
    BounceIn,
    /// Bounces at the end, like a ball on the floor
    Bounce,
}

impl Curve {
    pub const ALL: [Curve; 15] = [Curve::Linear, Curve::Smooth, Curve::In, Curve::Out, Curve::InOut, Curve::CubicIn, Curve::CubicOut, Curve::CubicInOut,
        Curve::BackIn, Curve::Back, Curve::BackInOut, Curve::ElasticIn, Curve::Elastic, Curve::BounceIn, Curve::Bounce];

    /// Nome usado na cena e nos scripts.
    pub fn name(self) -> &'static str {
        match self {
            Curve::Linear => "linear", Curve::Smooth => "smooth", Curve::In => "in", Curve::Out => "out", Curve::InOut => "in_out",
            Curve::CubicIn => "cubic_in", Curve::CubicOut => "cubic_out", Curve::CubicInOut => "cubic_in_out",
            Curve::BackIn => "back_in", Curve::Back => "back", Curve::BackInOut => "back_in_out",
            Curve::ElasticIn => "elastic_in", Curve::Elastic => "elastic", Curve::BounceIn => "bounce_in", Curve::Bounce => "bounce",
        }
    }
    pub fn parse(name: &str) -> Option<Curve> { Self::ALL.into_iter().find(|c| c.name() == name) }
    /// "linear, smooth, in, ..." para mensagens de erro e manual.
    pub fn names() -> String { Self::ALL.map(Curve::name).join(", ") }

    /// Progresso da curva em `k` (0 a 1). Fora de 0 a 1 o tempo e limitado; o resultado pode passar de 1
    /// (back, elastic) ou ficar abaixo de 0 (back_in), por isso quem usa nao deve limitar o valor.
    pub fn at(self, k: f32) -> f32 {
        let k = if k.is_nan() { 0.0 } else { k.clamp(0.0, 1.0) };
        let mirror = |f: fn(f32) -> f32| if k < 0.5 { (1.0 - f(1.0 - 2.0 * k)) / 2.0 } else { (1.0 + f(2.0 * k - 1.0)) / 2.0 };
        match self {
            Curve::Linear => k,
            Curve::Smooth => k * k * (3.0 - 2.0 * k),
            Curve::In => k * k,
            Curve::Out => out_quad(k),
            Curve::InOut => mirror(out_quad),
            Curve::CubicIn => k * k * k,
            Curve::CubicOut => out_cubic(k),
            Curve::CubicInOut => mirror(out_cubic),
            Curve::BackIn => 1.0 - out_back(1.0 - k),
            Curve::Back => out_back(k),
            Curve::BackInOut => mirror(out_back),
            Curve::ElasticIn => 1.0 - out_elastic(1.0 - k),
            Curve::Elastic => out_elastic(k),
            Curve::BounceIn => 1.0 - out_bounce(1.0 - k),
            Curve::Bounce => out_bounce(k),
        }
    }
}

fn out_quad(k: f32) -> f32 { k * (2.0 - k) }
fn out_cubic(k: f32) -> f32 { let x = 1.0 - k; 1.0 - x * x * x }
/// Passa ~10% do fim e volta.
fn out_back(k: f32) -> f32 { let x = k - 1.0; 1.0 + x * x * (2.70158 * x + 1.70158) }
fn out_elastic(k: f32) -> f32 {
    if k <= 0.0 || k >= 1.0 { return k; }
    2f32.powf(-10.0 * k) * ((10.0 * k - 0.75) * TAU / 3.0).sin() + 1.0
}
fn out_bounce(k: f32) -> f32 {
    let hop = |c: f32, base: f32| { let x = k - c / 2.75; 7.5625 * x * x + base };
    match k * 2.75 { x if x < 1.0 => hop(0.0, 0.0), x if x < 2.0 => hop(1.5, 0.75), x if x < 2.5 => hop(2.25, 0.9375), _ => hop(2.625, 0.984375) }
}

/// Mistura de `a` ate `b` com `k` vindo de uma curva (pode passar de 1).
pub fn mix(a: f32, b: f32, k: f32) -> f32 { a + (b - a) * k }
/// O mesmo para listas de numeros do mesmo tamanho (vetor, cor).
pub fn mix_n<const N: usize>(a: [f32; N], b: [f32; N], k: f32) -> [f32; N] { std::array::from_fn(|i| mix(a[i], b[i], k)) }
/// Onda de 0 a 1 e de volta, para pulsar e piscar sem guardar estado: `pulse(tempo * ritmo)`.
pub fn pulse(t: f32) -> f32 { 0.5 - 0.5 * (t * TAU).cos() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_curve_starts_at_zero_and_ends_at_one() {
        for c in Curve::ALL {
            assert!(c.at(0.0).abs() < 1e-4 && (c.at(1.0) - 1.0).abs() < 1e-3, "{}: {} {}", c.name(), c.at(0.0), c.at(1.0));
            // Sem saltos no caminho.
            for i in 0..1000 { let k = i as f32 / 1000.0; assert!((c.at(k + 0.001) - c.at(k)).abs() < 0.03, "{} em {k}", c.name()); }
        }
    }
    #[test]
    fn names_round_trip_and_match_the_scene_format() {
        for c in Curve::ALL {
            assert_eq!(Curve::parse(c.name()), Some(c));
            assert_eq!(serde_json::to_value(c).unwrap(), serde_json::json!(c.name()));
        }
        assert_eq!(Curve::parse("lenta"), None);
        // Os nomes que move_to ja aceitava continuam valendo.
        for n in ["linear", "smooth", "in", "out", "back", "bounce", "elastic"] { assert!(Curve::parse(n).is_some(), "{n}"); }
        assert_eq!(Curve::default(), Curve::Smooth);
    }
    #[test]
    fn simple_curves_never_go_back_nor_pass_the_end() {
        for c in [Curve::Linear, Curve::Smooth, Curve::In, Curve::Out, Curve::InOut, Curve::CubicIn, Curve::CubicOut, Curve::CubicInOut, Curve::Bounce, Curve::BounceIn] {
            let mut last = 0.0;
            for i in 0..=100 {
                let v = c.at(i as f32 / 100.0);
                assert!((-1e-4..=1.0 + 1e-4).contains(&v), "{} sai de 0..1: {v}", c.name());
                if !matches!(c, Curve::Bounce | Curve::BounceIn) { assert!(v >= last - 1e-5, "{} volta em {i}", c.name()); }
                last = v;
            }
        }
    }
    #[test]
    fn in_and_out_mirror_each_other() {
        for (i, o) in [(Curve::In, Curve::Out), (Curve::CubicIn, Curve::CubicOut), (Curve::BackIn, Curve::Back), (Curve::ElasticIn, Curve::Elastic), (Curve::BounceIn, Curve::Bounce)] {
            for n in 0..=20 { let k = n as f32 / 20.0; assert!((i.at(k) - (1.0 - o.at(1.0 - k))).abs() < 1e-5, "{} x {} em {k}", i.name(), o.name()); }
        }
        for c in [Curve::Smooth, Curve::InOut, Curve::CubicInOut, Curve::BackInOut] { assert!((c.at(0.5) - 0.5).abs() < 1e-5, "{}", c.name()); }
    }
    #[test]
    fn back_and_elastic_pass_the_end_bounce_does_not() {
        let max = |c: Curve| (0..=200).map(|i| c.at(i as f32 / 200.0)).fold(f32::MIN, f32::max);
        assert!(max(Curve::Back) > 1.05 && max(Curve::Elastic) > 1.1, "{} {}", max(Curve::Back), max(Curve::Elastic));
        assert!(max(Curve::Bounce) <= 1.0 + 1e-5);
        assert!((0..=200).map(|i| Curve::BackIn.at(i as f32 / 200.0)).fold(f32::MAX, f32::min) < -0.05, "back_in recua");
        // Fora de 0..1 o tempo e limitado.
        assert_eq!(Curve::Elastic.at(3.0), 1.0);
        assert_eq!(Curve::Linear.at(-1.0), 0.0);
        assert_eq!(Curve::Linear.at(f32::NAN), 0.0);
    }
    #[test]
    fn mix_and_pulse() {
        assert_eq!(mix(2.0, 4.0, 0.5), 3.0);
        assert_eq!(mix_n([0.0, 10.0], [10.0, 0.0], 0.25), [2.5, 7.5]);
        assert!(pulse(0.0).abs() < 1e-5 && (pulse(0.5) - 1.0).abs() < 1e-5 && pulse(1.0).abs() < 1e-5);
    }
}

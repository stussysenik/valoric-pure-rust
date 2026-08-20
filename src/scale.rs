//! The closed design-token algebra.
//!
//! Faithful port of `kernel/scale/Scale.hx`. A `Style` is one property of the
//! algebra as data: every field is `Option`, all-`None` is the default, and a
//! write returns a new record (never a mutated one). The only style derivations
//! in the kernel live here — `tighter`/`looser`/`smaller`/`larger`/`soften` —
//! each pure, total, saturating at ladder ends.
//!
//! The numeric token tables (`SPACE_PX`, `STEP_SIZE`, …) are reachable only
//! through refusal rendering; no public declaration exposes a number. Emission
//! writes `var()` refs only.

use crate::ir::SpaceRank;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Tone families. Members are exactly the keys their ramp defines in
// ds/tokens.json — a tone the design system lacks does not compile and needs
// no gate or runtime check.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorRole {
    CrSurfaceDesk,
    CrTextPrimary,
    CrGrammar,
    CrGrammarSoft,
    CrGolem,
    CrGolemSoft,
    CrAlive,
    CrAliveSoft,
    CrRefusal,
    CrRefusalSoft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InkTone {
    Ik30,
    Ik50,
    Ik70,
    Ik100,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaperTone {
    Pa0,
    Pa10,
    Pa20,
    Pa30,
    Pa40,
    Pa50,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlueTone {
    Bl10,
    Bl20,
    Bl40,
    Bl60,
    Bl70,
    Bl80,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmberTone {
    Am10,
    Am20,
    Am40,
    Am60,
    Am70,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GreenTone {
    Gr10,
    Gr20,
    Gr60,
    Gr70,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RedTone {
    Rd10,
    Rd40,
    Rd60,
    Rd70,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Paint {
    PRole(ColorRole),
    PInk(InkTone),
    PPaper(PaperTone),
    PBlue(BlueTone),
    PAmber(AmberTone),
    PGreen(GreenTone),
    PRed(RedTone),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeStep {
    TsM2,
    TsM1,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
    Ts6,
    Ts7,
    TsMonoM2,
    TsMonoM1,
    TsMono0,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Radius {
    RaS,
    RaM,
    RaL,
    RaFull,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Motion {
    MoFast,
    MoBase,
    MoSlow,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stroke {
    SkHair,
    SkThin,
    SkThick,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Border {
    pub w: Stroke,
    pub p: Paint,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Elev {
    ElSoft,
    ElMid,
    ElDeep,
    ElHard,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Measure {
    MeNarrow,
    MeText,
    MeWide,
    MeFull,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Align {
    AlStart,
    AlCenter,
    AlEnd,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Family {
    FaSans,
    FaSerif,
    FaMono,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weight {
    WtLight,
    WtBook,
    WtMed,
    WtBold,
    WtBlack,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Track {
    TkTight,
    TkFlat,
    TkWide,
}

// ---------------------------------------------------------------------------
// Style — one property of the algebra as data. All-`None` is the default.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Style {
    pub align: Option<Align>,
    pub bg: Option<Paint>,
    pub border: Option<Border>,
    pub family: Option<Family>,
    pub fg: Option<Paint>,
    pub measure: Option<Measure>,
    pub motion: Option<Motion>,
    pub pad: Option<SpaceRank>,
    pub radius: Option<Radius>,
    pub shadow: Option<Elev>,
    pub step: Option<TypeStep>,
    pub track: Option<Track>,
    pub weight: Option<Weight>,
}

// ---------------------------------------------------------------------------
// Ladder membership
// ---------------------------------------------------------------------------

impl ColorRole {
    pub const ALL: [ColorRole; 10] = [
        ColorRole::CrSurfaceDesk,
        ColorRole::CrTextPrimary,
        ColorRole::CrGrammar,
        ColorRole::CrGrammarSoft,
        ColorRole::CrGolem,
        ColorRole::CrGolemSoft,
        ColorRole::CrAlive,
        ColorRole::CrAliveSoft,
        ColorRole::CrRefusal,
        ColorRole::CrRefusalSoft,
    ];
}
impl TypeStep {
    pub const ALL: [TypeStep; 13] = [
        TypeStep::TsM2,
        TypeStep::TsM1,
        TypeStep::Ts0,
        TypeStep::Ts1,
        TypeStep::Ts2,
        TypeStep::Ts3,
        TypeStep::Ts4,
        TypeStep::Ts5,
        TypeStep::Ts6,
        TypeStep::Ts7,
        TypeStep::TsMonoM2,
        TypeStep::TsMonoM1,
        TypeStep::TsMono0,
    ];
    /// The chrome register: what ui/ may set. Ts5..Ts7 are editorial.
    pub const CHROME: [TypeStep; 8] = [
        TypeStep::TsM2,
        TypeStep::TsM1,
        TypeStep::Ts0,
        TypeStep::Ts1,
        TypeStep::Ts2,
        TypeStep::TsMonoM2,
        TypeStep::TsMonoM1,
        TypeStep::TsMono0,
    ];
}
impl Radius {
    pub const ALL: [Radius; 4] = [Radius::RaS, Radius::RaM, Radius::RaL, Radius::RaFull];
}
impl Motion {
    pub const ALL: [Motion; 3] = [Motion::MoFast, Motion::MoBase, Motion::MoSlow];
}
impl Stroke {
    pub const ALL: [Stroke; 3] = [Stroke::SkHair, Stroke::SkThin, Stroke::SkThick];
}
impl Elev {
    pub const ALL: [Elev; 4] = [Elev::ElSoft, Elev::ElMid, Elev::ElDeep, Elev::ElHard];
}
impl Measure {
    pub const ALL: [Measure; 4] = [Measure::MeNarrow, Measure::MeText, Measure::MeWide, Measure::MeFull];
}
impl Align {
    pub const ALL: [Align; 3] = [Align::AlStart, Align::AlCenter, Align::AlEnd];
}
impl Family {
    pub const ALL: [Family; 3] = [Family::FaSans, Family::FaSerif, Family::FaMono];
}
impl Weight {
    pub const ALL: [Weight; 5] = [
        Weight::WtLight,
        Weight::WtBook,
        Weight::WtMed,
        Weight::WtBold,
        Weight::WtBlack,
    ];
}
impl Track {
    pub const ALL: [Track; 3] = [Track::TkTight, Track::TkFlat, Track::TkWide];
}

/// Every constructible paint, in wire order: roles first, then each ramp
/// ascending. One list feeds emission, reading, refusal text and the gates.
/// Built at call time (const array concat is not yet stable); the set is
/// small and this is never on a hot path.
pub fn all_paints() -> Vec<Paint> {
    use ColorRole::*;
    use InkTone::*;
    use PaperTone::*;
    use BlueTone::*;
    use AmberTone::*;
    use GreenTone::*;
    use RedTone::*;
    use Paint::*;
    let mut v = Vec::with_capacity(38);
    v.extend([PRole(CrSurfaceDesk), PRole(CrTextPrimary), PRole(CrGrammar), PRole(CrGrammarSoft),
              PRole(CrGolem), PRole(CrGolemSoft), PRole(CrAlive), PRole(CrAliveSoft),
              PRole(CrRefusal), PRole(CrRefusalSoft)]);
    v.extend([PInk(Ik30), PInk(Ik50), PInk(Ik70), PInk(Ik100)]);
    v.extend([PPaper(Pa0), PPaper(Pa10), PPaper(Pa20), PPaper(Pa30), PPaper(Pa40), PPaper(Pa50)]);
    v.extend([PBlue(Bl10), PBlue(Bl20), PBlue(Bl40), PBlue(Bl60), PBlue(Bl70), PBlue(Bl80)]);
    v.extend([PAmber(Am10), PAmber(Am20), PAmber(Am40), PAmber(Am60), PAmber(Am70)]);
    v.extend([PGreen(Gr10), PGreen(Gr20), PGreen(Gr60), PGreen(Gr70)]);
    v.extend([PRed(Rd10), PRed(Rd40), PRed(Rd60), PRed(Rd70)]);
    v
}

// ---------------------------------------------------------------------------
// Composition closure — the ONLY style derivations in the kernel. Pure, total,
// saturating at ladder ends.
// ---------------------------------------------------------------------------

pub fn tighter(r: SpaceRank) -> SpaceRank {
    use SpaceRank::*;
    match r {
        Micro => Micro,
        Inline => Micro,
        Within => Inline,
        GroupPad => Within,
        Between => GroupPad,
        Sections => Between,
        Page => Sections,
    }
}

pub fn looser(r: SpaceRank) -> SpaceRank {
    use SpaceRank::*;
    match r {
        Micro => Inline,
        Inline => Within,
        Within => GroupPad,
        GroupPad => Between,
        Between => Sections,
        Sections => Page,
        Page => Page,
    }
}

pub fn smaller(s: TypeStep) -> TypeStep {
    use TypeStep::*;
    match s {
        TsM2 => TsM2,
        TsM1 => TsM2,
        Ts0 => TsM1,
        Ts1 => Ts0,
        Ts2 => Ts1,
        Ts3 => Ts2,
        Ts4 => Ts3,
        Ts5 => Ts4,
        Ts6 => Ts5,
        Ts7 => Ts6,
        TsMonoM2 => TsMonoM2,
        TsMonoM1 => TsMonoM2,
        TsMono0 => TsMonoM1,
    }
}

pub fn larger(s: TypeStep) -> TypeStep {
    use TypeStep::*;
    match s {
        TsM2 => TsM1,
        TsM1 => Ts0,
        Ts0 => Ts1,
        Ts1 => Ts2,
        Ts2 => Ts3,
        Ts3 => Ts4,
        Ts4 => Ts5,
        Ts5 => Ts6,
        Ts6 => Ts7,
        Ts7 => Ts7,
        TsMonoM2 => TsMonoM1,
        TsMonoM1 => TsMono0,
        TsMono0 => TsMono0,
    }
}

pub fn soften(c: ColorRole) -> ColorRole {
    use ColorRole::*;
    match c {
        CrGrammar => CrGrammarSoft,
        CrGolem => CrGolemSoft,
        CrAlive => CrAliveSoft,
        CrRefusal => CrRefusalSoft,
        other => other,
    }
}

// ---------------------------------------------------------------------------
// Names / readers
// ---------------------------------------------------------------------------

pub fn role_name(c: ColorRole) -> &'static str {
    use ColorRole::*;
    match c {
        CrSurfaceDesk => "surface-desk",
        CrTextPrimary => "text-primary",
        CrGrammar => "grammar",
        CrGrammarSoft => "grammar-soft",
        CrGolem => "golem",
        CrGolemSoft => "golem-soft",
        CrAlive => "alive",
        CrAliveSoft => "alive-soft",
        CrRefusal => "refusal",
        CrRefusalSoft => "refusal-soft",
    }
}

pub fn step_name(s: TypeStep) -> &'static str {
    use TypeStep::*;
    match s {
        TsM2 => "_2",
        TsM1 => "_1",
        Ts0 => "0",
        Ts1 => "1",
        Ts2 => "2",
        Ts3 => "3",
        Ts4 => "4",
        Ts5 => "5",
        Ts6 => "6",
        Ts7 => "7",
        TsMonoM2 => "mono_2",
        TsMonoM1 => "mono_1",
        TsMono0 => "mono0",
    }
}

pub fn radius_name(r: Radius) -> &'static str {
    match r {
        Radius::RaS => "s",
        Radius::RaM => "m",
        Radius::RaL => "l",
        Radius::RaFull => "full",
    }
}

pub fn motion_name(m: Motion) -> &'static str {
    match m {
        Motion::MoFast => "fast",
        Motion::MoBase => "base",
        Motion::MoSlow => "slow",
    }
}

pub fn stroke_name(s: Stroke) -> &'static str {
    match s {
        Stroke::SkHair => "hair",
        Stroke::SkThin => "thin",
        Stroke::SkThick => "thick",
    }
}

pub fn elev_name(e: Elev) -> &'static str {
    match e {
        Elev::ElSoft => "1",
        Elev::ElMid => "2",
        Elev::ElDeep => "3",
        Elev::ElHard => "hard",
    }
}

pub fn measure_name(m: Measure) -> &'static str {
    match m {
        Measure::MeNarrow => "narrow",
        Measure::MeText => "text",
        Measure::MeWide => "wide",
        Measure::MeFull => "full",
    }
}

pub fn align_name(a: Align) -> &'static str {
    match a {
        Align::AlStart => "start",
        Align::AlCenter => "center",
        Align::AlEnd => "end",
    }
}

pub fn family_name(f: Family) -> &'static str {
    match f {
        Family::FaSans => "sans",
        Family::FaSerif => "serif",
        Family::FaMono => "mono",
    }
}

pub fn weight_name(w: Weight) -> &'static str {
    match w {
        Weight::WtLight => "light",
        Weight::WtBook => "book",
        Weight::WtMed => "med",
        Weight::WtBold => "bold",
        Weight::WtBlack => "black",
    }
}

pub fn track_name(t: Track) -> &'static str {
    match t {
        Track::TkTight => "tight",
        Track::TkFlat => "flat",
        Track::TkWide => "wide",
    }
}

pub fn read_role(s: &str) -> Option<ColorRole> {
    ColorRole::ALL.iter().find(|r| role_name(**r) == s).copied()
}
pub fn read_step(s: &str) -> Option<TypeStep> {
    TypeStep::ALL.iter().find(|t| step_name(**t) == s).copied()
}
pub fn read_radius(s: &str) -> Option<Radius> {
    Radius::ALL.iter().find(|r| radius_name(**r) == s).copied()
}
pub fn read_motion(s: &str) -> Option<Motion> {
    Motion::ALL.iter().find(|m| motion_name(**m) == s).copied()
}
pub fn read_stroke(s: &str) -> Option<Stroke> {
    Stroke::ALL.iter().find(|k| stroke_name(**k) == s).copied()
}
pub fn read_elev(s: &str) -> Option<Elev> {
    Elev::ALL.iter().find(|e| elev_name(**e) == s).copied()
}
pub fn read_measure(s: &str) -> Option<Measure> {
    Measure::ALL.iter().find(|m| measure_name(**m) == s).copied()
}
pub fn read_align(s: &str) -> Option<Align> {
    Align::ALL.iter().find(|a| align_name(**a) == s).copied()
}
pub fn read_family(s: &str) -> Option<Family> {
    Family::ALL.iter().find(|f| family_name(**f) == s).copied()
}
pub fn read_weight(s: &str) -> Option<Weight> {
    Weight::ALL.iter().find(|w| weight_name(**w) == s).copied()
}
pub fn read_track(s: &str) -> Option<Track> {
    Track::ALL.iter().find(|t| track_name(**t) == s).copied()
}

/// A tone's key is the digits in its constructor — one spelling, no table to
/// drift. Enum names ARE the lexicon, so this stays a grep away.
fn tone_key(t: InkTone) -> &'static str {
    match t {
        InkTone::Ik30 => "30",
        InkTone::Ik50 => "50",
        InkTone::Ik70 => "70",
        InkTone::Ik100 => "100",
    }
}
fn tone_key_t(t: PaperTone) -> &'static str {
    match t {
        PaperTone::Pa0 => "0",
        PaperTone::Pa10 => "10",
        PaperTone::Pa20 => "20",
        PaperTone::Pa30 => "30",
        PaperTone::Pa40 => "40",
        PaperTone::Pa50 => "50",
    }
}
fn tone_key_b(t: BlueTone) -> &'static str {
    match t {
        BlueTone::Bl10 => "10",
        BlueTone::Bl20 => "20",
        BlueTone::Bl40 => "40",
        BlueTone::Bl60 => "60",
        BlueTone::Bl70 => "70",
        BlueTone::Bl80 => "80",
    }
}
fn tone_key_a(t: AmberTone) -> &'static str {
    match t {
        AmberTone::Am10 => "10",
        AmberTone::Am20 => "20",
        AmberTone::Am40 => "40",
        AmberTone::Am60 => "60",
        AmberTone::Am70 => "70",
    }
}
fn tone_key_g(t: GreenTone) -> &'static str {
    match t {
        GreenTone::Gr10 => "10",
        GreenTone::Gr20 => "20",
        GreenTone::Gr60 => "60",
        GreenTone::Gr70 => "70",
    }
}
fn tone_key_r(t: RedTone) -> &'static str {
    match t {
        RedTone::Rd10 => "10",
        RedTone::Rd40 => "40",
        RedTone::Rd60 => "60",
        RedTone::Rd70 => "70",
    }
}

/// The custom property a paint references (no leading dashes). A role reads the
/// semantic layer; a tone reads its ramp key directly.
pub fn paint_var(p: &Paint) -> String {
    match p {
        Paint::PRole(c) => format!("semantic-{}", role_name(*c)),
        Paint::PInk(t) => format!("ink-{}", tone_key(*t)),
        Paint::PPaper(t) => format!("paper-{}", tone_key_t(*t)),
        Paint::PBlue(t) => format!("blue-{}", tone_key_b(*t)),
        Paint::PAmber(t) => format!("amber-{}", tone_key_a(*t)),
        Paint::PGreen(t) => format!("green-{}", tone_key_g(*t)),
        Paint::PRed(t) => format!("red-{}", tone_key_r(*t)),
    }
}

/// The wire word: a role keeps its spelling, a tone is its ramp key. The two
/// sets do not collide, so one word names one paint.
pub fn paint_name(p: &Paint) -> String {
    match p {
        Paint::PRole(c) => role_name(*c).to_string(),
        Paint::PInk(t) => format!("ink-{}", tone_key(*t)),
        Paint::PPaper(t) => format!("paper-{}", tone_key_t(*t)),
        Paint::PBlue(t) => format!("blue-{}", tone_key_b(*t)),
        Paint::PAmber(t) => format!("amber-{}", tone_key_a(*t)),
        Paint::PGreen(t) => format!("green-{}", tone_key_g(*t)),
        Paint::PRed(t) => format!("red-{}", tone_key_r(*t)),
    }
}

pub fn read_paint(s: &str) -> Option<Paint> {
    for p in all_paints() {
        if paint_name(&p) == s {
            return Some(p);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Style value semantics — writes return new records, never a mutated one.
// ---------------------------------------------------------------------------

fn rule_ink(s: Style) -> Paint {
    match s.border {
        Some(b) => b.p,
        None => Paint::PInk(InkTone::Ik30),
    }
}

fn rule_width(s: Style) -> Stroke {
    match s.border {
        Some(b) => b.w,
        None => Stroke::SkHair,
    }
}

/// Apply a mutation to a copy of `s`, returning the new Style.
fn with<F: FnOnce(&mut Style)>(s: &Style, f: F) -> Style {
    let mut n = *s;
    f(&mut n);
    n
}

/// Set a property by wire name; returns `None` on an unknown word (the
/// refusal is the reader's).
pub fn set(s: &Style, prop: &str, value: &str) -> Option<Style> {
    match prop {
        "Fill" => {
            let bg = if value == NONE { None } else { read_paint(value) };
            // Refuse an invalid color (Haxe: `p == null ? null : ...`), don't silently clear.
            if value != NONE && bg.is_none() {
                None
            } else {
                Some(with(s, |b| { b.bg = bg; }))
            }
        }
        "Ink" => {
            let fg = if value == NONE { None } else { read_paint(value) };
            if value != NONE && fg.is_none() {
                None
            } else {
                Some(with(s, |b| { b.fg = fg; }))
            }
        }
        "Rule" => Some(with(s, |b| {
            if value == NONE {
                b.border = None;
            } else if let Some(k) = read_stroke(value) {
                b.border = Some(Border { w: k, p: rule_ink(*b) });
            }
        })),
        "Tint" => Some(with(s, |b| {
            if value == NONE {
                b.border = None;
            } else if let Some(p) = read_paint(value) {
                b.border = Some(Border { w: rule_width(*b), p });
            }
        })),
        "Shadow" => Some(with(s, |b| {
            b.shadow = if value == NONE { None } else { read_elev(value) };
        })),
        "Measure" => Some(with(s, |b| {
            b.measure = if value == NONE { None } else { read_measure(value) };
        })),
        "Align" => Some(with(s, |b| {
            b.align = if value == NONE { None } else { read_align(value) };
        })),
        "Size" => Some(with(s, |b| {
            b.step = if value == NONE { None } else { read_step(value) };
        })),
        "Family" => Some(with(s, |b| {
            b.family = if value == NONE { None } else { read_family(value) };
        })),
        "Weight" => Some(with(s, |b| {
            b.weight = if value == NONE { None } else { read_weight(value) };
        })),
        "Track" => Some(with(s, |b| {
            b.track = if value == NONE { None } else { read_track(value) };
        })),
        "Pad" => Some(with(s, |b| {
            b.pad = if value == NONE { None } else { crate::ir::read_rank(value) };
        })),
        "Radius" => Some(with(s, |b| {
            b.radius = if value == NONE { None } else { read_radius(value) };
        })),
        "Motion" => Some(with(s, |b| {
            b.motion = if value == NONE { None } else { read_motion(value) };
        })),
        _ => None,
    }
}

/// The wire word for a style property's current value, or `NONE` if unset.
pub fn get(s: &Style, prop: &str) -> String {
    match prop {
        "Fill" => s.bg.map_or(NONE.to_string(), |p| paint_name(&p)),
        "Ink" => s.fg.map_or(NONE.to_string(), |p| paint_name(&p)),
        "Rule" => s.border.map_or(NONE.to_string(), |b| stroke_name(b.w).to_string()),
        "Tint" => s.border.map_or(NONE.to_string(), |b| paint_name(&b.p)),
        "Shadow" => s.shadow.map_or(NONE.to_string(), |e| elev_name(e).to_string()),
        "Measure" => s.measure.map_or(NONE.to_string(), |m| measure_name(m).to_string()),
        "Align" => s.align.map_or(NONE.to_string(), |a| align_name(a).to_string()),
        "Size" => s.step.map_or(NONE.to_string(), |t| step_name(t).to_string()),
        "Family" => s.family.map_or(NONE.to_string(), |f| family_name(f).to_string()),
        "Weight" => s.weight.map_or(NONE.to_string(), |w| weight_name(w).to_string()),
        "Track" => s.track.map_or(NONE.to_string(), |t| track_name(t).to_string()),
        "Pad" => s.pad.map_or(NONE.to_string(), |r| crate::ir::rank_name(r).to_string()),
        "Radius" => s.radius.map_or(NONE.to_string(), |r| radius_name(r).to_string()),
        "Motion" => s.motion.map_or(NONE.to_string(), |m| motion_name(m).to_string()),
        _ => NONE.to_string(),
    }
}

/// The style vocabulary as data — the property table. Every property appears
/// once, carrying its closed member list. Emission, the inspector, and the edit
/// path are three renderings of this one table.
pub const NONE: &str = "—";

pub const PROP_NAMES: [&str; 13] = [
    "Fill", "Ink", "Rule", "Tint", "Shadow", "Measure", "Align",
    "Size", "Family", "Weight", "Track", "Pad", "Radius",
];

pub fn prop_opts(prop: &str) -> &'static [&'static str] {
    match prop {
        "Fill" | "Ink" | "Tint" => &[
            NONE, "surface-desk", "text-primary", "grammar", "grammar-soft",
            "golem", "golem-soft", "alive", "alive-soft", "refusal", "refusal-soft",
            "ink-30", "ink-50", "ink-70", "ink-100",
            "paper-0", "paper-10", "paper-20", "paper-30", "paper-40", "paper-50",
            "blue-10", "blue-20", "blue-40", "blue-60", "blue-70", "blue-80",
            "amber-10", "amber-20", "amber-40", "amber-60", "amber-70",
            "green-10", "green-20", "green-60", "green-70",
            "red-10", "red-40", "red-60", "red-70",
        ],
        "Rule" => &[NONE, "hair", "thin", "thick"],
        "Shadow" => &[NONE, "1", "2", "3", "hard"],
        "Measure" => &[NONE, "narrow", "text", "wide", "full"],
        "Align" => &[NONE, "start", "center", "end"],
        "Size" => &[
            NONE, "_2", "_1", "0", "1", "2", "3", "4", "5", "6", "7",
            "mono_2", "mono_1", "mono0",
        ],
        "Family" => &[NONE, "sans", "serif", "mono"],
        "Weight" => &[NONE, "light", "book", "med", "bold", "black"],
        "Track" => &[NONE, "tight", "flat", "wide"],
        "Pad" => &[NONE, "micro", "inline", "within-group", "group-pad", "between-groups", "between-sections", "page"],
        "Radius" => &[NONE, "s", "m", "l", "full"],
        "Motion" => &[NONE, "fast", "base", "slow"],
        _ => &[NONE],
    }
}

// ---------------------------------------------------------------------------
// Emission — var() refs only. Fixed order: `step` writes the `font` shorthand,
// which resets family and weight, so their overrides must follow it.
// ---------------------------------------------------------------------------

pub fn css_of(s: &Style) -> String {
    let mut out: Vec<String> = Vec::new();
    if let Some(p) = s.bg {
        out.push(format!("background-color:var(--{})", paint_var(&p)));
    }
    if let Some(p) = s.fg {
        out.push(format!("color:var(--{})", paint_var(&p)));
    }
    if let Some(b) = s.border {
        out.push(format!(
            "border:var(--stroke-{}) solid var(--{})",
            stroke_name(b.w),
            paint_var(&b.p)
        ));
    }
    if let Some(e) = s.shadow {
        out.push(format!("box-shadow:var(--elev-{})", elev_name(e)));
    }
    if let Some(m) = s.measure {
        out.push(format!("max-width:var(--measure-{})", measure_name(m)));
    }
    if let Some(a) = s.align {
        let flex = match a {
            Align::AlStart => "flex-start",
            Align::AlCenter => "center",
            Align::AlEnd => "flex-end",
        };
        out.push(format!("align-items:{};text-align:{}", flex, align_name(a)));
    }
    if let Some(m) = s.motion {
        out.push(format!(
            "transition-duration:var(--motion-{});transition-timing-function:var(--motion-ease)",
            motion_name(m)
        ));
    }
    if let Some(r) = s.pad {
        out.push(format!("padding:var(--space-{})", crate::ir::rank_name(r)));
    }
    if let Some(r) = s.radius {
        out.push(format!("border-radius:var(--radius-{})", radius_name(r)));
    }
    if let Some(t) = s.step {
        out.push(format!("font:var(--type-{})", step_name(t)));
    }
    if let Some(f) = s.family {
        out.push(format!("font-family:var(--type-{})", family_name(f)));
    }
    if let Some(w) = s.weight {
        out.push(format!("font-weight:var(--weight-{})", weight_name(w)));
    }
    if let Some(t) = s.track {
        out.push(format!("letter-spacing:var(--track-{})", track_name(t)));
    }
    out.join(";")
}

// ---------------------------------------------------------------------------
// Refusal rendering — the only path to the numeric tables. Two nearest tokens
// by absolute distance, ties toward the smaller value, ascending.
// ---------------------------------------------------------------------------

const SPACE_PX: [i64; 7] = [2, 4, 8, 12, 16, 32, 64];
const RADIUS_PX: [i64; 4] = [2, 4, 6, 999];
const MOTION_MS: [i64; 3] = [80, 150, 240];
const STEP_SIZE: [i64; 13] = [9, 11, 13, 12, 14, 18, 24, 32, 48, 72, 9, 10, 12];
const STEP_LINE: [i64; 13] = [12, 16, 20, 16, 20, 24, 32, 40, 56, 76, 12, 16, 20];

#[allow(dead_code)]
fn _near(all: &[(String, i64)], n: i64) -> String {
    let mut best: Vec<(i64, i64)> = all.iter().map(|(_, v)| ((*v - n).abs(), *v)).collect();
    best.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut two: Vec<(i64, i64)> = best.into_iter().take(2).collect();
    two.sort_by(|a, b| a.1.cmp(&b.1));
    two.iter()
        .map(|(d, v)| format!("{}({})", v, d))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn off_rank(n: i64) -> String {
    let all: Vec<(String, i64)> = crate::ir::RANKS
        .iter()
        .enumerate()
        .map(|(i, r)| (crate::ir::rank_name(*r).to_string(), SPACE_PX[i]))
        .collect();
    format!("{} is not a space rank; nearest: {}", n, near_pairs(&all, n, false))
}

pub fn off_step(n: i64) -> String {
    let all: Vec<(String, i64)> = TypeStep::ALL
        .iter()
        .enumerate()
        .map(|(i, t)| (step_name(*t).to_string(), STEP_SIZE[i]))
        .collect();
    format!("{} is not a type step; nearest: {}", n, near_pairs(&all, n, true))
}

pub fn off_radius(n: i64) -> String {
    let all: Vec<(String, i64)> = Radius::ALL
        .iter()
        .enumerate()
        .map(|(i, r)| (radius_name(*r).to_string(), RADIUS_PX[i]))
        .collect();
    format!("{} is not a radius; nearest: {}", n, near_pairs(&all, n, false))
}

pub fn off_motion(n: i64) -> String {
    let all: Vec<(String, i64)> = Motion::ALL
        .iter()
        .enumerate()
        .map(|(i, m)| (motion_name(*m).to_string(), MOTION_MS[i]))
        .collect();
    format!("{} is not a motion; nearest: {}", n, near_pairs(&all, n, false))
}

fn near_pairs(all: &[(String, i64)], n: i64, typed: bool) -> String {
    let mut best: Vec<(i64, i64)> = all.iter().map(|(_, v)| ((*v - n).abs(), *v)).collect();
    best.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut two: Vec<(i64, i64)> = best.into_iter().take(2).collect();
    two.sort_by(|a, b| a.1.cmp(&b.1));
    two.iter()
        .map(|(_, v)| {
            if typed {
                // typed steps print size/line
                let i = all.iter().position(|(_, val)| val == v).unwrap_or(0);
                format!("{}({}/{})", all[i].0, STEP_SIZE[i], STEP_LINE[i])
            } else {
                let i = all.iter().position(|(_, val)| val == v).unwrap_or(0);
                format!("{}({})", all[i].0, v)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

// Unknown-name refusals list the closed set in ladder order.
pub fn bad_rank(s: &str) -> String {
    format!(
        "\"{}\" is not a space rank; space ranks: {}",
        s,
        crate::ir::RANKS
            .iter()
            .map(|r| crate::ir::rank_name(*r))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
pub fn bad_step(s: &str) -> String {
    format!(
        "\"{}\" is not a type step; type steps: {}",
        s,
        TypeStep::ALL.iter().map(|t| step_name(*t)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_radius(s: &str) -> String {
    format!(
        "\"{}\" is not a radius; radii: {}",
        s,
        Radius::ALL.iter().map(|r| radius_name(*r)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_motion(s: &str) -> String {
    format!(
        "\"{}\" is not a motion; motions: {}",
        s,
        Motion::ALL.iter().map(|m| motion_name(*m)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_stroke(s: &str) -> String {
    format!(
        "\"{}\" is not a stroke; strokes: {}",
        s,
        Stroke::ALL.iter().map(|k| stroke_name(*k)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_elevation(s: &str) -> String {
    format!(
        "\"{}\" is not an elevation; elevations: {}",
        s,
        Elev::ALL.iter().map(|e| elev_name(*e)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_measure(s: &str) -> String {
    format!(
        "\"{}\" is not a measure; measures: {}",
        s,
        Measure::ALL.iter().map(|m| measure_name(*m)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_align(s: &str) -> String {
    format!(
        "\"{}\" is not an alignment; alignments: {}",
        s,
        Align::ALL.iter().map(|a| align_name(*a)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_family(s: &str) -> String {
    format!(
        "\"{}\" is not a family; families: {}",
        s,
        Family::ALL.iter().map(|f| family_name(*f)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_weight(s: &str) -> String {
    format!(
        "\"{}\" is not a weight; weights: {}",
        s,
        Weight::ALL.iter().map(|w| weight_name(*w)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_track(s: &str) -> String {
    format!(
        "\"{}\" is not a track; tracks: {}",
        s,
        Track::ALL.iter().map(|t| track_name(*t)).collect::<Vec<_>>().join(", ")
    )
}
pub fn bad_role(s: &str) -> String {
    if hexish(s) || rampish(s) {
        return format!(
            "\"{}\" is not a color role; color is roles only — hex and ramps are unrepresentable",
            s
        );
    }
    format!(
        "\"{}\" is not a color role; color roles: {}",
        s,
        ColorRole::ALL.iter().map(|c| role_name(*c)).collect::<Vec<_>>().join(", ")
    )
}

fn hexish(s: &str) -> bool {
    s.starts_with('#')
}
fn rampish(s: &str) -> bool {
    let bytes = s.as_bytes();
    let dash = bytes.iter().rposition(|&b| b == b'-').unwrap_or(0);
    if dash == 0 || dash == bytes.len() - 1 {
        return false;
    }
    bytes[..dash].iter().all(|&b| b.is_ascii_lowercase())
        && bytes[dash + 1..].iter().all(|&b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composition_saturates() {
        assert_eq!(tighter(SpaceRank::Micro), SpaceRank::Micro);
        assert_eq!(looser(SpaceRank::Page), SpaceRank::Page);
        assert_eq!(smaller(TypeStep::TsM2), TypeStep::TsM2);
        assert_eq!(larger(TypeStep::Ts7), TypeStep::Ts7);
        assert_eq!(larger(TypeStep::TsMono0), TypeStep::TsMono0);
    }

    #[test]
    fn paint_round_trip() {
        for p in all_paints() {
            let name = paint_name(&p);
            assert_eq!(read_paint(&name), Some(p), "{}", name);
        }
    }

    #[test]
    fn style_set_get() {
        let s = Style::default();
        let s = set(&s, "Fill", "grammar").unwrap();
        assert_eq!(get(&s, "Fill"), "grammar");
        let s = set(&s, "Fill", NONE).unwrap();
        assert_eq!(get(&s, "Fill"), NONE);
        assert!(set(&s, "NotAProp", "x").is_none());
        assert!(set(&s, "Fill", "not-a-color").is_none());
    }

    #[test]
    fn css_uses_only_vars() {
        let mut s = Style::default();
        s.fg = Some(Paint::PRole(ColorRole::CrTextPrimary));
        s.step = Some(TypeStep::Ts3);
        s.bg = Some(Paint::PInk(InkTone::Ik50));
        s.pad = Some(SpaceRank::Within);
        let css = css_of(&s);
        assert!(css.contains("var(--"));
        // The closed-scale contract: every declaration's VALUE is a var()
        // reference — no literal `12px` etc. Digits inside a var() *name*
        // (var(--type-3)) are fine; what must not appear is a bare literal.
        for decl in css.split(';') {
            if decl.is_empty() {
                continue;
            }
            let value = decl.split(':').nth(1).expect("decl has a value");
            assert!(
                value.starts_with("var("),
                "value is not a var ref: {:?} in {}",
                value,
                css
            );
        }
    }

    #[test]
    fn refusal_lists_closed_set() {
        assert!(bad_rank("bogus").contains("space ranks:"));
        assert!(bad_role("#fff").contains("hex and ramps are unrepresentable"));
        assert!(bad_role("ink-50").contains("hex and ramps are unrepresentable"));
    }
}

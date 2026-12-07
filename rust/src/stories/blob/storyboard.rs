//! ============================================================================
//! COMPUTABLE CINEMA ENGINE — FOUNDATIONAL STORYBOARD SPECIFICATION (LIVING DOC)
//! ============================================================================
//!
//! CORE THESIS ("MIDI FOR FILMMAKING"):
//!   Generated media (pixels and waveforms) is a disposable preview artifact.
//!   The true goldmine is the structured, style-agnostic data model that
//!   generates it. Every moving-image work—from a 15-second hype cut to a
//!   live rap video, drift-phonk edit, Soviet montage documentary, or feature
//!   narrative—reduces to one mathematical relationship:
//!
//! ```text
//! Film(t) = Observer( WorldState(t), t )
//! ```
//!
//! THE THREE FOUNDATIONAL PILLARS:
//!   1. PILLAR ONE — MULTI-SCENE WORLD-STATES (`Scene`, `WorldGraph`):
//!      What physically exists, the rules/laws of the space, and strict
//!      cause-and-effect state mutations over time.
//!   2. PILLAR TWO — OBSERVER, COMPOSITING & MONTAGE (`ShotNode`, `CutTransition`):
//!      How cameras frame and optically interpret those worlds, and how shots
//!      collide or flow together to manufacture meaning and emotion.
//!   3. PILLAR THREE — MULTI-TRACK TIMELINE & MODULATION (`ReelSlot`, `AudioTrack`, `ModulationPatch`):
//!      The master clock that sequences parallel visual/audio lanes and routes
//!      acoustic energy into visual parameters.
//!
//! ARCHITECTURAL INVARIANTS:
//!   - ZERO-PROMPT DETERMINISM: Every creative intention is captured via bounded
//!     scalars and discrete `u8` constants. `override_intent` text buffers exist
//!     strictly for rare surgical disambiguation, never as a requirement.
//!   - SPARSE INTENT, SMART DEFAULTS: Creators never model scenes atom-by-atom
//!     by default. Macro environment dials populate background reality; active
//!     entities inherit physical archetype defaults; atomic physics, blocking,
//!     and optics overrides are strictly opt-in (`has_*_override` + `override_*`).
//!   - THE BIRTHPLACE RULE: No orphaned or opaque media can sit directly on the
//!     timeline. External assets enter strictly through structured Storyboard
//!     interfaces (such as `AudioTrack` asset ids paired with beat/energy curves) so
//!     the Storyboard remains the single source of truth.
//!   - DECLARATIVE CREATIVE LINEAGE: A `Storyboard` can cite up to
//!     `MAX_BASE_STORYBOARDS` reference boards (`base_storyboard_ids`). These
//!     pointers carry zero mechanical merge rules in the schema; instead, the
//!     external Invoker synthesizes their structural patterns with the user's
//!     explicit inputs and materializes concrete nodes into this board so
//!     playback remains 100% self-contained and deterministic.
//!   - FRAMEWORK VS. INVOKER BOUNDARY: This schema stores a single deterministic
//!     state of creative intent. Take management, multi-board creative synthesis,
//!     and neural rendering belong to the external Invoker runtime.
//!   - EVOLVING VOCABULARY: New props, lighting rigs, camera moves, or montage
//!     operators are added purely as new `pub const ...: u8` values without
//!     altering struct sizes, byte offsets, or binary compatibility.
//!   - FLAT LAYOUT: Every struct is `#[repr(C)]` with no hidden bytes, no heap,
//!     no generics and no Rust `enum`s, so a Storyboard is read and written
//!     where it sits in its mapped file and cloned as plain bytes.
//!
//! HOW THE BYTES ARE KEPT:
//!   - An empty record is all zeros. In every list of `u8` constants, 0 means
//!     not chosen: the Invoker chooses.
//!   - Text is UTF-8, zero padded: it ends at its first zero byte.
//!   - One Storyboard is one record of the `storyboard` table.
//! ============================================================================

use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

// ============================================================================
// 0. FIXED CAPACITY LIMITS & BASE PRIMITIVES
// ============================================================================
// WHY FIXED CAPACITIES:
//   Per-board limits stay compact so an entire Storyboard fits cleanly in
//   contiguous memory. Multi-chapter or feature-length works are sequenced
//   externally by the Invoker runtime across standalone Storyboard files.

pub const MAX_INTENT_LEN: usize = 128;
pub const MAX_URI_LEN: usize = 256;
pub const MAX_BASE_STORYBOARDS: usize = 8;
pub const MAX_SCENES: usize = 16;
pub const MAX_ACTIVE_ENTITIES: usize = 16;
pub const MAX_CAUSAL_EDGES: usize = 64;
pub const MAX_SHOTS: usize = 128;
pub const MAX_CUTS: usize = 128;
pub const MAX_REEL_SLOTS: usize = 512;
pub const MAX_AUDIO_TRACKS: usize = 8;
pub const MAX_TRANSIENTS: usize = 1024;
pub const MAX_ENVELOPE_POINTS: usize = 512;
pub const MAX_PATCHES: usize = 64;

/// A 128-bit UUID. All-zero bytes (`NodeId::NIL`) are an unset reference.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct NodeId {
    /// The UUID's 16 bytes.
    pub bytes: [u8; 16], // Offset 0..16 (16 bytes)
}

impl NodeId {
    pub const NIL: Self = Self { bytes: [0; 16] };
}

/// 3D Cartesian spatial coordinate, velocity, or directional vector.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Vec3 {
    /// Along x.
    pub x: f32, // Offset 0..4  (4 bytes)
    /// Along y.
    pub y: f32, // Offset 4..8  (4 bytes)
    /// Along z.
    pub z: f32, // Offset 8..12 (4 bytes)
}

/// Timestamped control-curve sample.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct CurvePoint {
    /// When the sample is, in ms.
    pub timestamp_ms: u64, // Offset 0..8   (8 bytes)
    /// Normalized `0.0..=1.0`.
    pub value: f32, // Offset 8..12  (4 bytes)
    /// Unused.
    pub _pad: [u8; 4], // Offset 12..16 (4 bytes)
}

const _: () = assert!(std::mem::size_of::<NodeId>() == 16);
const _: () = assert!(std::mem::size_of::<Vec3>() == 12);
const _: () = assert!(std::mem::size_of::<CurvePoint>() == 16);

// ============================================================================
// 1. PILLAR ONE: MULTI-SCENE WORLD-STATES (Physics, Blocking & Causality)
// ============================================================================
// INDUSTRY PRACTICES MAPPED:
//   - Pre-visualization (Previs) & Blocking: Establishing spatial truth and
//     movement trajectories before committing to final render textures.
//   - Script Supervision & Continuity Tracking: Enforcing physical prop state,
//     spatial orientation, and causal consistency across out-of-order cuts.
//   - OpenUSD (Universal Scene Description): Storing scene laws and physical
//     relationships as pure data completely decoupled from final rendering skins.
//   - "Shot by Shot" Overhead Floorplans: Defining where subjects stand and
//     how they move independently of where the camera is placed.
//
// WHY THIS PILLAR EXISTS:
//   AI video models hallucinate when asked to invent physics and pixels at the
//   same time. Locking cause-and-effect ("A impacts B -> B fractures") first
//   gives every downstream camera angle a deterministic physical reality.

/// MACRO-ENVIRONMENT: Sets 95% of a scene's passive visual reality in 5 dials.
///
/// WHY: Prevents "3D environment modeling fatigue." Instead of forcing creators
/// to manually spawn background beds, dust motes, or street puddles, these macro
/// parameters instruct the backend generator to deterministically populate and
/// lock background details across every shot inside the scene.
/// set designer and lighting crew
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct EnvironmentSpec {
    /// 0.0 = sterile/pristine -> 1.0 = ruined/grimy.
    pub decay_and_dust: f32, // Offset 0..4 (4 bytes)
    /// 0.0 = minimalist/empty -> 1.0 = dense background props.
    pub clutter_density: f32, // Offset 4..8 (4 bytes)
    /// The location: one of the ARCHETYPE_ consts, 0 when not chosen.
    pub archetype: u8, // Offset 8..9 (1 byte)
    /// The atmospheric medium: one of the ATMOSPHERE_ consts, 0 when not chosen.
    pub atmosphere: u8, // Offset 9..10 (1 byte)
    /// The lighting key: one of the LIGHTING_ consts, 0 when not chosen.
    pub lighting: u8, // Offset 10..11 (1 byte)
    /// Unused.
    pub _pad: [u8; 5], // Offset 11..16 (5 bytes)
    /// Rare surgical disambiguation, as UTF-8, zero padded.
    pub override_intent: [u8; MAX_INTENT_LEN], // Offset 16..144 (128 bytes)
}

impl EnvironmentSpec {
    // Location Archetypes (Expandable vocabulary)
    pub const ARCHETYPE_DOMESTIC_BEDROOM: u8 = 1;
    pub const ARCHETYPE_CONCRETE_WAREHOUSE: u8 = 2;
    pub const ARCHETYPE_SUBWAY_PLATFORM: u8 = 3;
    pub const ARCHETYPE_NEON_ALLEYWAY: u8 = 4;
    pub const ARCHETYPE_BRUTALIST_HALL: u8 = 5;
    pub const ARCHETYPE_OPEN_DESERT: u8 = 6;
    pub const ARCHETYPE_ABSTRACT_VOID: u8 = 7; // Supports non-narrative/visualizer cinema

    // Atmospheric Mediums
    pub const ATMOSPHERE_CLEAR: u8 = 1;
    pub const ATMOSPHERE_DUST_MOTES: u8 = 2;
    pub const ATMOSPHERE_HEAVY_FOG: u8 = 3;
    pub const ATMOSPHERE_SMOKE_HAZE: u8 = 4;
    pub const ATMOSPHERE_RAIN_SLICKED: u8 = 5;
    pub const ATMOSPHERE_ASH_FALL: u8 = 6;

    // Lighting Key Presets
    pub const LIGHTING_SINGLE_WINDOW_SIDE: u8 = 1;
    pub const LIGHTING_HARSH_OVERHEAD: u8 = 2;
    pub const LIGHTING_NEON_BACKLIT: u8 = 3;
    pub const LIGHTING_CHIAROSCURO_LOW_KEY: u8 = 4;
    pub const LIGHTING_OVERCAST_FLAT: u8 = 5;
    pub const LIGHTING_PITCH_DARK_SILHOUETTE: u8 = 6;
    pub const LIGHTING_STROBE_PULSE: u8 = 7;
}

/// MESO-LEVEL ACTIVE NODE (Chekhov's Gun Rule):
/// Only physical elements that actively participate in cause-and-effect or carry
/// focal attention are added here. Passive background objects belong to `EnvironmentSpec`.
///
/// WHY SMART DEFAULTS:
/// Setting `kind` and `prop_kind` automatically supplies natural physical mass,
/// fragility, and scene blocking. All `override_*` fields stay inactive until
/// `has_physics_override` or `has_blocking_override` is flipped to `1`.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct WorldEntity {
    /// Opt-in spatial blocking override (`has_blocking_override == 1`): where the subject stands.
    pub override_position: Vec3, // Offset 0..12 (12 bytes)
    /// Opt-in spatial blocking override (`has_blocking_override == 1`): how the subject moves.
    pub override_velocity: Vec3, // Offset 12..24 (12 bytes)
    /// Opt-in spatial blocking override (`has_blocking_override == 1`): which way the subject faces.
    /// Establishes the 180-degree spatial axis enforced by `CutTransition::lock_180_degree_axis`.
    pub override_facing_direction: Vec3, // Offset 24..36 (12 bytes)
    /// Opt-in atomic physics override (`has_physics_override == 1`): 0.0 = weightless -> 1.0 = immovable.
    pub override_mass: f32, // Offset 36..40 (4 bytes)
    /// Opt-in atomic physics override (`has_physics_override == 1`): 0.0 = frictionless ice -> 1.0 = high drag.
    pub override_friction: f32, // Offset 40..44 (4 bytes)
    /// Opt-in atomic physics override (`has_physics_override == 1`): 0.0 = light-absorbing -> 1.0 = blinding emitter.
    pub override_luminance: f32, // Offset 44..48 (4 bytes)
    /// Opt-in atomic physics override (`has_physics_override == 1`): 0.0 = static -> 1.0 = peak velocity/momentum.
    pub override_kinetic_energy: f32, // Offset 48..52 (4 bytes)
    /// This entity's id.
    pub id: NodeId, // Offset 52..68 (16 bytes)
    /// What it is: one of the KIND_ consts, 0 when not chosen.
    pub kind: u8, // Offset 68..69 (1 byte)
    /// Which prop: one of the PROP_ consts.
    pub prop_kind: u8, // Offset 69..70 (1 byte)
    /// 0 = use archetype defaults, 1 = use override_*.
    pub has_physics_override: u8, // Offset 70..71 (1 byte)
    /// Used when `has_physics_override == 1`: one of the MATERIAL_ consts, 0 when not chosen.
    pub override_materiality: u8, // Offset 71..72 (1 byte)
    /// 0 = auto-blocked by scene, 1 = use override_*.
    pub has_blocking_override: u8, // Offset 72..73 (1 byte)
    /// Unused.
    pub _pad: [u8; 3], // Offset 73..76 (3 bytes)
    /// Rare surgical disambiguation, as UTF-8, zero padded.
    pub override_intent: [u8; MAX_INTENT_LEN], // Offset 76..204 (128 bytes)
}

impl WorldEntity {
    pub const KIND_ACTOR: u8 = 1;
    pub const KIND_PROP: u8 = 2;
    pub const KIND_LIGHT_EMITTER: u8 = 3;
    pub const KIND_FORCE_FIELD: u8 = 4;
    pub const KIND_CROWD: u8 = 5; // Collective audience/posse energy as 1 node
    pub const KIND_TYPOGRAPHY: u8 = 6; // Kinetic text overlays for promos/docs

    pub const PROP_NONE: u8 = 0;
    pub const PROP_GENERIC: u8 = 1;
    pub const PROP_DRINKING_GLASS: u8 = 2;
    pub const PROP_CHAIR: u8 = 3;
    pub const PROP_TABLE: u8 = 4;
    pub const PROP_MIRROR: u8 = 5;
    pub const PROP_VEHICLE: u8 = 6;
    pub const PROP_FABRIC_CURTAIN: u8 = 7;
    pub const PROP_HERO_PRODUCT: u8 = 8;
    pub const PROP_TURNTABLE: u8 = 9;

    pub const MATERIAL_RIGID: u8 = 1;
    pub const MATERIAL_BRITTLE: u8 = 2;
    pub const MATERIAL_LIQUID: u8 = 3;
    pub const MATERIAL_ATMOSPHERIC: u8 = 4;
    pub const MATERIAL_ELASTIC: u8 = 5;
    pub const MATERIAL_ORGANIC: u8 = 6;
}

/// DIRECTED CAUSAL EDGE: Represents a strict state mutation ("Agent acts on Patient").
///
/// WHY BIDIRECTIONAL AUDIO:
/// In music videos, audio drives visuals; in narrative/doc film, physical events
/// produce diegetic sound. When `has_diegetic_audio == 1`, this physical event
/// emits a foley/dialogue sync trigger onto `AudioTrack[emits_audio_track_index]`.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct CausalEdge {
    /// When the event happens, in world ms.
    pub timestamp_ms: u64, // Offset 0..8 (8 bytes)
    /// 0.0..=1.0 intensity of energy transfer.
    pub magnitude: f32, // Offset 8..12 (4 bytes)
    /// What the agent does: one of the OP_ consts, 0 when not chosen.
    pub operator: u8, // Offset 12..13 (1 byte)
    /// 1 when the event emits a sound.
    pub has_diegetic_audio: u8, // Offset 13..14 (1 byte)
    /// The audio track the sound lands on, when `has_diegetic_audio` is 1.
    pub emits_audio_track_index: u8, // Offset 14..15 (1 byte)
    /// Unused.
    pub _pad: [u8; 1], // Offset 15..16 (1 byte)
    /// This edge's id.
    pub id: NodeId, // Offset 16..32 (16 bytes)
    /// Entity initiating the action.
    pub agent_id: NodeId, // Offset 32..48 (16 bytes)
    /// Target entity (`NodeId::NIL` if self-contained).
    pub patient_id: NodeId, // Offset 48..64 (16 bytes)
    /// Rare surgical disambiguation, as UTF-8, zero padded.
    pub override_intent: [u8; MAX_INTENT_LEN], // Offset 64..192 (128 bytes)
}

impl CausalEdge {
    pub const OP_IMPACTS: u8 = 1;
    pub const OP_TRANSFERS_MOMENTUM: u8 = 2;
    pub const OP_FRACTURES: u8 = 3;
    pub const OP_OCCLUDES: u8 = 4;
    pub const OP_ATTRACTS: u8 = 5;
    pub const OP_IGNITES: u8 = 6;
    pub const OP_DEFORMS: u8 = 7;
    pub const OP_SHIFTS_POSTURE: u8 = 8;
    pub const OP_PERFORMS_VOCAL: u8 = 9; // Binds lip-sync/cadence to vocal stem
    pub const OP_EMITS_PARTICLES: u8 = 10; // Tire smoke, sparks, haze bursts
}

/// Complete physical state and causal timeline for a single self-contained space.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct WorldGraph {
    /// The cause-and-effect events of this space.
    pub causal_chain: [CausalEdge; MAX_CAUSAL_EDGES], // Offset 0..12288 (12288 bytes)
    /// The entities that take part in cause and effect or hold attention.
    pub active_entities: [WorldEntity; MAX_ACTIVE_ENTITIES], // Offset 12288..15552 (3264 bytes)
    /// The passive background of this space.
    pub environment: EnvironmentSpec, // Offset 15552..15696 (144 bytes)
    /// Used when `has_gravity_override` is 1.
    pub override_gravity: Vec3, // Offset 15696..15708 (12 bytes)
    /// How many of `active_entities` are in use.
    pub active_entities_count: u32, // Offset 15708..15712 (4 bytes)
    /// How many of `causal_chain` are in use.
    pub causal_chain_count: u32, // Offset 15712..15716 (4 bytes)
    /// 0 = natural gravity, 1 = use override.
    pub has_gravity_override: u8, // Offset 15716..15717 (1 byte)
    /// Unused.
    pub _pad: [u8; 3], // Offset 15717..15720 (3 bytes)
}

/// A distinct location/world-state within a Storyboard.
///
/// WHY MULTI-SCENE:
/// Separating `Scene` from `Storyboard` allows a single timeline to freely
/// cross-cut between multiple locations (e.g., an interview room and an archival
/// club) inside one self-contained edit.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Scene {
    /// The physical state and causal timeline of this location.
    pub world: WorldGraph, // Offset 0..15720 (15720 bytes)
    /// This scene's id.
    pub id: NodeId, // Offset 15720..15736 (16 bytes)
}

const _: () = assert!(std::mem::size_of::<EnvironmentSpec>() == 144);
const _: () = assert!(std::mem::offset_of!(EnvironmentSpec, override_intent) == 16);
const _: () = assert!(std::mem::size_of::<WorldEntity>() == 204);
const _: () = assert!(std::mem::offset_of!(WorldEntity, id) == 52);
const _: () = assert!(std::mem::offset_of!(WorldEntity, kind) == 68);
const _: () = assert!(std::mem::offset_of!(WorldEntity, override_intent) == 76);
const _: () = assert!(std::mem::size_of::<CausalEdge>() == 192);
const _: () = assert!(std::mem::offset_of!(CausalEdge, id) == 16);
const _: () = assert!(std::mem::offset_of!(CausalEdge, override_intent) == 64);
const _: () = assert!(std::mem::size_of::<WorldGraph>() == 15_720);
const _: () = assert!(std::mem::offset_of!(WorldGraph, active_entities) == 12_288);
const _: () = assert!(std::mem::offset_of!(WorldGraph, environment) == 15_552);
const _: () = assert!(std::mem::offset_of!(WorldGraph, override_gravity) == 15_696);
const _: () = assert!(std::mem::size_of::<Scene>() == 15_736);
const _: () = assert!(std::mem::offset_of!(Scene, id) == 15_720);

// ============================================================================
// 2. PILLAR TWO: OBSERVER, COMPOSITING & MONTAGE MATRIX (Camera & Edit Grammar)
// ============================================================================
// INDUSTRY PRACTICES MAPPED:
//   - "Shot by Shot" Camera Setups: Translating spatial floorplans into
//     deliberate camera positions, lenses, and movement rigs.
//   - "The Five C's of Cinematography" (Mascelli): Camera Angles, Composition,
//     Close-Ups, Cutting, and Continuity codified as hard data constraints.
//   - Soviet Montage (Eisenstein / Kuleshov): Manufacturing subtext and
//     emotional shock through the collision of unrelated shots rather than
//     relying solely on invisible continuity.
//
// WHY THIS PILLAR EXISTS:
//   A WorldGraph has no camera. `ShotNode` acts as a virtual lens peering into
//   a specific `Scene`, while `CutTransition` governs how two shots join.
//   Because all parameters are discrete constants, an AI agent can autonomously
//   explore valid camera/edit variations without hallucinating random nonsense.

/// A camera query observing a slice of diegetic world-time (`world_start_ms`..`world_end_ms`)
/// inside one `Scene`.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct ShotNode {
    /// Start of the slice of diegetic world-time this shot observes, in ms.
    pub world_start_ms: u64, // Offset 0..8 (8 bytes)
    /// End of that slice, in ms.
    pub world_end_ms: u64, // Offset 8..16 (8 bytes)
    /// 0.25 = slow-mo, 1.0 = real-time, 4.0 = speed-ramp. 0.0 when not chosen: real-time.
    pub time_scale: f32, // Offset 16..20 (4 bytes)
    /// 45.0 = crisp stutter, 180.0 = natural, 360.0 = smear. 0.0 when not chosen: natural.
    pub shutter_angle_deg: f32, // Offset 20..24 (4 bytes)
    /// Horizon tilt when `angle == ANGLE_DUTCH_ROLL`.
    pub dutch_roll_degrees: f32, // Offset 24..28 (4 bytes)
    /// 0.0..=1.0 camera shake amplitude.
    pub handheld_jitter_intensity: f32, // Offset 28..32 (4 bytes)
    /// Opt-in (`has_optics_override == 1`): 0.0 = deep -> 1.0 = thin bokeh.
    pub override_depth_of_field: f32, // Offset 32..36 (4 bytes)
    /// Opt-in (`has_optics_override == 1`): auto-matched from `scale` if 0.
    pub override_focal_length_mm: u16, // Offset 36..38 (2 bytes)
    /// This shot's id.
    pub id: NodeId, // Offset 38..54 (16 bytes)
    /// Which `Scene` this camera is filming.
    pub scene_id: NodeId, // Offset 54..70 (16 bytes)
    /// Subject focus (`NodeId::NIL` = establishing shot).
    pub target_entity_id: NodeId, // Offset 70..86 (16 bytes)
    /// Framing scale: one of the SCALE_ consts, 0 when not chosen.
    pub scale: u8, // Offset 86..87 (1 byte)
    /// Camera angle: one of the ANGLE_ consts, 0 when not chosen.
    pub angle: u8, // Offset 87..88 (1 byte)
    /// Composition geometry: one of the COMP_ consts, 0 when not chosen.
    pub composition: u8, // Offset 88..89 (1 byte)
    /// Camera movement rig: one of the RIG_ consts, 0 when not chosen.
    pub rig: u8, // Offset 89..90 (1 byte)
    /// 0 = auto-derive lens from `scale`, 1 = use override_*.
    pub has_optics_override: u8, // Offset 90..91 (1 byte)
    /// Per-shot aesthetic override: allows cutting between archival VHS/8mm
    /// and modern 35mm within the same timeline without changing world physics.
    /// 0 = the Storyboard's `default_skin`, 1 = use override.
    pub has_skin_override: u8, // Offset 91..92 (1 byte)
    /// One of the Storyboard's SKIN_ consts, when `has_skin_override` is 1.
    pub override_skin: u8, // Offset 92..93 (1 byte)
    /// Unused.
    pub _pad: [u8; 3], // Offset 93..96 (3 bytes)
    /// Rare surgical disambiguation, as UTF-8, zero padded.
    pub override_intent: [u8; MAX_INTENT_LEN], // Offset 96..224 (128 bytes)
}

impl ShotNode {
    // Five C's: Close-Ups & Framing Scale
    pub const SCALE_EXTREME_CLOSE_UP: u8 = 1; // ECU
    pub const SCALE_CLOSE_UP: u8 = 2; // CU
    pub const SCALE_MEDIUM_CLOSE_UP: u8 = 3; // MCU
    pub const SCALE_MEDIUM_SHOT: u8 = 4; // MS
    pub const SCALE_WIDE_SHOT: u8 = 5; // WS
    pub const SCALE_EXTREME_WIDE: u8 = 6; // EWS

    // Five C's: Camera Angles
    pub const ANGLE_EYE_LEVEL: u8 = 1;
    pub const ANGLE_LOW_ANGLE: u8 = 2;
    pub const ANGLE_HIGH_ANGLE: u8 = 3;
    pub const ANGLE_OVERHEAD_BIRDS_EYE: u8 = 4;
    pub const ANGLE_DUTCH_ROLL: u8 = 5;

    // Five C's: Composition Geometry
    pub const COMP_RULE_OF_THIRDS: u8 = 1;
    pub const COMP_CENTER_SYMMETRY: u8 = 2;
    pub const COMP_GOLDEN_RATIO: u8 = 3;
    pub const COMP_NEGATIVE_SPACE_LEFT: u8 = 4;
    pub const COMP_NEGATIVE_SPACE_RIGHT: u8 = 5;
    pub const COMP_LEADING_LINES: u8 = 6;

    // Camera Movement Rigs
    pub const RIG_STATIC_TRIPOD: u8 = 1;
    pub const RIG_DOLLY_TRACK: u8 = 2;
    pub const RIG_STEADICAM_FOLLOW: u8 = 3;
    pub const RIG_CRANE_ARC: u8 = 4;
    pub const RIG_HANDHELD_JITTER: u8 = 5;
    pub const RIG_WHIP_PAN: u8 = 6;
}

/// Relational operator binding `from_shot` to `to_shot`.
/// Includes Five C's continuity flags (`1` = enforce invisible editing, `0` =
/// deliberately shatter spatial rules for Soviet montage / psychedelic shock).
/// When cutting across two different `Scene`s, the compiler inspects both
/// `EnvironmentSpec`s to compute lighting contrast or carry momentum vectors.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct CutTransition {
    /// Lead/trail duration for `OP_J_CUT` and `OP_L_CUT`.
    pub audio_offset_ms: u32, // Offset 0..4 (4 bytes)
    /// The shot cut from.
    pub from_shot: NodeId, // Offset 4..20 (16 bytes)
    /// The shot cut to.
    pub to_shot: NodeId, // Offset 20..36 (16 bytes)
    /// How the two shots join: one of the OP_ consts, 0 when not chosen.
    pub operator: u8, // Offset 36..37 (1 byte)
    /// 1 = keep the 180-degree axis across the cut, 0 = free to break it.
    pub lock_180_degree_axis: u8, // Offset 37..38 (1 byte)
    /// 1 = carry the direction of movement across the cut, 0 = free to break it.
    pub preserve_momentum_vector: u8, // Offset 38..39 (1 byte)
    /// 1 = props keep their state across the cut, 0 = free to break it.
    pub enforce_prop_state: u8, // Offset 39..40 (1 byte)
}

impl CutTransition {
    // Classical Invisible Continuity Operators
    pub const OP_MATCH_ON_ACTION: u8 = 1;
    pub const OP_EYELINE_MATCH: u8 = 2;
    pub const OP_J_CUT: u8 = 3; // Next scene's audio enters before visual cut
    pub const OP_L_CUT: u8 = 4; // Previous scene's audio trails over next shot

    // Eisensteinian / Soviet Montage Operators
    pub const OP_METRIC_BEAT_CUT: u8 = 5; // Cut strictly on musical beat/transient
    pub const OP_RHYTHMIC_VELOCITY_CUT: u8 = 6; // Cut driven by internal subject velocity
    pub const OP_TONAL_CONTRAST_CUT: u8 = 7; // Cut colliding dark/light or calm/chaotic tone
    pub const OP_INTELLECTUAL_METAPHOR_CUT: u8 = 8; // Juxtapose unrelated scenes to synthesize idea
}

const _: () = assert!(std::mem::size_of::<ShotNode>() == 224);
const _: () = assert!(std::mem::offset_of!(ShotNode, override_depth_of_field) == 32);
const _: () = assert!(std::mem::offset_of!(ShotNode, id) == 38);
const _: () = assert!(std::mem::offset_of!(ShotNode, scale) == 86);
const _: () = assert!(std::mem::offset_of!(ShotNode, override_intent) == 96);
const _: () = assert!(std::mem::size_of::<CutTransition>() == 40);
const _: () = assert!(std::mem::offset_of!(CutTransition, operator) == 36);

// ============================================================================
// 3. PILLAR THREE: MULTI-TRACK TIMELINE & MODULATION BUS (Time & Sound)
// ============================================================================
// INDUSTRY PRACTICES MAPPED:
//   - Disney Storyboard & Story Reel: Locking ordered visual panels against a
//     master soundtrack clock before final rendering.
//   - OpenTimelineIO (OTIO) & Edit Decision Lists: Representing a multi-track
//     edit as lightweight, portable structural metadata rather than baked video.
//   - DAW Control Voltage (CV) / Automation Routing: Using audio stems as
//     decoupled modulation sources that drive downstream parameters.
//
// WHY THIS PILLAR EXISTS:
//   A true film timeline requires parallel audio tracks (dialogue, foley,
//   music) and layered visual tracks (A-roll, B-roll, split-screens). Decoupling
//   audio curves via `ModulationPatch` lets you swap out a song and watch the
//   entire edit automatically re-time and re-modulate without manual re-cutting.

/// Decomposed audio stem lane sitting on the master timeline.
/// Accepts external audio files (`asset_id`, a row of the asset table) alongside extracted beat
/// transients and energy curves.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct AudioTrack {
    /// When each sound starts, in ms.
    pub transients_ms: [u64; MAX_TRANSIENTS], // Offset 0..8192 (8192 bytes)
    /// Loudness over time.
    pub energy_envelope: [CurvePoint; MAX_ENVELOPE_POINTS], // Offset 8192..16384 (8192 bytes)
    /// Dissonance against resolution over time.
    pub harmonic_tension_curve: [CurvePoint; MAX_ENVELOPE_POINTS], // Offset 16384..24576 (8192 bytes)
    /// Where the track starts on the master clock, in ms.
    pub timeline_offset_ms: u64, // Offset 24576..24584 (8 bytes)
    /// `0.0` for non-rhythmic dialogue/ambient stems.
    pub bpm: f32, // Offset 24584..24588 (4 bytes)
    /// 0.0 when not chosen: unity gain.
    pub gain: f32, // Offset 24588..24592 (4 bytes)
    /// How many of `transients_ms` are in use.
    pub transients_count: u32, // Offset 24592..24596 (4 bytes)
    /// How many of `energy_envelope` are in use.
    pub energy_envelope_count: u32, // Offset 24596..24600 (4 bytes)
    /// How many of `harmonic_tension_curve` are in use.
    pub harmonic_tension_count: u32, // Offset 24600..24604 (4 bytes)
    /// What the track carries: one of the ROLE_ consts, 0 when not chosen.
    pub role: u8, // Offset 24604..24605 (1 byte)
    /// Unused.
    pub _pad: [u8; 3], // Offset 24605..24608 (3 bytes)
    /// This track's id.
    pub id: NodeId, // Offset 24608..24624 (16 bytes)
    /// The track's sound file: the id of its row in the asset table. `NodeId::NIL` when it has none.
    pub asset_id: NodeId, // Offset 24624..24640 (16 bytes)
    /// Unused: the rest of the 256 bytes the file's address took, kept so no offset after it moves.
    pub _pad_2: [u8; 240], // Offset 24640..24880 (240 bytes)
}

impl AudioTrack {
    pub const ROLE_MUSIC_STEM: u8 = 1;
    pub const ROLE_DIALOGUE_VOCAL: u8 = 2;
    pub const ROLE_FOLEY_SFX: u8 = 3;
    pub const ROLE_ROOM_TONE: u8 = 4;
}

/// Virtual patch cable routing an `AudioTrack` signal into any Pillar 1 or
/// Pillar 2 parameter without permanently binding the visuals to one audio file.
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct ModulationPatch {
    /// Array index when targeting `cuts[i]`.
    pub target_index: u32, // Offset 0..4 (4 bytes)
    /// Modulation depth / multiplier.
    pub gain: f32, // Offset 4..8 (4 bytes)
    /// The `AudioTrack` the signal comes from.
    pub source_track_id: NodeId, // Offset 8..24 (16 bytes)
    /// The scene, entity or shot the signal drives.
    pub target_node_id: NodeId, // Offset 24..40 (16 bytes)
    /// The audio signal taken: one of the SRC_ consts, 0 when not chosen.
    pub source: u8, // Offset 40..41 (1 byte)
    /// The parameter driven: one of the TARGET_ consts, 0 when not chosen.
    pub target_kind: u8, // Offset 41..42 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 42..44 (2 bytes)
}

impl ModulationPatch {
    // Audio Signal Extractors
    pub const SRC_TRANSIENT_SPIKE: u8 = 1; // Kicks, snares, impacts
    pub const SRC_ENERGY_ENVELOPE: u8 = 2; // RMS loudness / sub-bass pressure
    pub const SRC_HARMONIC_TENSION: u8 = 3; // Dissonance vs. resolution
    pub const SRC_VOCAL_FORMANT: u8 = 4; // Speech cadence and intensity

    // Modulatable Visual & Physical Targets
    pub const TARGET_ENV_ATMOSPHERE_DENSITY: u8 = 1;
    pub const TARGET_WORLD_GRAVITY_Z: u8 = 2;
    pub const TARGET_ENTITY_KINETIC_ENERGY: u8 = 3;
    pub const TARGET_SHOT_FOCAL_LENGTH: u8 = 4;
    pub const TARGET_SHOT_HANDHELD_JITTER: u8 = 5;
    pub const TARGET_SHOT_TIME_SCALE: u8 = 6;
    pub const TARGET_TRIGGER_METRIC_CUT: u8 = 7;
}

/// Places a `ShotNode` onto the master Story Reel clock across parallel visual
/// tracks (`visual_track_index`: `0` = primary A-roll, `1+` = B-roll / overlays).
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct ReelSlot {
    /// Where the shot starts on the master clock, in ms.
    pub reel_start_ms: u64, // Offset 0..8 (8 bytes)
    /// How long the shot runs on the master clock, in ms.
    pub duration_ms: u64, // Offset 8..16 (8 bytes)
    /// 0.0 when not chosen: fully opaque.
    pub opacity: f32, // Offset 16..20 (4 bytes)
    /// 0 = primary A-roll, 1+ = B-roll / overlays.
    pub visual_track_index: u8, // Offset 20..21 (1 byte)
    /// How it sits over the track below: one of the BLEND_ consts, 0 when not chosen.
    pub blend_mode: u8, // Offset 21..22 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 22..24 (2 bytes)
    /// The `ShotNode` placed here.
    pub shot_id: NodeId, // Offset 24..40 (16 bytes)
}

impl ReelSlot {
    pub const BLEND_NORMAL: u8 = 1;
    pub const BLEND_ADDITIVE: u8 = 2;
    pub const BLEND_MULTIPLY: u8 = 3;
    pub const BLEND_SPLIT_SCREEN_LEFT: u8 = 4;
    pub const BLEND_SPLIT_SCREEN_RIGHT: u8 = 5;
    pub const BLEND_PIP: u8 = 6; // Picture-in-Picture overlay
}

const _: () = assert!(std::mem::size_of::<AudioTrack>() == 24_880);
const _: () = assert!(std::mem::offset_of!(AudioTrack, energy_envelope) == 8_192);
const _: () = assert!(std::mem::offset_of!(AudioTrack, harmonic_tension_curve) == 16_384);
const _: () = assert!(std::mem::offset_of!(AudioTrack, timeline_offset_ms) == 24_576);
const _: () = assert!(std::mem::offset_of!(AudioTrack, id) == 24_608);
const _: () = assert!(std::mem::offset_of!(AudioTrack, asset_id) == 24_624);
const _: () = assert!(std::mem::offset_of!(AudioTrack, _pad_2) == 24_640);
const _: () = assert!(std::mem::size_of::<ModulationPatch>() == 44);
const _: () = assert!(std::mem::offset_of!(ModulationPatch, source) == 40);
const _: () = assert!(std::mem::size_of::<ReelSlot>() == 40);
const _: () = assert!(std::mem::offset_of!(ReelSlot, shot_id) == 24);

// ============================================================================
// 4. THE MASTER ARTIFACT (Portable, Style-Agnostic, Self-Contained Goldmine)
// ============================================================================
// WHY THIS STRUCT IS THE PRODUCT:
//   1. Infinite Derivatives: Flipping `default_skin` or `aspect_ratio` renders
//      an unrecognizable visual artifact with identical causality and pacing.
//   2. Creative Synthesis Lineage: Citing `base_storyboard_ids` lets the Invoker
//      synthesize structural patterns from multiple reference boards with your
//      sparse inputs into concrete, self-contained arrays—so playback never
//      depends on external files being present.

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Storyboard64 {
    /// Copy of the Storyboard's `id`.
    pub id: NodeId, // Offset 0..16 (16 bytes)
    /// Copy of the Storyboard's `scenes_count`.
    pub scenes_count: u32, // Offset 16..20 (4 bytes)
    /// Copy of the Storyboard's `shots_count`.
    pub shots_count: u32, // Offset 20..24 (4 bytes)
    /// Copy of the Storyboard's `cuts_count`.
    pub cuts_count: u32, // Offset 24..28 (4 bytes)
    /// Copy of the Storyboard's `reel_count`.
    pub reel_count: u32, // Offset 28..32 (4 bytes)
    /// Copy of the Storyboard's `audio_tracks_count`.
    pub audio_tracks_count: u32, // Offset 32..36 (4 bytes)
    /// Copy of the Storyboard's `patchbay_count`.
    pub patchbay_count: u32, // Offset 36..40 (4 bytes)
    /// Copy of the Storyboard's `default_skin`.
    pub default_skin: u8, // Offset 40..41 (1 byte)
    /// Copy of the Storyboard's `aspect_ratio`.
    pub aspect_ratio: u8, // Offset 41..42 (1 byte)
    /// Unused.
    pub _pad: [u8; 22], // Offset 42..64 (22 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Storyboard {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Storyboard64, // Offset 0..64 (64 bytes)
    /// This storyboard's id.
    pub id: NodeId, // Offset 64..80 (16 bytes)
    /// The locations.
    pub scenes: [Scene; MAX_SCENES], // Offset 80..251856 (251776 bytes)
    /// The camera setups.
    pub shots: [ShotNode; MAX_SHOTS], // Offset 251856..280528 (28672 bytes)
    /// The shots placed on the master clock.
    pub reel: [ReelSlot; MAX_REEL_SLOTS], // Offset 280528..301008 (20480 bytes)
    /// The audio lanes.
    pub audio_tracks: [AudioTrack; MAX_AUDIO_TRACKS], // Offset 301008..500048 (199040 bytes)
    /// How the shots join.
    pub cuts: [CutTransition; MAX_CUTS], // Offset 500048..505168 (5120 bytes)
    /// The routes from audio signals to parameters.
    pub patchbay: [ModulationPatch; MAX_PATCHES], // Offset 505168..507984 (2816 bytes)
    /// Creative lineage / style-synthesis references (`NodeId::NIL` if unused).
    /// Purely declarative: carries no mechanical merge rules in the schema,
    /// allowing the external Invoker to analyze these boards and synthesize
    /// their structural patterns with this Storyboard's explicit inputs.
    pub base_storyboard_ids: [NodeId; MAX_BASE_STORYBOARDS], // Offset 507984..508112 (128 bytes)
    /// How many of `base_storyboard_ids` are in use.
    pub base_storyboards_count: u32, // Offset 508112..508116 (4 bytes)
    /// How many of `scenes` are in use.
    pub scenes_count: u32, // Offset 508116..508120 (4 bytes)
    /// How many of `shots` are in use.
    pub shots_count: u32, // Offset 508120..508124 (4 bytes)
    /// How many of `cuts` are in use.
    pub cuts_count: u32, // Offset 508124..508128 (4 bytes)
    /// How many of `reel` are in use.
    pub reel_count: u32, // Offset 508128..508132 (4 bytes)
    /// How many of `audio_tracks` are in use.
    pub audio_tracks_count: u32, // Offset 508132..508136 (4 bytes)
    /// How many of `patchbay` are in use.
    pub patchbay_count: u32, // Offset 508136..508140 (4 bytes)
    /// The rendering skin: one of the SKIN_ consts, 0 when not chosen.
    pub default_skin: u8, // Offset 508140..508141 (1 byte)
    /// The frame's shape: one of the ASPECT_ consts, 0 when not chosen.
    pub aspect_ratio: u8, // Offset 508141..508142 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 508142..508144 (2 bytes)
}

impl Storyboard {
    // Decoupled Aesthetic Rendering Skins
    pub const SKIN_PREVIS_GREYBOX: u8 = 1; // Instant structural/timing preview
    pub const SKIN_PHOTOREAL_35MM: u8 = 2;
    pub const SKIN_GRITTY_16MM_HANDHELD: u8 = 3;
    pub const SKIN_CEL_SHADED_ANIME: u8 = 4;
    pub const SKIN_BRUTALIST_MONOCHROME: u8 = 5;
    pub const SKIN_ARCHIVAL_VHS: u8 = 6;
    pub const SKIN_ARCHIVAL_8MM: u8 = 7;

    // Frame Aspect Ratios
    pub const ASPECT_16_9: u8 = 1; // Standard widescreen
    pub const ASPECT_9_16: u8 = 2; // Vertical social / reels
    pub const ASPECT_4_3: u8 = 3; // Classic documentary / archival
    pub const ASPECT_2_39_1: u8 = 4; // Anamorphic cinema
}

impl Row for Storyboard {
    type First64 = Storyboard64;

    /// Zeroes the first 64 bytes, then copies the id, the six counts, the skin and the aspect ratio into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Storyboard64::new_zeroed();
        self._64.id.bytes = self.id.bytes;
        self._64.scenes_count = self.scenes_count;
        self._64.shots_count = self.shots_count;
        self._64.cuts_count = self.cuts_count;
        self._64.reel_count = self.reel_count;
        self._64.audio_tracks_count = self.audio_tracks_count;
        self._64.patchbay_count = self.patchbay_count;
        self._64.default_skin = self.default_skin;
        self._64.aspect_ratio = self.aspect_ratio;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Storyboard64>() == 64);
const _: () = assert!(std::mem::size_of::<Storyboard>() == 508_144);
const _: () = assert!(std::mem::offset_of!(Storyboard, _64) == 0);
const _: () = assert!(std::mem::offset_of!(Storyboard, id) == 64);
const _: () = assert!(std::mem::offset_of!(Storyboard, scenes) == 80);
const _: () = assert!(std::mem::offset_of!(Storyboard, shots) == 251_856);
const _: () = assert!(std::mem::offset_of!(Storyboard, reel) == 280_528);
const _: () = assert!(std::mem::offset_of!(Storyboard, audio_tracks) == 301_008);
const _: () = assert!(std::mem::offset_of!(Storyboard, cuts) == 500_048);
const _: () = assert!(std::mem::offset_of!(Storyboard, patchbay) == 505_168);
const _: () = assert!(std::mem::offset_of!(Storyboard, base_storyboard_ids) == 507_984);
const _: () = assert!(std::mem::offset_of!(Storyboard, base_storyboards_count) == 508_112);
const _: () = assert!(std::mem::offset_of!(Storyboard, scenes_count) == 508_116);
const _: () = assert!(std::mem::offset_of!(Storyboard, default_skin) == 508_140);

impl Stored for Storyboard {
    const FILE: &'static str = "storyboard";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}

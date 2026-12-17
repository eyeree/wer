//! Closed 20-face World Loom experiment and host boundary for Stage 0B.
//!
//! This crate stops before Visualization. It owns canonical integer Model
//! outputs and one-traveler update semantics, but no renderer or platform API.

use core::fmt;
use loom_core::{
    IntentTerm, Mass, MeasureKind, NormalizedIntent, StatePacket, StateRoot, MASS_ONE,
};
use loom_transport::{
    advance, probe, select, step_profile, verify_certificate, CompleteProbe, EgressMode,
    EgressStepProfileId, ProbeOutcome, SegmentCertificate, SelectedEgressPlan, UnresolvedReason,
    STAGE_0_STEP_PROFILE_ID,
};
use sha2::{Digest, Sha256};

/// Number of triangular faces in the closed Stage 0B planet.
pub const FACE_COUNT: usize = 20;
/// Barycentric fixed-point unit.
pub const BARYCENTRIC_ONE: u32 = 1 << 16;
/// Egress micro-length granted by one millimetre of physical travel.
pub const CREDIT_PER_MILLIMETRE: u64 = 1;
/// Greatest Stage 0B adjacent change of one impression-eligible Q24 value.
pub const MAX_OBSERVABLE_DELTA: u32 = MASS_ONE / 64;
/// Greatest number of faces changed by one toy-profile step.
pub const MAX_CHANGED_FACES: usize = 9;
/// Greatest number of threshold events in one toy-profile step.
pub const MAX_TRANSITION_EVENTS: usize = 4;

// Standard combinatorial icosahedron. Geometry is deliberately deferred.
const FACE_VERTICES: [[u8; 3]; FACE_COUNT] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// Canonical face id.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct FaceId(u8);

impl FaceId {
    /// Construct a checked face id.
    pub const fn new(value: u8) -> Result<Self, WorldError> {
        if value < FACE_COUNT as u8 {
            Ok(Self(value))
        } else {
            Err(WorldError::FaceOutOfRange)
        }
    }

    /// Integer face index.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Return the three neighboring faces in ascending id order.
#[must_use]
pub fn neighbors(face: FaceId) -> [FaceId; 3] {
    let vertices = FACE_VERTICES[usize::from(face.get())];
    let mut result = [FaceId(0); 3];
    let mut count = 0;
    for (index, candidate) in FACE_VERTICES.iter().enumerate() {
        if index == usize::from(face.get()) {
            continue;
        }
        let shared = vertices
            .iter()
            .filter(|vertex| candidate.contains(vertex))
            .count();
        if shared == 2 {
            result[count] = FaceId(index as u8);
            count += 1;
        }
    }
    debug_assert_eq!(count, 3);
    result
}

/// Exact Stage 0B position on a face.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlanetPosition {
    /// Containing face.
    pub face: FaceId,
    /// First barycentric coordinate in Q16.
    pub u: u32,
    /// Second barycentric coordinate in Q16.
    pub v: u32,
    /// Altitude in centimetres.
    pub altitude_cm: i32,
}

impl PlanetPosition {
    /// Validate an exact face-local position.
    pub const fn new(face: FaceId, u: u32, v: u32, altitude_cm: i32) -> Result<Self, WorldError> {
        if u > BARYCENTRIC_ONE || v > BARYCENTRIC_ONE || u.saturating_add(v) > BARYCENTRIC_ONE {
            Err(WorldError::BarycentricOutOfRange)
        } else {
            Ok(Self {
                face,
                u,
                v,
                altitude_cm,
            })
        }
    }
}

/// Canonical physical movement supplied once to a host update.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TravelerPathSegment {
    /// Authoritative pre-update position.
    pub start: PlanetPosition,
    /// Authoritative post-update position.
    pub end: PlanetPosition,
    /// Quantized spherical surface length.
    pub distance_mm: u64,
}

impl TravelerPathSegment {
    /// Validate locality and zero-distance identity.
    pub fn validate(self) -> Result<(), WorldError> {
        if self.distance_mm == 0 && self.start != self.end {
            return Err(WorldError::InvalidZeroSegment);
        }
        if self.start.face != self.end.face && !neighbors(self.start.face).contains(&self.end.face)
        {
            return Err(WorldError::NonAdjacentSegment);
        }
        Ok(())
    }
}

/// One tiny canonical face realization.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FaceSample {
    /// Face address.
    pub face: FaceId,
    /// Material field sample, Q24.
    pub material: u32,
    /// Two-atom habitat measure summing exactly to Q24 one.
    pub habitat: [u32; 2],
    /// Organism trait sample, Q24.
    pub organism_trait: u32,
}

/// Complete coarse fallback required before a Stage 0B step can commit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RealizationClosure {
    /// Packet realized by this closure.
    pub state_root: StateRoot,
    /// All tiny-planet faces in canonical order.
    pub faces: [FaceSample; FACE_COUNT],
    /// Content digest of the complete fallback payload.
    pub closure_root: [u8; 32],
}

impl RealizationClosure {
    fn for_packet(packet: &StatePacket) -> Self {
        let faces = realize(packet);
        let mut digest = Sha256::new();
        digest.update(b"loom-world-0b-fallback-v2");
        digest.update(packet.root());
        for face in faces {
            digest.update([face.face.get()]);
            let mut bytes = Vec::new();
            encode_sample(&mut bytes, face);
            digest.update(bytes);
        }
        Self {
            state_root: packet.root(),
            faces,
            closure_root: digest.finalize().into(),
        }
    }

    fn verify(&self) -> bool {
        let mut digest = Sha256::new();
        digest.update(b"loom-world-0b-fallback-v2");
        digest.update(self.state_root);
        for (index, face) in self.faces.iter().copied().enumerate() {
            if usize::from(face.face.get()) != index {
                return false;
            }
            digest.update([face.face.get()]);
            let mut bytes = Vec::new();
            encode_sample(&mut bytes, face);
            digest.update(bytes);
        }
        <[u8; 32]>::from(digest.finalize()) == self.closure_root
    }
}

/// Realize the complete tiny planet in canonical face order.
#[must_use]
pub fn realize(packet: &StatePacket) -> [FaceSample; FACE_COUNT] {
    core::array::from_fn(|index| realize_face(packet, FaceId(index as u8)))
}

fn realize_face(packet: &StatePacket, face: FaceId) -> FaceSample {
    let material_bias = packet.mass(MeasureKind::Material, 0, face.get() % 8).raw();
    let trait_bias = packet.mass(MeasureKind::Trait, 0, face.get() % 8).raw();
    let material_noise = sample_q24(b"material", face);
    let habitat_noise = sample_q24(b"habitat", face);
    let trait_noise = sample_q24(b"organism-trait", face);
    let material = average_q24(material_bias, material_noise);
    let habitat_a = average_q24(trait_bias, habitat_noise);
    let organism_trait = average_q24(trait_bias, trait_noise);
    FaceSample {
        face,
        material,
        habitat: [habitat_a, MASS_ONE - habitat_a],
        organism_trait,
    }
}

fn average_q24(a: u32, b: u32) -> u32 {
    ((u64::from(a) + u64::from(b)) / 2) as u32
}

fn sample_q24(channel: &[u8], face: FaceId) -> u32 {
    let mut digest = Sha256::new();
    // The innovation thread is constitution-independent. Packet measures bias
    // these fixed samples smoothly, so a small certified packet step cannot
    // resample unrelated faces merely because the State root changed.
    digest.update(b"loom-world-0b-innovation-v2");
    digest.update(channel);
    digest.update([face.get()]);
    let bytes: [u8; 32] = digest.finalize().into();
    u32::from_be_bytes(bytes[..4].try_into().expect("four digest bytes")) & (MASS_ONE - 1)
}

/// Interaction target in the tiny closed world.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Subject {
    /// Conserved material atom.
    Material(u8),
    /// Habitat trait atom.
    Habitat(u8),
    /// Organism trait atom.
    OrganismTrait(u8),
}

/// Stage 0B influence vocabulary.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Influence {
    Accentuate,
    Repress,
    Hold,
}

/// One order-independent player interaction.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Interaction {
    /// Semantic subject.
    pub subject: Subject,
    /// Direction or preservation request.
    pub influence: Influence,
    /// Q24 control magnitude before weight.
    pub amount: u32,
    /// Nonnegative importance.
    pub weight: u16,
}

/// Lower interactions to the Stage 0A canonical intent surface.
pub fn lower_interactions(interactions: &[Interaction]) -> Result<NormalizedIntent, WorldError> {
    let mut canonical = interactions.to_vec();
    canonical.sort();
    canonical.dedup();
    let mut terms = Vec::new();
    for interaction in &canonical {
        if interaction.amount > MASS_ONE {
            return Err(WorldError::InteractionOutOfRange);
        }
        let (kind, atom) = subject_address(interaction.subject)?;
        let mut delta =
            match interaction.influence {
                Influence::Accentuate => i32::try_from(interaction.amount)
                    .map_err(|_| WorldError::InteractionOutOfRange)?,
                Influence::Repress => -i32::try_from(interaction.amount)
                    .map_err(|_| WorldError::InteractionOutOfRange)?,
                Influence::Hold => 0,
            };
        if interaction.influence != Influence::Hold
            && canonical.iter().any(|other| {
                other.subject == interaction.subject && other.influence == Influence::Hold
            })
        {
            delta /= 4;
        }
        terms.push(IntentTerm {
            id: interaction_id(*interaction),
            kind,
            level: 0,
            atom,
            delta,
            weight: interaction.weight,
        });
    }
    NormalizedIntent::normalize(terms).map_err(|_| WorldError::InvalidIntent)
}

fn subject_address(subject: Subject) -> Result<(MeasureKind, u8), WorldError> {
    let (kind, atom) = match subject {
        Subject::Material(atom) => (MeasureKind::Material, atom),
        Subject::Habitat(atom) | Subject::OrganismTrait(atom) => (MeasureKind::Trait, atom),
    };
    if atom >= 64 {
        Err(WorldError::InteractionOutOfRange)
    } else {
        Ok((kind, atom))
    }
}

fn interaction_id(interaction: Interaction) -> u64 {
    let mut digest = Sha256::new();
    digest.update(b"loom-world-0b-interaction-v1");
    let (subject, atom) = match interaction.subject {
        Subject::Material(a) => (0, a),
        Subject::Habitat(a) => (1, a),
        Subject::OrganismTrait(a) => (2, a),
    };
    digest.update([subject, atom, interaction.influence as u8]);
    digest.update(interaction.amount.to_be_bytes());
    digest.update(interaction.weight.to_be_bytes());
    let bytes: [u8; 32] = digest.finalize().into();
    u64::from_be_bytes(bytes[..8].try_into().expect("eight digest bytes"))
}

/// One identity face correspondence for the unrefined planet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FaceChange {
    pub face: FaceId,
    pub before: FaceSample,
    pub after: FaceSample,
}

/// Threshold event exposed to a future Visualization.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TransitionEvent {
    Birth(FaceId),
    Death(FaceId),
}

/// Complete bounded Stage 0B transition description.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransitionPlan {
    pub source_root: StateRoot,
    pub destination_root: StateRoot,
    pub mode_id: [u8; 32],
    pub step_profile: EgressStepProfileId,
    pub step_certificate: SegmentCertificate,
    pub total_length: u64,
    pub max_observable_delta: u32,
    pub fallback_root: [u8; 32],
    pub correspondences: [(FaceId, FaceId); FACE_COUNT],
    pub changes: Vec<FaceChange>,
    pub events: Vec<TransitionEvent>,
}

impl TransitionPlan {
    /// Stable replay payload for parity and later presentation tests.
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"LWTP");
        bytes.extend_from_slice(&self.source_root);
        bytes.extend_from_slice(&self.destination_root);
        bytes.extend_from_slice(&self.mode_id);
        bytes.extend_from_slice(&self.step_profile.raw().to_be_bytes());
        let certificate = self.step_certificate.canonical_bytes();
        bytes.extend_from_slice(&(certificate.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&certificate);
        bytes.extend_from_slice(&self.total_length.to_be_bytes());
        bytes.extend_from_slice(&self.max_observable_delta.to_be_bytes());
        bytes.extend_from_slice(&self.fallback_root);
        bytes.push(self.changes.len() as u8);
        bytes.push(self.events.len() as u8);
        for (before, after) in self.correspondences {
            bytes.extend_from_slice(&[before.get(), after.get()]);
        }
        for change in &self.changes {
            bytes.push(change.face.get());
            encode_sample(&mut bytes, change.before);
            encode_sample(&mut bytes, change.after);
        }
        for event in &self.events {
            match event {
                TransitionEvent::Birth(face) => bytes.extend_from_slice(&[0, face.get()]),
                TransitionEvent::Death(face) => bytes.extend_from_slice(&[1, face.get()]),
            }
        }
        bytes
    }
}

fn transition(source: &StatePacket, mode: &EgressMode) -> Result<TransitionPlan, WorldError> {
    if mode.step_profile != STAGE_0_STEP_PROFILE_ID || step_profile(mode.step_profile).is_none() {
        return Err(WorldError::UnsupportedStepProfile);
    }
    let before = realize(source);
    let fallback = RealizationClosure::for_packet(&mode.endpoint);
    let after = fallback.faces;
    let mut changes = Vec::new();
    let mut events = Vec::new();
    let mut observed_delta = 0;
    for index in 0..FACE_COUNT {
        observed_delta = observed_delta.max(sample_delta(before[index], after[index]));
        if before[index] != after[index] {
            changes.push(FaceChange {
                face: before[index].face,
                before: before[index],
                after: after[index],
            });
        }
        let threshold = MASS_ONE / 2;
        if before[index].organism_trait < threshold && after[index].organism_trait >= threshold {
            events.push(TransitionEvent::Birth(before[index].face));
        }
        if before[index].organism_trait >= threshold && after[index].organism_trait < threshold {
            events.push(TransitionEvent::Death(before[index].face));
        }
    }
    events.sort();
    if observed_delta > MAX_OBSERVABLE_DELTA
        || changes.len() > MAX_CHANGED_FACES
        || events.len() > MAX_TRANSITION_EVENTS
    {
        return Err(WorldError::StepProfileBound);
    }
    Ok(TransitionPlan {
        source_root: source.root(),
        destination_root: mode.endpoint.root(),
        mode_id: mode.mode_id,
        step_profile: mode.step_profile,
        step_certificate: mode.certificate.clone(),
        total_length: mode.path_length,
        max_observable_delta: observed_delta,
        fallback_root: fallback.closure_root,
        correspondences: core::array::from_fn(|index| (FaceId(index as u8), FaceId(index as u8))),
        changes,
        events,
    })
}

fn sample_delta(before: FaceSample, after: FaceSample) -> u32 {
    before
        .material
        .abs_diff(after.material)
        .max(before.habitat[0].abs_diff(after.habitat[0]))
        .max(before.habitat[1].abs_diff(after.habitat[1]))
        .max(before.organism_trait.abs_diff(after.organism_trait))
}

fn encode_sample(bytes: &mut Vec<u8>, sample: FaceSample) {
    bytes.extend_from_slice(&sample.material.to_be_bytes());
    bytes.extend_from_slice(&sample.habitat[0].to_be_bytes());
    bytes.extend_from_slice(&sample.habitat[1].to_be_bytes());
    bytes.extend_from_slice(&sample.organism_trait.to_be_bytes());
}

/// Model-neutral Map input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MapSnapshot {
    pub state_root: StateRoot,
    pub traveler: PlanetPosition,
    pub faces: [FaceSample; FACE_COUNT],
}

/// Integer local tangent descriptor; Visualization chooses actual projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TangentFrame {
    pub face: FaceId,
    pub orientation_code: u8,
}

/// Model-neutral local POV input.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PovSnapshot {
    pub state_root: StateRoot,
    pub traveler: PlanetPosition,
    pub tangent: TangentFrame,
    pub neighborhood: [FaceSample; 4],
}

/// Impression-eligible canonical observable in the tiny world.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observable {
    Material,
    Habitat0,
    Habitat1,
    OrganismTrait,
}

/// Minimal canonical capture proving displayed-packet alignment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Impression {
    pub state_root: StateRoot,
    pub face: FaceId,
    pub observable: Observable,
    pub value: u32,
}

/// One complete but not yet authoritative adjacent world step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedEgressStep {
    pub source_root: StateRoot,
    pub destination: StatePacket,
    pub selected_plan_id: [u8; 32],
    pub step_profile: EgressStepProfileId,
    pub step_certificate: SegmentCertificate,
    pub transition: TransitionPlan,
    pub fallback: RealizationClosure,
    pub consumed_path_length: u64,
}

/// Outputs of one authoritative host update.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HostFrame {
    pub map: MapSnapshot,
    pub pov: PovSnapshot,
    pub transition: Option<TransitionPlan>,
    /// Off-screen next step, if one is ready; Map/POV still name the old root.
    pub prepared: Option<PreparedEgressStep>,
    pub unused_credit: u64,
}

/// One-traveler Stage 0B host state.
#[derive(Clone, Debug)]
pub struct LoomHost {
    packet: StatePacket,
    traveler: PlanetPosition,
    selected: Option<SelectedEgressPlan>,
    prepared: Option<PreparedEgressStep>,
    credit: u64,
}

impl LoomHost {
    /// Start one host at a canonical packet and position.
    pub const fn new(packet: StatePacket, traveler: PlanetPosition) -> Self {
        Self {
            packet,
            traveler,
            selected: None,
            prepared: None,
            credit: 0,
        }
    }
    /// Current canonical state.
    pub const fn packet(&self) -> &StatePacket {
        &self.packet
    }
    /// Current unused travel credit.
    pub const fn credit(&self) -> u64 {
        self.credit
    }
    /// Prepared next step, which is not yet the current or displayed packet.
    pub const fn prepared(&self) -> Option<&PreparedEgressStep> {
        self.prepared.as_ref()
    }
    /// Probe and select one mode by id.
    pub fn plan(
        &mut self,
        intent: &NormalizedIntent,
        mode_id: Option<[u8; 32]>,
        profile: EgressStepProfileId,
    ) -> Result<CompleteProbe, WorldError> {
        let outcome = probe(&self.packet, intent, profile, u64::MAX);
        let ProbeOutcome::Complete(complete) = outcome else {
            let ProbeOutcome::Unresolved(reason) = outcome else {
                unreachable!()
            };
            return Err(WorldError::Unresolved(reason));
        };
        for mode in &complete.modes {
            verify_certificate(&self.packet, intent, mode)
                .map_err(|_| WorldError::InvalidStepCertificate)?;
            if mode.endpoint.root() != self.packet.root() {
                transition(&self.packet, mode)?;
            }
        }
        let selected_id = mode_id.unwrap_or(complete.default_mode_id);
        let selected = select(&complete, &selected_id).ok_or(WorldError::UnknownMode)?;
        // Replacing a plan also cancels its prepared work and plan-specific
        // accumulated credit. The current packet remains unchanged.
        let replaces_active_plan = self.selected.is_some() || self.prepared.is_some();
        self.selected = Some(selected);
        self.prepared = None;
        if replaces_active_plan {
            self.credit = 0;
        }
        Ok(complete)
    }
    /// Apply travel once and prepare at most one step without committing it.
    pub fn update(&mut self, segment: TravelerPathSegment) -> Result<HostFrame, WorldError> {
        segment.validate()?;
        if segment.start != self.traveler {
            return Err(WorldError::TravelerDiscontinuity);
        }
        if self.selected.is_some() || self.prepared.is_some() {
            self.credit = self
                .credit
                .checked_add(
                    segment
                        .distance_mm
                        .checked_mul(CREDIT_PER_MILLIMETRE)
                        .ok_or(WorldError::CreditOverflow)?,
                )
                .ok_or(WorldError::CreditOverflow)?;
        }
        self.traveler = segment.end;
        if self.prepared.is_none() {
            if let Some(selected) = self.selected.as_ref() {
                let result = advance(&self.packet, selected, self.credit);
                if let Some(segment) = result.prepared {
                    if segment.destination.root() == self.packet.root() {
                        self.selected = None;
                        self.credit = 0;
                    } else {
                        let fallback = RealizationClosure::for_packet(&segment.destination);
                        let transition = transition(&self.packet, &selected.mode)?;
                        if transition.fallback_root != fallback.closure_root {
                            return Err(WorldError::InvalidFallback);
                        }
                        self.prepared = Some(PreparedEgressStep {
                            source_root: segment.source_root,
                            destination: segment.destination,
                            selected_plan_id: segment.selected_plan_id,
                            step_profile: segment.step_profile,
                            step_certificate: segment.certificate,
                            transition,
                            fallback,
                            consumed_path_length: segment.consumed_path_length,
                        });
                    }
                }
            }
        }
        Ok(self.frame(None, None))
    }
    /// Atomically publish one prepared packet and its impression-bearing DTOs.
    pub fn commit_prepared(&mut self) -> Result<HostFrame, WorldError> {
        let prepared = self.prepared.as_ref().ok_or(WorldError::NoPreparedStep)?;
        if prepared.source_root != self.packet.root()
            || prepared.destination.root() != prepared.transition.destination_root
            || prepared.transition.source_root != self.packet.root()
            || prepared.transition.step_profile != prepared.step_profile
            || prepared.transition.step_certificate != prepared.step_certificate
            || prepared.transition.fallback_root != prepared.fallback.closure_root
            || prepared.fallback.state_root != prepared.destination.root()
            || !prepared.fallback.verify()
            || self.credit < prepared.consumed_path_length
            || self
                .selected
                .as_ref()
                .is_none_or(|selected| selected.selected_plan_id != prepared.selected_plan_id)
        {
            return Err(WorldError::InvalidPreparedStep);
        }
        let prepared = self.prepared.take().expect("checked prepared step");
        self.credit -= prepared.consumed_path_length;
        self.packet = prepared.destination;
        self.selected = None;
        Ok(self.frame(Some(prepared.transition), Some(prepared.fallback.faces)))
    }
    /// Cancel all uncommitted plan work and its plan-specific credit.
    pub fn cancel_prepared(&mut self) {
        self.prepared = None;
        self.selected = None;
        self.credit = 0;
    }
    /// Capture one canonical value from the currently displayed packet.
    #[must_use]
    pub fn capture(&self, observable: Observable) -> Impression {
        let sample = realize_face(&self.packet, self.traveler.face);
        let value = match observable {
            Observable::Material => sample.material,
            Observable::Habitat0 => sample.habitat[0],
            Observable::Habitat1 => sample.habitat[1],
            Observable::OrganismTrait => sample.organism_trait,
        };
        Impression {
            state_root: self.packet.root(),
            face: self.traveler.face,
            observable,
            value,
        }
    }
    /// Read presentation inputs without mutating Model or travel state.
    #[must_use]
    pub fn snapshot(&self) -> HostFrame {
        self.frame(None, None)
    }
    fn frame(
        &self,
        transition_plan: Option<TransitionPlan>,
        prepared_faces: Option<[FaceSample; FACE_COUNT]>,
    ) -> HostFrame {
        let faces = prepared_faces.unwrap_or_else(|| realize(&self.packet));
        let current = usize::from(self.traveler.face.get());
        let adjacent = neighbors(self.traveler.face);
        let neighborhood = [
            faces[current],
            faces[usize::from(adjacent[0].get())],
            faces[usize::from(adjacent[1].get())],
            faces[usize::from(adjacent[2].get())],
        ];
        HostFrame {
            map: MapSnapshot {
                state_root: self.packet.root(),
                traveler: self.traveler,
                faces,
            },
            pov: PovSnapshot {
                state_root: self.packet.root(),
                traveler: self.traveler,
                tangent: TangentFrame {
                    face: self.traveler.face,
                    orientation_code: self.traveler.face.get(),
                },
                neighborhood,
            },
            transition: transition_plan,
            prepared: self.prepared.clone(),
            unused_credit: self.credit,
        }
    }
}

/// Stage 0B bounded failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorldError {
    FaceOutOfRange,
    BarycentricOutOfRange,
    InvalidZeroSegment,
    NonAdjacentSegment,
    TravelerDiscontinuity,
    InteractionOutOfRange,
    InvalidIntent,
    CreditOverflow,
    UnknownMode,
    UnsupportedStepProfile,
    StepProfileBound,
    InvalidStepCertificate,
    InvalidFallback,
    NoPreparedStep,
    InvalidPreparedStep,
    Unresolved(UnresolvedReason),
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for WorldError {}

/// Frozen source used by native and wasm Stage 0B checks.
pub fn fixture() -> Result<(StatePacket, PlanetPosition, NormalizedIntent), WorldError> {
    let packet = StatePacket::normalize(
        vec![loom_core::AtomEntry {
            kind: MeasureKind::Material,
            level: 0,
            atom: 0,
            mass: Mass::ONE,
        }],
        Mass::ONE,
        Mass::ONE,
    )
    .map_err(|_| WorldError::InvalidIntent)?;
    let position =
        PlanetPosition::new(FaceId::new(0)?, BARYCENTRIC_ONE / 3, BARYCENTRIC_ONE / 3, 0)?;
    let intent = lower_interactions(&[
        Interaction {
            subject: Subject::Material(3),
            influence: Influence::Accentuate,
            amount: MASS_ONE / 4,
            weight: 2,
        },
        Interaction {
            subject: Subject::OrganismTrait(5),
            influence: Influence::Accentuate,
            amount: MASS_ONE / 3,
            weight: 2,
        },
    ])?;
    Ok((packet, position, intent))
}

/// Digest of the frozen topology, realization, host, and transition fixture.
pub fn parity_digest() -> Result<[u8; 32], WorldError> {
    let (packet, position, intent) = fixture()?;
    let mut host = LoomHost::new(packet, position);
    let complete = host.plan(&intent, None, STAGE_0_STEP_PROFILE_ID)?;
    let prepared_frame = host.update(TravelerPathSegment {
        start: position,
        end: position,
        distance_mm: complete.modes[0].path_length,
    })?;
    let capture = host.capture(Observable::OrganismTrait);
    let prepared = host.prepared().ok_or(WorldError::NoPreparedStep)?.clone();
    let frame = host.commit_prepared()?;
    let mut digest = Sha256::new();
    digest.update(b"loom-world-0b-parity-v2");
    digest.update(STAGE_0_STEP_PROFILE_ID.raw().to_be_bytes());
    digest.update(prepared_frame.map.state_root);
    digest.update(prepared.destination.root());
    digest.update(prepared.fallback.closure_root);
    digest.update(prepared.transition.canonical_bytes());
    digest.update(capture.state_root);
    digest.update([capture.face.get(), capture.observable as u8]);
    digest.update(capture.value.to_be_bytes());
    for face in frame.map.faces {
        digest.update([face.face.get()]);
        let mut bytes = Vec::new();
        encode_sample(&mut bytes, face);
        digest.update(bytes);
        for neighbor in neighbors(face.face) {
            digest.update([neighbor.get()]);
        }
    }
    digest.update(frame.map.state_root);
    digest.update(frame.pov.state_root);
    digest.update(frame.pov.traveler.u.to_be_bytes());
    digest.update(frame.pov.traveler.v.to_be_bytes());
    digest.update(
        frame
            .transition
            .expect("a full fixture segment commits")
            .canonical_bytes(),
    );
    Ok(digest.finalize().into())
}

/// Frozen native/wasm Stage 0B vector.
#[must_use]
pub fn frozen_parity_vector_matches() -> bool {
    parity_digest().ok()
        == Some([
            0x5d, 0xcd, 0xed, 0x27, 0xb7, 0x64, 0x99, 0xff, 0x86, 0xd1, 0xa4, 0x60, 0x8d, 0xec,
            0xe3, 0xc5, 0x49, 0x53, 0x83, 0x4b, 0xf8, 0xea, 0x87, 0x59, 0x14, 0x49, 0x50, 0x97,
            0xdb, 0x15, 0x6b, 0xcd,
        ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topology_is_closed_symmetric_and_has_thirty_edges() {
        let mut edges = 0;
        for raw in 0..FACE_COUNT as u8 {
            let face = FaceId::new(raw).unwrap();
            let adjacent = neighbors(face);
            assert!(adjacent.windows(2).all(|pair| pair[0] < pair[1]));
            for other in adjacent {
                assert!(neighbors(other).contains(&face));
                if face < other {
                    edges += 1;
                }
            }
        }
        assert_eq!(edges, 30);
    }

    #[test]
    fn travel_without_a_selected_plan_never_mints_egress_credit() {
        let (packet, position, _) = fixture().unwrap();
        let mut host = LoomHost::new(packet, position);
        let frame = host
            .update(TravelerPathSegment {
                start: position,
                end: position,
                distance_mm: 10_000,
            })
            .unwrap();
        assert_eq!(host.credit(), 0);
        assert_eq!(frame.unused_credit, 0);
        assert!(frame.prepared.is_none());
    }

    #[test]
    fn prepare_keeps_old_authority_then_commit_switches_both_views() {
        let (packet, position, intent) = fixture().unwrap();
        let source_root = packet.root();
        let mut host = LoomHost::new(packet, position);
        let complete = host.plan(&intent, None, STAGE_0_STEP_PROFILE_ID).unwrap();
        assert_eq!(complete.modes.len(), 2);
        assert_ne!(
            complete.modes[0].endpoint.root(),
            complete.modes[1].endpoint.root()
        );
        let distance = complete.modes[0].path_length;
        let prepared_frame = host
            .update(TravelerPathSegment {
                start: position,
                end: position,
                distance_mm: distance,
            })
            .unwrap();
        assert_eq!(prepared_frame.map.state_root, source_root);
        assert_eq!(prepared_frame.pov.state_root, source_root);
        assert!(prepared_frame.transition.is_none());
        let prepared = prepared_frame.prepared.unwrap();
        assert_ne!(prepared.destination.root(), source_root);
        let capture = host.capture(Observable::Material);
        assert_eq!(capture.state_root, source_root);
        assert_eq!(
            capture.value,
            prepared_frame.map.faces[usize::from(position.face.get())].material
        );
        for _ in 0..3 {
            let stalled = host.snapshot();
            assert_eq!(stalled.map.state_root, source_root);
            assert_eq!(stalled.pov.state_root, source_root);
            assert!(stalled.prepared.is_some());
        }

        let frame = host.commit_prepared().unwrap();
        assert_eq!(frame.map.state_root, frame.pov.state_root);
        assert_eq!(frame.map.traveler, frame.pov.traveler);
        assert_eq!(
            host.capture(Observable::Material).state_root,
            frame.map.state_root
        );
        let plan = frame.transition.unwrap();
        assert_eq!(plan.correspondences.len(), FACE_COUNT);
        assert!(!plan.changes.is_empty());
        assert_eq!(plan.destination_root, frame.map.state_root);
        assert!(plan.max_observable_delta <= MAX_OBSERVABLE_DELTA);
    }

    #[test]
    fn cancel_discards_only_uncommitted_plan_state() {
        let (packet, position, intent) = fixture().unwrap();
        let source_root = packet.root();
        let mut host = LoomHost::new(packet, position);
        let complete = host.plan(&intent, None, STAGE_0_STEP_PROFILE_ID).unwrap();
        host.update(TravelerPathSegment {
            start: position,
            end: position,
            distance_mm: complete.modes[0].path_length,
        })
        .unwrap();
        assert!(host.prepared().is_some());
        host.cancel_prepared();
        assert_eq!(host.packet().root(), source_root);
        assert_eq!(host.credit(), 0);
        assert!(host.prepared().is_none());
        assert_eq!(host.snapshot().map.state_root, source_root);
    }

    #[test]
    fn replanning_reaches_the_same_ordered_steps_across_travel_cadence() {
        let (packet, position, intent) = fixture().unwrap();
        let mut single = LoomHost::new(packet.clone(), position);
        let mut split = LoomHost::new(packet, position);
        let mut single_roots = Vec::new();
        let mut split_roots = Vec::new();
        for _ in 0..3 {
            let complete = single.plan(&intent, None, STAGE_0_STEP_PROFILE_ID).unwrap();
            let distance = complete.modes[0].path_length;
            single
                .update(TravelerPathSegment {
                    start: position,
                    end: position,
                    distance_mm: distance,
                })
                .unwrap();
            single_roots.push(single.commit_prepared().unwrap().map.state_root);

            let complete = split.plan(&intent, None, STAGE_0_STEP_PROFILE_ID).unwrap();
            let distance = complete.modes[0].path_length;
            let first = distance / 3;
            split
                .update(TravelerPathSegment {
                    start: position,
                    end: position,
                    distance_mm: first,
                })
                .unwrap();
            assert!(split.prepared().is_none());
            split
                .update(TravelerPathSegment {
                    start: position,
                    end: position,
                    distance_mm: distance - first,
                })
                .unwrap();
            assert!(split.prepared().is_some());
            split_roots.push(split.commit_prepared().unwrap().map.state_root);
        }
        assert_eq!(single_roots, split_roots);
    }

    #[test]
    fn hold_reduces_requested_delta_order_independently() {
        let accent = Interaction {
            subject: Subject::OrganismTrait(2),
            influence: Influence::Accentuate,
            amount: MASS_ONE / 2,
            weight: 1,
        };
        let hold = Interaction {
            subject: Subject::OrganismTrait(2),
            influence: Influence::Hold,
            amount: 0,
            weight: 4,
        };
        let plain = lower_interactions(&[accent]).unwrap();
        let held = lower_interactions(&[accent, hold]).unwrap();
        let reversed = lower_interactions(&[hold, accent]).unwrap();
        assert_eq!(held, reversed);
        assert!(held.terms()[0].delta.abs() < plain.terms()[0].delta.abs());
    }

    #[test]
    fn frozen_parity_vector_matches_native() {
        assert!(
            frozen_parity_vector_matches(),
            "actual parity digest: {:02x?}",
            parity_digest().unwrap()
        );
    }
}

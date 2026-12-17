//! Bounded fixed-point Egress for the World Loom Stage 0A experiment.
//!
//! The solver intentionally implements only the frozen two-law fragment. Every
//! complete result is canonical, bounded, and independently certificate-checked.

use core::fmt;
use loom_core::{
    AtomEntry, IntentTerm, Mass, MeasureKind, NormalizedIntent, PacketError, StatePacket,
    StateRoot, MASS_ONE, MAX_ACTIVE_LEVELS, MAX_ATOMS,
};
use sha2::{Digest, Sha256};

/// Fixed Stage 0A relaxation work cap.
pub const SCALING_ITERATIONS: u8 = 24;
/// Maximum returned path modes.
pub const MAX_MODES: usize = 8;
/// Maximum alternatives in addition to the default.
pub const MAX_ALTERNATIVES: usize = 2;
/// Canonical solver/checker revision.
pub const SOLVER_REVISION: u16 = 2;
/// Positive cost of activating the optional trait law.
pub const REWRITE_LENGTH: u64 = 1_000;
/// Toy Stage 0 Egress Step Profile shared by the mathematical and world gates.
pub const STAGE_0_STEP_PROFILE_ID: EgressStepProfileId = EgressStepProfileId(1);
const BIRTH_DEATH_COST: u64 = 8;

/// Canonical identity of a reviewed adjacent-step contract.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EgressStepProfileId(u16);

impl EgressStepProfileId {
    /// Construct an id for decoding or an explicit fail-closed request.
    pub const fn new(raw: u16) -> Self {
        Self(raw)
    }

    /// Canonical integer representation.
    pub const fn raw(self) -> u16 {
        self.0
    }
}

/// Bounded packet-side portion of an Egress Step Profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EgressStepProfile {
    /// Stable profile identity committed by requests and certificates.
    pub id: EgressStepProfileId,
    /// Greatest directed length of one adjacent canonical packet step.
    pub max_path_length: u64,
    /// Greatest absolute Q24 change of one packet atom.
    pub max_atom_delta: u32,
    /// Greatest number of adaptive binary subdivisions.
    pub max_subdivisions: u8,
}

/// Resolve a supported profile without silently substituting another one.
#[must_use]
pub const fn step_profile(id: EgressStepProfileId) -> Option<EgressStepProfile> {
    if id.0 == STAGE_0_STEP_PROFILE_ID.0 {
        Some(EgressStepProfile {
            id,
            max_path_length: 5_000_000,
            max_atom_delta: MASS_ONE / 32,
            max_subdivisions: 16,
        })
    } else {
        None
    }
}

/// One normalized path signature. Alternatives differ in control magnitude,
/// never solver traversal order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum PathSignature {
    /// Apply the full normalized control.
    Direct = 0,
    /// Apply a tempered half-strength control.
    Reverse = 1,
    /// Activate the optional trait law with full control.
    RewriteDirect = 2,
    /// Activate the optional trait law with tempered control.
    RewriteReverse = 3,
}

impl PathSignature {
    const fn uses_rewrite(self) -> bool {
        matches!(self, Self::RewriteDirect | Self::RewriteReverse)
    }

    const fn numerator(self) -> i64 {
        match self {
            Self::Direct | Self::RewriteDirect => 2,
            Self::Reverse | Self::RewriteReverse => 1,
        }
    }
}

/// Why a bounded Stage 0A request could not yield a canonical complete prefix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnresolvedReason {
    /// Request exceeds the declared atom/level/mode fragment.
    RequestCapExceeded,
    /// Checked fixed-point arithmetic overflowed.
    ArithmeticOverflow,
    /// No typed feasible compromise exists.
    Infeasible,
    /// Supplied length limit cannot reach a nonzero certified step.
    LengthLimit,
    /// Packet normalization rejected the generated endpoint.
    InvalidEndpoint,
    /// The requested Egress Step Profile is not supported by this package.
    UnsupportedStepProfile,
    /// No representable subdivision met every declared adjacent-step bound.
    StepProfileBound,
}

/// A compact independently replayable Stage 0A segment witness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentCertificate {
    /// Source packet root.
    pub source_root: StateRoot,
    /// Certified endpoint root.
    pub destination_root: StateRoot,
    /// Normalized intent digest.
    pub request_digest: [u8; 32],
    /// Mode-specific path signature.
    pub signature: PathSignature,
    /// Quantized directed path length.
    pub path_length: u64,
    /// Request length limit.
    pub length_limit: u64,
    /// Selected adjacent-step contract.
    pub step_profile: EgressStepProfileId,
    /// Binary subdivision depth used for this next step.
    pub subdivision_depth: u8,
    /// Declared maximum Q24 change of one packet atom.
    pub max_atom_delta: u32,
    /// Observed maximum Q24 change of one packet atom.
    pub observed_atom_delta: u32,
    /// Exact material residual (always zero when accepted).
    pub material_residual: i64,
    /// Lower objective bound.
    pub objective_lower: u64,
    /// Upper objective bound.
    pub objective_upper: u64,
    /// Solver/checker revision.
    pub solver_revision: u16,
    /// Material/trait × level × atom dual potentials proving the exact
    /// transport lower bound independently of planner replay.
    pub dual_potentials: Vec<i8>,
}

impl SegmentCertificate {
    /// Canonical certificate bytes; certificate identity is not State identity.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(132);
        bytes.extend_from_slice(b"LCRT");
        bytes.extend_from_slice(&self.solver_revision.to_be_bytes());
        bytes.extend_from_slice(&self.source_root);
        bytes.extend_from_slice(&self.destination_root);
        bytes.extend_from_slice(&self.request_digest);
        bytes.push(self.signature as u8);
        bytes.extend_from_slice(&self.path_length.to_be_bytes());
        bytes.extend_from_slice(&self.length_limit.to_be_bytes());
        bytes.extend_from_slice(&self.step_profile.raw().to_be_bytes());
        bytes.push(self.subdivision_depth);
        bytes.extend_from_slice(&self.max_atom_delta.to_be_bytes());
        bytes.extend_from_slice(&self.observed_atom_delta.to_be_bytes());
        bytes.extend_from_slice(&self.material_residual.to_be_bytes());
        bytes.extend_from_slice(&self.objective_lower.to_be_bytes());
        bytes.extend_from_slice(&self.objective_upper.to_be_bytes());
        bytes.extend(
            self.dual_potentials
                .iter()
                .map(|value| value.to_be_bytes()[0]),
        );
        bytes
    }
}

/// One certified candidate route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EgressMode {
    /// Stable id derived from canonical inputs, never discovery order.
    pub mode_id: [u8; 32],
    /// Normalized route signature.
    pub signature: PathSignature,
    /// Adjacent-step contract used to construct this endpoint.
    pub step_profile: EgressStepProfileId,
    /// Canonical endpoint packet.
    pub endpoint: StatePacket,
    /// Quantized directed length.
    pub path_length: u64,
    /// Weighted request miss after the step.
    pub yearning_cost: u64,
    /// Replayable witness.
    pub certificate: SegmentCertificate,
}

/// Complete Stage 0A top-three mode prefix.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompleteProbe {
    /// Explicit profile shared by every returned next-step mode.
    pub step_profile: EgressStepProfileId,
    /// Globally least certified lexicographic mode id.
    pub default_mode_id: [u8; 32],
    /// Default followed by at most two structurally distinct alternatives.
    pub modes: Vec<EgressMode>,
}

/// Bounded probe outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProbeOutcome {
    /// The complete selectable prefix is certified.
    Complete(CompleteProbe),
    /// No canonical answer is claimed.
    Unresolved(UnresolvedReason),
}

/// One explicitly selected, profile-bound next-step plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectedEgressPlan {
    /// Stable identity of the selected plan and its profile.
    pub selected_plan_id: [u8; 32],
    /// Certified candidate chosen from a complete prefix.
    pub mode: EgressMode,
}

/// Purely prepared transport segment; callers still own authoritative state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PreparedSegment {
    /// Current packet root that must still be authoritative at commit.
    pub source_root: StateRoot,
    /// Next complete canonical packet.
    pub destination: StatePacket,
    /// Selected plan that earned the segment.
    pub selected_plan_id: [u8; 32],
    /// Profile certified by the segment.
    pub step_profile: EgressStepProfileId,
    /// Independently checkable adjacent-step witness.
    pub certificate: SegmentCertificate,
    /// Exact Possibility length to debit only on commit.
    pub consumed_path_length: u64,
}

/// Result of pure next-step preparation at a cumulative credit prefix.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdvanceResult {
    /// At most one next canonical step.
    pub prepared: Option<PreparedSegment>,
    /// Mathematical remainder after the prepared step, if any.
    pub unused_credit: u64,
}

/// Probe one path-constrained minimizing-movement step.
#[must_use]
pub fn probe(
    source: &StatePacket,
    intent: &NormalizedIntent,
    profile: EgressStepProfileId,
    length_limit: u64,
) -> ProbeOutcome {
    probe_with_execution(source, intent, profile, length_limit, &[0, 1], 0)
}

/// Execute the same immutable mode jobs in a caller-supplied completion order.
/// Bits in `cancel_once` suppress that job's first result; the canonical cold
/// retry must still settle identically. This is the Stage 0A scheduler harness
/// surface, not an identity input.
#[must_use]
pub fn probe_with_execution(
    source: &StatePacket,
    intent: &NormalizedIntent,
    profile_id: EgressStepProfileId,
    length_limit: u64,
    completion_order: &[u8],
    cancel_once: u8,
) -> ProbeOutcome {
    let Some(profile) = step_profile(profile_id) else {
        return ProbeOutcome::Unresolved(UnresolvedReason::UnsupportedStepProfile);
    };
    if intent
        .terms()
        .iter()
        .any(|term| term.atom >= MAX_ATOMS || term.level >= MAX_ACTIVE_LEVELS)
    {
        return ProbeOutcome::Unresolved(UnresolvedReason::RequestCapExceeded);
    }
    let needs_rewrite = !source.trait_rewrite_active()
        && intent
            .terms()
            .iter()
            .any(|term| term.kind == MeasureKind::Trait && term.delta > 0 && term.weight > 0);
    let signatures: &[PathSignature] = if needs_rewrite {
        &[PathSignature::RewriteDirect, PathSignature::RewriteReverse]
    } else {
        &[PathSignature::Direct, PathSignature::Reverse]
    };
    let subdivision_depth =
        match find_subdivision_depth(source, intent, length_limit, profile, signatures[0]) {
            Ok(depth) => depth,
            Err(reason) => return ProbeOutcome::Unresolved(reason),
        };
    let mut modes = Vec::with_capacity(signatures.len());
    let mut scheduled = Vec::with_capacity(signatures.len());
    for &index in completion_order {
        if let Some(&signature) = signatures.get(usize::from(index)) {
            if !scheduled.contains(&signature) {
                scheduled.push(signature);
            }
        }
    }
    for &signature in signatures {
        if !scheduled.contains(&signature) {
            scheduled.push(signature);
        }
    }
    for (job, &signature) in scheduled.iter().take(MAX_MODES).enumerate() {
        if cancel_once & (1 << job) != 0 {
            // A canceled immutable job publishes nothing. Its cold retry below
            // consumes the same inputs and is therefore the only accepted result.
            let _discarded = solve_mode(
                source,
                intent,
                length_limit,
                profile,
                subdivision_depth,
                signature,
            );
        }
        match solve_mode(
            source,
            intent,
            length_limit,
            profile,
            subdivision_depth,
            signature,
        ) {
            Ok(mode) => modes.push(mode),
            Err(reason) => return ProbeOutcome::Unresolved(reason),
        }
    }
    if modes.is_empty() {
        return ProbeOutcome::Unresolved(UnresolvedReason::LengthLimit);
    }
    modes.sort_by_key(|mode| {
        (
            mode.path_length,
            mode.yearning_cost,
            mode.signature,
            mode.mode_id,
        )
    });
    modes.truncate(1 + MAX_ALTERNATIVES);
    let default_mode_id = modes[0].mode_id;
    ProbeOutcome::Complete(CompleteProbe {
        step_profile: profile_id,
        default_mode_id,
        modes,
    })
}

fn find_subdivision_depth(
    source: &StatePacket,
    intent: &NormalizedIntent,
    length_limit: u64,
    profile: EgressStepProfile,
    full_signature: PathSignature,
) -> Result<u8, UnresolvedReason> {
    let mut last_bound = UnresolvedReason::StepProfileBound;
    for depth in 0..=profile.max_subdivisions {
        match solve_mode(source, intent, length_limit, profile, depth, full_signature) {
            Ok(_) => return Ok(depth),
            Err(reason @ (UnresolvedReason::LengthLimit | UnresolvedReason::StepProfileBound)) => {
                last_bound = reason;
            }
            Err(reason) => return Err(reason),
        }
    }
    Err(last_bound)
}

fn solve_mode(
    source: &StatePacket,
    intent: &NormalizedIntent,
    length_limit: u64,
    profile: EgressStepProfile,
    subdivision_depth: u8,
    signature: PathSignature,
) -> Result<EgressMode, UnresolvedReason> {
    let mut masses = [[[0u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize]; 2];
    for entry in source.entries() {
        masses[entry.kind as usize][entry.level as usize][entry.atom as usize] = entry.mass.raw();
    }
    let mut desired = masses;
    for term in intent.terms() {
        if term.weight == 0 || term.delta == 0 {
            continue;
        }
        let weighted = i64::from(term.delta)
            .checked_mul(i64::from(term.weight))
            .and_then(|value| value.checked_mul(signature.numerator()))
            .map(|value| value / (2i64 << subdivision_depth))
            .ok_or(UnresolvedReason::ArithmeticOverflow)?;
        let slot = &mut desired[term.kind as usize][term.level as usize][term.atom as usize];
        let next = i64::from(*slot)
            .checked_add(weighted)
            .ok_or(UnresolvedReason::ArithmeticOverflow)?;
        *slot = u32::try_from(next.clamp(0, i64::from(MASS_ONE)))
            .map_err(|_| UnresolvedReason::ArithmeticOverflow)?;
    }

    restore_total(
        &mut desired[MeasureKind::Material as usize],
        source.material_total().raw(),
    )?;
    cap_total(
        &mut desired[MeasureKind::Trait as usize],
        source.trait_capacity().raw(),
    );

    let mut entries = Vec::new();
    for kind in [MeasureKind::Material, MeasureKind::Trait] {
        for level in 0..MAX_ACTIVE_LEVELS {
            for atom in 0..MAX_ATOMS {
                let raw = desired[kind as usize][level as usize][atom as usize];
                if raw != 0 {
                    entries.push(AtomEntry {
                        kind,
                        level,
                        atom,
                        mass: Mass::new(raw).map_err(|_| UnresolvedReason::InvalidEndpoint)?,
                    });
                }
            }
        }
    }
    let endpoint =
        StatePacket::normalize(entries, source.material_total(), source.trait_capacity())
            .map_err(|_| UnresolvedReason::InvalidEndpoint)?;
    let observed_atom_delta = maximum_atom_delta(source, &endpoint);
    if observed_atom_delta > profile.max_atom_delta {
        return Err(UnresolvedReason::StepProfileBound);
    }
    let (transport, dual_potentials) = transport_cost_and_dual(&masses, &desired)?;
    let rewrite = if signature.uses_rewrite() && endpoint.trait_rewrite_active() {
        REWRITE_LENGTH
    } else {
        0
    };
    let path_length = transport
        .checked_add(rewrite)
        .ok_or(UnresolvedReason::ArithmeticOverflow)?;
    if path_length > length_limit {
        return Err(UnresolvedReason::LengthLimit);
    }
    if path_length > profile.max_path_length {
        return Err(UnresolvedReason::StepProfileBound);
    }
    let yearning_cost = yearning_cost(&desired, intent)?;
    let certificate = SegmentCertificate {
        source_root: source.root(),
        destination_root: endpoint.root(),
        request_digest: intent.digest(),
        signature,
        path_length,
        length_limit,
        step_profile: profile.id,
        subdivision_depth,
        max_atom_delta: profile.max_atom_delta,
        observed_atom_delta,
        material_residual: 0,
        objective_lower: transport,
        objective_upper: transport,
        solver_revision: SOLVER_REVISION,
        dual_potentials,
    };
    let mode_id = mode_id(
        source,
        intent,
        &endpoint,
        signature,
        profile.id,
        subdivision_depth,
    );
    Ok(EgressMode {
        mode_id,
        signature,
        step_profile: profile.id,
        endpoint,
        path_length,
        yearning_cost,
        certificate,
    })
}

fn maximum_atom_delta(source: &StatePacket, endpoint: &StatePacket) -> u32 {
    let mut maximum = 0;
    for kind in [MeasureKind::Material, MeasureKind::Trait] {
        for level in 0..MAX_ACTIVE_LEVELS {
            for atom in 0..MAX_ATOMS {
                maximum = maximum.max(
                    source
                        .mass(kind, level, atom)
                        .raw()
                        .abs_diff(endpoint.mass(kind, level, atom).raw()),
                );
            }
        }
    }
    maximum
}

fn restore_total(
    values: &mut [[u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize],
    required: u32,
) -> Result<(), UnresolvedReason> {
    let sum = values.iter().flatten().try_fold(0u32, |sum, &value| {
        sum.checked_add(value)
            .ok_or(UnresolvedReason::ArithmeticOverflow)
    })?;
    if sum < required {
        adjust(values, required - sum, true);
    } else if sum > required {
        adjust(values, sum - required, false);
    }
    Ok(())
}

fn cap_total(values: &mut [[u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize], capacity: u32) {
    let sum = values
        .iter()
        .flatten()
        .fold(0u64, |sum, &value| sum + u64::from(value));
    if sum > u64::from(capacity) {
        adjust(values, (sum - u64::from(capacity)) as u32, false);
    }
}

fn adjust(
    values: &mut [[u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize],
    mut amount: u32,
    add: bool,
) {
    for index in 0..usize::from(MAX_ACTIVE_LEVELS) * usize::from(MAX_ATOMS) {
        let flat = index;
        let slot = &mut values[flat / usize::from(MAX_ATOMS)][flat % usize::from(MAX_ATOMS)];
        let room = if add { MASS_ONE - *slot } else { *slot };
        let change = room.min(amount);
        if add {
            *slot += change;
        } else {
            *slot -= change;
        }
        amount -= change;
        if amount == 0 {
            break;
        }
    }
}

fn transport_cost_and_dual(
    source: &[[[u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize]; 2],
    target: &[[[u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize]; 2],
) -> Result<(u64, Vec<i8>), UnresolvedReason> {
    let mut cost = 0u64;
    let mut witness = Vec::with_capacity(2 * MAX_ACTIVE_LEVELS as usize * MAX_ATOMS as usize);
    for kind in [MeasureKind::Material, MeasureKind::Trait] {
        for level in 0..MAX_ACTIVE_LEVELS as usize {
            let mut delta = [0i64; MAX_ATOMS as usize];
            for (atom, value) in delta.iter_mut().enumerate() {
                *value = i64::from(target[kind as usize][level][atom])
                    - i64::from(source[kind as usize][level][atom]);
            }
            if kind == MeasureKind::Material && delta.iter().sum::<i64>() != 0 {
                return Err(UnresolvedReason::Infeasible);
            }
            let bound = if kind == MeasureKind::Trait {
                BIRTH_DEATH_COST as i8
            } else {
                (MAX_ATOMS - 1) as i8
            };
            let (block, potentials) =
                maximize_chain_dual(&delta, bound, kind == MeasureKind::Material)?;
            cost = cost
                .checked_add(block)
                .ok_or(UnresolvedReason::ArithmeticOverflow)?;
            witness.extend_from_slice(&potentials);
        }
    }
    Ok((cost, witness))
}

fn maximize_chain_dual(
    delta: &[i64; MAX_ATOMS as usize],
    bound: i8,
    anchored: bool,
) -> Result<(u64, [i8; MAX_ATOMS as usize]), UnresolvedReason> {
    const WIDTH: usize = 127;
    const OFFSET: i16 = 63;
    const NEG_INF: i128 = i128::MIN / 4;
    let low = -i16::from(bound);
    let high = i16::from(bound);
    let mut previous = [NEG_INF; WIDTH];
    let mut parent = [[0i8; WIDTH]; MAX_ATOMS as usize];
    for potential in low..=high {
        if !anchored || potential == 0 {
            previous[(potential + OFFSET) as usize] = i128::from(delta[0]) * i128::from(potential);
        }
    }
    for atom in 1..MAX_ATOMS as usize {
        let mut next = [NEG_INF; WIDTH];
        for potential in low..=high {
            let slot = (potential + OFFSET) as usize;
            for prior in (potential - 1).max(low)..=(potential + 1).min(high) {
                let candidate = previous[(prior + OFFSET) as usize]
                    + i128::from(delta[atom]) * i128::from(potential);
                if candidate > next[slot] {
                    next[slot] = candidate;
                    parent[atom][slot] = prior as i8;
                }
            }
        }
        previous = next;
    }
    let (mut slot, &best) = previous
        .iter()
        .enumerate()
        .filter(|(slot, _)| {
            let potential = *slot as i16 - OFFSET;
            (low..=high).contains(&potential)
        })
        .max_by_key(|(slot, value)| (**value, core::cmp::Reverse(*slot)))
        .ok_or(UnresolvedReason::Infeasible)?;
    let mut potentials = [0i8; MAX_ATOMS as usize];
    for atom in (0..MAX_ATOMS as usize).rev() {
        potentials[atom] = (slot as i16 - OFFSET) as i8;
        if atom != 0 {
            slot = (i16::from(parent[atom][slot]) + OFFSET) as usize;
        }
    }
    Ok((
        u64::try_from(best).map_err(|_| UnresolvedReason::Infeasible)?,
        potentials,
    ))
}

fn yearning_cost(
    target: &[[[u32; MAX_ATOMS as usize]; MAX_ACTIVE_LEVELS as usize]; 2],
    intent: &NormalizedIntent,
) -> Result<u64, UnresolvedReason> {
    intent.terms().iter().try_fold(0u64, |cost, term| {
        let actual = i64::from(target[term.kind as usize][term.level as usize][term.atom as usize]);
        let miss = actual
            .saturating_sub(i64::from(term.delta).max(0))
            .unsigned_abs();
        cost.checked_add(miss.saturating_mul(u64::from(term.weight)))
            .ok_or(UnresolvedReason::ArithmeticOverflow)
    })
}

fn mode_id(
    source: &StatePacket,
    intent: &NormalizedIntent,
    endpoint: &StatePacket,
    signature: PathSignature,
    profile: EgressStepProfileId,
    subdivision_depth: u8,
) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"loom-mode-v2");
    digest.update(source.root());
    digest.update(intent.digest());
    digest.update([signature as u8]);
    digest.update(profile.raw().to_be_bytes());
    digest.update([subdivision_depth]);
    digest.update(endpoint.root());
    digest.update(SOLVER_REVISION.to_be_bytes());
    digest.finalize().into()
}

/// Verify a certificate without trusting its producer.
pub fn verify_certificate(
    source: &StatePacket,
    intent: &NormalizedIntent,
    mode: &EgressMode,
) -> Result<(), CertificateError> {
    let certificate = &mode.certificate;
    let profile = step_profile(certificate.step_profile).ok_or(CertificateError::Mismatch)?;
    if certificate.solver_revision != SOLVER_REVISION
        || certificate.source_root != source.root()
        || certificate.destination_root != mode.endpoint.root()
        || certificate.request_digest != intent.digest()
        || certificate.signature != mode.signature
        || certificate.step_profile != mode.step_profile
        || certificate.max_atom_delta != profile.max_atom_delta
        || certificate.subdivision_depth > profile.max_subdivisions
        || certificate.observed_atom_delta != maximum_atom_delta(source, &mode.endpoint)
        || certificate.observed_atom_delta > certificate.max_atom_delta
        || certificate.path_length != mode.path_length
        || certificate.path_length > certificate.length_limit
        || certificate.path_length > profile.max_path_length
        || certificate.material_residual != 0
        || certificate.objective_lower != certificate.objective_upper
        || mode.mode_id
            != mode_id(
                source,
                intent,
                &mode.endpoint,
                mode.signature,
                mode.step_profile,
                certificate.subdivision_depth,
            )
    {
        return Err(CertificateError::Mismatch);
    }
    let rewrite = if mode.signature.uses_rewrite() && mode.endpoint.trait_rewrite_active() {
        REWRITE_LENGTH
    } else {
        0
    };
    if certificate.objective_upper.checked_add(rewrite) != Some(certificate.path_length)
        || !verify_dual_witness(source, &mode.endpoint, certificate)
    {
        return Err(CertificateError::InvalidDualWitness);
    }
    let replay = probe(
        source,
        intent,
        certificate.step_profile,
        certificate.length_limit,
    );
    let ProbeOutcome::Complete(replay) = replay else {
        return Err(CertificateError::ReplayUnresolved);
    };
    let Some(replayed) = replay
        .modes
        .iter()
        .find(|candidate| candidate.mode_id == mode.mode_id)
    else {
        return Err(CertificateError::ModeMissing);
    };
    if replayed != mode {
        return Err(CertificateError::Mismatch);
    }
    Ok(())
}

/// Certificate validation failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CertificateError {
    /// A committed field does not match canonical inputs.
    Mismatch,
    /// Dual potentials violate a bound or do not attain the claimed objective.
    InvalidDualWitness,
    /// Replaying the bounded solver did not resolve.
    ReplayUnresolved,
    /// The certified mode was absent from the complete prefix.
    ModeMissing,
}

fn verify_dual_witness(
    source: &StatePacket,
    endpoint: &StatePacket,
    certificate: &SegmentCertificate,
) -> bool {
    let expected_len = 2 * MAX_ACTIVE_LEVELS as usize * MAX_ATOMS as usize;
    if certificate.dual_potentials.len() != expected_len {
        return false;
    }
    let mut objective = 0i128;
    let mut offset = 0;
    for kind in [MeasureKind::Material, MeasureKind::Trait] {
        let bound = if kind == MeasureKind::Trait {
            BIRTH_DEATH_COST as i16
        } else {
            i16::from(MAX_ATOMS - 1)
        };
        for level in 0..MAX_ACTIVE_LEVELS {
            let potentials = &certificate.dual_potentials[offset..offset + MAX_ATOMS as usize];
            offset += MAX_ATOMS as usize;
            if (kind == MeasureKind::Material && potentials[0] != 0)
                || potentials
                    .iter()
                    .any(|&value| i16::from(value).abs() > bound)
                || potentials
                    .windows(2)
                    .any(|pair| (i16::from(pair[1]) - i16::from(pair[0])).abs() > 1)
            {
                return false;
            }
            let mut balance = 0i64;
            for atom in 0..MAX_ATOMS {
                let delta = i64::from(endpoint.mass(kind, level, atom).raw())
                    - i64::from(source.mass(kind, level, atom).raw());
                balance += delta;
                objective += i128::from(delta) * i128::from(potentials[atom as usize]);
            }
            if kind == MeasureKind::Material && balance != 0 {
                return false;
            }
        }
    }
    u64::try_from(objective).ok() == Some(certificate.objective_lower)
}

impl fmt::Display for CertificateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CertificateError {}

/// Purely select one returned mode and commit its profile to a plan id.
pub fn select(probe: &CompleteProbe, mode_id: &[u8; 32]) -> Option<SelectedEgressPlan> {
    let mode = probe
        .modes
        .iter()
        .find(|mode| &mode.mode_id == mode_id)?
        .clone();
    let mut digest = Sha256::new();
    digest.update(b"loom-selected-plan-v2");
    digest.update(mode.certificate.source_root);
    digest.update(mode.certificate.request_digest);
    digest.update(mode.mode_id);
    digest.update(mode.step_profile.raw().to_be_bytes());
    digest.update(mode.path_length.to_be_bytes());
    Some(SelectedEgressPlan {
        selected_plan_id: digest.finalize().into(),
        mode,
    })
}

/// Prepare at most one selected segment without changing authoritative state.
/// A smaller or zero budget yields no step and retains all supplied credit.
#[must_use]
pub fn advance(
    source: &StatePacket,
    selected: &SelectedEgressPlan,
    cumulative_credit: u64,
) -> AdvanceResult {
    if source.root() != selected.mode.certificate.source_root
        || cumulative_credit < selected.mode.path_length
    {
        AdvanceResult {
            prepared: None,
            unused_credit: cumulative_credit,
        }
    } else {
        AdvanceResult {
            prepared: Some(PreparedSegment {
                source_root: source.root(),
                destination: selected.mode.endpoint.clone(),
                selected_plan_id: selected.selected_plan_id,
                step_profile: selected.mode.step_profile,
                certificate: selected.mode.certificate.clone(),
                consumed_path_length: selected.mode.path_length,
            }),
            unused_credit: cumulative_credit - selected.mode.path_length,
        }
    }
}

/// Convenience fixture shared by native and wasm parity tests.
pub fn parity_fixture() -> Result<(StatePacket, NormalizedIntent, CompleteProbe), FixtureError> {
    let source = StatePacket::normalize(
        vec![
            AtomEntry {
                kind: MeasureKind::Material,
                level: 0,
                atom: 0,
                mass: Mass::new(MASS_ONE / 2)?,
            },
            AtomEntry {
                kind: MeasureKind::Material,
                level: 0,
                atom: 2,
                mass: Mass::new(MASS_ONE / 2)?,
            },
        ],
        Mass::ONE,
        Mass::ONE,
    )?;
    let intent = NormalizedIntent::normalize(vec![
        IntentTerm {
            id: 9,
            kind: MeasureKind::Trait,
            level: 0,
            atom: 3,
            delta: 1 << 20,
            weight: 1,
        },
        IntentTerm {
            id: 4,
            kind: MeasureKind::Material,
            level: 0,
            atom: 1,
            delta: 1 << 19,
            weight: 2,
        },
    ])?;
    let ProbeOutcome::Complete(probe) = probe(&source, &intent, STAGE_0_STEP_PROFILE_ID, u64::MAX)
    else {
        return Err(FixtureError::Unresolved);
    };
    Ok((source, intent, probe))
}

/// Digest of frozen packet, intent, profile, modes, endpoints, and witnesses.
pub fn parity_digest() -> Result<[u8; 32], FixtureError> {
    let (source, intent, probe) = parity_fixture()?;
    let mut digest = Sha256::new();
    digest.update(b"loom-stage-0a-parity-v2");
    digest.update((source.canonical_bytes().len() as u32).to_be_bytes());
    digest.update(source.canonical_bytes());
    digest.update((intent.canonical_bytes().len() as u32).to_be_bytes());
    digest.update(intent.canonical_bytes());
    digest.update(probe.step_profile.raw().to_be_bytes());
    digest.update(probe.default_mode_id);
    digest.update([probe.modes.len() as u8]);
    for mode in probe.modes {
        digest.update(mode.mode_id);
        digest.update(mode.endpoint.root());
        digest.update((mode.endpoint.canonical_bytes().len() as u32).to_be_bytes());
        digest.update(mode.endpoint.canonical_bytes());
        let certificate = mode.certificate.canonical_bytes();
        digest.update((certificate.len() as u32).to_be_bytes());
        digest.update(certificate);
    }
    Ok(digest.finalize().into())
}

/// Check the frozen Stage 0A cross-platform byte vector.
#[must_use]
pub fn frozen_parity_vector_matches() -> bool {
    parity_digest().ok()
        == Some([
            0x5c, 0x17, 0x4f, 0x90, 0xa6, 0xc3, 0x8b, 0xde, 0x07, 0x38, 0x22, 0x4c, 0x69, 0xf3,
            0x90, 0x4d, 0x5d, 0xe8, 0xa8, 0x8c, 0xd9, 0x5f, 0x9f, 0x4f, 0xed, 0x54, 0x97, 0x01,
            0xe7, 0xb2, 0xe4, 0x0f,
        ])
}

/// Frozen-fixture construction failure.
#[derive(Debug)]
pub enum FixtureError {
    /// Packet validation failed.
    Packet(PacketError),
    /// Intent normalization failed.
    Intent(loom_core::IntentError),
    /// Solver unexpectedly failed to resolve.
    Unresolved,
}

impl From<PacketError> for FixtureError {
    fn from(value: PacketError) -> Self {
        Self::Packet(value)
    }
}

impl From<loom_core::IntentError> for FixtureError {
    fn from(value: loom_core::IntentError) -> Self {
        Self::Intent(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_is_complete_and_certificates_replay() {
        let (source, intent, probe) = parity_fixture().unwrap();
        assert_eq!(probe.modes.len(), 2);
        let profile = step_profile(STAGE_0_STEP_PROFILE_ID).unwrap();
        assert!(probe
            .modes
            .windows(2)
            .all(|modes| modes[0].certificate.subdivision_depth
                == modes[1].certificate.subdivision_depth));
        for mode in &probe.modes {
            verify_certificate(&source, &intent, mode).unwrap();
            assert!(mode.path_length <= profile.max_path_length);
            assert!(mode.certificate.observed_atom_delta <= profile.max_atom_delta);
        }
        assert_ne!(
            probe.modes[0].endpoint.root(),
            probe.modes[1].endpoint.root()
        );
    }

    #[test]
    fn frozen_native_vector_matches() {
        assert!(
            frozen_parity_vector_matches(),
            "actual parity digest: {:02x?}",
            parity_digest().unwrap()
        );
    }

    #[test]
    fn zero_and_split_credit_are_cadence_independent() {
        let (source, _, probe) = parity_fixture().unwrap();
        let selected = select(&probe, &probe.default_mode_id).unwrap();
        assert!(advance(&source, &selected, 0).prepared.is_none());
        let total = selected.mode.path_length;
        let one = advance(&source, &selected, total);
        let staged_credit = total / 3 + total - total / 3;
        let staged = advance(&source, &selected, staged_credit);
        assert_eq!(one, staged);
        assert_eq!(one.prepared.unwrap().source_root, source.root());
    }

    #[test]
    fn insufficient_length_is_explicitly_unresolved() {
        let (source, intent, _) = parity_fixture().unwrap();
        assert_eq!(
            probe(&source, &intent, STAGE_0_STEP_PROFILE_ID, 0),
            ProbeOutcome::Unresolved(UnresolvedReason::LengthLimit)
        );
    }

    #[test]
    fn unknown_profile_fails_closed() {
        let (source, intent, _) = parity_fixture().unwrap();
        assert_eq!(
            probe(&source, &intent, EgressStepProfileId::new(999), u64::MAX,),
            ProbeOutcome::Unresolved(UnresolvedReason::UnsupportedStepProfile)
        );
    }

    #[test]
    fn exact_chain_oracle_and_dual_tamper_are_checked() {
        let source = StatePacket::normalize(
            vec![AtomEntry {
                kind: MeasureKind::Material,
                level: 0,
                atom: 0,
                mass: Mass::new(4).unwrap(),
            }],
            Mass::new(4).unwrap(),
            Mass::ONE,
        )
        .unwrap();
        let intent = NormalizedIntent::normalize(vec![IntentTerm {
            id: 1,
            kind: MeasureKind::Material,
            level: 0,
            atom: 2,
            delta: 1,
            weight: 1,
        }])
        .unwrap();
        let ProbeOutcome::Complete(result) =
            probe(&source, &intent, STAGE_0_STEP_PROFILE_ID, u64::MAX)
        else {
            panic!("small exact fixture must resolve");
        };
        let direct = result
            .modes
            .iter()
            .find(|mode| mode.signature == PathSignature::Direct)
            .unwrap();
        // One unit moved across two unit-cost chain edges.
        assert_eq!(direct.certificate.objective_lower, 2);
        verify_certificate(&source, &intent, direct).unwrap();
        let mut tampered = direct.clone();
        tampered.certificate.dual_potentials[0] = 1;
        assert_eq!(
            verify_certificate(&source, &intent, &tampered),
            Err(CertificateError::InvalidDualWitness)
        );
    }
}

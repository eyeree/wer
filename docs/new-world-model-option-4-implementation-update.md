# World Loom Stage 0A/0B implementation update

## Status and purpose

This document is the implementation delta between the substantially revised
[`new-world-model-option-4.md`](new-world-model-option-4.md) and the landed
[`Stage 0A`](new-world-model-option-4-implementation-stage-0A.md) and
[`Stage 0B`](new-world-model-option-4-implementation-stage-0B.md) experiments.
It does not rewrite those plans or their July 18, 2026 evidence: they accurately
describe the contract that was implemented and measured at the time. This update
changes that experimental contract where the current model now requires
canonical, impression-safe Egress steps instead of one large packet transition.

The work remains isolated to `loom-core`, `loom-transport`, `loom-world`, the two
Loom ledgers, and their native/wasm fixtures. It does not change the existing
production prototype, `WORLD_ALGORITHM_VERSION`, any production layer revision,
persistence format, renderer, viewer, or accepted ADR. The Loom fixture and
certificate bytes are experimental identities and are deliberately revised and
re-frozen by this work.

Stage 0B remains a pre-visualization gate. This update can machine-check profile
selection, bounded adjacent changes, preparation, atomic commit, canonical
capture alignment, and schedule/cadence independence. It still cannot establish
visible distinctness, absence of a perceived reload, or the preregistered human
playtest result.

## What changed in the model

The old plans and implementation use one selected Stage 0A mode as one complete
segment: sufficient travel credit immediately replaces the source packet with
the mode endpoint, and the host constructs a Transition Plan afterward. The
revised model adds a stronger continuity contract:

| Area | Landed Stage 0A/0B contract | Required updated contract |
|---|---|---|
| Egress unit | one complete selected route/packet crossing | one adaptively bounded canonical step, followed by replanning |
| Continuity bound | packet representability and route length | an explicit versioned Egress Step Profile with directed-length, typed adjacent-change, event, work, and fallback bounds |
| Request identity | source, intent, signature, endpoint, solver revision | those fields plus profile id and subdivision/step-certificate semantics |
| `advance` | mutates conceptually by returning the committed endpoint once credit is sufficient | pure preparation of at most one next step; the current packet remains authoritative |
| Credit | debited when `advance` returns the endpoint | debited only when the prepared packet and impression-bearing presentation commit together |
| Replanning | after the complete selected segment | after every committed canonical step; a longer route is advisory |
| Transition | one plan for the full endpoint jump | one bounded plan for each adjacent canonical pair, carrying its profile/certificate and fallback closure |
| Presentation boundary | post-update DTOs from the newly committed packet | prepare a current-packet-independent fallback off-screen, then atomically publish the new packet and DTOs |
| Impression semantics | not represented by the Stage 0B host | capture is available only against the one directly displayed committed packet |
| Realization sensitivity | innovation samples are keyed by the complete State root, so any packet change can decorrelate every face | one constitution-independent innovation thread plus smoothly varying packet biases, allowing the profile to certify adjacent field deltas |
| Evidence | completion, latency, endpoint distinction, schedule/order and Map/POV agreement | those checks plus step bounds, ordered microstep equality, prepare/commit non-mutation, delayed-commit invariance, capture/display agreement, fallback closure, density, stall, and maximum-adjacent-change ledgers |

The Realization change is essential rather than cosmetic. Hashing innovation by
the complete State root makes an arbitrarily small packet change resample every
face, so no useful semantic step bound can be certified. Stage 0B must use a
fixed, domain-separated innovation address and let canonical packet measures
provide the state-dependent bias. The resulting fixture change is confined to
the Loom experiment.

## Frozen updated experiment contract

### One explicit toy Egress Step Profile

The experiment publishes one profile, `STAGE_0_STEP_PROFILE_ID`, with versioned
canonical identity. It declares:

- at most 16 adaptive binary subdivisions;
- a maximum adjacent packet-atom delta of Q24 `1/32`;
- a maximum directed step length of 5,000,000 micro-length units;
- a maximum adjacent Stage 0B material/habitat/organism observable delta of Q24
  `1/64`;
- at most nine changed faces and four threshold events in the complete 20-face
  fallback closure; and
- the complete 20-face snapshot as the required coarse fallback, so this tiny
  experiment has no truncation, continuation, or old-state tile substitution.

The profile is intentionally small and testable, not a claim that these values
are suitable for the eventual game. An unknown profile fails closed. Profile
selection is explicit probe input, enters mode/selected-plan/certificate
identity, and cannot be changed for an active plan.

### Adaptive next-step selection

`loom-transport` first finds the least binary subdivision depth at which the
full-control candidate satisfies the profile's atom and directed-length bounds.
All returned route strengths use that same depth, preserving their semantic
distinction instead of letting independent clipping collapse them to the same
endpoint. The certificate records the profile, subdivision depth, declared
bound, and observed maximum atom delta. The independent checker recomputes all
of them in addition to the existing roots, intent, feasibility, exact transport
dual, and mode identity.

`select` mints a `SelectedEgressPlan` whose id commits to the certified next
step. `advance` is pure: below the step length it returns no preparation and all
credit remains; at or above the length it returns one immutable prepared segment
and the mathematical remainder without changing caller state. Re-probing from
the committed endpoint is the only way to obtain the following step.

### Stage 0B preparation and atomic commit

`loom-world` extends the transport certificate with the full adjacent
Transition Plan and a content-addressed `RealizationClosure`. `LoomHost::update`
applies one physical path segment once and may prepare at most one step, but its
Map, POV, current packet, and capturable Impression remain on the old root.
`commit_prepared` validates the stored source, fallback, certificate, profile,
and available credit, then changes the packet and both presentation DTOs in one
operation and debits the exact step length. The selected plan is consumed, so
the caller must replan from the new packet.

The host stores a prepared-but-uncommitted step explicitly and exposes
cancellation. Replacing/cancelling an active plan clears its plan-specific
credit. Because the Stage 0B fallback contains every face, traveler movement
during preparation cannot expose a mixed-root active view.

### Impression alignment

The Stage 0B experiment adds a minimal canonical face-observable Impression.
Capture reads the currently displayed committed snapshot only. Tests capture
before preparation, while a different root is prepared, and after commit; the
captured root/value must match the active Map and POV root/value at each point.
No cinematic mixed-endpoint mode is implemented, so capture never needs a
temporary disabled state in this slice.

## Implementation sequence

1. Add the profile id/descriptor and step bounds to `loom-transport`; make the
   profile explicit in probe, mode, selection, advance, mode id, and certificate
   APIs.
2. Implement shared-depth adaptive subdivision, independent step-bound checking,
   a pure prepared-segment result, and ordered multi-step determinism tests.
3. Change Stage 0B innovation addressing from State-root-keyed resampling to a
   fixed domain-separated thread with packet-controlled biases.
4. Add profile-certified adjacent Transition Plans, complete fallback closures,
   prepared host state, explicit atomic commit/cancel, and canonical Impression
   capture.
5. Extend the Stage 0A and Stage 0B ledgers with profile/certificate checks,
   microstep cadence and delayed-commit schedules, adjacent-change maxima,
   prepared-stall counts, fallback/capture agreement, and step-density
   reporting.
6. Re-freeze native/wasm parity digests over the new profile, certificate,
   prepared state, transition, fallback, and committed DTO bytes.
7. Run focused Loom tests and both release ledgers, followed by the complete CI
   gate surface from `AGENTS.md`.

## Required gates and decision rule

The updated implementation must pass:

```sh
cargo fmt --all -- --check
RUSTFLAGS="-D warnings" cargo clippy --workspace --all-targets
cargo check --workspace
cargo test --workspace
cargo check -p world-core -p world-runtime -p viewer-host -p platform-web \
  -p loom-core -p loom-transport -p loom-world --target wasm32-unknown-unknown
wasm-pack test --node crates/platform-web
cargo run --release --bin wer-loom
cargo run --release --bin wer-loom-0b
```

The ordinary complete-rate gates remain 99%; Stage 0A probe latency remains
below 4 ms native/10 ms wasm, updated step certification is gated below 5 ms
native/12 ms wasm, and the combined Stage 0B case remains below 8 ms native/20
ms wasm. The ledgers must report rather than conceal adversarial unresolved
cases, step density, preparation stalls, and maximum adjacent change.

Passing these commands restores only `ReadyForVisualization` under the revised
pre-visualization contract. A profile-bound integer experiment cannot ratify the
visual continuity or playtest portions of Stage 0B, and no result in this update
authorizes Stage 1.

## Execution result

Implemented and executed on 2026-07-20.

The release `wer-loom` ledger passed 135 exhaustive small cases, 10,000
randomized permutation/schedule/cancellation cases, 128 ordered four-step
replanning/cadence cases, 128/128 ordinary probes, and 9/9 adversarial checks.
The worst ordinary normalization was 853 ns, worst Egress probe 729.788 us, and
worst independent step-certificate check 1.523428 ms. The revised Stage 0A
native/wasm parity digest is
`5c174f90a6c38bde0738224c69f3904d5de8a88cd95f9f4fed549701e7b2e40f`.

The release `wer-loom-0b` ledger passed 128/128 ordinary interactions, 10,000
randomized interaction/order/schedule/travel-preparation cases, and 9/9
adversarial checks. The ordinary corpus committed 37 non-noop canonical steps
over its 36,044,800 mm aggregate credited travel, reported 1.027 steps/km and 37
explicit preparation stalls, and observed a maximum adjacent Q24 semantic
change of 131,072 against the profile bound of 262,144. The worst complete
ordinary Stage 0B case was 1.823077 ms. The revised Stage 0B native/wasm parity
digest is
`5dcded27b76499ff86d1a4608dece3c54953834bf8ea875914495097db156bcd`.

The aggregate travel value is ledger input rather than canonical Model identity;
step density is the result compared by the gate. All required repository
commands passed:

- `cargo fmt --all -- --check`;
- warnings-as-errors workspace Clippy;
- native workspace check and complete workspace tests;
- the required seven-crate `wasm32-unknown-unknown` check;
- the Node wasm suite, including all four Loom/parity tests; and
- both release Loom ledgers.

`wasm-pack` emitted a non-fatal "failed to get wasm-pack version" tooling warning
after the Node tests, but returned success and all nine wasm tests (five library
tests and four parity tests) passed.

**Decision:** the revised machine-checkable contract is
`ReadyForVisualization`. The update closes the stale whole-segment commit,
State-root resampling, missing profile identity, and prepare/commit/capture
alignment gaps in the Stage 0 experiment. Stage 0B itself remains open: visible
mode distinction, perceived no-blank/no-reload continuity, and the
preregistered 80%/majority playtest gate have not been run, so this result does
not authorize Stage 1.

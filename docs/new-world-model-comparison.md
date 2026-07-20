# New World Model Comparison

## Status and scope

This document compares the four proposed replacements for the current world
model:

- [Option 1](new-world-model-option-1.md): a 32-dimensional latent manifold of
  complete procedural planets;
- [Option 2](new-world-model-option-2.md): a public attribute-native manifold
  realized as a finite spherical planet, with audited outcomes and a bounded
  two-endpoint presentation wake;
- [Option 3](new-world-model-option-3.md): a coupled exponential family of
  statistical world-laws realized on a finite spherical planet, with Fisher
  geometry and WFR/Bures presentation continuity; and
- [Option 4](new-world-model-option-4.md): the World Loom, a typed causal
  constitution navigated by transport and grammar rewrites.

The comparison uses [the conceptual model](conceptual-model.md) as the
requirements baseline. It evaluates the proposals as written, not their own
claims about one another. A few cross-references in Option 3 still describe the
superseded planar/per-tile form of Option 2; the substantive assessment below
uses the current Option 2 contract.

All four are designs rather than measured implementations. Consequently,
"meets" below means that the design supplies a credible, testable contract. It
does not mean that native/wasm determinism, real-time performance, memory
plateaus, or player comprehension have been demonstrated.

## Executive assessment

**Option 1 is the lowest-regret implementation baseline.** It has the most
complete, concrete, and testable planet model among the less ambitious options,
a strong portable determinism contract, and the best risk-adjusted chance of
producing varied but coherent worlds. Revised Options 2 and 3 now specify
comparably serious Canonical/fail-closed contracts, but add more ambitious
all-state audit or global moment machinery. Option 1's cold global work and
whole-coordinate cache turnover must still be benchmarked before it can be
called real-time.

**Option 4 has the highest ceiling and the highest risk by a wide margin.** It is
the only proposal whose state vocabulary can grow beyond a fixed latent axis or
sufficient-statistic set. It also has the strongest account of conservation,
relational structure, structural change, deterministic failure, and transition
correspondence. It should be treated as a staged research program through its
own Stage 0A/0B kill gates, not as an unconditional production commitment.

**Option 2 is now a credible direct-control alternative.** Its revised contract
uses exact public intrinsic coordinates, audits every core attribute against a
finite spherical Realization, makes Canonical Egress and Realization portable,
and confines its two-endpoint wake to Visualization state. Its principal risk
is no longer foundational ambiguity; it is whether domain-wide AttributeLocks,
fixed-point constrained navigation, planetary closure, and broad endpoint
turnover can all complete quickly without compressing world variety.

**Option 3 is the strongest fixed-vocabulary research alternative.** Its convex
reconciliation, bounded statistical modes, and Fisher geometry are elegant,
while a finite moment ledger now ties every steerable law mean to the realized
spherical planet within declared bounds. That bridge is still fitted and
certified machinery rather than an identity of the exponential family. V3 also
has the heaviest numerical and calibration surface among the compact-vector
options: dual solves, global moment closure, canonical enclosures, and living
mass transport all remain unmeasured.

### Decision matrix

The ratings describe confidence in the present proposal, not only its intended
end state.

| Criterion | Option 1 | Option 2 | Option 3 | Option 4 |
|---|---|---|---|---|
| Requirements coverage | **Strongest practical world-generation/runtime core**; Build and Attractor integration remain partial | **Strong**; finite planet/time, audited attributes, canonical entities, query grades, Builds, Attractors, and bounded continuity are integrated | **Strong**; finite planet/time, moment-checked attributes, entities, Builds, modes, Attractors, and bounded continuity are integrated | **Broadest specification**; covers the full reference planet and optional integration profiles, but much is explicitly research-stage |
| Portable determinism | **Strong** Canonical native/wasm contract; manifest still uninstantiated | **Strong on paper**; fixed-point Canonical realization, audits, Resonance, and commits fail closed under explicit bounds | **Strong on paper**; every permanent commit and semantic result uses the Canonical enclosure path; previews cannot choose state | **Strongest contract**; fixed-point, checked intervals, canonical operation paths, and fail-closed `Unresolved` results |
| Real-time confidence | **Moderate at best**; bounded local work, but important cold global costs are omitted from the budget | **Medium-low**; compact navigation is offset by global locks/audits, closure work, and broad two-endpoint regeneration | **Low to medium-low**; Newton/CG, global responsibility scaling and moment closure, calibration queries, and continuity transport are unmeasured | **Lowest**; explicit latency and resolved-rate targets are good gates, not evidence that the gates can be met |
| Attribute extensibility | **Low-medium**; optional derived channels are natural, new independent controls require refitting/versioning | **Low, explicitly acknowledged**; a new steerable or independent attribute changes locks, metric, schema, and Model identity | **Low**; the fixed sufficient-statistic schema, bank, and regime atlas define the ceiling | **Highest**; typed motifs, relations, strata, and adapters can be added under explicit package and kernel versioning |
| Implementation risk | **Medium-high, but comparatively contained** | **High**, centered on all-state attribute certification, fixed-point solves, spherical closure, and endpoint turnover | **High to very high mathematical, calibration, global-closure, and numerical risk** | **Very high**, explicitly acknowledged and staged |
| Runtime compute/memory | **Medium to high** | **Medium to high**; small state and bounded wake, but global audits and two endpoint snapshots can be expensive | **High among compact options** | **Largest planned surface; likely highest** |
| Intuitive steerability | **Best near-term confidence** if observable probes and Scope are calibrated | **Most direct audited mental model**; risks are collateral lock effects, one-mode compromise, and certification stalls | **Strongest formal fixed-schema reconciliation and explicit mode handling**; weakened by fitted mean-to-planet calibration | **Highest semantic ceiling**, with the greatest risk of opaque modes or `Unresolved` gameplay |
| Dependence on cross-world blending | **Lowest for continuous channels**; nearby committed states can be realized directly, though topology and asynchronous loading still need help | **High**; canonical state jumps `q0 -> q1` and the intended experience depends on a travel-length two-endpoint wake | **Very high for the intended experience**; canonical Q24 commits jump while WFR/Bures/Sinkhorn creates the visible drift | **Low for bounded continuous channels, high for structural events**; packet quanta are below declared continuity tolerances, while a rich Transition Plan reconciles discrete changes |
| Variety plus coherence | **Strongest likely deliverable** | **Plausible but lock-constrained**; concrete spherical closures and shared features remain uninstantiated | **Potentially rich but visibly bounded by one fitted statistical family and moment-correction system** | **Highest theoretical ceiling and strongest typed interconnection; least implementation evidence** |
| Novelty | High within a conventional procedural-planet architecture | High; public audited world coordinates, constructional AttributeLocks, and a bounded far-first endpoint wake | High; world-law/Fisher navigation, finite moment closure, and WFR continuity | Highest; typed causal programs, transport navigation, projective realization, and explicit correspondence |

## Important common ground

The proposals are not four unrelated generators. All four intend to provide:

- one global canonical state for one complete world;
- a finite planetary World Space with canonical spatial addressing and Model
  forcing time;
- lazy deterministic realization rather than stored generated planets;
- a non-Euclidean relationship between nearby worlds;
- global-prevalence Scope rather than spatial falloff;
- simultaneous, order-independent reconciliation of weighted Yearnings;
- Egress gated by physical travel at the Traveler layer;
- portable integer-derived permanent identity;
- immutable, dependency-keyed work that is intended to be schedule- and
  cache-independent; and
- a platform-neutral Model boundary with presentation history outside the
  canonical state.

Those are baseline requirements, not selection differentiators. The important
differences are the ontology of a world state, the strength of the canonical
numeric contract, how directly Yearnings control realized outcomes, how nearby
worlds share procedural innovation, and how much runtime/compiler machinery is
needed.

## 1. Requirements, determinism, and real-time compute

### Option 1

Within the world-generation and runtime core, Option 1 is the strongest
practical match to the conceptual requirements. It specifies a finite oblate
planet, exact cube-map addresses, canonical forcing time, geology, water
inventory, drainage, climate, soil, ecology, entity identity, immutable queries,
accuracy grades, continuity-risk reporting, and a testable Yearning solve.

Its integration coverage is thinner. Builds receive a clean Model-boundary
paragraph rather than a reproduction contract, and community Attractor evidence
is external to the Model without a comparable abuse-resistance and removal
design. Those gaps matter for full conceptual conformance, though not for the
core generator decision.

Its three determinism grades are appropriately separated: portable integer
identity, bit-identical Canonical realization on native and wasm, and bounded
but potentially low-bit-different Interactive realization. Canonical results
specify traversal, iteration, rounding, and portable transcendental
approximations before an Impression is committed.

The contract is still incomplete until the parameter manifest fixes every
coefficient and numeric operation. There is also a versioning contradiction to
resolve: `minor` is described as capable of adding optional capabilities without
changing old results, while hashes are described as including the full Model
identity, apparently including `minor`.

Portable polynomial approximations are necessary but not sufficient for the
claimed native/wasm bit identity. The eventual manifest and kernels must also
freeze FMA contraction, subnormal handling, conversions, intermediate rounding,
and reduction semantics.

The real-time design is locally bounded, but the published operation table is
not a complete cold-path budget. In particular, it omits or does not isolate:

- the 16,384-sample, 16-step global sea-level solve for a new coordinate;
- the 1,536-cell, six-level climate work and monthly outputs;
- the dependencies and cold work beneath the stated sub-2-ms, 256-probe metric
  and Yearning budget; and
- possible population or refresh of coordinate-keyed preference buckets over
  the 4,096-lineage species pool.

Because cache keys include the complete Possibility coordinate, continuous
travel may get little reuse from per-coordinate global caches. Option 1 is
structurally plausible at real-time rates, but only a cold-snapshot and
continuous-Egress benchmark can establish that.

### Option 2

Option 2 now supplies a broad, explicit requirements contract. World Space is a
finite round planet with a nested twelve-patch equal-area address, unique seam
and pole ownership, a canonical integer forcing clock, a planetary closure, the
nine-layer terrain-to-ecology graph, stable entities, immutable query grades,
typed failures, Builds, and removable multimodal Attractors. Every core
YearningSteerable value has a declared finite spherical or lineage population
and an AttributeLock/audit obligation against the final Realization.

Its revised coordinate contract is internally consistent. The exact world
address is 24–48 unsigned Q32 lattice words with declared per-axis commit
quanta. A separate Traveler-owned fixed-point Navigation Accumulator retains
subquantum progress but cannot affect `W` until an atomic validated commit. The
intent digest resets unrelated accumulated progress, and a fixed-tick movement
odometer makes the same path independent of rendered-frame subdivision.

Canonical reductions use checked integer accumulation; attributes, metric,
active-set solve, periodic functions, Resonance, audit, and commit selection use
fixed-point kernels and outward enclosures. Preview arithmetic cannot choose a
world. The native/wasm claim is therefore now comparable in form to the other
strong Canonical contracts, though none of the required tables, coefficients,
or kernels has been implemented and tested.

The path-dependent per-tile `Xi` field has been removed. Canonical content
changes immediately from `W(q0)` to `W(q1)`; Visualization may retain one
bounded old/new `TransitionRecipe`, and a Traveler-owned cooldown prevents a
third ordinary endpoint from accumulating before the transition interval ends.
Eviction or absent history falls back to `W(q1)`, so presentation history is no
longer cache authority. The remaining continuity risk is visual: discrete
topology has only fixed-slot/event-page staging, and the displayed old-looking
surface must remain compatible with canonical `q1` collision and movement.

The proposal also retracts its microsecond and thin-annulus claims. Its ledger
now includes fixed-point KKT work, Attractor distance probes, global locks and
audits, sea/climate closure, endpoint generation, and Impression confirmation.
Those operations are bounded in the design, but a commit can invalidate broad
composed output and require two endpoint dependency closures. Real-time
confidence therefore remains below Option 1 until cold and sustained-Egress
measurements pass.

### Option 3

Option 3 gives a fixed coordinate a precise statistical meaning and makes
reconciliation a strictly convex problem with a unique target inside each
selected statistical mode. Its revised Realization is a finite HEALPix-NESTED
twelve-patch sphere with canonical integer time, water inventory and sea-level
closure, drainage, climate, ecology, entities, immutable accuracy grades,
Build reproduction semantics, and normalized removable Attractor clusters.

V3 now separates known causal regimes into a bounded atlas rather than averaging
all stories into one law. Each regime/Attractor candidate has one convex target
and safe corridor; separated near-equal candidates return `AmbiguousModes` or
require an explicit Traveler selection. Accentuate and complement Repress are
one-sided, Hold records its activation snapshot, and Attractor evidence sharpens
a cluster without multiplying its center toward an extreme.

The law-to-ground bridge is also much stronger. One coupled
categorical-Gaussian family supplies scalar/prevalence cross-covariance, all
nearby worlds transform coordinate-independent spherical innovations, and a
finite whole-planet responsibility apportionment plus moment ledger checks every
steerable statistic against the final Realization. This makes the requested mean
operationally testable. It does not make the deterministic planet a draw with
the law's entire higher-order distribution; the bank, correction maps, and
error bounds remain fitted and certified machinery.

Permanent navigation no longer rounds an ordinary float result. The Canonical
path freezes reductions and portable math, encloses the dual solve and mixture
geodesic, commits only when every component selects one Q24 cell, and otherwise
returns a deterministic continuation or `Unresolved`. Interactive math is only
a preview. This repairs the earlier cross-platform and quantization-boundary
gap on paper.

The price is a larger cold and numerical surface. Every navigation tick may
evaluate several regime/Attractor candidates and run Newton/CG, arclength, and
support solves; a new spherical state may also require `O(N_c R)` responsibility
scaling, sea/drainage/climate work, simultaneous nonlinear moment closure, and
visible tile regeneration. WFR/Bures buffers and optional Sinkhorn work remain
presentation costs. V3 now places all of these in one native/wasm ledger with
completion-rate gates, but none is measured.

### Option 4

Option 4 has the strongest requirements and determinism specification. Its
Canonical contract includes normalized packet bytes, checked integer totals,
fixed-point costs and coefficients, canonical sparse ordering and balanced
reductions, portable tables for transcendental operations, bounded active-set
selection, complete dependency closures, and explicit interval results. If a
result cannot be certified under the work cap, the API returns `Partial` or
`Unresolved`; it never returns a platform-dependent Canonical best effort.

That semantic strength does not make the runtime feasible. A representative
Egress probe may inspect eight modes, two rewrites, four levels, twelve
transport blocks with as many as 256 atoms, path feasibility intervals, and
separate free/valid Resonance probes. The proposed target is below 4 ms native
and 10 ms wasm at 10 Hz while at least 99% of ordinary probes complete. The
target is an appropriately strict kill gate and an aggressive research bet.

Option 4 made latency and resolution rate one product metric; the revised
Options 2 and 3 now adopt the same essential discipline in their ledgers. A
solver that is fast because it frequently returns `Unresolved` does not meet the
requirement. Until the Stage 0A/0B gates pass, Option 4 has the best contract on
paper and the lowest confidence of meeting the interaction envelope.

### Requirements conclusion

No option currently proves real-time operation or native/wasm parity. For a
near-term implementation, Option 1 still has the best balance of specification
strength and feasibility. Revised Option 2 is now a meaningful competing
prototype when direct audited control is the priority; revised Option 3 is the
more research-heavy fixed-law prototype when statistical modes and living-mass
transport are the priority. Option 4 is stronger semantically but cannot be
ranked as production-feasible before its early gates.

## 2. Flexibility and extensibility

It is important to distinguish adding a query from adding a new independent way
for worlds to vary.

| Change | Option 1 | Option 2 | Option 3 | Option 4 |
|---|---|---|---|---|
| Add an optional derived observable | Relatively easy through a new capability/channel | Compatible only if it does not enter state, steering, metric, identity, or old dependency keys | Compatible if it is derived from existing canonical channels or means | Native through a capability and semantic adapter |
| Make a new attribute directly steerable | May fit existing latent directions; otherwise refit decoder/metric and version | Changes the attribute chart, Jacobian, metric, and usually coordinate schema | Changes the sufficient-statistic set, free energy, bank, metric, and calibration | Add a typed observation and sensitivity path; still requires compiler evidence and versioning |
| Add a new independent physical/ecological degree of freedom | Usually a new major model or latent redesign | New public intrinsic dimension, locks, and address schema; Model-major | A new family/refit; the fixed schema is an explicit ceiling | Add a motif, relation, law level, or stratum if the grammar and kernel can certify it |
| Add a new causal regime or relationship topology | Awkward discrete exception around the smooth decoder | Deliberately poor fit for the fixed public manifold | Possible only inside the bounded frozen regime atlas; new regimes require identity/bank work | First-class through zero-mass introduction, typed rewrites, and relation measures |

Option 4 therefore wins extensibility decisively, but it is not cost-free or
unbounded. New opcodes or canonical operations require a kernel/application
version; some phenomena still require a new stratum or major package; packet,
grammar, compiler, and proof sizes have hard ceilings.

Among the compact options, Option 1 has the cleanest separation between latent
addressing, derived channels, capabilities, and observations. Revised Option 2
now states its fixed-vocabulary boundary honestly: appending a directly
steerable attribute is a Model-major change because the public manifold, locks,
metric, reduction schema, and usually address all change. Option 3 is the most
mathematically coupled: in a minimal exponential family, adding a sufficient
statistic changes the coordinate dimension and the object that generates nearly
every navigation operation. Its bounded regime atlas handles known alternatives
without providing open-ended structural extensibility.

## 3. Risks and ambiguity

### Option 1

- The frozen decoder and fitted corpus can be perfectly deterministic while
  producing implausible, repetitive, or unintentionally correlated worlds.
- A 256-location probe summary can miss localized or rare features, especially
  when Scope claims to represent tails near 0.1% prevalence.
- The global cold work and whole-coordinate dependency keys may cause bursts or
  broad cache turnover and regeneration during continuous Egress.
- Exact species genomes and entity ids hash the complete coordinate and can
  churn at every quantum. The proposal does distinguish q-specific
  manifestations from persistent lineage slots, but every downstream ecology,
  identity, and correspondence consumer must use the correct grade or a smooth
  world step can still look like wholesale replacement.
- Topology margins expose river, lake, biome, and entity discontinuities; they
  do not by themselves make those transitions visually acceptable.
- If a Visualization retains old near-field content, the proposal does not say
  how a click on an old-only subject maps to the current canonical Impression.
  Recording the current state is safe but may not match what the player saw.

### Option 2

- Certifying a monotone AttributeLock and final audit tolerance for every core
  attribute over every valid lattice state is a very strong obligation. Failed
  interactions among locks, conservation, and downstream physics can shrink the
  valid state set, cause frequent `Unresolved`, or sterilize the worlds.
- The custom equal-area grid has substantial trusted detail at seams and poles:
  fixed-point direction maps, polar control volumes, conservative
  restriction/prolongation, drainage ownership, and bounded stencil condition
  all need independent fixtures.
- The state-independent spherical feature bank may reveal a common procedural
  skeleton. Attribute locks and fixed global corrections can make several worlds
  satisfy their audits while sharing a recognizable house style.
- The fixed-point metric/active-set solve, Attractor distance oracle and finite
  differences, complete commit audit, and broad endpoint invalidation may make a
  nominally small navigation core expensive or frequently unresolved.
- `NoAcceptedRay` can stall even when an unsearched off-ray lattice move would
  improve the objective. The single compromise direction also cannot explain
  genuinely different causal routes.
- The wake is bounded and nonauthoritative, but its fixed-slot/event-page
  staging is not a general river/species correspondence solve. Falling back to
  immediate `q1`, or visually retaining `q0` while collision uses `q1`, can
  still produce visible discontinuities and Impression/display mismatch.

### Option 3

- The archetype bank is a systemic quality risk: it defines validity, means,
  geometry, reachable combinations, regime atlas, and much of steering, but is
  validated by a corpus rather than a mathematical identity.
- The law is over idealized whole-planet summary atoms while the player receives
  one deterministic mean-matched representative. The finite moment ledger makes
  that bridge testable for every steerable statistic, but it does not guarantee
  the law's higher-order distribution or visible local experience.
- Responsibility scaling, quota corrections, and coupled nonlinear moment
  closure can sterilize spatial structure or repair one statistic at the expense
  of another. The claimed all-cell contraction and simultaneous idempotence
  certificates are difficult trusted artifacts.
- The coupled family and nonstationary/common-innovation fields repair the old
  independence and reseeding gaps, but a fixed bank, shared low modes, and a
  bounded synthetic physics family may still produce a recognizable house style.
- The bounded regime atlas prevents known causal stories from being averaged,
  but cannot express an unforeseen regime. Frequent `AmbiguousModes` or bland
  within-mode compromises would make the formal solution poor gameplay.
- Portable commits require a large numeric kernel: softmax and dual inversion,
  CG, interval quadrature, responsibility scaling, spherical tables, and moment
  closure. Fail-closed `Pending`/`Unresolved` protects identity but may prevent
  responsive travel.
- A coordinate change can trigger global census, sea, drainage, climate, moment,
  entity-summary, and visible-tile work. Common innovation preserves
  correspondence but does not preserve coordinate-keyed composed caches.
- WFR genuinely transports resident living measures, but abiotic fast paths
  mostly reshape spectra rather than moving features. Repeated rebases,
  topology events, and degraded fallbacks can still create artifacts despite
  the two-buffer bound, and old-only displayed organisms are uncapturable.

### Option 4

- Runtime transport, rewrite, active-set, correspondence, and path-feasibility
  searches can exceed their caps. Semantically correct `Unresolved` results may
  still yield an unplayable product.
- Projective restriction creates one coherent synthetic hierarchy, not a proof
  that a continuum physical model converges. Hard coarse constraints can create
  visible or systemic coarse-grid artifacts.
- Reduced bases can fail near bifurcations; nonconvex active sets can grow
  combinatorially; compiler parameter-cell subdivision can explode.
- Generated certificates, bounds, and proof artifacts can be wrong. Independent
  checking reduces but does not remove the trusted implementation surface.
- Strong convexity and uniqueness can sterilize worlds; relaxing them brings
  back candidate explosion and ambiguity.
- A global Scope request may legitimately invalidate most chunks. Structural
  sharing is a benchmark hypothesis, not a guaranteed local-update theorem.
- A State root is not self-decoding. Large packet/chunk closures make standalone
  Impressions and package distribution materially heavier.
- Typed ground costs and law weights determine what feels intuitively causal;
  type safety and solver certificates cannot prove that those choices are fun.
- A continuous Egress Plan does not make its non-packet points capturable.
  Unresolved correspondence can delay an exact Impression during a visible
  blend even when navigation itself remains valid.

Option 4 exposes and contains its risks more honestly than the other proposals,
but it also has many more independent subsystems in which unknown unknowns can
hide. Option 1 has the smallest unresolved research surface. Revised Option 2
has a coherent contract but a demanding all-state audit and spherical/numeric
implementation surface; Option 3 adds still more fitted geometry, global moment
machinery, and transport. Both now fail or succeed on measurable gates rather
than unresolved document contradictions.

## 4. Complexity, compute, and memory

| Dimension | Option 1 | Option 2 | Option 3 | Option 4 |
|---|---|---|---|---|
| Canonical coordinate before metadata | 32 `i32`s, about 128 bytes | 24–48 `u32`s, about 96–192 bytes | About 40 `i32`s, about 160 bytes | Up to 64 KiB and 4,096 entries, plus required chunk closure |
| Navigation core | 256 realized probes, Jacobian/metric, fixed trust-region solve | Exact request reduction, attribute Jacobian/metric, fixed-point active-set solve, certified Attractor probes, commit audit | Up to about 256 archetypes, bounded modes, convex targets, dual Newton/CG and mixture-arclength enclosures | Bounded multimode route search, typed transport, rewrites, path certification, multiple Resonance probes |
| World realization | Global sea/climate work plus local terrain-to-ecology stack and 4,096 lineage pool | Spherical feature bank, planetary water/energy closure, nine layers, AttributeLocks/audits, bounded ecology | Common spherical modes, global sea/drainage/climate, `O(N_cR)` responsibility scaling and moment closure, bounded candidates | Projective planet, global/coarse sections, reduced bases, variational physics/ecology, certified refinement |
| Continuity work | Transition descriptor; Visualization owns retention/blending | One recipe, at most two endpoint worlds, scalar far-first blend, optional paged topology events, commit cooldown | WFR living/biome transport, Bures/spectral abiotic reshaping, optional coarse Sinkhorn, two-buffer rebase | Transport couplings, persistence, exact bounded feature matching, split/merge event pages |
| Package/tooling | Frozen numeric manifest and canonical kernels | Public attribute/lock manifest, fixed-point kernels, custom sphere tables, closure and audit certificates | Fitted statistic/archetype/regime/field bank, sphere and portable-math tables, moment certificates | Compiler-generated operators, bases, restriction maps, interval bounds, certificates, fixtures, and optional AOT kernels |
| Primary memory risk | Per-state global caches and broad cache turnover | Two endpoint closures, broad state-dependent cache turnover, paged evidence/event data | Bank, global-ledger scratch, solver scratch, transport buffers, and regenerated endpoint tiles | Package/startup closure, packets/chunks, solver state, transitions, certificates, and caches |

The likely engineering-complexity ordering is:

```text
Option 1 ≲ Option 2 < Option 3 << Option 4
```

That is not a reliable total runtime ordering. Option 2's dense navigation is
small, but its all-state audits, spherical closure, and two endpoint snapshots
can dominate it. Option 1's unbudgeted global work may likewise be expensive.
Option 3's algebraic metric avoids realized probes, while its dual solves,
`O(N_cR)` moment machinery, and continuity/ecology path are heavier. Option 4
has the largest planned runtime surface and is likely the heaviest; it is
unambiguously the largest memory, package, and compiler commitment.

## 5. Intuitive steerability

Steerability is not only whether the mathematical target matches a request. The
Traveler also needs the changing environment to be a legible, capturable
representation of the path toward that target.

There are two materially different continuity contracts:

- In an **operationally continuous Model**, Egress commits sufficiently dense
  intermediate states, each intermediate Realization is the authoritative world
  the Traveler is seeing, and an Impression can address that state directly.
  Visualization still handles animation and isolated topology events, but it
  does not have to invent most of the transition.
- In a **checkpoint/jump Model**, only old and new checkpoints are canonical.
  Any apparent intermediate terrain, ecology, or organism is a Visualization
  composite. An Impression must record one checkpoint, never the displayed
  mixture. This creates a **capture-fidelity gap**: capture may remain available,
  but it cannot preserve the transient environment exactly and may be delayed or
  refused for a displayed subject that has no current-world counterpart.

No proposal explicitly imposes a blanket period in which *all* Impressions are
forbidden. Canonical query work can delay capture in every option, independent
of blending. The important distinction is whether the particular environment or
subject being shown during Egress is itself canonical and capturable:

| Option | Are visible intermediate worlds authoritative? | Impression behavior during visible transition |
|---|---|---|
| Option 1 | Closest to yes for smooth channels: the generator and Egress path are continuous in the latent coordinate, and small committed states can be rendered directly. Discrete topology remains eventful. | An Impression records the current canonical state, never a local blend. There is no stated transition-wide blackout, but the proposal does not fully specify how capture maps an old retained/blended subject to that current state. |
| Option 2 | No. A commit atomically replaces `q0` with `q1`; the far-first wake is a travel-length Visualization blend of the two endpoints. | Capture, inspection, and picking read `W(q1)` throughout the wake. General capture is available, but the blended appearance and any old-only displayed subject are not capturable as shown. |
| Option 3 | No. Each Q24 commit selects a new law; WFR/Bures/Sinkhorn morphing is transient presentation and rapid commits may repeatedly rebase it. | Capture always samples the newest canonical law. A displayed organism whose common slot is absent at that endpoint is explicitly refused, so subject-specific capture can be unavailable throughout its fade. |
| Option 4 | Partly for smooth channels: each packet is authoritative and one packet quantum must stay below its declared continuity tolerance. Intermediate non-packet path points are still not capturable worlds, and structural events require presentation reconciliation. | A resolved Transition Plan maps the displayed subject to the current packet. Otherwise exact capture is delayed or downgraded to attribute-by-value with `transition_unresolved`; the blend itself is never recorded as canonical. |

This makes dependence on blending a product-level risk rather than only a
renderer detail. A Traveler may spend most of sustained Egress inside a wake or
rebased morph even though each individual transition is bounded. A useful
prototype metric is therefore the fraction of traveled time for which the
display is not the current canonical Realization, together with the fractions
of attempted captures that are exact, value-only, delayed, or refused.

### Option 1: measured outcomes, indirect controls

Option 1 defines each steerable attribute through an observation function,
population measure, membership function, applicability, uncertainty, and
derivative. Scope targets a soft global quantile, and the trust-region solve
balances fit, distance, continuity risk, and Hold terms. This is indirect for a
player but grounded in measured world output. It has the best near-term chance
of doing what a Yearning appears to ask, provided the fixed probes and decoder
are calibrated against actual player observations.

The main UX risk is proxy error: the metric and objective may say a rare trait
changed while the player never encounters it, or may miss a localized phenomenon
that dominates the player's experience.

Option 1 is least dependent on cross-world blending for its core experience.
Its fields share residual structure and vary continuously with the latent
coordinate, while Egress follows a continuously differentiable path and commits
fine Q1.23 states. If current-state generation keeps up, the Visualization can
show each committed intermediate world directly and portable capture can confirm
that same state. Blending is still needed around river/entity/classifier events
and when asynchronous realization lags. If the Visualization chooses to retain
old near-field content, the current proposal says the Impression records the
canonical state rather than the mixture but lacks Option 4's explicit
correspondence/refusal rule for the displayed subject.

### Option 2: direct controls with constructional outcome audits

Option 2 is easiest to explain: weighted requests form an attribute target and
a constrained natural gradient moves toward it. Designers can inspect every
public intrinsic axis, the attribute Jacobian, and the coupling penalty.
Prevalence now has a fixed spherical/lineage denominator and every core request
is accepted only when its AttributeLock and final audit certify the realized
value. Accentuate and complement Repress are one-sided, Hold uses an activation
snapshot, and scalars that lack prevalence semantics are explicitly Hold-only.

The risk has shifted from weak meaning to difficult delivery. Locks can force
collateral changes or narrow variety, request-specific local support can slow a
clear global intention, one direction can average qualitatively distinct
solutions, and `NoAcceptedRay` or an unresolved audit can stall a request. If
those gates pass, Option 2 offers the strongest direct fixed-vocabulary mental
model.

Its steering math is direct, but its visual feedback is not. Every accepted
step is an atomic `q0 -> q1` jump, followed by a prescribed travel-length wake;
the cooldown prevents another ordinary commit until that interval ends. Showing
`W(q1)` directly would preserve Impression fidelity but expose the global jump.
Showing the intended wake makes the journey legible, but any Impression created
during it describes `q1`, not the blended world on screen. This is a high and
deliberate dependence on Visualization compensation.

### Option 3: unique targets per statistical mode, bounded visible bridge

Option 3 gives Scope the cleanest fixed-schema mathematical meaning: it targets
a mean of the world-law. The KL proximal term makes retaining the current law
explicit, each bounded regime/Attractor candidate has one unique convex
compromise, and separated near-equal modes remain selectable or ambiguous rather
than being silently averaged. Complement Repress, activation-time Hold, and
normalized multimodal Attractors are now explicit. Resonance reports ecological
support, requested-direction susceptibility, and disagreement.

The player still sees one deterministic representative rather than the abstract
law. The finite moment ledger bounds every steerable mean against the planet,
which is a substantial improvement, but coarse populations, correction error,
and encounter bias can leave the visible local experience unlike the global
target. Mode choice and `Pending`/`Unresolved` results also add more UX surface
than Option 2's single direct direction.

V3 depends even more on its Visualization transition for the intended feel.
Canonical movement is a sequence of enclosed Q24 law commits; the visible
migration, bloom, extinction, and abiotic reshaping between them are WFR/Bures
presentation, not intermediate worlds. During sustained Egress, repeated commits
may keep rebasing the morph, so the Traveler can remain in a noncanonical-looking
environment for an extended journey. General Impression creation still targets
the newest law, but a fading organism absent from that law is explicitly
uncapturable until it has a canonical counterpart.

### Option 4: causally legible surprise, if it resolves

Option 4 has the best semantic definitions: absolute one-sided Scope,
complement-based Repress, Hold against the activation snapshot, explicit
applicability denominators, exact hierarchical weighting, distinct causal modes,
and reported compromise/error intervals. It can tell the UI whether gliding
became prevalent through canopy, cliffs, atmosphere, or another certified
route, and its Transition Plan can explain births, deaths, splits, and merges.

That expressive power raises the UX burden. Observables are deliberately not
control coordinates; least-cost causal consequences may be non-obvious; modes
need selection; and partial or unresolved results must be communicated without
making the Yearning feel broken. Option 4's proposed playtest target—most
players identify the requested direction while still finding consequences
surprising but coherent—is exactly the right kill gate and is currently only a
target.

The Loom has the richest transition semantics but remains a checkpoint model.
It reduces ordinary blend dependence by requiring every packet quantum to keep
continuous-channel changes below a declared tolerance; a Visualization can show
those current packets directly. Its continuous transport/rewrite path explains
what happens between commits but does not make non-packet points capturable
Model States. Structural events still require a Transition Plan, which can map
a blended feature to a current canonical subject better than the other
proposals. When correspondence is unresolved, exact capture is delayed or
reduced to a value-only record. The machinery makes jumps more intelligible and
less frequent for smooth content; it does not eliminate them.

### Steering conclusion

For a fixed vocabulary, Option 1 retains the best risk-adjusted implementation
confidence and the clearest route to directly rendering capturable intermediate
states. Option 2 has the most direct audited control contract but deliberately
jumps between worlds. Option 3 has the cleanest statistical geometry and
explicit fixed-mode reconciliation but depends most strongly on an ongoing
presentation morph. Option 4 has the highest long-term ceiling for intuitive
semantic requests and explanatory surprise, plus the best jump-correspondence
data, but the lowest confidence until ordinary requests resolve quickly and
pass blinded playtests without unacceptable capture gaps.

If “what I see at every point of Egress can immediately become an exact
Impression” is a hard product requirement, none of the four proposals fully
satisfies it as written. Option 1 is the closest starting point. Options 2, 3,
and 4 would need a Model-level change that promotes sufficiently dense path
intermediates to authoritative, capturable states; a more elaborate renderer
cannot close that semantic gap by itself.

## 6. Unique and novel aspects

### Option 1

- A finite procedural planet with canonical spatial/time addressing.
- Shared spherical harmonics and smoothly transformed hashed residuals, giving
  nearby worlds a common source of detail.
- Water-volume-derived sea level, deterministic hierarchical drainage, and
  contractive climate/soil/ecology blocks.
- A pullback metric over realized observable probes rather than raw latent axes.
- Explicit classifier/topology margins and transition-risk descriptors.

### Option 2

- A torus-times-box public intrinsic topology whose axes have named attribute
  semantics rather than an opaque latent interpretation.
- Constructional AttributeLocks and final spherical/population audits that make
  every core steerable coordinate a bounded claim about realized output.
- A compact fixed-point constrained least-squares/natural-gradient Egress
  pipeline with a separate subquantum Traveler accumulator.
- A custom equal-area spherical grid and a far-first, exactly two-endpoint
  presentation wake with no per-tile world coordinate.
- Certified multimodal KDE Attractors with removable evidence, geodesic distance
  bounds, and dual-space rate matching.

### Option 3

- A world defined as a coupled exponential-family probability law over typed
  whole-planet observation records.
- One free energy generating the mean map, Fisher metric, KL/Bregman comparison,
  and convex reconciliation geometry, with a bounded atlas for separated modes.
- Natural/mean dual coordinates that make prevalence a coordinate of the law.
- A finite spherical responsibility apportionment and moment ledger tying every
  steerable law mean to one deterministic representative planet.
- Coordinate-independent spherical innovation and bounded hash-thinned candidate
  ecology, preserving slots and features across nearby laws.
- Information geometry for navigation and WFR/Bures only for presentation
  continuity.

### Option 4

- A Possibility Coordinate that is a typed causal program plus multiscale
  measures, coefficients, and relational couplings.
- Structural regime changes through typed zero-mass introduction and grammar
  rewrites rather than hidden discontinuities in a smooth decoder.
- A state-independent universal innovation thread transformed by each
  constitution, preserving common procedural chance across worlds.
- Projective planetary realization with explicit conservation, restriction,
  residual, and failure contracts.
- Transport navigation plans reused as correspondence evidence for entities,
  species, and topology events.
- A compiler-generated, certificate-carrying data package with independent
  runtime checking.

## 7. Variety, uniqueness, plausibility, and interconnection

The number of addressable states is not the limiting factor in any option; even
the fixed-vector spaces contain far more coordinates than can be visited. The
real issue is semantic rank: how many independent kinds of world change exist,
how well the generator uses them, and whether constraints produce coherent
consequences rather than repetitive interpolation.

### Option 1

Option 1 is the strongest risk-adjusted proposal. Global harmonics, shared
multiscale residuals, plates, ocean inventory, terrain, drainage, climate,
soil/productivity feedback, a 4,096-lineage pool, and bounded local ecological
assembly provide a concrete path to diverse worlds with causal links.

Its limits are Earth-like bounds, 32 latent dimensions, a fixed decoder, fixed
probe bias, and the possibility that all worlds reveal a common procedural
skeleton. Validity-by-construction guarantees bounds and solver properties, not
that every decoded world is interesting or scientifically plausible.

### Option 2

Option 2 now has a concrete route to interconnected variety: state-independent
spherical feature sites, a planetary water/energy/productivity closure, the
nine declared layers, conserved inventories, bounded ecology, and
coordinate-specific manifestations over stable candidate slots. Nearby states
reshape a common feature bank rather than reseeding every detail, and no
per-tile possibility coordinate can tear physical layers apart.

Its limits are different now. Most layer algorithms remain manifest
obligations rather than instantiated equations; direct AttributeLocks and
global corrections may trade away spatial richness to hit audited outcomes;
and the common feature bank can expose a house style. One fixed public manifold
also cannot express genuinely new causal regimes. It is plausible, but still
has less demonstrated generative depth than Option 1.

### Option 3

Option 3 can generate enormous sample-level variety and encode plausible
statistical correlations through its coupled archetype bank. Common spherical
innovation, nonstationary plate/regime structure, water and drainage closure,
bounded candidate ecology, and living-mass continuity could make nearby worlds
both recognizable and unusually evocative. The finite moment ledger makes
global law means accountable to the final planet rather than relying on an
asymptotic ecology argument.

However, every world remains inside one fitted statistic vocabulary, bank, and
bounded regime atlas. Shared low modes and aggressive moment correction can
produce a recognizable house style or sterilize higher-order structure. A
planet can satisfy every certified mean and conservation bound while still
feeling causally weak, repetitive, or uninteresting.

### Option 4

Option 4 has the highest theoretical ceiling. Different causal programs,
inventories, phase regimes, relation graphs, motif measures, multiscale patches,
and ecology modes can vary independently while typed units, conservation,
couplings, global sections, and refinement contracts keep them interconnected.
The common innovation thread should also make nearby changes feel like
transformations of one world rather than reseeding.

Those are guarantees only relative to the synthetic laws in the package, not
proof of Earth science or fun. Strong convex closures may sterilize outcomes;
nonconvex modes may exceed search bounds; bounded packets may exclude important
variation; and no world-quality corpus yet demonstrates the claimed range.

### Variety conclusion

- **Best likely deliverable:** Option 1.
- **Highest eventual ceiling:** Option 4.
- **Most distinctive statistical/ecological family:** Option 3.
- **Most direct audited variety controls:** Option 2.

## 8. Other material differences

| Dimension | Option 1 | Option 2 | Option 3 | Option 4 |
|---|---|---|---|---|
| Initial World Space | Finite oblate planet, cube map | Finite round planet, custom nested twelve-patch equal-area grid | Finite sphere, HEALPix-NESTED twelve-patch profile | Finite oblate planet, nested icosahedron |
| Canonical time | Orbital/environmental forcing | Integer epoch with orbital, rotational, seasonal, and optional tidal forcing | Integer epoch with orbital, rotational, seasonal, tidal, and phenology forcing | Orbital, tidal, seasonal forcing plus replay boundary |
| Nearby-world coupling | Same residual gradients, smoothly transformed | State-independent spherical feature sites; attributes change gains, filters, and thresholds | Coordinate-independent modes, plates, candidates, and lineage slots transformed by the law | Explicit shared innovation thread transformed by state |
| Continuity | Model reports risk/descriptors; Visualization blends | Canonical `q1` plus one far-first two-endpoint Visualization recipe and canonical cooldown | Visualization transports living/biome mass and spectrally reshapes abiotic fields, with bounded rebase | Model emits law/feature/topology correspondences; Visualization owns presentation history |
| Impression during visible transition | Records the current canonical intermediate state, never the mixture; old-only blended-subject handling is unspecified | Records `q1`; the wake itself is never capturable, and picking is canonical `q1` | Records the newest law; refuses a displayed organism absent from that endpoint | Uses Transition Plan correspondence; otherwise delays exact capture or records value-only with `transition_unresolved` |
| Multiple plausible consequences | Up to three local compromise directions in flat cases | One constrained least-cost direction; selected Attractor mode stays separate | Bounded regime/Attractor candidates; one unique convex target per selected mode | Bounded, structurally distinct path modes with explicit selection |
| Failure model | Errors, bounds, unresolved identities, acceptance gates | General `Complete`/`Continue`/`Partial`/`Unresolved`; Egress atomically commits, no-ops, or fails closed | `Complete`/`Pending`/bounded `Partial`/`Unresolved`; atomic commits fail closed | `Complete`, deterministic continuation, `Partial`, `Unresolved`, or certified unreachable |
| Shareable state | Compact coordinate and Impression record | Compact attribute state and spherical Impression; accumulator/cooldown/wake are run-local | Compact law coordinate and spherical Impression; transport history is run-local presentation | Merkle-addressed packet; root requires a self-contained chunk closure |
| Offline maintenance | Hand-designed/fitted manifest | Hand-designed attribute/lock, sphere, closure, and numeric manifest with all-state certificates | Fitted archetype/statistic/regime/field bank plus sphere, moment, and numeric certificates | Compiler-generated operators, bases, bounds, certificates, and fixtures |
| Delivery shape | One substantial but conventional clean-slate model | Substantial attribute-native spherical model with a demanding audit/numeric program | Research-heavy fixed-family spherical model with global moment and transport systems | Multi-stage kernel, planet, ecology, records, and integration program |

## Cross-reference reconciliation

The revisions have resolved most of the source-hygiene and sibling-description
issues recorded by the previous comparison. Option 2 now uses the repository's
declared Terrain/Geology/Drainage/Climate order, names the native
`LaneExecutor`, keeps canonical generation CPU-side, and no longer contains the
title, signed-Q32, or work-stealing artifacts. Option 3 now describes itself as
a compact fixed vector rather than claiming to abandon vectors, and its World
Loom comparison acknowledges both Loom versioning limits and the full
transport/rewrite/control-path navigation mechanism.

Two Option 3 references to Option 2 remain stale:

- its opening describes Option 2 as a plane with a travel-gated relaxation
  wake; and
- Section 17 says Option 2 retains a path-dependent spatial wake.

Current Option 2 instead uses a finite sphere and makes canonical content exactly
`W(q, x, time)`. Its only wake is a bounded old/new Visualization recipe; no
resident tile carries a possibility coordinate. Option 3's broader shorthand
that Options 1 and 2 share a latent-decoder shape is also loose for the current
Option 2, whose public intrinsic axes and decoded audited attributes are
deliberately non-opaque.

The central substantive contrast remains current: Option 2 uses public audited
attribute geometry, Option 3 uses a fixed statistical family and Fisher geometry
with optimal transport confined to presentation continuity, and Option 4 makes
typed measures and programs the state and uses transport plus rewrites to choose
and explain paths through Possibility.

## Recommendation and decision gates

### Recommended default

Adopt **Option 1 as the implementation baseline**, conditional on two early
spikes:

1. benchmark cold snapshot creation and sustained Egress on native and wasm,
   including sea level, climate, metric probes, visible-tile regeneration, and
   cache/memory plateaus; and
2. run blinded Yearning/Scope playtests against actual realized prevalence,
   including rare traits, conflicts, Hold, barren regions, topology changes,
   and Impressions captured during sustained Egress.

Useful ideas from the other proposals can improve an Option 1 successor without
adopting their entire ontology: Option 2's constructional outcome audits,
request-specific support, and bounded endpoint/cooldown contract; Option 3's
separate fixed modes, normalized Attractor clusters, and finite moment ledger;
and Option 4's absolute one-sided Scope, interval/`Unresolved` discipline, and
explicit transition events are particularly valuable. The revised Options 2
and 3 also agree with Option 4 on activation-time Hold and a strict split between
common innovation identity and coordinate-specific manifestation identity.
Combining these ideas would still require a new coherent design and appropriate
versioning; it should not be described as implementing Option 1 unchanged.

### When to choose Option 4 instead

Choose Option 4 only if open-ended causal regimes, relationship topology, and
explainable structural change are the product's defining durable advantage.
Even then, commit first only to Stage 0A and 0B. Continue to the planetary
family only if all of these hold:

- at least 99% of the frozen ordinary-intent corpus returns a complete default
  within the native/wasm interaction budgets; and
- blinded players reliably identify the requested direction while rating the
  non-obvious consequences coherent, with no visible global reload; and
- Transition Plan correspondence keeps exact in-transition capture above the
  predeclared availability threshold without recording a blended subject as a
  false current-world identity.

Failure of any gate should select the cheaper baseline rather than defer the
question to later stages.

### Role of Options 2 and 3

Option 2 is now a coherent alternative, not merely a cheap UI/math spike. Choose
it over Option 1 only if public attribute semantics and constructionally audited
direct control are more important than the lower-risk latent generator. Before
committing to it, prove the custom sphere/polar fixtures, all-state AttributeLock
coverage, fixed-point Egress completion rate, cold planetary closure cost, and
sustained two-endpoint cache/memory plateau and capture-fidelity rate. Failure
of the lock or completion gates would undermine its defining advantage.

Use Option 3 as an R&D branch if the project wants to test Fisher geometry,
convex mean-space steering with separated statistical modes, or living-mass
transport. Its earlier law-to-Realization, common-innovation, projection-typing,
Hold/Repress, Attractor, and Canonical-enclosure gaps are now specified. It
should not become the core until the coupled bank and regime atlas pass held-out
quality tests, the finite moment ledger certifies all steerable attributes, the
portable numeric path meets its completion/latency gate, and WFR/Bures rebasing
passes visible continuity and in-transition capture tests.

### Common evidence required before final selection

Whichever option proceeds must demonstrate:

1. bit-identical Canonical addresses, Egress commits, fields, topology, and
   entities on native and wasm, including adversarial rounding boundaries;
2. a single cold and warm performance ledger covering navigation, global work,
   visible realization, transition work, and Canonical Impression confirmation;
3. fixed memory under long, fast, turning, and revisiting travel with multiple
   simultaneous Yearnings and pervasive Scope;
4. schedule, cancellation, cache-capacity, resource-tier, and frame-subdivision
   independence;
5. novice, intermediate, and expert blind playtests of Accentuate, Repress,
   activation-time Hold, Disable, conflict, and Scope monotonicity;
6. a held-out world-quality corpus measuring diversity, repeated motifs,
   conservation/plausibility failures, ecological structure, and nearby-world
   correspondence;
7. visible continuity tests across coordinate quanta, river/coast topology,
   species birth/death/split/merge, cache eviction, and unfinished transitions;
   and
8. an Egress capture ledger reporting how much traveled time displays the current
   canonical Realization versus a blend, plus exact, value-only, delayed,
   refused, and display-mismatched Impression attempts.

Until that evidence exists, the most defensible production-oriented decision is
still Option 1. Option 2 is the conditional direct-control alternative, Option 3
the conditional statistical/transport alternative, and Option 4 the separately
kill-gated open-ended research path.

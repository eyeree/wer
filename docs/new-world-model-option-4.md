# New World Model Option 4: The World Loom

## Status and purpose

This document proposes a fourth complete Model for
[`conceptual-model.md`](conceptual-model.md). It is a design, not a description of
landed behavior. The implemented prototype remains documented in
[`world-model.md`](world-model.md).

The sibling proposals explore three compact-coordinate designs:
[Option 1](new-world-model-option-1.md) uses a 32-dimensional latent cube and a
perceptual pullback metric; [Option 2](new-world-model-option-2.md) uses a
24--48-dimensional latent manifold and a travel-gated realization wake; and
[Option 3](new-world-model-option-3.md) makes Possibility an exponential family
of world-laws with Fisher geometry, using unbalanced transport for spatial
continuity. All three deliberately freeze a small global coordinate vocabulary.
This proposal explores what becomes possible when the vocabulary itself is
typed, extensible, and navigable.

The name **V4** identifies this proposed contract, not the current value of
`WORLD_ALGORITHM_VERSION` and not a claim that four implementation generations
already exist.

> **Central departure.** A point in Possibility is a normalized, typed
> **causal constitution**: a content-addressed program plus compatible measures
> of material, process, and ecological traits at every modeled scale. Possibility
> is a glued, scale-extensible typed space of those constitutions, not a fixed
> 32- or 48-dimensional latent manifold. Egress transports one constitution into
> another through a sequence of small, canonical Egress steps. Realization
> solves each successive constitution's local-to-global constraints against one
> shared, addressable source of procedural innovation. The transport solve also
> supplies explicit correspondence between adjacent worlds, so the Visualization
> can present the current point directly instead of manufacturing a long-lived
> mixture of several Possibility points.

The proposal is called **The World Loom** because it separates three things:

- the **constitution**, which says what kinds of processes and distributions a
  complete world has;
- the **thread**, a fixed counter-addressed innovation field shared by every
  world in one Model family; and
- the **weave**, the unique, lazily queried Realization obtained by reconciling
  the constitution and thread on a planetary cell complex.

V4 accepts substantially more package-building and verification complexity than
the compact-coordinate options. A versioned Model package may contain thousands
of generated restriction maps, reduced bases, sparse operators, interval bounds,
and conformance fixtures. An offline compiler, maintained by people and agents,
may generate that artifact; the runtime must still remain finite,
deterministic, inspectable, and independent of any online model or service.
That trade is justified only if the staged gates below show that the generated
artifacts make rich change tractable rather than merely moving complexity out of
sight.

This is a staged research architecture, not a claim that its most ambitious
pieces already compose into a production system. The typed packet, measure,
transport, and bounded-query kernel is intended to be directly implementable.
The projective planetary solver, certified ecological modes, and transition
correspondence machinery must earn their place at explicit gates; the design
requires an `Unresolved` result wherever those gates cannot yet be met.

The main claims of the proposal are:

1. one canonical constitution denotes one complete planet;
2. measure transport expresses prevalence, birth, death, split, and merger
   without forcing all change through a smooth Euclidean chart;
3. typed conservation laws and certified residuals give a stronger notion of
   plausibility than bounded generator knobs;
4. projective refinement makes declared coarse summaries and their fine queries
   agree by construction, while other outputs carry narrowing intervals;
5. Egress advances through adaptive, impression-safe canonical steps, and each
   adjacent transition is a first-class correspondence plan rather than only a
   blend amount;
6. a compiler-generated Model can exceed what anyone would tune matrix by
   matrix while keeping its semantic laws, bounds, and failures reviewable; and
7. every bounded runtime query either returns a certified result, a deterministic
   continuation, or an explicit `Unresolved` status instead of guessing.

## Decision summary

V4 is the strongest option when the project's durable advantage is meant to be
**semantically rich world change**: not only turning fixed knobs, but adding and
removing ecological roles, changing causal regimes, transporting prevalence,
preserving typed inventories, and explaining how entities correspond across the
change. Its State Packet is larger and its toolchain is harder, but the state is
not permanently limited to the concepts anticipated by one latent decoder.

It is not the strongest option if the primary objective is the shortest path to
a production viewer, the smallest shareable address, or a uniformly smooth
low-dimensional navigation surface. Options 1--3 make those trades more
directly. V4 should be selected only if the following bets survive measurement:

| Design bet | Player-facing payoff | Evidence required before commitment |
|---|---|---|
| Typed programs and measures can stay canonical | worlds may change regime or relational structure without becoming arbitrary scripts | a terminating, confluent bounded grammar fragment with injective packet normalization |
| Transport and rewrite paths can resolve interactively | Yearnings can express prevalence, birth/death, split/merge, and relational change | Stage 0 latency **and resolved-rate** ledgers on representative and adversarial requests |
| Projective realization can reconcile local detail with planetary promises | distant refinement does not contradict oceans, rivers, climate, or ecology already observed | seam, conservation, restriction, and error-bound gates through Stages 1--3 |
| Canonical Egress microsteps and transition correspondence are useful enough to justify their cost | each view is mostly one actual Possibility point, while change still reads as migration, succession, and transformation rather than a global reload | step-density ledgers, Impression/display agreement tests, playtests, bounded match/event coverage, and visible low-margin reporting |
| Generated artifacts remain reviewable and bounded | a richer Model need not require runtime learning or an online service | reproducible package builds, independent witness checking, hard compiler caps, and useful failure diagnostics |

A representative play sequence shows the intended difference. A Traveler might
capture a gliding canopy organism and a basalt archipelago, ask for gliding to
become pervasive, and Hold the current river topology. V4 does not turn a
"gliding" scalar upward. It transports trait and habitat mass, considers a
bounded set of causal routes such as denser air, taller canopies, or cliff
ecologies, and returns distinct feasible modes when those routes imply materially
different worlds. Exploration commits one selected route in small canonical
steps, replanning toward the Yearning after each step. Every step is a complete
Possibility point, and its Transition Plan tells the Visualization which species
and landscape features persist, split, merge, appear, or disappear between that
point and the next. The result can surprise the Traveler while remaining
attributable to typed laws and explicit compromises, without asking the
Visualization to hide a large semantic jump by blending incompatible worlds.

V4 is not a claim to reproduce Earth science, a license for arbitrary runtime
code, or a runtime machine-learning system. It is a deterministic synthetic
world model whose most ambitious components remain hypotheses until their stage
gates pass.

The document deliberately specifies three architectural layers:

| Layer | Normative content | Selection meaning |
|---|---|---|
| **Loom kernel** | typed packets, measures, grammar rewrites, transport geometry, bounded queries, identity, and determinism | the minimum implementation that may call itself V4-compatible |
| **Reference planetary family** | the icosahedral planet, projective physical/ecological solvers, species modes, and transition extractors | one ambitious family used to test whether the kernel produces the desired game |
| **Optional integration profiles** | durable records, Attractors/service privacy, Builds, complete Visualization replay, and production host integration | independently negotiated capabilities; absence does not invalidate the kernel |

Later acceptance criteria name the applicable profile. In particular, selecting
the Loom kernel does not commit the project to deploying Privacy Pass or a
network service.

## 1. System overview

One Model family provides a public family key `K`, a versioned causal grammar,
motif dictionaries, constraint operators, and a compiler manifest. A Model State
selects and weights pieces of that grammar at every scale. It never contains
resident tiles, simulated organisms, cache state, or transition history.

The principal flow is:

```text
Impressions + Influence + Scope + weight
                 |
                 v
       canonical intent measures
                 |
                 v
  constrained minimum-length transport  <---- Attractor distribution
                 |
                 +----> Resonance + alternate path modes
                 |
                 v
      certified constitution path
                 |
       adaptive next canonical step
                 |
       Traveler supplies path-length budget
                 v
        next canonical State Packet
                 |
     +-----------+------------------+
     |                              |
     v                              v
fixed innovation thread       Transition Plan
     |                  (adjacent matches/events/risk)
     v                              |
typed multiscale constraints        v
     |                    prepare then atomically present
     v
certified, lazy Realization snapshot
```

Egress planning is a pure Model operation. The Traveler/controller decides how
much of a returned path may be committed from physical distance traveled. The
Model divides that prefix into adaptive **canonical Egress steps**, each ending
at a complete representable State Packet and bounded by a model-side
impression-safety contract. The next step is prepared before its packet becomes
current; once ready, the Traveler changes the canonical packet and the
Visualization's impression-bearing content together. A Visualization receives
immutable adjacent snapshots and transition descriptions. It may use
correspondence to carry transient simulation forward, but it does not need to
retain a spatial blend of old and new canonical content to make ordinary Egress
continuous. The Model chooses only the next authoritative step and replans after
it commits; any longer route preview is advisory rather than a precommitted
dense packet schedule.

## 2. The mathematical object

### 2.1 Model identity and package

A stable semantic `GenerationId` is

$$
M_g=(\text{family},\text{major},h_{\rm semantics},K).
$$

A loadable semantic `PackageId` is

$$
P=(M_g,\text{minor},h_{\rm extensions}).
$$

The bytes of one compiled package have a separate

$$
A_P=H(\texttt{"loom-artifact"}\mathbin\|\text{canonical package bytes}),
$$

called its `ArtifactId`.

Here:

- `family` names one concrete Model family implementing the V4 contract;
- `major` or $h_{\rm semantics}$ changes the meaning of an existing base address or
  canonical result;
- `minor` and $h_{\rm extensions}$ may append optional capabilities without
  changing an old address, field, counter, or id;
- $h_{\rm semantics}$ identifies every base grammar rule, atom dictionary,
  unit, ground cost, solver constant, rounding point, and other input that can
  change a canonical result; and
- $K$ is a public 128- or 256-bit family key used by the universal innovation
  field.

Test vectors, certificates, documentation, compiler metadata, and optimized
code that leave semantics unchanged affect `ArtifactId`, not `GenerationId`.
Better evidence for the same semantics must not reidentify a world. The names
`GenerationId`, `PackageId`, and `ArtifactId` are normative API types, not three
spellings of a generic `ModelId`. A State Packet records $M_g$ plus only those
extension ids it actually uses. Installing an unused optional extension cannot
change its root.

All V4 Merkle roots, chunks, manifests, and untrusted record ids use a
domain-separated, versioned cryptographic digest; the initial profile uses
SHA-256. The counter generator used for procedural innovation is not an
integrity hash. A compiler may emit an unsigned candidate, but only the reviewed
release pipeline signs an `ArtifactId` after independent witness checks. The
trusted base is the neutral opcode kernels, canonical decoder/checker, digest
implementation, and release key—not the agent or compiler that proposed the
artifact.

#### Runtime package form

A runtime package is immutable **data**, not dynamically loaded Rust or native
code. It contains no secret weights, and the runtime performs no learning. Its
grammar nodes lower only to a bounded opcode/kernel set implemented by
the versioned neutral runtime. Compiler-generated Rust scalar/SIMD kernels are
ahead-of-time optimization artifacts: shipping them requires rebuilding the
native/wasm application and binding the resulting kernel ABI in `ArtifactId`.
A minor extension may compose supported opcodes and add data; a new opcode or
new canonical operation requires an application/kernel version change.

Each deployment profile declares hard limits for total package bytes, required
startup-closure bytes, decoded working memory, chunk count/depth/fanout, and
lazy-load work. The static browser artifact embeds the required base closure;
optional immutable chunks may be supplied lazily, but no canonical query may
depend on an implicit network fetch. A missing or corrupt required chunk is a
bounded `ModelError`; a missing optional closure disables its advertised
capability. Stage 1 must replace these profile limits with measured native and
wasm startup, download, decode, and peak-memory ledgers before the planetary
package is accepted.

Every primitive has a typed domain tag. A permanent hash or random counter folds
the stable `InnovationId`

$$
(\text{family},\text{major},K,\text{semantic channel id},
\text{channel algorithm revision}),
$$

plus scale, canonical spatial address, and ordinal in a specified order. It does
not blindly fold `minor`, `ArtifactId`, or the extension-package digest.
Unchanged channels intentionally retain the same innovation thread across a
semantic-manifest revision; changing a channel's innovation semantics bumps its
channel revision. Floating-point bits are never sources of identity.

### 2.2 A typed causal constitution

A constitution has a normalized typed program $G$ and a numeric assignment
$q$ of inventories, measures, couplings, and coefficients:

$$
\omega=(G,q).
$$

$G$ is a directed hypergraph in a small declarative language. Its ports carry
quantities with explicit dimensions and semantic kinds. Initial node families
are:

| Node family | Meaning | Example |
|---|---|---|
| `Inventory` | a conserved or bounded stock | water, atmospheric nitrogen, crustal mass |
| `Constitutive` | a local relation | permeability from lithology and porosity |
| `Variational` | a unique equilibrium or constrained optimum | climate balance, trait assembly |
| `Topology` | an integer active-set extraction with margins | river support, species mode, coastline |
| `Forcing` | canonical time-dependent boundary data | insolation, tide phase, seasonal envelope |
| `Observation` | a versioned canonical attribute | aridity, body plan, habitat connectivity |
| `Refinement` | parent/child restriction and prolongation | coarse flux to child boundary traces |

Feedback such as soil-productivity coupling is represented as one declared
solver block. The graph of blocks is acyclic even when equations inside a block
are simultaneous. Each solver block declares whether it is strongly convex,
strongly monotone with an existence/coercivity witness, contractive on a complete
declared domain, or an explicitly finite active-set search. Mere monotonicity is
not a uniqueness claim. An undeclared cycle is a compile error.

“Causal” has a limited, testable meaning here. Replacing an input law or
inventory is an intervention: only downstream blocks in the condensation DAG
may change. A simultaneous block is one constitutive macro-node; the Model makes
no causal-direction claim among variables inside it. The program is a
generative process model, not an empirically identified structural-causal model
of a real planet.

Program normalization sorts commutative ports, combines equal terms, removes
zero-mass optional nodes, and applies only versioned semantics-preserving
rewrites. Thus a constitution has one canonical byte representation. Distinct
canonical programs are distinct Model States even if a finite set of
observations happens to be equal.

This is not arbitrary user code. There are no loops, clocks, I/O operations,
native calls, dynamic allocation policies, or unbounded recursion in the
language. Every node lowers to a bounded neutral-core kernel plus a dependency
declaration.

In the rest of this document, $\omega=(G,q)$ denotes an interpreted constitution
or Model State, $\hat\omega$ denotes its canonical `StatePacket`, $q_\ell$
denotes numeric assignment data at one level, and $\Gamma$ denotes an Egress
path. API prose may say “packet” or “current state” when the distinction is
already explicit; rewrite history is never part of any of these values.

### 2.3 Typed assignments as compatible measures

For each type $c$ and scale $\ell$, the package defines a compact motif space
$A_{c,\ell}$. Examples include lithology mixtures, storm-track modes, leaf
strategies, body plans, trophic roles, and disturbance regimes. A world assigns
a finite positive measure

$$
\mu_{c,\ell}\in\mathcal M_+(A_{c,\ell})
$$

and a vector of constitutive coefficients $a_{c,\ell}$. Mass has a declared
meaning: fraction, inventory, capacity, expected abundance, or rate budget. It
is never an untyped probability merely because a solver wants one.

Relation nodes carry coupling measures. For example, a physical feeding-flow
relation may have

$$
\phi_{\rm feed}\in
\mathcal M_+(A_{\rm consumer}\times A_{\rm resource}),
$$

with energy-per-time units. Its resource projection is bounded by typed
available-energy supply, its consumer projection by typed intake capacity, and
declared conversion/respiration/detritus slack closes the balance. It is not
required to have two differently unitized biomass and energy budgets as literal
marginals; any normalized role-correspondence coupling is a separate law. A
climate relation may couple heat-source, moisture-carrier, and seasonal-mode
measures under analogous typed balance maps. These couplings let a state
describe relational structure, not only a bag of scalar prevalence values.

State measures encode **priors, capacities, rates, and inventories**. They are not
automatically the realized population measures shown to a player. The ecology
block, for example, derives $\nu_x^*$ and a food-web flow from state priors and
budgets. Canonical prevalence integrates those derived outputs. Egress transports
the constitutive measures; a Yearning on derived prevalence is differentiated or
bounded through the realization solve and is generally nonlinear. Sinkhorn is a
solver for typed transport subproblems, not a claim that the entire Model is one
linear transport problem.

Scale compatibility is explicit. Let $r_\ell$ coarsen level $\ell+1$ into
level $\ell$. A valid tower obeys

$$
r_\ell(q_{\ell+1})=q_\ell.
$$

For one fixed program $G$, theoretical states form the inverse limit

$$
\Theta_G=\varprojlim
\left(
\Theta_{G,0}\xleftarrow{r_0}\Theta_{G,1}
\xleftarrow{r_1}\Theta_{G,2}\leftarrow\cdots
\right).
$$

Intuitively, every finer law must preserve the masses, moments, and boundary
semantics already promised by its parent. Signed coefficient fields may use
zero-parent-moment lifting details. Positive measures instead store nonnegative
child allocations whose integer sum equals the parent mass; the signed
difference from a default prolongation is a derived coordinate, not a positive
measure. A positive measure is never described as a nonzero zero-mass detail.

Program topology may also change. The whole Possibility is

$$
\Theta=
\left(\coprod_{G\in\mathfrak G}\Theta_G\right)/\sim,
$$

where $\sim$ identifies normalized programs at shared zero-mass boundaries. A
new causal motif is introduced with zero mass and can then grow continuously; a
motif can disappear only after its mass reaches zero. This glues typed pieces
into a proposed **stratified state complex**. Phase changes and categorical
regimes are real parts of the topology, not singularities hidden behind a
decoder.

“Stratified” is a compiler obligation, not a consequence of the quotient
notation. The compiler refines program cells by measure support, factor rank,
cone face, and active set, then must establish the declared local cone/manifold
models, frontier incidence, local finiteness, and separation properties for the
bounded grammar fragment. A fragment lacking those witnesses is merely a glued
candidate quotient navigated through explicit cells; no stratified-space
theorem is invoked for it.

A rewrite may use this gluing only when the compiler proves its zero-mass
embedding is semantically neutral: every new output is gated to zero and every
old restriction map is unchanged at the boundary. Merely setting one displayed
coefficient to zero is not enough.

The normalization rewrite system must also be terminating and confluent, and
its equivalence relation must be transitive. Until the compiler verifies those
properties for a grammar fragment, its programs remain separate strata rather
than being asserted to form a quotient or moduli space.

### 2.4 Possibility Coordinate and Model State

The canonical **State Packet** is the Possibility Coordinate. It contains:

```text
GenerationId, semantic package closure, and sorted used extension ids
program normal-form id (rewrite history excluded)
sorted fixed-point measure atoms and relation couplings
sorted fixed-point constitutive coefficient patches
procedural-tail rule and packet-format version
```

The initial implementation bounds a packet to 64 KiB, at most 4,096 explicit
patch entries, at most 16 active law levels, and 24-fractional-bit nonnegative
mass quanta. A fractional mass is stored in a `u32` whose valid range is
`0..=2^24`, representing $[0,1]$; larger typed inventories declare a separate
scaled integer format rather than overloading that fraction encoding.
Each declared inventory has an exact integer total. A canonical entropy coding
may shrink the record, but equality is defined on the decoded normalized packet.

Measure patches are absolute nonnegative child allocations. Coefficient patches
are signed deltas. A relation law declares one canonical representable form:
bounded sparse support or bounded-rank nonnegative factors, plus exact
correction for its declared marginal/submarginal/slack balances. The total
4,096-entry ceiling covers atoms, relation support/factors, and coefficients.
Support/rank selection is a finite active-set problem; a dense
entropic transport plan is a transition sidecar, not automatically a valid
endpoint packet.

The packet is a finite sparse patch over a versioned procedural tail. The tail
is a fixed part of the Model package, so omitting a fine coefficient never means
“whatever happens to be in cache.” Removing all finite complexity ceilings would
make finite patches a natural approximation family for the theoretical inverse
limit. V4's fixed 64 KiB/4,096-entry subset is finite and is not claimed to be
dense by itself.

A 256-bit Merkle root makes structural sharing and lookup cheap. `StatePacket`
names the decoded normalized value bounded above; `StateAddress` is only
`(GenerationId, root)`, and `StateEnvelope` carries that address plus a bounded
closure of canonical packet chunks. A `StateBundle` may deduplicate chunk bytes
across several envelopes. A root alone is not self-decoding. An Impression or
atlas bundle must carry the immutable closure it references, directly or through
its own self-contained bundle envelope whose availability is part of record
validation.

Neutral code never discovers those chunks by opening a file or URL. A caller
either supplies a complete `StateEnvelope` or passes an explicit bounded,
read-only `ChunkSource`; missing chunks become a deterministic continuation or
`ModelError` according to the request. `ChunkSource` is distinct from the
mutable durable `Storage` trait and conveys no authority to fetch from an
implicit network service.

The root is computed over the normalized payload and child-chunk digests,
excluding the root field itself. Packet validation recomputes it before any
lookup or identity use.

Validation and reachability certificates are sidecars excluded from packet
equality and the root. Two proof witnesses or tighter interval enclosures for
the same normalized $(G,q)$ cannot create two Possibility Coordinates. A
certificate names the State root, manifest/checker version, and claim it proves.

The **Model State** is the fully interpreted $(G,q)$ tower denoted by that
packet. Compiled operators, factorizations, tiles, and transition plans are
derived caches. There is no second hidden state.

This coordinate is deliberately larger than a latent vector. It is still tiny
relative to a planet, portable, diffable, and structurally shared. More
importantly, it does not force every future concept of geology or life into a
permanent handful of axes.

### 2.5 Theoretical, Representable, and Reachable Possibility

The three sets from the conceptual model have precise meanings:

- **Theoretical Possibility** is $\Theta$, including real-valued, infinitely
  refined compatible constitutions admitted by the grammar.
- **Representable Possibility** is the set of canonical State Packets obeying
  the finite complexity ceiling, fixed-point formats, and supported grammar for
  which the semantic validity predicate holds. A certificate proves that
  intrinsic fact; availability of a particular witness does not change set
  membership.
- **Reachable Possibility** from $\hat\omega_0$ is the set of packets at the end of a
  finite certified path whose directed transport length and grammar rewrites obey the
  directional controls in Section 3 and whose hard feasibility residual is zero.

Representable coordinates form a finite quantized subset at one Model
version, while Egress plans a continuous path of measures and coefficients
between them. Error-feedback quantization commits canonical packets without
losing sub-quantum motion while the same selected plan remains active.

The API distinguishes four statuses that are easy to conflate: syntactically
representable bytes, semantically valid State, locally available and verified
State closure, and reachability from a named source. A packet can be intrinsically
valid while its required chunks or current checker evidence are unavailable;
`open` then fails or continues explicitly rather than redefining Possibility.

The packet quantum is only a numerical representability limit; it is not an
acceptable unit of player-facing change by itself. Each family therefore
publishes at least one versioned **Egress Step Profile**. A profile declares:

- a maximum directed length between adjacent committed packets;
- a maximum certified change for every impression-eligible continuous
  capability and observable, including pointwise or regional norms where the
  capability can be captured spatially;
- a per-locality budget and separation rule for births, deaths, splits, merges,
  classifier crossings, and topology events; and
- bounds on checkpoint count, proof work, Transition Plan closure, and the
  coarsest fallback Realization that must be ready before a step can commit.

These are Model-side semantic bounds over canonical queries, not pixel
differences chosen by one renderer. Nor is there one universal presentation
epsilon: a profile carries a typed vector of limits with declared units,
supports, and norms. The compiler must bound unresolved fine-tail contributions
as well as explicit packet channels.

Two limits must not be conflated. The packet-quantum bound is a numerical
representability requirement; the profile's per-step semantic bounds are a
product continuity contract and will usually be tighter.

The package therefore certifies the largest direct change that one packet
quantum can induce in every quantized continuous channel or moment. That
certificate establishes whether a profile is numerically supportable; it does
not by itself bound derived Realization, active-set crossings, or topology.
Those endpoint effects remain obligations of each actual step certificate.
If one packet quantum can exceed a profile's continuous bound, the format needs
more precision and that profile is unsupported. A family may publish several
reviewed profiles, but the chosen profile id is explicit canonical request
input; a runtime cannot silently loosen it when preparation becomes expensive.

For each probe the planner adaptively shortens or subdivides a candidate path
until it can place one next representable packet checkpoint satisfying the
selected Egress Step Profile. After that step commits, replanning chooses the
next checkpoint. Proof subdivisions inside a step and checkpoints in a longer
route preview do not become a precommitted packet schedule. Discrete ids, active
sets, and topology cannot satisfy a Lipschitz promise; they instead require
margins, explicit pre/post event packets, `Unresolved` status, and an adjacent
Transition Plan. A genuinely discontinuous event may still be perceptible, but
it cannot be hidden inside a larger step or made capturable only by blending two
worlds. Making a continuous step smaller never manufactures a smaller discrete
event.

Failure to construct a bounded representable step returns `Unresolved`. The
certified continuous path remains useful for solving, rate accounting, and
correspondence, but canonical microsteps—not arbitrary points on that path—are
what the Traveler successively inhabits. Tighter profiles move cost into more
planning, packet commits, dependency invalidation, and Realization work; they do
not make continuity free. Section 13 therefore gates density, readiness, and
changed work together with semantic step size.

Sub-quantum path length is a `NavigationAccumulator` owned by the Traveler. It
is movement credit along a named Selected Egress Plan, not a partially realized
local world or a second canonical coordinate. It belongs in an exact run-session
snapshot but not in an Impression. Until the next canonical Egress step is
prepared and committed, both canonical Realization and impression-bearing
presentation remain at the current packet. Continuing the identical
`selected_plan_id` preserves credit; any replan that changes that id clears it.
World Space arclength not yet converted when a boundary is crossed is handled by
the event rule in Section 8.2 and is not discarded or double counted.

Reachability is generally directed. Adding atmospheric oxygen through a slow
biogeochemical control need not cost the same as consuming it; acquiring a
symbiosis may require an intermediate ecology even if the endpoint coefficients
look close. The symmetric neighborhood distance and directed admissible length
are therefore separate concepts.

### 2.6 World Space and canonical time

V4 World Space is an oblate planet addressed on a recursively subdivided
icosahedron. A canonical surface point is

$$
x=(f,b_0,b_1),
$$

where $f\in\{0,\ldots,19\}$ is a base face and $b_0,b_1$ use one fixed Q2.46
storage format. Validation requires $b_0\ge0$, $b_1\ge0$, and
$b_0+b_1\le1$ exactly; the third barycentric component is the exact remainder.
Signed centimetre altitude along the reference normal completes a
three-dimensional address. On an edge or vertex, the lowest numbered incident
face wins and coordinates are remapped through the manifest's oriented vertex
order before hashing. A hierarchical **cell** address
has a separate level $L$; it is not another encoding of the point. The World
Space path metric is the declared product metric

$$
ds_W^2=ds_{\rm ellipsoid}^2+dh^2,
$$

where $h$ is normal altitude. Thus vertical flight is not zero-distance and
surface travel at fixed altitude reduces to the ellipsoid term. The Traveler
credits the arclength of its full canonical 3-D controller path under this
metric, never camera/View motion. This is not a distance in Possibility.

The hierarchy supplies stable cell, edge, and vertex addresses for refinement
and discrete calculus. World Space is finite in extent but resolution is
scale-extensible. A planar development Model could implement the same contract,
but the first World Loom target should be planetary so astronomy, seams, and
global inventories are not deferred architectural problems.

This deliberately changes where the project's “infinite” promise lives. One V4
State is one finite, complete planet; unbounded exploration comes from the
continuum and combinatorial depth of reachable planets in Possibility, not from
one endless planar World Space. A family that requires a literally unbounded
World Space can implement the Loom kernel with a different spatial profile.

Canonical model time is an integer number of SI seconds from a versioned epoch.
The Model exposes orbital, lunar, tidal, illumination, and seasonal forcing, as
well as time-independent geological age labels and initial-condition envelopes.
It does not advance weather, move an animal, grow a plant, or mutate simulation
state. Those operations belong to the Visualization.

An Impression includes canonical time only when its subject or attribute depends
on forcing phase. It may separately include or reference a self-contained
`VisualizationReplayBundle` carrying the complete tuple in Section 6.4. A
simulation timestamp by itself never claims exact presentation replay.

View Space is entirely a Visualization concept: cameras, projections, screen
coordinates, and display transforms never enter a State Packet or World Space
address. The Traveler may therefore move independently along three axes:
Exploration in World Space, Egress in Possibility, and temporal movement through
canonical forcing and/or Visualization simulation time.

## 3. Geometry and paths in Possibility

### 3.1 Transport distance inside a stratum

Changing a distribution is different from changing a scalar. Moving trait mass
from “small nocturnal grazer” to “large diurnal grazer” should cost according to
the semantic distance between those traits. Creating or eliminating a lineage
should also be possible, but not free.

For conserved measures, the Model uses quadratic Wasserstein transport. For
mass that may appear or disappear, it uses a versioned Hellinger--Kantorovich /
Wasserstein--Fisher--Rao ground metric. On a smooth Riemannian motif space, one
dynamic form is

$$
HK_\kappa^2(\mu_0,\mu_1)=
\inf_{\rho,v,\alpha}
\int_0^1\!\int
\left(\|v\|_c^2+\kappa_c^2\alpha^2\right)d\rho_t\,dt
$$

subject to

$$
\partial_t\rho+\nabla\!\cdot(\rho v)=\alpha\rho,
\qquad \rho_0=\mu_0,\quad \rho_1=\mu_1.
$$

$v$ transports mass through a motif space; $\alpha$ creates or removes it.
$\kappa_c>0$ states how expensive birth/death is relative to transformation. The
ground cost $\|\cdot\|_c$ is part of the manifest and is expressed in canonical
observable units, not learned from a player's current Yearnings.
HK/WFR normalizations differ in the literature; the displayed dynamic energy and its
$\kappa_c$ convention are part of the versioned manifest.

Not every compact motif space has a velocity or divergence. A finite/categorical
runtime block instead declares either a graph incidence operator and discrete
continuity equation, or a static finite Kantorovich/entropy-transport cost table
with the same creation penalty. Its integer cost matrix and normalization are
canonical data; the continuum PDE is motivation, not an undefined operation on
category labels.

For two constitutions in one stratum,

$$
D_G(q,p)^2=
\sum_{\ell=0}^{\infty}2^{-2s\ell}
\left[
(\sum_c \lambda_c
\mathcal T_c(\mu_{c,\ell}^q,\mu_{c,\ell}^p)^2)
+
(a_{\ell}^q-a_{\ell}^p)^T
R_{\ell}(a_{\ell}^q-a_{\ell}^p)
\right].
$$

$\mathcal T_c$ is $W_2$ for an exactly conserved measure and the declared
unbalanced $HK_{\kappa_c}$ metric for a measure whose typed laws admit
creation/destruction. An exact inventory cannot disappear through a convenient
unbalanced penalty. The coefficient quadratic is also summed over its declared
channels; the abbreviated display assumes $a_\ell$ and $R_\ell$ are the
concatenated block vector and SPD block matrix. Every $\lambda_c$ is positive,
motif ground spaces are metrics after their declared semantic quotient, and
$R_\ell$ is SPD. If a schema deliberately identifies distinct atoms, the result
is named a pseudometric rather than silently called a metric.

This is also a unit contract. $\lambda_c$ and the entries of $R_\ell$
nondimensionalize heterogeneous channel costs into one declared squared
Possibility-length unit $L_P^2$ before they are added. A manifest that adds
meters, kilograms, and trait dissimilarity as bare numbers is ill typed.

$s>0$ alone does not prove convergence. The manifest supplies a level bound
$B_\ell$ for the bracket, including growth in atom and coefficient dimension,
and must prove

$$
\sum_{\ell\ge0}2^{-2s\ell}B_\ell<\infty.
$$

For example, $B_\ell\le C2^{d\ell}$ requires $s>d/2$. Within that contract,
coarse continental or biospheric changes dominate tiny texture changes, while
no finite scale is declared semantically nonexistent.

Relation couplings may use a manifest-defined fused pairwise transport cost: one
term compares node attributes and another compares relation-graph structure.
This lets two food webs be close when roles correspond despite different exact
species counts. A higher-order hyperedge term requires its own explicit bounded
loss and checker; pairwise fused transport does not imply one.
Such a relation cost enters the symmetric neighborhood metric only when the
compiler verifies its metric/pseudometric conditions on the declared quotient;
otherwise it is labeled a transition or control penalty, not folded into $D_G$.

The solver returns the transport plans $\pi_{c,\ell}$, not only the scalar
distance. They are reusable semantic correspondences.

The dynamic optimal-transport displays define a **quadratic energy**. Egress
budgeting instead needs an additive prefix coordinate. For each path mode the
manifest therefore defines a positively one-homogeneous, possibly asymmetric
control norm $F_m(q,\dot q)$ and directed length

$$
\mathscr L_m^\rightarrow[\Gamma]
=\int_0^1 F_m(\Gamma(t),\dot\Gamma(t))\,dt
+\sum_{r\in\Gamma}\ell_r.
$$

Licensed rewrites have additive lengths $\ell_r$. In a symmetric stratum the
compiler must choose $F_m$ as the metric derivative/Finsler norm induced by the
displayed $W_2$/HK/coefficient product action, so $F_m^2$ is its action density;
only under that obligation does minimizing length give $D_G$ and minimizing the
corresponding fixed-time energy give $D_G^2$. Asymmetric modes may add directed
control constraints and costs. Length is invariant under monotone
reparameterization and additive under concatenation. It—not squared energy—is
the Egress horizon and `NavigationAccumulator` coordinate.

### 3.2 Crossing program strata

A grammar rewrite is an explicitly typed morphism

$$
r:G_a\rightsquigarrow G_b
$$

with preconditions, a zero-mass embedding, an inverse when one exists, and a
nonnegative path length. Examples are splitting one ecological guild into two,
adding a methane cycle, or changing a single-ocean circulation block into a
two-basin block after the connecting strait closes.

A cross-stratum path embeds both endpoints in a common refinement graph, moves
optional mass continuously away from zero, and then normalizes. There is no
instantaneous portal. If no common refinement is licensed, the states are in
different reachable components even if a renderer could cross-fade them. Only a
complete grammar/rewrite connectivity proof may establish that fact; failure of
the bounded runtime search establishes only
`Unresolved(SearchHorizonExhausted)`.
The symmetric neighborhood distance is treated as an extended metric with
$D=\infty$ between certified disconnected components.

The Model exposes:

- a symmetric topology for “nearby world” queries, obtained as the induced
  shortest-path metric on the normalized rewrite graph with within-stratum
  transport lengths and symmetric rewrite edges; zero-cost edges identify the
  same quotient point and every other rewrite edge has positive length;
- a directed length for Egress, obtained from admissible controls and directed
  rewrite lengths; and
- a rewrite-stratum signature recording which licensed rewrites a route crosses.

This can admit branches, one-way controls, and phase boundaries. Calling two
rewrite sequences homotopic would additionally require versioned 2-cells and
path-equivalence laws, which V4 does not assume. A single local Jacobian is not
expected to describe all of Possibility.

### 3.3 Finite route search

An Egress probe does not enumerate every program. The compiler emits, for each
normalized stratum, a bounded neighborhood of applicable rewrites and lower
bounds on their length. The initial runtime examines at most eight path modes,
at most two rewrites ahead, and at most four active law levels. Within each mode,
the measure problem is solved by fixed-count proximal/Sinkhorn blocks. A
deterministic branch-and-bound order rejects a mode only when a certified lower
bound on its **entire remaining lexicographic key**—primary
length/Yearning/Attractor objective first, then the most favorable closure
prior, then path signature—already exceeds the best certified upper tuple. The
prior is not numerically folded into the primary objective. A length-only lower
bound is not safe pruning.

The other packet levels and procedural tail are not ignored. A mode either
declares them frozen, in which case their path length is exactly zero, or includes
certified lower/upper bounds obtained from parent moments and the tail envelope.
If omitted-level intervals can change feasibility, the length limit, pruning, or
mode selection, the planner activates more levels up to the 16-level packet
ceiling. Remaining ambiguity returns
`Unresolved(SearchHorizonExhausted)`, never a false canonical winner.

Twenty-four scaling iterations are a hard work ceiling, not a convergence
promise. Each transport block must return a feasible primal upper bound and a
dual lower bound; failure to meet the requested gap returns `Unresolved` for
that mode.

The Model certifies at most one candidate per normalized path-mode signature.
Two next-step candidates are mode-equivalent only when their normalized
rewrite/control signature, certified path, and endpoint checkpoint are equal;
equivalent candidates deduplicate by `mode_id`. Advisory later checkpoints do
not enter that equivalence. A `mode_id` is derived from the source root, request
digest, normalized signature, endpoint root, and consumed solver revisions—not
from discovery order.

A complete result contains a deterministic `default_mode_id`, the globally
least certified lexicographic key, plus at most two best structurally distinct
alternatives under that same ordering. This is a bounded alternative policy,
not an undefined Pareto frontier. If branch-and-bound cannot prove the default
and top-three prefix complete, the query returns `Partial` with a continuation
or `Unresolved(ModePrefixTooLarge)`; it never lets iteration order decide the
default or silently omits a candidate that could enter that prefix.

Selection is an explicit pure Model operation. The Traveler may accept the
default or choose another returned `mode_id`; that choice becomes canonical
request input. Choosing it
mints a `SelectedEgressPlan` whose id commits to source root, normalized intent
and Attractor digest, mode-specific certified path, Resonance/rate inputs, and
the Egress Step Profile and length horizon. Only that selected plan can be
advanced; a collection containing three alternatives is never itself an
ambiguous path. Selection is enabled only
after the top-three prefix is `Complete`, or when a certificate proves omitted
pages cannot outrank the explicitly chosen mode.

Long travel replans from every committed canonical Egress step in
model-predictive-control fashion. A mode may preview a longer route, but only its
next impression-safe step can become current before the Yearning is evaluated
again. This does not make endpoint realization path-dependent: a State Packet
always realizes identically. The path affects which endpoint is selected, just
as two physical routes can reach different destinations.

Runtime discoverability is therefore weaker than mathematical Reachability. A
positive segment certificate proves a discovered admissible path; only a
complete grammar cut/certificate can produce `ProvenUnreachable`. Exhausting the local
mode, rewrite, level, or iteration ceiling means
`Unresolved(SearchHorizonExhausted)`, not `ProvenUnreachable`.

### 3.4 Reachability certificates

A committed segment may emit a compact certificate containing:

```text
source and destination State roots plus required chunks
normalized rewrite sequence
quantized directed path length and length limit
Egress Step Profile id and adjacent-change/event bounds
hard-constraint primal residuals
dual lower bound / optimality interval
canonical solver and manifest versions
```

A future Attractor service can validate a reported route by replaying bounded
segments and checking certificates. Verification is bounded **per segment**;
replaying an uncheckpointed expedition remains linear in its segment count.
Long routes therefore use signed checkpoint roots or separately specified
recursive aggregation proofs before claiming bounded whole-route validation.
The service need not solve an existential path problem over arbitrary Yearnings.
A destination without a valid source chain may still be representable but is
not accepted as proven reachable from that source.

## 4. Plausibility by compilation and constraint

### 4.1 Static validity

The compiler rejects a constitution before runtime if:

- a port's units or semantic type do not match;
- a conserved inventory has no balanced source/sink relation;
- a relation measure violates its declared marginal, submarginal, conversion, or slack balance;
- a refinement fails its parent-moment identities;
- a solver block lacks a uniqueness or finite-selection rule;
- a coefficient leaves its certified parameter cell;
- a capability exposes an observation without a canonical error policy; or
- a dependency is cyclic outside a declared simultaneous block.

This is validity by typed construction, but it does not pretend types alone
prove a planet physically coherent. Numeric feasibility is a separate solve.

### 4.2 Numeric feasibility

Packet feasibility and derived-solver accuracy are separate. The exact packet
set is

$$
\mathcal F_G^{\rm packet}=
\{q:Cq=d,\ q\in\mathcal K,\ E_k(q)\le0,
\operatorname{complexity}(q)\le B_G\},
$$

where $Cq=d$ expresses exact inventories and declared balance equalities, $\mathcal K$ is a
product of nonnegative/simplex/positive-semidefinite cones, $E_k$ are exact
fixed-point inequalities, and $B_G$ includes support/rank/packet ceilings. These
claims are checked exactly on packet integers.

Let $y$ collect a derived global section or query result. Its equations and
inequalities are evaluated with certified residual and output-error intervals;
“inside tolerance” is not renamed exact equality. Every representable packet
must support a Canonical **base grade** for required terrain, forcing, and
ecological-summary channels. Higher accuracy, optional classifiers, or topology
resolution may return `Unresolved` with a deterministic continuation.

The authoritative design prefers unique convex or strongly monotone blocks. A
typical block is

$$
y^*(q)=\arg\min_{y\in C(q)}
\left[
\tfrac12\|A(q)y-b(q)\|^2+
\sum_j\lambda_j\Psi_j(y)+
\tfrac\epsilon2\|y\|^2
\right],
\qquad \epsilon>0.
$$

This block has a unique canonical answer only when $C(q)$ is convex, each
$\Psi_j$ is convex, and the compiler certifies a positive strong-convexity bound
on the feasible tangent space. Adding the final quadratic term does not rescue a
nonconvex feasible set. A query is resolved only when its residual and stability
bound enclose the requested output error.

Some valuable natural structures are genuinely nonconvex. They are isolated
behind finite active sets: enumerate a bounded canonical candidate set, solve a
unique problem for each candidate, choose the least certified objective, and
break a tie by integer candidate id only when canonical fixed-point objectives
are exactly equal. Overlapping objective intervals at the refinement ceiling
return `Unresolved`; they are not an exact tie. The Model reports the certified
objective margin. It never labels a discontinuous classifier “smooth” merely to
simplify navigation.

### 4.3 Local-to-global consistency

Each spatial tile, layer, and refinement level has a local state space. Typed
restriction maps send its boundary values, fluxes, and parent moments to shared
edges and coarser cells. They form a cellular sheaf only when the compiler
checks the functorial composition laws on the declared incidence/refinement
poset. A valid global section is a collection of local results whose
restrictions agree.

For finite-dimensional linear stalks, let $\delta_{\mathcal S}^0$ stack those
restriction differences. Then

$$
L_{\mathcal S}^0=(\delta_{\mathcal S}^0)^*\delta_{\mathcal S}^0,
\qquad
\chi_{\rm glue}(s)=\langle s,L_{\mathcal S}^0s\rangle
=\|\delta_{\mathcal S}^0s\|^2.
$$

Its kernel is the space of global sections. Nonlinear local state spaces use a
sheaf of sets plus a declared local linearization for diagnostics; the linear
spectral theorem is not applied to them without that reduction. Canonical
integration accepts a tile only when the relevant restrictions match exactly in
fixed point and the remaining certified residual is within its declared bound.

This is stronger than hoping neighboring procedural evaluations happen to
match. It also gives cancellation semantics: an incomplete local result is not
a global section and cannot become authoritative. A zero glue residual proves
compatibility of overlaps, not correctness of each local physical solve; that
requires its separate residual/error certificate.

### 4.4 The certificate-carrying manifest

The package includes machine-readable evidence for every numeric claim:

- interval bounds on coefficient cells;
- contraction, monotonicity, convexity, or active-set declarations;
- exact parent/child restriction identities;
- conservation vectors and unit derivations;
- reduced-basis residual estimators;
- canonical operation counts and rounding modes; and
- native/wasm golden fixtures.

“Certificate-carrying” does not imply a formally verified theorem prover for the
entire planet. It means every optimization relied upon by the runtime has a
small checkable witness or conservative declaration, and the conformance harness
can reject a stale or overstated artifact. Golden fixtures are regression
evidence, not mathematical proofs.

## 5. Realization: weaving one deterministic planet

### 5.1 The universal innovation thread

All worlds sharing one `InnovationId` use one addressable innovation tower; two
`GenerationId`s may intentionally retain unchanged channels of that thread as
specified in Section 2.1. For semantic channel $c$, let

$$
\zeta_{c,\ell,k}=R(D_c,\ell,k),
\qquad
D_c=(\text{family},\text{major},K,c,\text{algorithm revision}).
$$

where $k$ is an integer cell, edge, vertex, mode, or sample address and $R$ is a
specified counter-based integer generator. There is no mutable random stream.
Evaluation order, worker count, cancellation, and cache history cannot change a
sample.

Raw counters at different levels are not assumed compatible. The manifest
constructs

$$
\xi_{c,0}=Q_{c,0}\zeta_{c,0},
\qquad
\xi_{c,\ell+1}=P_{c,\ell}\xi_{c,\ell}
+Q_{c,\ell+1}\zeta_{c,\ell+1},
$$

with exact fixed-point identities

$$
r_{c,\ell}P_{c,\ell}=I,
\qquad
r_{c,\ell}Q_{c,\ell+1}=0.
$$

Thus restricting an innovation exactly recovers its parent. When an SPDE-like
block wants a finite-element approximation to correlated or white forcing, the
compiler declares its load covariance explicitly; iid vertex counters are not
mislabeled finite-element white noise. Exact Galerkin white-noise loads have
covariance equal to the finite-element mass matrix $M$. Because
$\mathcal L^TM^{-1}\mathcal L$ is generally dense, V4 gets a sparse canonical
coefficient precision only through a diagonal mass-lumped $\widetilde M$ or
another specifically verified construction with a versioned error certificate.
A retained auxiliary forcing variable may give a sparse **joint** system; its
marginal precision after elimination is not called sparse without a separate
proof. A small exact-$M$ base solve may instead be dense and bounded; it may not
simultaneously claim exact covariance and generic sparse precision.

The innovation is transformed by the constitution rather than reseeded by the
State root. Nearby constitutions therefore encounter the same underlying
“chance”: the same large-scale forcing mode may become wetter, steeper, or more
biologically productive instead of being replaced by unrelated noise. This is
the common-random-numbers coupling made part of the Model contract.

Counter values are converted to canonical fixed-point innovations through
versioned tables. This is a deterministic SPDE-inspired field, never an exact
Gaussian draw: a finite fixed-point table has a discrete finite-support law. A
package may call it an exact deterministic realization of its versioned
**approximate** SPDE/GMRF ensemble and certify distribution/covariance
discrepancy from a mathematical Gaussian reference. Interactive float kernels
may approximate the canonical field but may not mint identities.

### 5.2 Planetary complex and discrete forms

World Space uses nested icosahedral complexes

$$
X_0\prec X_1\prec\cdots.
$$

Physical quantities live where their conservation law belongs:

- potentials and some scalar attributes are 0-cochains on vertices;
- tangential circulation lives as primal 1-cochains, while normal flux in the
  surface mesh lives as dual 1-cochains or is mapped through a declared Hodge
  star;
- mass, heat, water, and biomass inventories live as 2-cochains on faces; and
- cross-layer relations live on typed hyperedges in the causal program.

Discrete exterior calculus supplies incidence matrices with exact topological
identities such as $d_1d_0=0$. Metric Hodge-star operators are versioned numeric
data with certified SPD bounds; mesh orientations are globally consistent. A
circumcentric star is used only on a mesh with positive suitable dual geometry,
otherwise a barycentric or other certified SPD star is required. This separates
topology from geometry and makes seam-free divergence, gradient, circulation,
and inventory accounting natural on a sphere.

Refinement uses lifting steps. Restricting the **represented coefficient and
innovation towers** exactly recovers their parents. That fact alone says nothing
about independently solving a nonlinear PDE on two grids.

World Loom therefore makes a deliberate modeling choice. Its authoritative
projective solver is recursive: solve $u_0$, then solve each $u_{\ell+1}$ with
hard constraints

$$
R_\ell u_{\ell+1}=u_\ell
$$

for the parent values, boundary flux sums, inventories, and other summaries the
capability declares invariant. This is a synthetic hierarchical Model, not a
claim that ordinary fine-grid continuum physics commutes with restriction. A
block that cannot impose those constraints instead returns a coarse interval
that refinement may narrow; it may not promise an exact coarse value. High-
fidelity offline solves measure modeling error but do not retroactively redefine
the shipped hierarchy.

### 5.3 Correlated primitive fields from sparse SPDE-inspired operators

Primitive geology, material, and environmental forcing fields use coupled local
elliptic operators evaluated against the frozen pseudorandom forcing $\xi$. A
representative supported diagonal block is

$$
\sum_d\mathcal L_{cd}(q)u_d=\xi_c,
\qquad
\mathcal L_{cc}u_c=
\left(\kappa_c(q,x)^2-
\nabla\!\cdot H_c(q,x)\nabla\right)^{r_c}
(\tau_c(q,x)u_c),
\qquad r_c\in\mathbb N.
$$

V4 permits only integer local powers, lowered through auxiliary variables to
sparse operators. A fractional power is nonlocal and is unsupported at Canonical
grade unless a separately versioned rational approximation has its own error
certificate. Positive bounds on $\kappa,\tau,H$, the ordering shown above, the
cross-channel covariance factor, and the coupled block's coercivity/invertibility
are compiler obligations. Nonstationary coefficients can follow continent,
latitude, lithology, or climate regimes.

After finite-element/discrete-form projection, the local elliptic operator is
sparse. The coefficient precision is sparse only under the explicitly declared
mass-lumped or separately verified construction above; an auxiliary construction
guarantees only its retained joint sparsity unless more is proved. The inverse
remains global; sparsity does not justify an exact bounded-halo solve by itself.

A canonical coarse level is solved for every queried snapshot. The compiler may
precompute symbolic sparsity, parameter-cell reduced bases, and boundary
layouts, but numeric Schur data are State-dependent and computed under the
relevant dependency subroot. Fine tiles use those bounded boundary summaries and
projective corrections. If a dense boundary exceeds the declared cap, a
required base query falls back to its bounded global/coarse solve; an optional
higher grade may return `Unresolved`. A local solve is conforming only when its
primal, boundary, and truncation bounds certify the declared hierarchical Model.

### 5.4 Astronomy, planet, and terrain

The constitution carries bounded distributions and inventories for stellar
luminosity, orbital elements, moons, atmosphere, hydrosphere, and crust. A typed
orbital block rejects unstable configurations under the V4 horizon and exposes
integer-time illumination and tide forcing.

Terrain is a coupled variational material problem, not an octave sum. One V4
form is

$$
E(z,m)=
\tfrac12\langle z,L_{\rm bend}(q)z\rangle
+\lambda_f\operatorname{TV}_\epsilon(m)
+\lambda_c E_{\rm compression}(z,m)
+\lambda_e E_{\rm erosion\ prior}(z,m)
-\langle \xi_z,z\rangle,
$$

subject to exact crustal-volume and material-simplex constraints. $z$ is
elevation and $m$ is a multiphase lithology field. Diffuse phase boundaries
allow faults, cratons, volcanic arcs, and basins to emerge from one coupled
equilibrium. Integer active-set extraction names robust plate/fault features and
reports the objective margin to the next candidate.

The displayed ingredients do not automatically make this energy convex. A V4
instantiation must either certify a positive Hessian lower bound within each
finite material active set or use the bounded candidate rule of Section 4.2.
Uncertified coefficients are not valid State cells.

Ocean level is the canonical monotone volume solve for the declared free-water
inventory over canonical quadrature. Uniqueness is specified at plateaus by the
least quantized level satisfying the inventory interval. Zero free water selects
a manifest lower bound below minimum terrain; inventory above the declared
surface capacity is invalid unless the constitution explicitly contains an ice,
subsurface, or atmospheric reservoir that receives the excess. Projective
terrain refinement must preserve the parent water-volume and coastline-summary
constraints (or narrow a previously returned interval); the generic lifting
identity alone is not enough. Elevation, slope, material, age, strength,
permeability, and uncertainty are canonical channels. Formation chronology is a
pure derived label or precompiled response mode; the Model does not run a live
tectonic simulation.

### 5.5 Hydrology as shared convex transport

For canonical source basins $k$, macro flow solves

$$
\min_{f^k\ge0}
\sum_e c_e(q,z)
\sqrt{\epsilon^2+\sum_k(f_e^k)^2}
+\frac\eta2\sum_{e,k}(f_e^k)^2
$$

subject to

$$
Bf^k=r^k-s^k
$$

and exact storage, capacity, and ocean-outlet constraints. Candidate edges are
oriented by quantized hydraulic head after a canonical depression/spill solve;
flat ties use an integer order, and the resulting directed graph admits no
unlicensed uphill or cyclic flux. Sharing an edge is cheaper than duplicating
nearby paths, so branching river networks emerge. The quadratic term gives a
unique flux field only under the manifest obligations $c_e\ge0$, $\epsilon>0$,
$\eta>0$, and a nonempty convex affine/capacity feasible set; otherwise the
packet is invalid or the block is unresolved. This is a deterministic convex surrogate for branched
transport, not a claim to reproduce geomorphological history exactly.

River, lake, watershed, and coastline entities are extracted from quantized
flux and level sets. Each reports its threshold margin and a persistent feature
signature. Local high-resolution runoff is a constrained refinement of the
macro flux, so it cannot create or destroy water at a tile seam.

### 5.6 Climate and canonical temporal modes

The authoritative climate block solves periodic energy, moisture, and coarse
circulation balance on discrete forms. Agents build a reduced basis offline
from a much higher-resolution structure-preserving solver. Runtime solves

$$
A_r(q)c_r=b_r(q,z,I_t),
$$

typically with 32--96 basis coefficients, then evaluates a certified residual
against the full operator. The certificate combines that residual with a
manifest lower bound on operator stability/coercivity; a residual alone is not
an error bound. A basis cell that cannot enclose the requested state falls back
to a larger basis or returns `Unresolved`; it never extrapolates silently.

The outputs are monthly or harmonic means, covariances, extrema envelopes,
prevailing fluxes, and deterministic response modes. They are initial and
boundary data for Visualization weather. A cloud at 14:03, a gust, and a storm
track realization are not Model entities.

### 5.7 Soil, biome, and disturbance

Soil is a constrained material balance over mineral fractions, water capacity,
organic matter, nutrients, pH, and disturbance response. Coupled soil and
productivity blocks use one simultaneous strongly monotone solve with declared
existence/coercivity bounds, so layer order cannot create a fictitious causal
priority.

Biome names are fuzzy observational labels over continuous canonical channels.
The full membership vector is authoritative; `argmax` is only a convenient
entity classifier with a returned margin. Fire, flood, and succession regimes
are canonical distributions and response modes. Individual events are
Visualization simulation unless an Impression explicitly addresses a canonical
forcing phase.

### 5.8 Ecology as transport over trait space

Ecology is a positive measure $\nu_x(a)$ over a versioned continuous trait
space, with local density represented on a finite adaptive atom dictionary. A
canonical equilibrium is

$$
\nu_x^*=\arg\min_{\nu\ge0}
\left[
\operatorname{Ent}(\nu\mid\nu_0(q,x))
+\tfrac\beta2\|R\nu-s_x\|^2
+\tfrac12\langle\nu,K_x\nu\rangle
\right]
$$

under exact energy, resource, abundance, and applicability constraints.
$\operatorname{Ent}$ is the generalized finite-measure entropy defined in
Section 8.1, including its zero/support conventions; ordinary probability KL is
not applied to an unnormalized biomass measure. At Canonical grade the feasible
set is nonempty and convex, $K_x$ is symmetric positive semidefinite on its
tangent space, and the compiler proves the total objective strongly convex or
uses the finite-candidate rule of Section 4.2. The entropy term is a
closure principle that selects one distribution from incomplete ecological
constraints; it is not asserted to be a universal law of nature.

Food-web flow uses entropy-regularized typed energy-flow couplings between
producer, consumer, scavenger, and decomposer roles. Their submarginals obey
supply/intake capacities derived from canonical biomass, while explicit
efficiency transforms and loss/slack channels close the energy budget in one
unit system. Optional normalized role couplings describe correspondence, not
physical energy. This makes relationship structure and trophic efficiency
queryable without simulating individual predation.

The local solves do not require a scan of every habitat cell to define a global
species. Each projective ecology tile restricts to a fixed summary of trait
mass, habitat membership, and trophic moments. The 1,280-face canonical ecology
summary level plus certified tail bounds therefore defines one bounded global
trait/habitat measure
using at most 256 atoms per declared trait block. A canonical scale-space
clustering rule first extracts modes on that coarse atom grid. Refinement may
resolve a mode whose interval was previously ambiguous, but may not rename a
mode already reported canonical; a tail bound crossing a split/merge threshold
returns `Unresolved`.

Species are the resolved modes of the bounded global trait/habitat measure.
Each has:

- a path-independent **lineage-basin key** derived from the family innovation
  basin, motif path, and canonical coarse support basin, used as one matching
  feature rather than asserted as cross-world identity;
- an **exact manifestation id** derived from State root, lineage-basin key, and mode
  ordinal;
- a trait distribution, tolerance, niche, trophic relations, and classifier
  margin; and
- transition-local predecessor, successor, split, and merge relations emitted
  by a Transition Plan with costs and margins.

The same endpoint always yields the same species modes and lineage-basin keys,
regardless of the path used to reach it. Only the exact manifestation id is an
identity. “Ancestry” across worlds is correspondence evidence local to a named
transition; it is not a hidden path-dependent lineage state.

A canonical organism manifestation is an addressable representative sample

$$
o=(\text{habitat cell},\text{manifestation id},\text{sample ordinal},
\text{canonical epoch}).
$$

It supplies age/size/sex or reproductive mode where applicable, health envelope,
and observable traits. Its live position, pose, behavior, and interactions
belong to the Visualization.

## 6. The Realization contract

### 6.1 Immutable query surface

The neutral API is snapshot-oriented:

```rust
pub enum QueryStatus<T> {
    Complete(T),
    Partial { value: T, continuation: ContinuationToken },
    Unresolved {
        reason: UnresolvedReason,
        continuation: Option<ContinuationToken>,
    },
}

pub enum EgressOutcome {
    Planned(EgressPlan),
    Idle,
    ProvenUnreachable(UnreachableCertificate),
}

/// Read-only immutable content supplied explicitly by a platform adapter.
pub trait ChunkSource {
    fn chunk(
        &self,
        id: ChunkId,
        out: &mut [u8],
    ) -> Result<QueryStatus<ChunkInfo>, ModelError>;
}

pub trait LoomModel {
    fn validate_state(
        &self,
        input: &StateInput<'_>, // StateEnvelope + optional explicit ChunkSource
    ) -> Result<QueryStatus<ValidatedState>, ModelError>;
    fn open(&self, state: &ValidatedState)
        -> Result<QueryStatus<Snapshot>, ModelError>;
    fn plan_egress(
        &self,
        request: &EgressRequest,
    ) -> Result<QueryStatus<EgressOutcome>, ModelError>;
    fn select_egress_mode(
        &self,
        plan: &EgressPlan,
        mode: ModeId,
    ) -> Result<QueryStatus<SelectedEgressPlan>, ModelError>;
    // Purely prepares at most the next profile-compliant canonical step.
    fn advance(
        &self,
        plan: &SelectedEgressPlan,
        cumulative_path_length_q32: u64,
    ) -> Result<QueryStatus<AdvanceResult>, ModelError>;
    fn transition(
        &self,
        request: &TransitionRequest,
    ) -> Result<QueryStatus<TransitionPlanPage>, ModelError>;
}

pub trait LoomRealization {
    fn planet(&self) -> PlanetDescriptor;
    fn sample(&self, request: &SampleRequest, out: &mut SampleBatch)
        -> Result<QueryStatus<PageInfo>, ModelError>;
    fn tile(&self, request: &TileRequest, out: &mut Tile)
        -> Result<QueryStatus<PageInfo>, ModelError>;
    fn features(&self, request: &FeatureRequest, out: &mut FeatureBatch)
        -> Result<QueryStatus<PageInfo>, ModelError>;
    fn ecology(&self, request: &EcologyRequest, out: &mut EcologyBatch)
        -> Result<QueryStatus<PageInfo>, ModelError>;
    fn forcing(&self, request: &ForcingRequest, out: &mut ForcingBatch)
        -> Result<QueryStatus<PageInfo>, ModelError>;
    fn sensitivity(&self, request: &SensitivityRequest)
        -> Result<QueryStatus<SensitivityReport>, ModelError>;
}
```

Requests carry sorted World Space addresses, canonical time or interval,
channel/capability ids, accuracy, tolerance, and optional transition direction.
`EgressRequest` additionally names an `EgressStepProfileId`; the selected plan
commits to that profile, and `AdvanceResult` contains at most one next
`StateEnvelope`, its step certificate, its adjacent Transition Plan closure, the
exact consumed path length, and retained sub-threshold credit when no step is
yet earned. `advance` is pure preparation, not a mutation of the Traveler's
current packet.
Every collection request also carries an explicit item/work cap and optional
continuation token. A token commits to the source root, normalized request,
manifest, canonical cursor, and accumulated certified bounds; replaying it is
deterministic. No API silently truncates. `SearchHorizonExhausted` is an
unresolved reason with a continuation, whereas `ProvenUnreachable` is a
complete result backed by a grammar-cut certificate. All results depend only on
the snapshot, request, continuation, and manifest. Caller-provided scratch
storage and a declarative job graph keep execution policy outside the neutral
crates.

The manifest also caps total intent terms, Attractor modes, State-envelope
bytes/chunks/depth, certified-path checkpoints and collocation points, coupling
nonzeros, continuation-token bytes, Transition Plan bytes, certificate-chain
length, and Build graph nodes/edges/content bytes. Every count is validated
before allocation or expensive decoding. Caller-owned output buffers are
transactional: an error or unresolved page leaves them unchanged, and a
`Partial` result commits only the complete prefix named by its continuation.

`ModelError` is reserved for invalid/corrupt inputs, missing required immutable
data, unsupported versions, or violated internal integrity contracts. Expected
approximation, classifier ambiguity, and bounded-work exhaustion are typed
`QueryStatus` values, not exceptional control flow.

### 6.2 Capability negotiation

Every capability descriptor includes:

```text
semantic id and schema version
required input channels and dependency revisions
units, ranges, applicability, and missing-value meaning
canonical / interactive determinism grade
spatial support and refinement behavior
model-time semantics
error and topology-resolution policy
required or optional status
```

A Visualization declares the capability versions and error grades it consumes.
The pair is compatible only if all required capabilities match. Optional
capabilities may be absent or rendered by a declared fallback. A Visualization
may reject the Model rather than reinterpret an unknown ecological relation.

Compatibility also requires at least one shared Egress Step Profile. The
Traveler/controller selects one explicit reviewed profile before forming the
request; a Visualization only declares whether it can present that profile. It
promises that impression-bearing content can be populated from the profile's
required canonical fallback before a prepared step is presented, while the
Model promises the profile's observable-delta and event bounds. This handshake
does not let a renderer alter a path, endpoint, Resonance, or the meaning of an
observable.

Profile selection may account for a declared product or resource envelope, but
it happens before planning and becomes part of the request. If the host later
cannot prepare the selected profile, it pauses or cancels the uncommitted step.
It may replan from the still-current packet under another explicitly selected
compatible profile, but may not downgrade the active plan or substitute an
old/new blend. Comparisons across resource tiers hold the request and profile id
fixed.

Every canonical capability that a compatible Visualization uses to depict an
Impression-capturable subject or attribute must be marked impression-eligible
and covered by the profile. A renderer cannot evade the bound by relabeling
terrain shape, organism morphology, or another semantic input as style. Purely
stylistic pixels may vary across Visualizations, but an Impression makes no
canonical claim about them unless a replay bundle is attached.

Presentation assets, meshes, textures, animation, audio, input, UI, hardware
tiers, and live simulation do not appear in a Model capability. Builds have a
separate negotiated presentation schema (Section 11).

### 6.3 Accuracy and error grades

Three query grades are defined:

1. **Preview** may use low-rank float approximations and coarse refinement. It
   returns conservative error bounds and no portable identities.
2. **Interactive** meets a requested screen/world tolerance, may use portable
   SIMD approximations, and marks any classifier or topology whose interval
   crosses a threshold as unresolved.
3. **Canonical** uses fixed-point inputs, specified operation order, canonical
   transcendental tables, fixed or certified-convergent solver rules, and exact
   active-set tie breaks. It is the only grade that confirms an Impression.

Refinement must narrow a returned interval and preserve all already-resolved
coarse moments. It may resolve a formerly unknown identity; it may not silently
change one that was reported canonical.

### 6.4 Model time versus simulation time

The Model returns deterministic forcing and statistical response. The
Visualization chooses a versioned simulator that turns those into transient
weather, motion, organism behavior, sound, and other activity. Its complete
simulation seed, parameters, resource tier, and time are explicit Visualization
inputs.

The versioned `VisualizationReplayBundle` names the complete tuple:
Visualization and simulator definitions and versions; content-addressed assets,
preferences, resource tier, and parameters; Realization snapshot and World
Space location; canonical initial simulation snapshot; deterministic
action/event log (or a replacement full snapshot); and simulation time. The
reference CPU simulation state and declared semantic event outputs are
bit-identical for the same tuple. GPU-rendered pixels, timing-dependent audio,
and other derived presentation are outside that bit-exact surface and instead
carry a declared semantic or tolerance grade. Exact pixels require a separately
versioned reference software renderer. A backend/hardware class may be recorded
to reproduce an approximate presentation profile, but naming it cannot turn
driver variation into bit identity. A different tuple may present the same
Model differently, but it cannot change canonical Model observations, Egress,
Resonance, or Reachability.

## 7. Observables, Impressions, and Yearnings

### 7.1 Observables are not control coordinates

The Model publishes a versioned catalog of canonical observables. An observable
$O_a$ declares:

- subject and applicability universes;
- units and a normalized comparison metric;
- a membership kernel for captured values or traits;
- a population measure over the whole planet or applicable population;
- spatial, species, relation, and temporal aggregation semantics;
- Preview/Interactive/Canonical evaluators and error bounds; and
- sensitivity support, which may be an analytic derivative, a dual solution,
  or certified finite differences.

Unlike Option 2's attribute chart and Option 3's natural/mean dual coordinates,
the observable catalog is not the coordinate system. The constitution may
contain causes that have no direct player-facing attribute, and two different
causal arrangements may produce similar observables. This is where surprise can
live without making navigation meaningless.

Cross-Model compatibility uses semantic ids plus explicit adapters. A generic
attribute such as `organism.body_plan.limb_count` may be shared; a Model-specific
attribute such as `photosynthesis.electron_acceptor` may have no adapter. An
Impression term is usable only when the destination Model declares a compatible
membership and prevalence measure. Unknown semantics are disabled, never
silently mapped by name.

### 7.2 Scope is measure mass

Let $h_I(a)\in[0,1]$ be the membership kernel around an attribute captured by an
Impression, and let $\nu_q$ be the applicable canonical population measure. Its
applicable mass and world-level prevalence are

$$
M_I(q)=\int 1_{\rm applicable}(a)\,d\nu_q(a),
\qquad
p_I(q)=\frac{\int h_I(a)1_{\rm applicable}(a)\,d\nu_q(a)}{M_I(q)}.
$$

There is no numeric epsilon in this semantic ratio. If the certified lower
bound on $M_I$ is zero, the term is `Inapplicable` when the mass is exactly zero
and otherwise `Unresolved`; in either case it contributes no steering energy.
Resolved division uses the manifest's canonical rational/interval arithmetic.

For environmental attributes, $\nu_q$ is the exact hierarchical area/time
measure; for organism traits, it is the species or biomass measure named by the
attribute schema. The schema must say which denominator it uses. “Most species”
and “most biomass” are not interchangeable.

A continuous Scope $s\in[0,1]$ maps to

$$
\tau(s)=10^{-4(1-s)}0.85^s.
$$

Thus singular begins near a one-in-ten-thousand exceptional share, common moves
through intermediate prevalence, and pervasive approaches 85% of applicable
cases. Named UI bands are intervals over $s$, not different algorithms.

The mass tower carries exact parent totals and bounded tail mass, so prevalence
queries do not scan the planet. A query sums canonical coarse atoms plus a
certified bound for unresolved fine detail.

Scope never uses distance from the source Impression's World Space location.
That location tells the Model what was observed; it does not define a radial
zone in the destination world.

### 7.3 The four Influence intentions

Each active Yearning produces canonical terms from its source Impressions.
Scope always denotes the **absolute destination prevalence of the predicate
requested by the Influence**, not a fraction of the remaining possible change:

| Influence | Model term |
|---|---|
| **Accentuate** | request the captured membership predicate at at least the Scope prevalence, plus any schema-declared magnitude target |
| **Repress** | request the complement of the captured membership predicate at at least the Scope prevalence |
| **Hold** | penalize transport of selected moments/couplings away from their value when the Yearning was activated |
| **Disable** | emit no term and no constraint |

If $p_0$ is the current canonical prevalence when the Yearning is activated, V4
uses the monotone one-sided prevalence targets

$$
p_{\rm accentuate}\ge \max(p_0,\tau(s)),
\qquad
p_{\rm repress}\le \min(p_0,1-\tau(s)).
$$

The second inequality is exactly the request
$\operatorname{prevalence}(1-h_I)\ge\tau(s)$. Thus higher Scope means broader
expression for Accentuate and broader absence for Repress. If the activation
world already exceeds the absolute target, prevalence supplies no pressure in
the opposite direction. Attribute schemas may also target magnitude or a
relation moment, but must publish an analogous absolute, monotone interpretation.
The captured value defines the membership kernel; $p_0$ comes from its
prevalence in the activation world.

Hold captures its reference packet and observable interval once. It does not
retarget to the moving current state every tick, which would ratchet and turn a
hold into viscous drag. Hold is finite unless the schema explicitly defines a
hard safety invariant. Ordinary Hold weight can be overcome by stronger
conflicting intent or by validity; it can never make an invalid world valid.

Accentuate and Repress are relative to the captured membership kernel, not an
assumption that the one observed organism represents its species. Applicability
and capture uncertainty widen the penalty interval. A term whose canonical
interval is too wide is reported unresolved and contributes only its certified
lower-confidence weight.

### 7.4 Order-independent intent

Each active Yearning $y$ has a positive unsigned top-level weight $W_y$; a
zero-weight Yearning is disabled before normalization. Each enabled
semantic request inside it becomes a term

$$
t_{y i}=(k_{y i},u_{y i},\Phi_{y i}),
$$

where $k_{y i}$ is its canonical semantic key, $u_{y i}$ is its positive unsigned
within-Yearning weight (equal by default), and $\Phi_{y i}(q)$ is a convex or
bounded finite-mode penalty over moments, measures, or relation couplings.

The aggregate Yearning energy is

$$
\mathcal Y(q)=
\sum_y\frac{W_y}{\sum_zW_z}
\left(
\sum_i\frac{u_{y i}}{\sum_j u_{y j}}\Phi_{y i}(q)
\right).
$$

Empty, zero-weight, or fully disabled Yearnings are removed before the outer normalization.
If none remain, $\mathcal Y=0$ exactly. This hierarchy prevents a Yearning with
many captured attributes from gaining more total influence merely because it
contains more terms. Both normalization denominators are checked positive before
division.

Inputs are a canonical multiset sorted by semantic key and Impression content
id. Duplicate references retain multiplicity; removing a duplicate removes its
weight. Equal terms are combined by checked integer weight addition only within
the same owning Yearning before inner normalization. Normalized
weights remain exact rationals at both hierarchy levels, and all remaining
numeric reductions use a fixed balanced tree. Scaling every top-level weight,
or all within-Yearning weights of one Yearning, by a common factor changes
nothing; relative weights express compromise. Duplicate multiplicity is
preserved inside its owning Yearning. Permuting Yearnings, Impressions, or
attributes therefore changes neither bits nor meaning.

Conflicts are simultaneous terms in one objective. There is no “accentuate
pass” or winner based on insertion order. When several path modes are nearly
equal, the Model returns the modes and their objective intervals instead of
pretending one local gradient expresses the full intent.

### 7.5 Impressions

A portable Impression contains or references a self-contained bundle with:

```text
GenerationId, PackageId, compatible ArtifactId, State root, and required immutable State chunks
exact fixed-point World Space address and attachment frame
optional canonical model time / forcing phase
canonical subject id and margin, or a canonical attribute-by-value record
attribute schema versions, applicability, and error intervals
optional self-contained/referenced VisualizationReplayBundle from Section 6.4
optional Build payload/content id
optional Reachability certificate chain
```

The State chunks make the root reproducible without an online registry. Atlas
bundles may deduplicate them across many Impressions.

An Impression may remain private, be shared directly as a bundle, or be
published to a library. Publication and discovery policy do not change its
canonical payload.

Robust canonical ids are preferred for stable species, river reaches, and other
features. An attribute-by-value record is mandatory when a classifier margin is
small, an entity is unresolved, or the desired Yearning does not require entity
identity. An Impression is an observation and address only; none of its fields
affects Egress until the Traveler places it in a Yearning.

The reference presentation contract is **impression-aligned**. While a canonical
Egress step is being prepared, the current packet and its presentation remain
unchanged. At commit, impression-bearing queries and visible subjects switch to
the prepared packet together. Old simulation trajectories may seed new
transient simulation through resolved Transition Plan correspondences, but an
old canonical manifestation is never presented as a current capturable subject.

A Visualization may offer an explicitly marked cinematic interpolation between
adjacent steps, but that mode is not impression-aligned: capture is unavailable
until it presents one endpoint directly. It may not silently capture the nearer
endpoint or attach a blended snapshot as if that repaired the semantic
mismatch. Decorative effects that do not assert a canonical subject or
attribute may continue across the boundary.

If a current subject is unresolved after a step, capture records canonical
attributes by value with `transition_unresolved` or waits for refinement; this
is uncertainty within one current world, not a mixture of two worlds. Thus an
Impression made whenever the capture control is available describes the content
the Traveler is actually being shown, and another compatible Visualization can
reproduce the same canonical Realization and subject.

## 8. Egress as constrained minimizing movement

### 8.1 One small-step navigation probe

Let $\omega_n$ be the current constitution, $\mathcal Y$ the aggregate Yearning
energy, $\mathcal A$ an optional Attractor potential, and $S$ the selected
Egress Step Profile. The manifest declares a hard per-probe directed-length
horizon $\Delta L_{\rm model}$, while $S$ declares its own maximum length for one
canonical step $\Delta L_S$. The caller may request a smaller horizon but never
a larger one. For bounded path mode $m$, let
$\mathcal C_{m,S}(\omega_n)$ be the class of paths that:

- start at $\omega_n$;
- remain in the continuous law-feasible set for every path parameter, with
  exact inventory/declared-balance constraints and certified derived-solver bounds;
- obey the mode's directed controls, measure continuity equations, and rewrite
  preconditions;
- end at the next certified representable packet whose constrained rounding
  satisfies the packet support/rank cap and exact integer balances; and
- certify that the adjacent source/destination pair satisfies every continuous-
  observable, event-density, transition-closure, and fallback-closure
  obligation of $S$.

The primary generalized proximal-control problem is

$$
\Gamma_m^\dagger\in
\arg\min_{\substack{\Gamma\in\mathcal C_{m,S}(\omega_n)\\
\mathscr L_m^{\rightarrow}[\Gamma]\le\Delta L}}
\left[
\frac{\mathscr L_m^{\rightarrow}[\Gamma]^2}{2\tau}
+\mathcal Y(\Gamma(1))
-\gamma\mathcal A(\Gamma(1))
\right].
$$

Here $\Delta L=\min(\Delta L_{\rm requested},\Delta L_{\rm model},\Delta L_S)$ and
$\mathscr L_m^{\rightarrow}$ is the additive asymmetric control/rewrite length
from Section 3.1. In a single geodesically convex stratum with symmetric length,
its infimum is transport distance and the displayed proximal term reduces to
$D^2/(2\tau)$. In general it does not. This is a constrained
minimizing-movement scheme **inspired by** the JKO
construction, not an assertion that classical JKO existence or convergence
theorems apply to the mixed glued state complex.

$\tau>0$ has units converting $L_P^2$ to the manifest's canonical intent-energy
unit. $\mathcal Y$ is normalized into that unit, $\mathcal A$ has a declared
potential unit, and $\gamma\ge0$ converts it to intent energy. These terms are
never added before dimensional type checking.

Among candidates whose certified primary objective is exactly equal, the Model
then minimizes $\mathcal P_{\rm law}(\Gamma(1))$ and finally the canonical path
signature. This is an actual lexicographic selection, not a small additive term
that could secretly trade against intent. The closure rule is reached only
after a non-idle Yearning/Attractor objective leaves directions underdetermined;
with neither, planning returns `Idle`. It cannot make ordinary unsteered walking
drift toward a prior. For positive finite measure channels it may use
generalized relative entropy

$$
\operatorname{Ent}(\mu\mid\nu)=
\sum_i\left[\mu_i\log\frac{\mu_i}{\nu_i}-\mu_i+\nu_i\right]
$$

on a declared common discrete support, with canonical zero conventions.
Coefficients use declared quadratic priors, and grammar rewrites use explicit
closure/complexity costs. Entropy is not applied to an opaque program byte
string and never overrides hard feasibility or primary intent.

Entropic regularization turns individual finite transport blocks into bounded
matrix-scaling iterations. The whole problem can still be nonconvex because
derived observables, support choices, physical guards, and rewrites are
nonconvex. V4 enumerates their bounded active sets and reports the best
**certified candidate within the searched horizon**, together with primal upper
bounds, dual/lower bounds where available, and a horizon status. It does not
claim a global optimum over unsearched programs. The mathematical distance, the
regularized subproblem, iteration count, and approximation interval are separate
versioned quantities; a finite-regularization cost is not called exact
Wasserstein distance.

Runtime path variables use a fixed collocation grid, then interval-check every
segment. A segment is subdivided up to a manifest ceiling if feasibility, a
rewrite guard, or an Egress Step Profile bound cannot be enclosed over its whole
parameter interval. Failure returns `Unresolved`; a feasible endpoint never
licenses an uncertified interpolation. These subdivisions are proof partitions,
not additional inhabited packets. The result therefore contains the actual
certified piecewise transport/control path

$$
\Gamma:[0,L_{\max}]\to\Theta,
\qquad \Gamma(0)=\omega_n,
$$

parameterized by cumulative directed path length, ending at the next canonical
packet. A longer route preview may accompany the mode, but it is advisory: the
Model reevaluates the Yearning from the next committed packet before any later
preview point can become current. Neither that preview nor a dense transport
sidecar within the step is a State Packet, and neither is independently
presented or captured.

`advance` at an arbitrary cumulative length returns at most this one prepared
next step when the prefix has earned it, and otherwise reports unchanged current
state plus unspent credit. The prepared result includes the next envelope,
step certificate, adjacent Transition Plan closure, the profile's required
coarse Realization fallback, and its exact consumed Possibility length. The
Traveler's fixed-point quadrature locates the corresponding World-path split.
The result does not change the current packet. The
Traveler commits only after the host has made those immutable inputs ready; the
commit atomically changes the canonical query source and impression-bearing
presentation. If no bounded next step satisfies representability and $S$, the
mode is `Unresolved`; path feasibility alone cannot mint an over-cap or
presentation-unsafe packet.

### 8.2 Traveler-owned travel gating

The Model does not read velocity, input, a clock, or the Visualization. The
shared Traveler/controller measures canonical accumulated World Space arclength
$\Delta s_W$ along the normalized Traveler path, not endpoint displacement. It
computes new path-length credit

$$
L_{\rm credit}=\beta\,\rho_{\rm plan}
\int_{\text{new path segment}} r_{\rm local}(x(s))\,ds.
$$

Without a declared local factor this is
$\beta\rho_{\rm plan}\Delta s_W$. With one, the integral uses versioned
fixed-point quadrature split at canonical cell and plan boundaries, never one
sample per render frame.
$\beta>0$ converts World Space length to Possibility length; both Resonance
factors are dimensionless and cannot create negative progress.
The selected plan commits to the exact $\rho_{\rm plan}$, local-factor
capability revision, $\beta$, World Space metric revision, controller-path
quantization and collision semantics, quadrature rule, and normalized request
digest used by this calculation.

The `NavigationAccumulator` stores the mode-specific `selected_plan_id`,
cumulative consumed path length, and unspent fixed-point credit.
`advance(plan, cumulative_length)` is idempotent and
uses a cumulative prefix coordinate, never a frame-local delta. The controller
consumes arclength in canonical step/plan-boundary order. Sufficient credit
prepares only the next step; it is debited when that step is atomically
committed, not while its Realization fallback is still being built. The
controller does not preconvert World arclength beyond that boundary. The current
packet remains authoritative during preparation, and any subsequently traveled
World-path segments wait in canonical order. After commit the Traveler replans
from that new packet and applies the remaining arclength to the new plan. Fast
travel may therefore prepare and commit
several small steps in sequence, but it may not skip an intermediate canonical
packet or replace the sequence with one visual blend. This event-driven rule
makes subdivision of the same input path into frames irrelevant.

Unspent sub-quantum credit persists only while the exact same
`selected_plan_id` remains active. An intent, Attractor digest, source packet,
rate contract, or mode change therefore clears it; credit cannot be banked under
one desire and spent under another. Zero Exploration
supplies zero path-length credit and therefore zero Egress. Build-only
collision is resolved before the Traveler supplies its normalized canonical
World Space path to this accumulator. Walking into a loaded Build wall therefore
supplies zero arclength; walking around it supplies the actual detour length.
The Traveler, not the Visualization or Model, applies the Egress conversion.

This preserves the gameplay coupling while keeping it out of both the Model
mathematics and Visualization simulation.

The controller may coordinate a longer route, pause Egress, or apply a gameplay
threshold. Pausing is
preferable to displaying content from several Possibility points at once. None
of those policies changes the State Packet denoted by a point, the Model's
distance, or the canonical path returned for explicit inputs.

### 8.3 Resonance

Resonance reports how much **certified continuation within this probe's bounded
horizon** the current intent has. Core Resonance uses only canonical Model
queries, the current State, normalized request, and directed-length horizon.
It is computed per returned path mode: both diagnostic probes below are
restricted to that mode's normalized rewrite/control signature, and a
`SelectedEgressPlan` carries only its own score. Resonance from an easier
unselected mode cannot accelerate the path actually advanced.

Let $L_{\rm req}=\mathcal Y-\gamma\mathcal A$. Resonance uses two diagnostic
probes distinct from the proximal choice in Section 8.1. Both have identical
directed control/length limits, packet complexity ceiling, and search horizon;
both **first maximize certified decrease in $L_{\rm req}$**, then minimize
directed length and the same closure keys only to choose among equally improving
paths. The **free** probe relaxes only the coupled physical/projective
constraints that can frustrate the requested observables; the **valid** probe
enforces them. Feasible-set inclusion therefore orders their best requested
improvements instead of relying on a clamp to conceal incomparable proximal
optima.

A relaxed point is not a Realization, so ordinary derived-observable queries are
not called on it. Every observable schema and Attractor mode admitted to the
free probe must provide a typed slack-augmented diagnostic extension
$\widetilde L_{\rm req}$ over its relaxed
control/moment space, with certified intervals and
$\widetilde L_{\rm req}=L_{\rm req}$ on valid global sections. Without that
extension, fit is `Unresolved`. A free diagnostic point can never be normalized
as a State Packet, mint an entity, or be captured in an Impression.

Both probes include the zero-length idle path, so their best improvement is
never negative. The valid feasible set embeds in the relaxed set under the same
mode signature and objective extension; this is the ordering used below.

Define

$$
I_{\rm free}=L_{\rm req}(\omega_n)-\widetilde L_{\rm req}(\omega^R_{\rm free}),
\qquad
I_{\rm valid}=L_{\rm req}(\omega_n)-L_{\rm req}(\omega^R_{\rm valid}),
$$

and

$$
r_{\rm fit}=\operatorname{clamp}_{[0,1]}
\frac{I_{\rm valid}}{I_{\rm free}}.
$$

The ratio is emitted only when its interval is certified and the lower bound of
$I_{\rm free}$ is positive. If the request is exactly satisfied, the result is
`Idle`; if the improvement interval straddles zero or bounded search found no
certified descent, the probe is `Unresolved` or reports zero fit with that
horizon status. It never turns failure of a finite probe into a proof that no
valid descent exists.

Let $C$ be the certified local control-to-requested-observable operator. The
manifest fixes Hilbert norms for controls and observables, so the normalized
singular values $\hat\sigma_i$ are dimensionless and invariant under a mere
unit/basis change. Requested schemas are canonically orthonormalized after equal
semantic terms are combined; duplicating an observable cannot manufacture an
extra direction. For $m$ independent requested directions,

$$
r_{\rm condition}^{\rm raw}=
\left[\prod_{i=1}^{m}
\frac{\hat\sigma_i}{\hat\sigma_i+\delta}\right]^{1/m}.
$$

This is a conditioned-controllability diagnostic, not proof of a globally broad
valley. For a valid Attractor-only plan with no requested observable basis,
$m=0$ and $r_{\rm condition}^{\rm raw}=1$. With neither an active Yearning nor an
Attractor the result is `Idle`, not a zero-dimensional optimization.

Rank deficiency is reported per requested direction, but it cannot veto a
certified compromise that improves other weighted requests or follows a
nonlinear/rewrite detour with zero local derivative. Whenever
$I_{\rm valid}>0$, the rate factor is

$$
r_{\rm condition}=r_{c,\min}+
(1-r_{c,\min})r_{\rm condition}^{\rm raw},
\qquad 0<r_{c,\min}<1.
$$

Thus poor local conditioning slows a certified plan but only absent/uncertified
fit stops it. Unmet directions remain visible in the objective intervals.

The other state/path factors are

$$
r_{\rm work}=\exp[-\mathscr L^\rightarrow[\Gamma^R_{\rm valid}]/\sigma_L],
\qquad
r_{\rm safe}=\exp[-\chi_{\rm topo}/\sigma_T],
$$

$\delta>0$ and $r_{c,\min}$ are dimensionless manifest constants,
$\sigma_L>0$ has Possibility-length units, and
$\sigma_T>0$ has the same unit as $\chi_{\rm topo}$. Also
$\hat\sigma_i\ge0$ and $\chi_{\rm topo}\ge0$ by construction.

Core Resonance is

$$
\rho_{\rm plan}=(r_{\rm fit}r_{\rm condition}r_{\rm work}r_{\rm safe})^{1/4}.
$$

A family may separately report a local opportunity multiplier
$r_{\rm local}\in[r_{\min},1]$, $r_{\min}>0$, from a fixed World Space
quadrature of canonical habitat/process channels. It reads no simulated
organism. The recommended travel rate is
$\rho_{\rm rate}=\rho_{\rm plan}r_{\rm local}$, but local opportunity is never
a path precondition and cannot change mathematical Reachability or a route
certificate. Families without it set it to one.

All factors and interval/status information are reported separately. A gameplay
threshold is optional. Zero fit stops committing this unresolved/current plan;
it proves neither global unreachability nor the absence of a path under a
different request. Cache readiness, resident tile count, frame time, worker
count, simulated animal density, Visualization, and hardware do not occur in
the definition.

### 8.4 Why the result can be surprising

Yearnings constrain observations and measures, not generator knobs. A request
for pervasive gliding body plans may be satisfied by forest canopies, cliff
ecologies, dense-atmosphere floaters, or several combinations. The constrained
transport solve pays for causal changes and preserves unrequested structure;
the maximum-entropy closure fills what the Traveler did not specify.

The bounded mode search can expose materially different compromises. Selection
is deterministic, but the relationship between an observed trait and the least-
directed-length complete world need not be obvious to a player.

## 9. Continuity as explicit correspondence

### 9.1 Adjacent Transition Plan

For two adjacent canonical Egress packets $\hat\omega_0,\hat\omega_1$ and
requested World Space bounds, the Model returns a `TransitionPlan` containing:

- the Egress Step Profile id and certificate for the adjacent pair;
- the constitution-level law-space transport couplings $\pi_{c,\ell}$;
- fixed-point bounds on every requested continuous channel;
- bounded candidate correspondences for robust endpoint spatial features;
- ancestry mapping for species and ecological modes;
- matches, births, deaths, splits, and merges for canonical entities;
- topology events with World Space bounds, persistence, and event parameter;
- old/new classifier margins and unresolved intervals; and
- the dependency closure for the coarsest impression-bearing Realization of the
  new packet, plus optional presentation-only correspondence hints.

Constitution transport does **not** imply that a trait-space coupling is a
spatial deformation. Endpoint features are extracted independently with their
own margins. An Interactive fused Gromov--Wasserstein solve may propose candidate
pairs from manifest-declared attribute and pairwise-structure costs, but its
nonconvex result is never authoritative. Higher-order/hyperedge matching is used
only if a separate bounded loss is actually defined; it is not smuggled into a
pairwise FGW citation.

Canonical correspondence builds a bounded candidate graph, converts all costs
and network-representable birth/death/split/merge penalties to integers, and
solves exact min-cost flow on each connected component of at most 64 nodes and
256 edges **after** any explicit node/arc expansion for linear or separable
piecewise-convex event costs. A nonseparable fixed-charge or higher-order event hypothesis is
handled only by complete bounded active-set/ILP enumeration whose leaves reduce
to those flow problems; exceeding that bound returns
`Unresolved(CorrespondenceSearchExhausted)` with an optional continuation.
Every omitted endpoint pair carries a certified cost lower bound proving that it
cannot improve the current exact upper bound, or the component is not called
complete. If those pruning bounds cannot reduce it to the ceiling, the result
is `Unresolved(CorrespondenceComponentTooLarge)`; exact flow is exact only for
the complete graph plus its certified exclusions.
Equal exact optima use the declared integer id order and expose a zero margin.
Larger components are split only by a compiler-certified independent partition;
solved partitions return `Partial { value, continuation }` pages until the final
`Complete` page. A component that cannot be independently partitioned returns
no authoritative match page: it either produces the typed unresolved entity
event requested by the caller, or the query status above.
Thus repeatability is not misrepresented as a proof that a nonconvex heuristic
found a global match. The resulting matching is a transition description, not
the identity of either endpoint.

### 9.2 Topological risk

Elevation, wetness, lake level, habitat suitability, and selected relation
fields have persistence diagrams. The guarantee is restricted to canonical
piecewise-linear, tame scalar fields on the same declared finite complex,
refinement level, and filtration convention. Under those hypotheses, stability
gives the useful bound

$$
d_B(\operatorname{Dgm}(f),\operatorname{Dgm}(g))
\le \|f-g\|_\infty.
$$

The Model incrementally tracks persistent features along $\Gamma$. A Vineyards
update handles filtration-order changes on a fixed complex. A rewrite,
remeshing, or cell insertion/deletion requires declared inter-complex maps and a
bounded zigzag-persistence kernel; without them the event is `Unresolved`.
Physical event parameters are located separately by interval root finding over
the certified path and threshold function. Persistence itself does not supply
an exact split/merge time.

A small low-persistence pond may be assigned little modeling risk; an impending
merger of two high-persistence ocean basins or collapse of a habitat corridor
may be assigned more. $\chi_{\rm topo}$ combines a **manifest-defined**
persistence-weighted event cost, classifier margins, and glue/solver residual
growth. Diagram stability is a mathematical bound; interpreting persistence as
physical or gameplay importance remains a tested modeling choice.

This detects changes that a smooth derivative can miss and tells the
Visualization where they occur. It does not promise every emergent ecological
change is predictable.

### 9.3 Canonical-step presentation, not blended-world authority

At every instant the Traveler has exactly one canonical committed State Packet
$\hat\omega_n$, denoting $\omega_n$, and its canonical Realization is
$W(\omega_n,x)$ everywhere. A selected Egress Plan carries a certified
continuous path to the next canonical step for solving, rate accounting, and
transition semantics, but an intermediate non-packet point is not a second
inhabited or capturable world. The Step Profile, rather than a renderer-specific
cross-fade, bounds ordinary adjacent change. Discrete changes use explicit
events.

Presentation uses a prepare/commit protocol:

1. the Model returns the next packet, adjacent Transition Plan, step
   certificate, and required coarse fallback closure without changing the
   current packet;
2. the host realizes at least that fallback off-screen while the Visualization
   continues to show only the current packet; preparation is keyed to an
   active-view epoch, so a material camera/layout change cancels or extends the
   required closure rather than exposing mixed inputs;
3. the Traveler atomically commits the packet once the fallback and all
   impression-bearing subjects in the active view are ready; and
4. the Visualization refines the new packet in place and uses correspondence to
   seed its new transient simulation, never to keep old canonical subjects
   resident as though they still belonged to the current world.

The active view may temporarily use coarser geometry or wider unresolved
intervals from the **new** packet. It may not fill a missing new-state tile with
an old-state tile, preserve an old near zone while far regions use the new
packet, or cross-fade impression-bearing attributes across multiple steps. Thus
revisiting, cache eviction, resource tier, or a different compatible
Visualization can change refinement and style, but not which Possibility point
the Traveler is shown when capture is available. A newly revealed region after
commit similarly waits for a current-packet fallback or uses a declared
current-packet placeholder; an as-yet-unrealized far region is not permission to
reuse old canonical content.

Direct presentation does not promise an imperceptible pixel delta. Step Profiles
bound declared semantic observables, while stylistic rendering may vary and a
flagged birth, death, split, merge, classifier crossing, or topology event may
remain visible at any step size. The adjacent Transition Plan makes that event
explicit; it does not pretend that denser stepping erased it.

There is no history-dependent effective-coordinate field in the Model. An
optional cinematic mode may preserve a short interpolation snapshot for exact
local replay, but it is explicitly noncanonical and Impression capture is
unavailable for its duration. A `VisualizationReplayBundle` may reproduce that
cinematic presentation; it cannot make the interpolated frame a canonical
observation.

## 10. Durable records, Attractors, and community evidence

### 10.1 Local routes, preserves, discovery, and sessions

V4 retains the prototype's player-facing durability without persisting derived
terrain, ecology tiles, meshes, or simulated organisms. The local record profile
stores sparse authored or traveled deviations:

- an **Expedition Route** is an ordered canonical World Space path with State
  checkpoints, cumulative 3-D arclength, selected-plan ids, and optional route
  certificates. A compatible route may be offered to the planner as an explicit
  bounded soft prior; it never proves reachability from a different source or
  changes the Model's path metric;
- a **Preserve Covenant** is a spatially scoped Hold over named canonical
  observations and intervals. It enters the normalized Egress request with
  explicit finite weight, or as a separately declared hard safety constraint.
  It never pins one region to an old Possibility state. An infeasible covenant
  yields a certified compromise, no progress, or `Unresolved`, not a second
  regional authority;
- the discovered-address set, names, and journals are sparse local records keyed
  by State and World Space addresses; and
- the exact run-local session records the package/artifact identities and
  required State closure, current packet, World Space address and model time,
  Yearnings/Holds/covenants, selected plan and `NavigationAccumulator`, active
  Egress Step Profile, route recorder, any prepared-but-uncommitted next step,
  and any claimed `VisualizationReplayBundle` state. A prepared step never
  replaces the saved current packet.

Save, load, and settle must reproduce the same canonical State, plan prefix,
World address, records, and declared reference CPU simulation state as an
uninterrupted run. Shareable records use canonical integer encodings and their
own self-contained State-envelope closures; bundles may deduplicate chunks
without turning one record into a dangling cross-record pointer. Their merge and
deletion algebra requires a successor record ADR because remove-wins service
tombstones and content-addressed State closures are not the prototype vault's
local-delete/self-contained-record semantics.

The current browser runtime may report this entire durable profile unavailable
until a real storage adapter exists. IndexedDB capability probing is not
durability. Native and browser adapters must preserve the backend success
meaning of [ADR 0022](adr/0022-persistence-success-requires-durable-backend-commit.md)
before claiming an exact save.

### 10.2 A future external service boundary

The current repository has no server, networking, or accounts. This section
defines a future record interface, not work performed by the Model runtime.

The service stores immutable evidence records keyed by content id:

```text
GenerationId, used extensions, State address, and optional Reachability certificate
optional World Space destination
visit or published-Impression evidence kind
independent-visitor proof class
optional published Build reference
expedition/time bucket
creator/service authorization and schema version
```

Attractor summaries are derived indexes. Raw id-keyed evidence remains the
authority. Removal is an immutable, separately content-addressed remove-wins
tombstone naming the evidence id; mutable moderation state is not embedded in
the evidence sketch. A tombstone is accepted only with the creator's signature
for that published record, an explicitly scoped moderator capability, or the
service authority for a visit record. Unauthorized tombstones are invalid, not
CRDT competitors. The union of authorized evidence and tombstones is
commutative, associative, and idempotent, and recomputation excludes tombstoned
evidence. A scalar counter that cannot explain or retract its mass is not
sufficient.

Ordinary evidence need not decay. A time-bounded community expedition is a
query over declared expedition/epoch records, not destructive aging of the base
ledger.

Accepted visit evidence must name a self-decodable representable packet and a
valid source/policy route segment or checkpoint chain. The service replays that
claim under the referenced Model before it contributes weight; missing chunks,
bounded-search `Unresolved`, or a certificate for a different source is rejected.

### 10.3 Distributions, not one averaged coordinate

Evidence is clustered under the transport/rewrite distance. Incompatible or
multimodal strata remain a mixture rather than being averaged into a possibly
nonexistent world. Within a compatible mode, its representative is a constrained
Fréchet representative under the composite World Loom metric,

$$
\bar q=\arg\min_{q\in\mathcal F}
\sum_i w_iD(q,q_i)^2.
$$

Compatible measure blocks reduce to Wasserstein/HK barycenter subproblems;
coefficients, grammar rewrites, and feasibility constraints do not. The bounded
representable candidate set gives an existence rule for V4. If several exact
minimizers remain, the summary publishes deterministic separate modes and their
zero/low margin rather than inventing a unique center.

The summary includes a certified evidence-cluster enclosure, support radius, and
path-mode mixture. Weak evidence supplies only a broad transport direction.
Independent visit evidence, published Impressions, and Builds change public
weights under versioned rules. Personal subscriptions are local per-Traveler
preferences applied after the public summary is verified; they are not public
evidence and do not change another Traveler's Attractor.

For navigation, a mixture with centers $\bar q_m$, strengths $\omega_m$, and
enclosure radii $h_m$ supplies the bounded soft potential

$$
\mathcal A(q)=\epsilon_A\log\left(1+
\sum_{m\in C_R}\omega_m
\exp\left[-\frac{D(q,\bar q_m)^2}
{2\epsilon_A(h_m^2+h_{\min}^2)}\right]\right).
$$

$\epsilon_A>0$ and $\omega_m\ge0$ are dimensionless manifest data;
$h_{\min}>0$ and $h_m$ have Possibility-length units, making $\mathcal A$ a
dimensionless declared potential.

$C_R$ is a candidate-center set frozen for the entire normalized request and
then committed into every `SelectedEgressPlan`. For each summary mode, planning
must either include both certified directed support from the source and a
distance evaluator valid along the whole candidate path, prove the mode
directionally unreachable/disconnected, or bound its omitted potential
contribution below the requested interval tolerance. If bounded discovery cannot do one of those,
the Attractor term is `Unresolved(AttractorSupportUnknown)` rather than changing membership halfway along
$\Gamma$. Canonical normalization makes the set invariant under equivalent
program encodings.

Strengths have a manifest total bound, so the added baseline makes $\mathcal A$
finite and nonnegative. If $C_R$ is empty, the potential is exactly zero and
reports `NoAttractorSupport`; an unreachable mode is not rewarded for producing
a logarithm of zero. Its certified path-mode subgradients bias the same transport
planner as Yearnings. A broad
$h_m$ gives only a weak regional direction; the formula does not turn a diffuse
cluster into an exact State address.

An Attractor may expose an exact destination only when:

1. one evidence-cluster mode contains the required evidence threshold;
2. every State allowed by its certified enclosure normalizes to the same
   representable State Packet at every active scale;
3. the immutable State chunks and Model manifest are available; and
4. any advertised route certificate validates for its named source and policy.

Otherwise it remains a distribution, even if its mean happens to land on a
packet. Reachability is source-specific: a contributor's certificate never
proves that a new Traveler can reach the destination. Egress always plans and
certifies a fresh path from the Traveler's current packet.

### 10.4 Anonymous abuse resistance

Visit reporting is enabled by default but may be disabled by the Traveler, and
is designed not to publish a stable visitor identity. A future service could
use the RFC 9576--9578 Privacy Pass roles:
Client, Attester, Issuer, and Origin. The minimum abuse-resistance contract is:

1. the Attester privately authenticates one persistent abuse-prevention
   credential or equivalent costly proof; it is not a public social identity;
2. a versioned private quota ledger permits at most $N$ attestations per
   credential, expedition, epoch, and coarse destination bucket;
3. the Issuer blindly issues a token bound through the challenge to that public
   policy tuple only after an eligible attestation; and
4. the Origin validates redemption and keeps a spent-token set, rejecting replay,
   malformed buckets, and contributions beyond the issuance policy.

This composition lets the public evidence record contain a bucket and one-time
authorization without a stable public identity. Published Impressions remain
separate signed content under the publishing service's creator policy.

Privacy Pass supplies the issuance--redemption unlinkability component only
under declared non-collusion, anonymity-set, and network-side-channel
assumptions. It does not
by itself supply the credential, quota ledger, Sybil resistance, or destination
privacy. The composed service enforces the declared per-credential quota, but
its Sybil resistance is only as strong as credential issuance. Bucket metadata
partitions anonymity sets; IP, TLS, and timing remain linkable side channels.
Stronger reusable anonymous quota protocols are deferred until a reviewed
construction and threat model exist. The Model itself verifies only State
representation and route certificates.

### 10.5 Dual-space travel

An Attractor target is a distribution in Possibility and, optionally, a World
Space address conditional on an exact destination packet. The distances remain
separate:

$$
\ell_P^\rightarrow(q,C_a)=
\inf_{\Gamma:q\leadsto C_a}\mathscr L^\rightarrow[\Gamma],
\qquad
d_W=d_{\rm World\;3D}(x,x_a).
$$

$D$ remains useful for symmetric clustering/neighborhoods, but source-specific
arrival uses directed route length to the compatible target mode $C_a$. Bounded
planning may return upper/lower bounds or
`Unresolved(SearchHorizonExhausted)` rather than the infimum. A
controller estimates remaining directed length and physical travel, then adjusts
Explore speed, Egress length allocation, or the next path segment so normalized
arrival times approach one another. It never adds meters to transport length or
constructs a hybrid metric. Either axis may arrive first; diffuse Attractors
cannot promise exact arrival on the Possibility axis.

## 11. Builds

A Build is optional authored Visualization content attached to an Impression.
Its versioned payload contains a semantic construction graph, quantized authored
dimensions/transforms, attachment points, interaction/collision tags, and
content references. The Model supplies the canonical terrain tangent frame,
gravity direction, and attachment feature at the Impression address.

A Build appears only while its owning Impression is explicitly loaded by that
Traveler. Publication, discovery, proximity, or presence in an Attractor index
does not auto-load it. Unloaded, hidden, or removed means absent from the
Visualization.

Across compatible Visualizations, these properties reproduce exactly:

- part topology and authored hierarchy;
- quantized dimensions, transforms, joints, and named attachment points;
- semantic material/role tags;
- authored interaction and collision intent; and
- the Possibility, World Space, and model-time attachment address.

Meshes, tessellation, shaders, texture style, particles, audio, animation
quality, and accessibility presentation may vary. A Visualization declares the
Build schema and semantic tags it supports and must reject or visibly degrade an
unsupported Build.

A terrain-modification Build overlays Visualization geometry and may affect that
Visualization's local collision or simulation. It never changes canonical
terrain, water flow, ecology, Realization queries, Model State, Yearnings, or
Reachability. Removing or hiding its Impression removes the overlay. A future
different concept of Model-authored terraforming would require Egress to a new
constitution; it is not a Build.

Loaded Build collision may stop or redirect Exploration, so the shared Traveler
uses the resulting post-collision canonical World Space path. This may change
how quickly a particular play session consumes an already selected Egress path,
just as choosing a physical detour does, but it cannot change the Model's
directed paths, Resonance, conversion per unit arclength, or Reachable
Possibility. For the same collision-resolved World path, every compatible
Visualization supplies identical credit.
Collision resolution uses the versioned quantized semantic geometry in the
shared controller; rendered meshes and GPU readback are never locomotion or
Egress authority.

Build moderation and creator identity are service concerns. Publishing a Build
adds removable Attractor evidence through its Impression record, not through a
mutation of the world.

## 12. Determinism, identity, and versioning

### 12.1 Canonical numeric contract

Canonical execution specifies:

- normalized packet encoding and checked integer totals;
- a portable content digest with test vectors, while equality still checks
  canonical bytes;
- counter-based integer innovations;
- fixed-point state, ground costs, and solver coefficients;
- canonical CSR ordering and balanced reduction trees;
- fixed iteration counts or interval-certified termination with a hard maximum;
- versioned integer polynomial/table implementations of `exp`, `log`, and
  square root;
- integer active-set extraction and lexicographic tie rules; and
- exact dependency keys including every upstream chunk and algorithm revision.

Failure to enclose the requested tolerance returns `Unresolved`; `ModelError`
is reserved for the invalid/integrity cases in Section 6.1. It may not return a
platform-dependent best effort at Canonical grade.

State identity is the normalized packet, not the result of a floating solve.
Entity identity folds `GenerationId`, State root, integer spatial key, kind,
only the consumed capability/channel revision, lineage-basin key where
applicable, and ordinal. It never folds an unused `PackageId` extension. Exact
manifestation ids change with the world; lineage-basin keys are matching
features, while only a named Transition correspondence expresses cross-world
continuity.

### 12.2 Schedule and cache independence

Every job consumes immutable inputs and publishes only under a complete
dependency key. A canceled job publishes nothing. Canonical cold initialization
is specified; a warm start may accelerate an Interactive result but cannot
change a Canonical one. Uniqueness plus a residual enclosure is not sufficient
for bit identity near a quantization boundary. Canonical either executes the
specified cold operation path or accepts a warm result only when its certified
enclosure lies wholly inside one canonical quantization cell and exact
normalization/tie rules therefore fix the same bytes. Otherwise it reruns cold.
A cached factorization is an optimization only when its dependency and
operation-order contract establishes that same result.

Worker count, job order, budget, cancellation, resource tier, cache ceiling, and
eviction affect latency and refinement availability, never settled results.
Deterministic farthest-first or equivalent eviction may be reused from the
current runtime.

The CPU reference is authoritative. SIMD kernels must be lane-wise equivalent
to scalar twins. GPU computation may refine derived presentation, but no GPU
readback creates identity, steering, persistence, Resonance, or gameplay input.

### 12.3 Version axes

The design needs distinct identities for:

- `GenerationId`, semantic `PackageId`, `ArtifactId`, and used-extension
  manifest closure;
- individual law/operator algorithm revisions;
- Egress Step Profile ids and certificate semantics;
- State Packet encoding;
- Impression/atlas record format;
- attribute/capability schemas;
- Visualization and simulation definitions; and
- Build semantic and asset formats.

Any canonical drift changes the appropriate identity and dependency closure.
An old Impression is either reproducible with its old package, explicitly
migratable into a new observation, or unsupported. It is never silently
reinterpreted.

## 13. Incremental execution and performance

### 13.1 Bounded runtime work

The first implementation should fix these ceilings:

| Operation | V4 ceiling | Acceptance target |
|---|---:|---:|
| State validation/normalization | 64 KiB, 4,096 patches | < 1 ms native, < 3 ms wasm |
| Egress probe | 8 modes, 2 rewrites, 4 active levels, <= 12 sparse/separable typed transport blocks, <= 256 atoms/block, <= 4,096 packet nonzeros, 24 scaling iterations | < 4 ms native, < 10 ms wasm at 10 Hz, and >= 99% Complete on the representative corpus |
| Egress step certification | <= 16 adaptive subdivisions, all profile observables/tail bounds, <= 1 event page, coarse fallback closure | < 5 ms native, < 12 ms wasm background; >= 99% of ordinary steps ready before their travel credit |
| Coarse planetary section | 1,280 faces, 48 reduced variables | < 3 ms incremental |
| Primitive 33x33 tile + halo | 8 coupled channels, 3 refinement levels | < 0.8 ms native |
| Derived terrain-to-soil tile | fixed 6-block job graph | < 2.0 ms native |
| Local ecology | 32-cell batch, <= 256 trait atoms/cell, <= 16 coupling edges/atom | < 1.0 ms native per batch |
| Transition candidates | <= 512 endpoint features, bounded Interactive FGW proposal | < 5 ms background |
| Canonical correspondence page | components <= 64 nodes/256 edges; larger work paginated | < 5 ms native per page |
| Persistence page | one fixed <= 8,192-cell complex, <= 512 tracked pairs/events | < 5 ms native background |
| Canonical Impression confirmation | requested subject + dependency closure | < 50 ms background |

These are proposed gates, not measured claims. A prototype must replace them
with native and wasm benchmark ledgers. Every dimension above is a hard request
cap. Overflow returns `Partial` with a canonical continuation or `Unresolved`;
it never allocates until the machine happens to run out of memory.
The maxima are not permission to run every block as a dense worst case: each
manifest supplies a certified sparse/separable operation-count bound. Missing a
gate causes a smaller supported profile or a different algorithm, not a latency
claim qualified away after the fact.

Transport benchmarks report both latency and the fraction of adversarial and
representative blocks whose primal/dual gap resolves within 24 iterations. A
fast solver that usually returns `Unresolved` does not meet the gate. Likewise,
the transition ledger reports unresolved/low-margin component rates, not only
candidate-generation time. The Egress-step ledger also reports step count per
unit of directed and World Space length, changed-chunk fraction, preparation
stalls, fallback use, and the maximum certified change in every
impression-eligible observable. A profile that avoids blending only by producing
an unplayable number of steps does not meet the gate. Results are reported per
profile id and reference resource envelope: small steps move work between
planning, invalidation, Realization, and presentation rather than deleting it.

No local query cost grows with travel history or explored area. Fixed coarse
planet work is bounded by the declared canonical base complex. Fine work grows
with requested tiles and accuracy. Scope reads measure totals and tail bounds,
not a planet scan.

### 13.2 Structural sharing and caches

Nearby State Packets are expected to replace a few Merkle chunks, but global
Scope or topology changes can invalidate many. Structural sharing is therefore
a benchmark hypothesis, not a complexity theorem. The ledger records median,
tail, and worst-case changed-chunk fractions for local and pervasive requests.
Dependency subroots allow genuinely unchanged law blocks, restriction maps, and
reduced bases to be shared.
Recommended bounded caches are:

1. validated/compiled State Packets;
2. coarse planetary sections and Schur boundary summaries;
3. primitive and derived tiles keyed by full subroot closure;
4. transport plans and factorization blocks;
5. feature/persistence summaries; and
6. canonical subject confirmations.

Cache residency is never evidence that an input is current. Local integration
checks the complete dependency key and sheaf restrictions.

### 13.3 Neutral crate shape

One possible clean-slate organization is:

```text
loom-core       packets, fixed point, hashes, grammar types, measures
loom-transport  ground costs, scaling/proximal solvers, route certificates
loom-spatial    icosahedral complex, discrete forms, restrictions, SPDE blocks
loom-world      geology, hydrology, climate, soil, ecology capabilities
loom-api        snapshots, queries, errors, transitions, navigation
loom-compiler   offline manifest/code/certificate generator (tool crate)
```

The runtime crates are platform-neutral. They do not open files, create threads,
read clocks, call graphics APIs, or use sockets. Platform crates provide storage
and execution through traits. `loom-compiler` is a development tool and may use
native facilities without entering the wasm dependency graph.

### 13.4 Agent-maintained Model compilation

The compiler is the main deliberate use of machine maintainers. A package build
can:

1. type-check units, conservation, marginals, and dependency closures;
2. generate sparse primal, dual, adjoint, restriction, and prolongation kernels;
3. run high-fidelity reference solves over parameter cells;
4. greedily grow reduced bases wherever residual certificates fail;
5. synthesize fixed-point ranges and transcendental approximations;
6. use equality saturation to optimize exact expressions while checking
   reference equivalence;
7. fuzz active-set margins, seams, and quantization boundaries;
8. emit data-only manifests, documentation, parity fixtures, and optional Rust
   scalar/SIMD AOT candidates whose use requires a reviewed application rebuild;
9. execute native/wasm differential suites and long-route adversarial probes;
   and
10. emit a content-addressed unsigned candidate for independent checking and
    release-pipeline signing.

Agents may propose new causal motifs, automatically split parameter cells, or
repair a failed reduced basis. They do not tune a live world after release. A
changed artifact has a changed manifest identity and must pass review gates.

Compilation is also bounded. Each operator family declares a maximum parameter-
cell count, basis dimension, sparse fill, certificate size, and reference-solve
budget. If adaptive splitting or basis growth exceeds any cap, the compiler
marks that package region unsupported instead of hiding a curse-of-dimensionality
failure in an enormous artifact.

Human comprehensibility is required at the contract and diagnostic level, not
at the level of manually inspecting every generated matrix entry. Every failure
still names a law node, dependency, unit, residual, parameter cell, and fixture.

## 14. Relationship to the other designs and current implementation

### 14.1 Why this is genuinely a fourth option

| Concern | Options 1 and 2 | Option 3 | World Loom (Option 4) |
|---|---|---|---|
| Possibility ontology | fixed low-dimensional smooth latent manifold | fixed-dimensional exponential family of observable world-laws | glued inverse-limit space of typed causal programs and measures, with certified strata where available |
| Coordinate | 32 or 24--48 fixed-point scalars | about 40 fixed-point natural parameters | canonical sparse State Packet with structural sharing |
| Validity | total bounded decoder or feasible chart | membership in a convex marginal polytope | type, unit, conservation, marginal, and numeric certificates |
| Geometry | observable pullback Riemannian metric | Fisher metric and KL/Bregman comparison | multiscale balanced/unbalanced transport plus rewrite length |
| Egress | local gradient/trust-region direction | natural-gradient motion toward a convex maximum-entropy target | proximal minimum-directed-length path with bounded alternate modes |
| Scope | statistic or global attribute target | an expectation/mean parameter of the world-law | absolute mass-ratio objective on a schema-declared applicability measure |
| Realization | parameterized procedural fields | one deterministic spatial sample from the statistical law | frozen innovations plus a certified variational global section |
| World change correspondence | derivatives, margins, or a scalar wake | unbalanced spatial transport of living/biome content for continuity | constitution couplings, feature matches, transition-local ancestry, and topology events |
| Ecology | fixed lineage pool or parameterized roster | log-Gaussian Cox intensity and marked point processes | trait measures, trophic couplings, and persistent modes |
| Extensibility | add axes or decoder outputs | extend/refit the observable and archetype bank | add typed motifs, strata, refinement laws, and semantic adapters |
| Maintenance | hand-authored or fitted finite manifest | fitted finite statistical bank | compiler-generated, certificate-carrying operator library |

V4 shares mathematical vocabulary with Option 3, especially measures,
unbalanced transport, and maximum-entropy closures, but assigns it a different
authority. Option 3 keeps information geometry as the geometry of Possibility
and uses optimal transport to present spatial continuity. V4 makes typed
measures and programs the state itself, uses transport and rewrite length for
navigation, and reuses the resulting couplings as evidence for endpoint
correspondence. It can therefore express a change in causal or relational
structure that has no coordinate in Option 3's frozen sufficient-statistic
family.

The price is substantially more infrastructure, larger addresses, and harder
solver engineering. The benefit is that causal regimes, relational Yearnings,
birth/death, and topology change are native rather than awkward exceptions to a
smooth vector space.

### 14.2 What can be retained from the prototype

The current implementation has valuable engineering patterns:

- integer-derived permanent identity and explicit versioning;
- declared layer dependencies and dependency-hash-gated integration;
- immutable generated data and sparse persisted deviations;
- schedule, cancellation, worker-count, and cache independence;
- portable scalar/SIMD differential testing;
- abstract storage and execution boundaries;
- CPU-authoritative gameplay with GPU-only derived presentation; and
- CRDT union-by-content-id record exchange.

World Loom should reuse those patterns and harness philosophy, not reinterpret
the current eight-dimensional regional possibility vector as a Loom
constitution.

### 14.3 Incompatibilities and ADR work

This is a clean-slate Model major that may coexist with the prototype during
development. Current anchors, preserves, routes, region histories, possibility
signatures, and species ids are not exact Loom addresses.

A migration tool may turn an old capture into an attribute-by-value Impression,
construct a Yearning, and search for a similar Loom state. The result is a new
world and must say so.

Accepted ADRs remain immutable. V4 must record its applicability explicitly
rather than claiming that every prototype persistence or navigation decision
continues unchanged:

| Treatment for V4 | Existing decisions | Required action |
|---|---|---|
| Retain the boundary or success meaning | [ADR 0002](adr/0002-workspace-crate-boundaries.md) neutral/platform dependency direction; [ADR 0017](adr/0017-gpu-compute-is-derived-presentation.md) and [ADR 0021](adr/0021-file-bound-debug-captures.md) CPU authority/readback boundary; [ADR 0022](adr/0022-persistence-success-requires-durable-backend-commit.md) durable-success meaning | cite them directly from Loom crates and adapters |
| Generalize the invariant to Loom keys and jobs | [ADR 0003](adr/0003-deterministic-integer-hashing.md), [ADR 0008](adr/0008-tiles-are-functions-of-their-dependency-hash.md), [ADR 0016](adr/0016-simd-kernels-bit-identical-to-scalar-twins.md), [ADR 0018](adr/0018-settled-state-is-schedule-independent.md), and [ADR 0019](adr/0019-dependency-hashes-gate-integration.md) | add successor ADRs defining cryptographic content ids separately from procedural counters, Loom dependency closures, and canonical schedule independence |
| Preserve the presentation principle, not the concrete `RegionMap` API | [ADR 0024](adr/0024-gameplay-uses-one-canonical-organism-slot.md) separates canonical gameplay samples from tier-only density; [ADR 0028](adr/0028-shared-viewer-host-and-one-world-multi-view.md) requires one traveler, one world update, and one surface frame | define Loom manifestations and the model-neutral or parallel host boundary during Stage 0B |
| Supersede only for the Loom family; leave prototype history intact | ADRs governing travel-fueled regional convergence, anchor/resonance math, presentation-grade species identity, route anchors, preserve ownership, and the deviations-only record schema | write successors for whole-world Possibility, transport Egress, species/mode identity, Preserve Covenants, ordered Expedition Routes, State envelopes, Transition Plans, and local/service deletion algebra |
| Keep prototype generation math scoped to the coexisting prototype | the declared nine-layer DAG and Terrain/Drainage revisions, including [ADR 0027](adr/0027-fixed-point-drainage-and-halo-sampled-terrain.md) | reuse its fixed-point topology and executed native/wasm parity **harness pattern**, not its layer algorithms or addresses |

In particular, [ADR 0014](adr/0014-vault-stores-deviations-with-crdt-merge.md)'s
deviations-only, self-contained, no-cross-record-pointer vault and
[ADR 0022](adr/0022-persistence-success-requires-durable-backend-commit.md)'s
local durable deletion are not automatically a
remove-wins distributed tombstone protocol. V4's self-contained State-envelope
closures and service tombstones need a successor decision before they are
called compatible.

## 15. Risks and honest failure modes

1. **The state is not tiny.** A 64 KiB packet is cheap for a world but expensive
   for every standalone Impression. Chunk deduplication and bundles are required.
2. **A Merkle root is not the world.** Missing chunks make an address
   unavailable; validation must report this instead of consulting an implicit
   service.
3. **Optimal transport is expensive and regularization is biased.** Small typed
   histograms, bounded modes, primal/dual bounds, and unresolved results are
   essential. A dense transition coupling may also fail the sparse endpoint
   packet cap; endpoint projection needs its own certified error or must fail.
4. **The grammar may be too restrictive.** New natural phenomena may require a
   new stratum or major package. The design makes this explicit but cannot make
   every future extension backward compatible.
5. **Convexity can look too orderly.** Frozen multiscale forcing and isolated
   finite topology events provide complexity, but an overly strong uniqueness
   policy could sterilize the worlds.
6. **Nonconvex active sets can explode.** Every such block needs a hard candidate
   ceiling and must fail closed if the compiler cannot certify it.
7. **Local solves can lie about global physics.** Schur summaries and sheaf
   residuals must prove equivalence or return wider bounds; locality cannot be
   assumed from wishful thinking.
8. **Reduced bases fail near bifurcations.** Residuals and topology margins must
   trigger a larger basis or canonical fallback.
9. **Feature matching is not identity.** Symmetric worlds can have several equal
   correspondences. Interactive FGW can miss the best candidates; exact bounded
   flow and unresolved pagination contain but do not abolish that risk.
10. **Maximum entropy is a modeling choice.** It resolves underdetermination; it
    is not evidence that nature optimizes entropy in the asserted way.
11. **Generated proof artifacts can be wrong.** Independent checkers, frozen
    compiler versions, adversarial fixtures, and reproducible package builds are
    required. Generator output must not be trusted because an agent wrote it.
12. **Stratified route search is locally bounded, not globally complete.** A
    two-rewrite horizon can miss a distant path. Long-range planning must expose
    uncertainty and iteratively deepen offline.
13. **Anonymous reporting remains a security system.** Privacy tokens reduce
    linkability but do not eliminate Sybil, issuer-collusion, or traffic-analysis
    risks.
14. **This may miss the fun.** Scientific elegance is not gameplay proof. A toy
   slice must demonstrate evocative, legible change before full investment.
15. **Endpoint feasibility is weaker than path feasibility.** Collocation and
   interval subdivision can fail to certify a valid path even when one exists;
   the only honest bounded-runtime result is `Unresolved`.
16. **Projectivity changes the modeled physics.** Hard restriction constraints
   make one coherent synthetic hierarchy, not a convergent discretization
   theorem for arbitrary continuum PDEs. Exact state-dependent Schur structure
   may be too dense or costly for the proposed caps.
17. **Global intent is globally expensive.** Pervasive Scope can legitimately
   invalidate most dependency chunks; structural sharing cannot be assumed to
   turn every Egress step into a local edit.
18. **Compiler dimensionality can explode.** Parameter-cell subdivision,
   active-set combinations, and reduced bases grow combinatorially. Hard build
   caps must reject unsupported regions rather than ship unverifiable tables.
19. **Local opportunity is only a rate heuristic.** Keeping it out of
   Reachability preserves the ontology, but may make the travel rate feel
   disconnected from a valid route; playtesting must judge that tradeoff.
20. **Fail-closed can feel like no game at all.** `Unresolved` is the correct
    semantic result, but ordinary requests must almost always resolve within the
    interaction envelope. Resolution rate is a product gate, not merely solver
    telemetry.
21. **Canonical microsteps can be too dense or too costly.** Bounding every
    impression-eligible observable may require many packets, repeated local
    Realization, and frequent replanning—especially near global bifurcations. A
    step profile must meet density, preparation-latency, and changed-chunk gates;
    a constrained tier may select a different reviewed profile before planning,
    but it may not silently loosen the active one or relax into long-lived
    blended worlds when it misses the gates. If no useful profile survives, this
    architecture has failed its central continuity bet.

## 16. Proposed implementation sequence

### Stage 0A: mathematical kernel

Build a topology-independent two-law kernel in neutral `loom-core` and
`loom-transport`, with harnesses in `tools`: 64-atom material and trait
measures, one optional grammar rewrite, sparse/separable fixed-point unbalanced
transport, State Packet normalization, and one path-constrained
minimizing-movement step with adaptive next-checkpoint selection under a toy
Egress Step Profile. Machine-check permutation, quantization, native/wasm,
step-bound, and certificate replay properties before adding physical world
generation.

Exit criterion: exhaustive small cases plus 10,000 randomized intent
permutations and schedules demonstrate one canonical default, stable alternate
mode ids, valid path-length/step certificates, and identical ordered microsteps
for identical credited travel. On a frozen representative corpus,
at least 99% of ordinary probes must return a complete default within the
Section 13 native/wasm latency targets; adversarial resolution rate is reported
separately. Missing either latency or ordinary resolution stops planetary work
and forces smaller atom sets, fewer modes, or simpler certificates. Randomized
tests are evidence, not proofs of the unbounded case.

### Stage 0B: playable and host-boundary kill gate

Build a tiny closed 20-face spherical world with one material field, one habitat
measure, one organism trait, one Accentuate/Repress/Hold interaction, physical
travel gating, two visibly distinct Egress modes, one bounded Egress Step
Profile, and adjacent Transition Plans. In parallel, spike either a
model-backend abstraction with model-neutral
presentation DTOs or a separate Loom host. The spike must define a canonical
`TravelerPathSegment`, planetary Map projection/local-tangent POV inputs, and
the one-update/one-traveler rule required by ADR 0028 on native and wasm.

Exit criterion: representative interactions retain the 99% complete-rate gate,
the Traveler reaches each mode through successive canonical steps, every
Impression-enabled frame is backed by exactly its displayed current packet, no
transition performs a global blank/reload, and a preregistered playtest shows
that at least 80% of participants can identify the requested direction while a
majority still rate the consequences as non-obvious but coherent. The ledger
reports steps per traveled kilometer, preparation stalls, and the largest
certified/displayed adjacent change. Failure means choose a cheaper option or
simplify the Loom before building climate and ecology—not move the fun test to
Stage 4.

### Stage 1: projective planet and primitive section

Implement the nested icosahedral address, discrete incidence operators, lifting
restrictions, counter innovations, one coupled SPDE field, and sheaf overlap
checks. Render only elevation/material.

Exit criterion: all face seams and parent/child restrictions are canonical;
local refinements lie inside global reference error bounds. The complete base
package and startup closure meet ratified static-web download, decode, peak
memory, and startup-time caps on the reference browser; otherwise the operator
family is reduced before Stage 2.

### Stage 2: inventories and hydrology

Add atmosphere/ocean inventories, water-level solve, shared convex macro flow,
local runoff refinement, feature persistence, and Transition Plans for terrain,
coasts, rivers, and lakes.

Exit criterion: mass is exact, topology changes are preceded by margins/events,
every robust entity in the bounded workload is matched or explicitly labeled
birth/death/split/merge/unresolved, low correspondence margins are visible, and
walking transitions atomically present each new canonical step rather than
substituting presentation history for canonical state.
On the representative visible-transition corpus, fewer than 1% of robust
requested entities may remain unresolved after the background continuation
budget; otherwise matching is simplified before ecology is added.

### Stage 3: climate, soil, and ecology

Create the offline reduced-basis pipeline, canonical temporal forcing, monotone
soil/productivity solve, trait measures, trophic couplings, species modes, and
canonical organism manifestations.

Exit criterion: Scope changes measured prevalence within returned bounds; live
organism simulation remains replaceable and cannot affect navigation. A frozen
world-quality corpus must show multiple stable niches, nontrivial trophic
structure, and materially different but coherent ecosystems across nearby and
distant States; a solver that passes residual checks but collapses to repetitive
ecology fails the stage.

### Stage 4: full navigation and records

Add multimode route search, all Influence types, Resonance diagnostics,
Impressions, State chunk bundles, expedition routes, Preserve Covenants,
discovery/journal records, exact session restore, and Attractor summary
import/export. Builds are an optional profile. Keep the external service and
anonymous-token issuance mocked behind record types.

Exit criterion: every in-scope Model and record-algebra invariant has a
machine-checkable harness; the mocked quota/replay/privacy boundary passes its
threat-model tests, while any real service still requires protocol review and
deployment audit.

### Stage 5: production integration

Productionize the host direction selected in Stage 0B. The current
`viewer-host`/`pov-host` APIs are concrete over planar `RegionMap`; V4 must not
pretend an icosahedral planet plugs into them unchanged. Either generalize them
behind model-neutral Realization/presentation DTOs or ship a parallel Loom host,
while preserving ADR 0028's one traveler, one world update, and one surface
frame. Native and web shells stay environment adapters. Establish memory
ceilings, implement double-buffered prepare/commit, optimize scalar/SIMD paths,
and run prolonged fast-travel tests that cannot skip canonical Egress steps.
GPU kernels remain presentation-only.

Exit criterion: CI parity, determinism, schedule, cache, cancellation, tier,
memory, performance, and browser sign-off gates pass without reinterpreting an
old Model address.

## 17. Conceptual-invariant conformance

| # | Invariant | World Loom construction |
|---:|---|---|
| 1 | One Possibility point is one complete world | one normalized State Packet denotes one global constitution $\omega$; $W(\omega,\cdot)$ covers the planet |
| 2 | One canonical current point; local history only for continuity | the Traveler holds and directly presents one committed packet; a next packet may be prepared off-screen, while any cinematic interpolation is noncanonical and disables Impression capture |
| 3 | Possibility and World Space are independent | transport/rewrite length and icosahedral geodesic distance are separate |
| 4 | Egress and Exploration are distinct | constitution path versus World Space motion |
| 5 | Gameplay couples them, but neither Model nor Visualization owns coupling | Traveler derives explicit Egress-length budget from physical displacement |
| 6 | Realization carries stable meaning | versioned typed capabilities and Canonical queries |
| 7 | Simulation belongs to Visualization | Model exposes forcing, distributions, response modes, and representative samples only |
| 8 | Identical inputs reproduce outputs | canonical packets, counters, operation order, solvers, and error policy are specified; reference CPU simulation state is bit-exact, while derived pixels/audio use declared tolerance profiles |
| 9 | Impressions remain meaningful across Visualizations | canonical microsteps keep impression-bearing presentation aligned with one packet; packet chunks + canonical address + subject/value schema reproduce its Model meaning |
| 10 | Yearnings are weighted and order-independent | one canonical multiset objective with integer aggregation and simultaneous solve |
| 11 | Scope is prevalence, not spatial falloff | an exact mass ratio over a declared applicable measure |
| 12 | Visualization does not change Reachable Possibility | paths, feasibility, certificates, and Resonance use Model inputs only |
| 13 | Builds are optional Visualization content | Build overlays attach to Impressions and never enter the constitution or Realization |
| 14 | Attractor evidence is historical, abuse-resistant, and removable | future service contract: authorized evidence+tombstones, private persistent credentials, versioned issuance quotas, Origin replay rejection, source-specific route validation, and derived summaries |

## 18. Answers to the conceptual model's open questions

| Open question | Proposed answer |
|---|---|
| Model State and compact coordinate | a normalized typed causal program plus a projective tower of fixed-point measures/coefficients, encoded as a bounded sparse State Packet |
| Metric, neighborhood, topology | multiscale balanced/unbalanced transport inside certified cells; zero-mass grammar morphisms glue the candidate quotient; directed length defines admissible paths |
| Continuity risk and chaotic divergence | adaptive canonical Egress steps bound impression-visible change; solver/glue residuals, active-set margins, persistent-homology events, and adjacent feature/transition correspondence certify each step |
| Realization contract and capability negotiation | typed versioned channels with units, inputs, time semantics, error grades, refinement behavior, and required/optional status |
| Canonical versus Visualization time | integer astronomy/seasonal forcing and response modes are Model time; weather, behavior, and other transient evolution are Visualization simulation time |
| Canonical organism information | exact manifestation id + lineage-basin matching key + trait/niche/relationship record + representative sample address and margin; cross-world ancestry is transition-local and live pose/behavior is excluded |
| Attribute and Scope representation across Models | semantic observable ids with explicit adapters; Scope is a mass ratio over a schema-declared applicability measure |
| Hold strength | finite weighted transport resistance against the activation snapshot; hard only for separately declared safety invariants; validity always wins |
| Resonance role | bounded-horizon fit, conditioned controllability, work, and topology diagnostics; a strictly rate-only local opportunity factor; no finite probe is called a global reachability proof |
| Coordinated dual-space arrival | controller equalizes estimated remaining travel times/directed length without combining metrics; either axis may arrive first |
| Attractor exactness | every State in one certified evidence-cluster enclosure normalizes to one packet and its chunks are available; any route proof names a source, and the current Traveler replans |
| Anonymous proof and rate limiting | private persistent credential + Attester quota ledger + Privacy Pass issuance/redemption unlinkability + Origin spent-token state; Sybil strength and metadata/network leakage remain explicit deployment assumptions |
| Build reproduction boundary | semantic graph, topology, authored transforms, attachments, and interactions are invariant; assets/style may vary; terrain modification is a Visualization overlay |

## 19. Acceptance criteria

Conformance is profile-scoped. Criteria are cumulative only for the profiles an
implementation claims; a full reference product claims every row, while a Loom
kernel does not need a server, Builds, or a production renderer.

| Claimed profile | Required criteria |
|---|---|
| **Core Loom kernel** | 1--2, 5--8, 10--11, 20--21, 23, 25--27, 29, and 32 |
| **Reference planetary/ecology family** | Core plus 3--4, 9, 12--14, and 28 |
| **Portable records and replay** | applicable Model profile plus 15--17 and 31 |
| **Build** | portable records plus 18 |
| **Future Attractor service/privacy** | portable records plus 19 |
| **Production native/web integration** | applicable profiles plus 22, 24, and 30 |

The numbered criteria are:

1. canonical packet encoding is injective over normalized representable states,
   bounded, round-trippable, and bit-identical on native and wasm;
2. every accepted state passes types, units, inventory, marginal, refinement,
   solver, and manifest checks;
3. one packet queried at arbitrary World Space addresses behaves as one whole
   planet, with no authoritative regional Possibility state;
4. all icosahedral seams, overlaps, and parent/child restrictions satisfy their
   fixed-point and interval contracts;
5. canonical recomputation after eviction equals the original result;
6. transport distance, path, and certificate are independent of solver task
   schedule and cache warmness;
7. every permutation of the same Yearning multiset produces identical intent,
   path modes, Resonance, and committed State Packet;
8. duplicate multiplicity, Hold activation state, Disable, applicability, and
   uncertainty behave exactly as specified;
9. singular/common/pervasive requests use absolute destination prevalence over
   a nonzero applicability measure, alter it within certified bounds rather than
   only local density, and report zero/uncertain denominators without epsilon;
10. incompatible requests yield a weighted feasible compromise or explicit no-
    progress result; no invalid packet is emitted;
11. standing still commits zero Egress, while supplying the same explicit
    request, profile id, and path-length budget commits the same ordered sequence
    of canonical Egress steps regardless of frame cadence, preparation latency,
    or resource tier;
12. core Resonance is unchanged across World locations, Visualizations, resource
    tiers, worker counts, cache capacities, and organism simulation densities;
    the optional local factor changes only recommended rate, never Reachability;
13. topology changes have prior margin/event reporting at the declared query
    tolerance, or are explicitly classified as unpredictable/unresolved;
14. every adjacent-step Transition Plan maps every robust requested entity or
    records a birth/death/split/merge/unresolved event with a margin;
15. an Impression bundle reproduces its canonical subject without a service and
    across two different compatible Visualizations;
16. whenever Impression capture is available, all impression-bearing content in
    the active view comes from the one committed packet named by the UI and an
    Impression confirms that displayed packet's subject or value; any cinematic
    mixed-endpoint presentation disables capture for its duration;
17. Model time forcing and Visualization simulation can be independently
    changed without conflating their identities, and replaying the identical
    complete Visualization tuple produces bit-identical reference CPU
    simulation state and semantic events; pixels/audio meet only their declared
    tolerance unless a reference software renderer is named;
18. an unloaded Build is absent, loading its owning Impression makes it
    available, hiding/removing/unloading makes it absent again, and none of
    those operations changes any canonical query, State root, planned Egress
    path, or Resonance value; loaded collision may only change the actual
    post-collision Exploration arclength consumed;
19. Attractor evidence merges by id, removed evidence ceases to contribute,
    duplicate/replayed/over-quota visit contributions are rejected, redemption
    records expose no stable public credential under the stated non-collusion
    test model, and diffuse multimodal evidence is not exposed as an exact
    coordinate;
20. each route-certificate segment rejects a tampered, unrepresentable, or
    over-length destination within its declared bound; whole-chain cost is
    reported honestly unless a separately specified checkpoint proof is used;
21. cancellation, scheduler, worker count, budget, cache, resource tier, scalar/
    SIMD path, and long-travel history do not change settled canonical output;
22. memory use reaches a plateau under long fast travel;
23. every approximate result contains an error/residual bound that encloses the
    canonical reference in randomized tests;
24. the benchmark ledger meets the V4 ceilings in Section 13 before a production
    claim is made; changing a ceiling requires a reviewed profile/version change,
    not a qualification attached to a failed result;
25. installing an unused optional minor extension leaves every prior packet,
    counter, canonical query, entity id, and golden fixture bit-identical;
26. all bounded collection APIs either complete, return a deterministic
    continuation, or report `Unresolved`; no transition/entity result silently
    truncates;
27. local search exhaustion is never serialized as `ProvenUnreachable`, and
    adversarial fixtures exercise reachable paths beyond the initial horizon;
28. ocean inventory, coastline summaries, drainage flux, and global ecology
    summaries obey their declared parent/refinement contracts;
29. path feasibility is certified for every returned segment, not inferred from
    endpoint validity, and every committable canonical step satisfies packet
    support/rank, constrained-rounding, Egress Step Profile, adjacent-transition,
    and fallback-closure contracts;
30. native and web continuity tests traverse packet, topology, and rewrite
    boundaries through prepared, atomic canonical steps without a global
    blank/reload or an old/new spatial mixture; eviction and optional cinematic
    history leave the canonical packet and queries unchanged;
31. save--load--settle reproduces the exact canonical packet, World address and
    model time, Yearnings/Holds/Preserve Covenants, selected path prefix and
    accumulator, Egress Step Profile, prepared-but-uncommitted step, expedition
    recorder, sparse records, and claimed reference CPU replay state; and
32. at least 99% of probes in the frozen ordinary-intent corpus return a complete
    canonical default within the claimed native/wasm interaction budget, while
    adversarial and continuation-heavy resolution rates are reported separately.

## 20. Research basis

The World Loom combination is novel to this project, but its ingredients have
substantial foundations:

- Benamou and Brenier's [dynamic formulation of optimal
  transport](https://doi.org/10.1007/s002110050002) motivates transport energy as a flow,
  not merely a distance between vectors.
- Liero, Mielke, and Savaré's [Hellinger--Kantorovich
  distance](https://doi.org/10.1007/s00222-017-0759-8) and Chizat et al.'s
  [dynamic unbalanced-transport
  formulation](https://doi.org/10.1016/j.jfa.2018.03.008) and
  [scaling algorithms for unbalanced
  transport](https://doi.org/10.1090/mcom/3303) support transport with controlled
  creation/destruction and motivate parallel iterative solvers. World Loom adds
  its own bounded-work primal/dual certificate contract.
- Jordan, Kinderlehrer, and Otto's [variational formulation of the
  Fokker--Planck equation](https://doi.org/10.1137/S0036141096303359) motivates
  one minimum-movement optimization per Egress step; Cuturi's
  [Sinkhorn-distance algorithm](https://proceedings.neurips.cc/paper_files/paper/2013/hash/af21d0c97db2e27e13572cbf59eb343d-Abstract.html)
  supplies the practical entropic scaling pattern.
- Sweldens' [lifting
  scheme](https://doi.org/10.1137/S0036141095289051) motivates exact
  coarse/detail refinement, while Desbrun, Hirani, Leok, and Marsden's
  [discrete exterior calculus](https://arxiv.org/abs/math/0508341) motivates
  topology-aware fields and conservation on cell complexes.
- Hansen and Ghrist's [spectral theory of cellular
  sheaves](https://doi.org/10.1007/s41468-019-00038-7) motivates explicit
  local-to-global restriction residuals.
- Lindgren, Rue, and Lindström's [SPDE link between Gaussian fields and sparse
  GMRFs](https://doi.org/10.1111/j.1467-9868.2011.00777.x) motivates correlated,
  nonstationary fields with sparse operators on a sphere; Hu et al.'s
  [systems of SPDEs](https://arxiv.org/abs/1307.1379) motivates the explicitly
  coupled extension. Neither source makes a fractional inverse solve local.
- Salmon et al.'s [counter-based parallel random
  generation](https://doi.org/10.1145/2063384.2063405) supports an addressable
  innovation thread independent of execution order.
- Cohen-Steiner, Edelsbrunner, and Harer's [stability of persistence
  diagrams](https://doi.org/10.1007/s00454-006-1276-5) and the
  [Vines and Vineyards](https://doi.org/10.1145/1137856.1137877)
  algorithm motivate topology-aware risk and event tracking on fixed
  complexes; Carlsson and de Silva's [zigzag
  persistence](https://doi.org/10.1007/s10208-010-9066-0) motivates the
  explicitly mapped changing-complex case.
- Vayer et al.'s [fused Gromov--Wasserstein distance for structured
  data](https://proceedings.mlr.press/v97/titouan19a.html) motivates matching
  both entity attributes and relation structure.
- Veroy, Rovas, and Patera's [certified reduced-basis
  method](https://www.numdam.org/articles/10.1051/cocv:2002041/) motivates expensive offline
  agent compilation with cheap online solves and rigorous output bounds.
- Agueh and Carlier's [Wasserstein
  barycenters](https://doi.org/10.1137/100805741) motivate Attractor centers in
  measure space rather than arithmetic means of addresses.
- The IETF [Privacy Pass architecture](https://www.rfc-editor.org/rfc/rfc9576),
  [challenge/redemption protocol](https://www.rfc-editor.org/rfc/rfc9577), and
  [issuance protocols](https://www.rfc-editor.org/rfc/rfc9578) provide a reviewed
  starting point for issuance--redemption unlinkability. They do not by
  themselves solve quotas, Sybil resistance, destination privacy, or network
  side channels.

These references justify useful mathematical and computational tools. They do
not prove that their proposed composition is correct, fun, performant, or
scientifically accurate. The staged acceptance harnesses must establish those
claims for this Model.

## Appendix A: illustrative packet and runtime types

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StateAddress {
    pub generation: GenerationId,
    pub root: StateRoot,
}

/// Self-contained wire closure; bundles may deduplicate these chunk bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateEnvelope {
    pub address: StateAddress,
    pub compatible_artifact: ArtifactId,
    pub chunks: Box<[StateChunk]>,
}

/// Canonical bytes are the identity; the root accelerates sharing and lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatePacket {
    pub generation: GenerationId,
    pub used_extensions: Box<[ExtensionId]>,
    pub format_version: u16,
    pub program: ProgramNormalForm,
    pub patches: Box<[LawPatch]>,
    pub root: StateRoot,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LawPatch {
    MeasureAllocation {
        level: u8,
        law: LawId,
        atom: AtomId,
        /// Valid range 0..=2^24 denotes the fraction 0..=1.
        fraction_q24: u32,
    },
    Coefficient {
        level: u8,
        law: LawId,
        coefficient: CoefficientId,
        signed_value_q: i64,
    },
    SparseRelation {
        level: u8,
        law: LawId,
        support: Box<[RelationMass]>,
    },
}

#[derive(Clone, Debug)]
pub struct EgressPlan {
    pub source: StateRoot,
    pub intent: IntentDigest,
    pub step_profile: EgressStepProfileId,
    pub default_mode: ModeId,
    pub modes: Box<[EgressMode]>,
}

#[derive(Clone, Debug)]
pub struct EgressMode {
    pub id: ModeId,
    pub path: CertifiedPath,
    pub resonance: ResonanceBreakdown,
    pub max_path_length_q32: u64,
}

#[derive(Clone, Debug)]
pub struct SelectedEgressPlan {
    pub id: SelectedPlanId,
    pub source: StateRoot,
    pub intent: IntentDigest,
    pub mode: ModeId,
    pub step_profile: EgressStepProfileId,
    pub path: CertifiedPath,
    pub resonance: ResonanceBreakdown,
    pub rate_contract: RateContractDigest,
    pub max_path_length_q32: u64,
}

#[derive(Clone, Debug)]
pub struct PreparedEgressStep {
    pub from: StateRoot,
    pub to: StateEnvelope,
    pub profile: EgressStepProfileId,
    pub certificate: EgressStepCertificate,
    pub transition: TransitionPlan,
    pub coarse_fallback: RealizationClosure,
    pub consumed_path_length_q32: u64,
}

#[derive(Clone, Debug)]
pub struct TransitionPlan {
    pub from: StateRoot,
    pub to: StateRoot,
    pub step_profile: EgressStepProfileId,
    pub law_couplings: Box<[SparseCoupling]>,
    pub feature_events: Box<[FeatureEvent]>,
    pub topology_events: Box<[TopologyEvent]>,
    pub channel_bounds: Box<[ChannelBound]>,
}
```

The actual implementation should use caller-owned arenas or capacity-bounded
containers on hot paths. The sketch shows semantic ownership, not final memory
layout.

## Appendix B: one navigation tick

Given current packet $\hat\omega_n$, active Yearnings $Y$, Attractor summaries $A$, an
`EgressStepProfileId`, a `NavigationAccumulator`, and a newly traversed
canonical World Space path segment after loaded-Build/other Exploration
collision resolution:

1. validate and canonicalize the Yearning multiset;
2. convert captured attributes and Scope into measure/moment penalties;
3. enumerate the bounded applicable program path modes;
4. solve the proximal next-step Egress candidates and the separate free/valid
   Resonance diagnostic probes with canonical reductions;
5. adaptively subdivide candidates until the selected Step Profile's canonical
   observable and event bounds are certified; compute objective intervals,
   transport plans, topology risk, and Resonance;
6. return the certified default plus up to two ordered alternatives, then accept
   the default or explicitly select another mode to mint a `SelectedEgressPlan`;
7. let the Traveler integrate the segment under that selected plan with
   canonical cell-boundary quadrature, compute new credit
   $\beta\rho_{\rm plan}\int r_{\rm local}(x(s))ds$, and add it to the same
   `selected_plan_id`;
8. call `advance` with cumulative credited path length; if sufficient, obtain
   one `PreparedEgressStep` containing the next packet, certificates, adjacent
   Transition Plan, coarse fallback, and exact consumed Possibility length, then
   let the Traveler's quadrature locate the corresponding World-path split;
9. build the coarse fallback and current-view impression-bearing content
   off-screen while the old packet remains both canonical and displayed;
10. atomically commit the prepared packet and presentation, debit its exact
    credit, and emit its reachability segment certificate;
11. replan toward the Yearning from the new packet, deterministically apply any
    remaining arclength, and repeat one prepared step at a time; and
12. refine only the current packet in place, using adjacent correspondence to
    seed transient simulation rather than blend canonical content.

Every Model operation in the tick is a pure function of explicit canonical
inputs. Physical travel supplies permission to advance; it does not become a
coordinate in Possibility.

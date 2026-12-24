# Backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)

## HTML viewport coordinate regressions
- [x] Keep representable zoomed-out tick and cursor coordinates finite.
- [x] Suppress heatmap samples at unrepresentable cursor coordinates without hiding valid cells.
- Both cases run against the packaged Canvas script in the Node viewport regression.

<a id="iris-stable-qualification"></a>
## IRIS-STABLE-QUALIFICATION — iris stable-release qualification [patch] — todo
- priority: verification; milestone: M-contract-verification; basis: `a902e959ed89`.
- Outcome: Qualify the field-view and color-map contracts used by renderers. Follow the [release scope](docs/adr/0003-release-scope-1-0.md) and [milestone exits](backlog/milestones.md). Planning targets for `iris-viz` are 0.1.5, then 0.2.0, then 1.0.0. Verification alone can advance the current version.
- [x] [patch] Consolidate the five shared-grid palettes. Compare full RGBA output to the released law and measure direct sampling into caller storage. [Measurements and residual performance work](gap_audit.md#uniform-rgb-palette-sampling).
- Representative manifest `iris-viz 0.1.4`. Target 1.0.0.
- [ ] [patch] Replay the zero-cardinality ScalarFieldView regression and its nonempty controls. Check the output length and the rejection of inconsistent shapes.
- [ ] [major] Reconcile the consumer table with actual renderer calls and verify a clean iris-viz consumer. Close the documentation and registry gates under ADR 0003.
- [ ] [patch] **0.1.5.** Release `iris-viz` 0.1.5 ([IRIS-023](#IRIS-023)). The zero and nonzero extent permutations of a field view are already checked by `tests/zero_cardinality_permutations.rs`.
- [ ] [minor] **0.2.0.** Pass the field through a real renderer. Compare palette endpoints and quantization transitions to the public color contract and verify the returned extent and buffer length.
- [ ] [major] **1.0.0-beta.1 → 1.0.0-rc.1 → 1.0.0.** Freeze the supported surface at beta. An external visualization caller reproduces the field-view and palette results with the supported feature set. Repeat the applicable exits on the exact RC before stable promotion. Attach exact-revision evidence for the local exits and this member’s [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json).

<a id="IRIS-023"></a>
## IRIS-023 — Release iris-viz 0.1.5
- Status: blocked; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: `iris-viz` 0.1.5, the planned version of the closed M-correctness block, is published, with its tag and a `CHANGELOG.md` heading.
- Closing commit fadf56b5d6f921dd4d42aeb70756b9bd4a13e959: the five M-correctness exit commands passed in an export of it, run outside the Atlas overlay.
- Blocker: release authority. Re-open trigger: the user's explicit release authority. A version is authorized only while the derivation still gives 0.1.5 at the release commit's first parent.
- Gap (read 2026-12-02): crates.io `max_version` is 0.1.4. `CHANGELOG.md` heading "Unreleased" sits below 0.1.3 and holds the 0.1.2 entry (`78c4781` is in `crate-iris-viz-v0.1.2`). Source commits since `crate-iris-viz-v0.1.4`: `087ee38`, `5c13d8d` and the `Cargo.toml` comment edit of `1cdc2a1`. The SemVer gate has not been run for them.
- Scope: `Cargo.toml` (`[package].version`), `CHANGELOG.md`, `docs/book/stack_position.md`, `.github/workflows/rust-release.yml`.
- Release coupling: the release commit that bumps `[package].version` also sets the registry example in `docs/book/stack_position.md:63` and `Cargo.toml:6` to it; `tools/check_registry_version.py` fails `verify` otherwise.
- Oracle: `GET https://crates.io/api/v1/crates/iris-viz` returns `max_version` 0.1.5; `git tag -l crate-iris-viz-v0.1.5` lists the tag; `CHANGELOG.md` at that tag holds a `## 0.1.5` heading. Fails at the basis. Release-time step: the SemVer gate (`cargo semver-checks` against the published 0.1.4) passes for the candidate.
- Next: on release authority, bump `[package].version`, re-head the `CHANGELOG.md` entries under 0.1.5, set the two registry examples, run the SemVer gate, and release through the workflow.
- Class: `[patch]` release. basis: fadf56b5d6f921dd4d42aeb70756b9bd4a13e959.

<a id="IRIS-019"></a>
## IRIS-019 — Check the consumer table against consumer manifests
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: the consumer table cannot drift from the stack's manifests; a committed check regenerates its manifest and coverage columns and diffs them.
- Scope: a stack-owned generator in atlas `scripts/` (reverse dependencies need every member's manifests), a marked generated region in `stack_position.md`, and its invocation in iris CI.
- Gap: atlas `a850dbc26a31` has no such script in `scripts/` and no board item names one; the hand-edited table drifted from the manifests before its last correction. Neither (a) nor (b) reads a row's revision against the member's tip: CFDrs `e522d8dd83f0` (an ancestor of the default tip `3dbc3bfc6898`) declares `iris` in `[workspace.dependencies]`, `[dependencies]` and a `[patch]` table of the root manifest, the tip in `[workspace.dependencies]` only (`tomllib` scan of both revisions).
- Oracle: (a) at each row's recorded revision the generated manifest column equals the table, failing on a hand edit; (b) a scheduled meta scan at current default commits fails when a registered member declaring `iris-viz` has no row, shown by a synthetic omitted row; (c) each row's revision is its member's default tip or an ancestor of it (`git merge-base --is-ancestor`) and the manifest column generated at the tip equals the one at that revision, run in the scheduled meta scan of (b) so a member's later manifest change fails a stale row without waiting for an iris PR, shown by a synthetic CFDrs row regenerated at `e522d8dd83f0`, which passes (a) and fails (c) (derived: no generator exists to run). Wrong fix tried: checking only that the revision resolves (`git cat-file -e e522d8dd83f0`) accepts that row. Fails at the basis: no generator exists.
- Non-goals: the "Iris items imported" prose column.
- Next: the lead files the atlas meta item that owns the generator and links here.
- Class: `[verification]` `[patch]`. basis: a99f4037015e3f403e36e9e4643fa47f1dd11db0.

<a id="IRIS-026"></a>
## IRIS-026 — Scope the lookup-table record's timing statements to their evidence
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: each timing statement in `docs/verification/lookup-table-sample.md` holds for the run, map and sampler it names, so a reader recomputing it from the tables reaches the same direction.
- Scope: `docs/verification/lookup-table-sample.md`. IRIS-024 rewrites the same observations; the later of the two rebases and drops a sentence the other replaced.
- Gap (lines at the basis): :212-213 says that for the three interpolated maps `direct_partial_sums` lies neither consistently below nor above `direct`; the second table has it above in 3 of 3 runs for `Viridis`, 1 of 3 for `Turbo` and 2 of 3 for `NamedColorMap::Viridis`. :90-92 states the table speedup for the interpolated maps in the present tense, while :148-155 says those figures describe the earlier sampler. :186-188 cites `table_4096` medians (0.79 to 1.14) whose cells the second table omits. :40-47 (Load and Method) describe the first record only.
- Oracle: on `git show <rev>:docs/verification/lookup-table-sample.md`, `J` = `tr '\n' ' ' | tr -s ' '` and `count(P)` = `grep -o -E P | wc -l`. (a) `J | count('neither consistently below nor above')` is 0, and `awk '/^## Which explanation/,0' | J | count('all three runs|3 of 3')` is at least 1. (b) `awk 'BEGIN{RS=""} /order of magnitude/ && /palette maps/' | J | count('earlier sampler|fa88cef|per-channel search')` is at least 1. (c) `J | count("table_4096. medians")` is 0, or, over `awk '/^## Second record/,/^## Which explanation/'`, `grep -c '| table_4096 |'` is 5 and `awk -F'|' '/\| table_4096 \|/{for(i=4;i<=6;i++){v=$i+0;if(min==""||v<min)min=v;if(v>max)max=v}}END{print min,max}'` over those rows prints `0.79 1.14`. (d) `awk '/^- Load/,/^- Dependency/' | J | count('first record')` is 2. Fails at the basis, run: (a) 1 and 0, (b) 0, (c) 1 with 0 rows, (d) 0.
- Wrong fixes tried on scratch copies, each failing its clause, with the counts printed: deleting the :212-213 sentence, or rewording it to "mostly above" (a: 0 and 0); the qualifier added to the "Not measured" paragraph instead, or the :90-92 sentence deleted (b: 0); the figures rounded to 0.8 to 1.1 (c: 1 with 0 rows), or one `table_4096` row added (c: 1 with 1 row, which prints `0.79 1.14`); `first record` in one bullet only (d: 1), or only in the section title (d: 0). One honest edit of the five sentences passes all four (a: 0 and 1, b: 1, c: 0, d: 2). The second branch of (c) was run on scratch rows with invented numbers, for the command only: five rows with extremes 0.79 and 1.14 print `0.79 1.14`, and one cell changed to 1.30 prints `0.79 1.3`. The counts are necessary, not sufficient: the per-map counts 3, 1 and 2 are the reading check.
- Next: edit the five sentences, computing the per-map counts from the second table.
- Class: `[verification]` `[patch]`. basis: 93cb73759690ac808371dc37a0057052bc93d958.

<a id="IRIS-027"></a>
## IRIS-027 — Make the record's and the book's codegen wording exact
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: each codegen statement in `docs/verification/lookup-table-sample.md` and `docs/book/colormaps.md` states the count, the scope and the cause that the assembly of the record's own build shows.
- Scope: `docs/verification/lookup-table-sample.md`, `docs/book/colormaps.md`. IRIS-024 edits the same files; the later of the two rebases.
- Gap (lines at the basis): record :107 says every instruction count is taken over every mnemonic of its function, while :117-119 gives eight `addss` per loop trip; `red_sum<direct_red<Grayscale>>` holds nine (eight in the unrolled loop, one in the remainder loop). :110-112 says the two maps "share one compiled sweep"; `bench_map<BlueRed>` calls four `Grayscale` sweep symbols (direct and `table_256`, each with and without partial sums). :158-161 argues that the `src` change spares `sequential.rs` and `lookup_table.rs` but not `BlueRed`'s module: `diverging.rs:3` imports `interpolation::linear_rgb`, `BlueRed::sample` (`diverging.rs:17-20`) does not call it, only `CoolWarm` does (:39, :41), and the body of `linear_rgb` is unchanged. `colormaps.md:116-123` attributes the closed-form slowdown to the assembly but omits the dependent chain of adds that the record's explanation section finds to be the direct sweep's cost.
- Oracle: `J` and `count` as in IRIS-026. On the record: (a) `J | count('eight scalar .addss. instructions per loop trip')` is 1 and `J | count('(nine|9) .addss.')` is at least 1; (b) `J | count('share one compiled sweep')` is 0 and `J | count('share (each|every) compiled sweep|share the same compiled sweeps')` is at least 1; (c) `J | count('diverging\.rs.{0,200}(CoolWarm|linear_rgb)')` is at least 1. On the book, from `^For .Grayscale. and .BlueRed. the same sweep` to `^Indexing rounds`: (d) `J | count('dependent (chain|adds)')` and `J | count('independent accumulators|partial sums')` are each at least 1. Fails at the basis, run: (a) 1 and 0, (b) 1 and 0, (c) 0, (d) 0 and 0.
- Wrong fixes tried on scratch copies, each failing its clause: "nine" or no "per loop trip" in the trip count (a: 0); "share a compiled sweep", or the sentence deleted (b: 0 and 0); `diverging.rs` added to the "neither ... refers to" list, which is false, or "`diverging.rs` is unchanged" (c: 0); "dependent chains" named without the accumulators, or "not a dependent chain" (d: 1 and 0). One honest edit of the four sites passes all (a: 1 and 1, b: 0 and 1, c: 1, d: 1 and 1). The counts are necessary, not sufficient: the nine `addss`, the four symbols and the unchanged `linear_rgb` body are the reading check.
- Next: edit the four sites; re-read `red_sum<direct_red<Grayscale>>` in the assembly of the record's build command.
- Class: `[verification]` `[patch]`. basis: 93cb73759690ac808371dc37a0057052bc93d958.

<a id="IRIS-028"></a>
## IRIS-028 — Make the partial-sum agreement guard detect a dropped block on every map
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: the start-up check of `benches/lookup_table_sample.rs` fails when `red_sum_partial` omits a block of terms on any of the five maps, with a tolerance derived and not tuned.
- Scope: `benches/lookup_table_sample.rs` (`reduction_order_bound` :98-112, `assert_reductions_agree` :114-122, call sites :147-156).
- Gap: the bound for 1,024 terms is 0.12489. `Grayscale` and `BlueRed` reduce the input value itself (red is the value), so skipping the first block of eight changes the partial sum by 28/1023 = 0.0274, inside the bound. float32 emulation (each operation rounded to binary32 in Python, not the bench) gives |sequential - partial| of 1.83e-4 unmutated and 2.75e-2 with the block skipped; both pass the check. The oracle below is therefore limited to those two maps. Not run: the bench (no cargo in the filing sweep).
- Oracle: on a scratch copy of the revision, delete the `bench_map` calls for `Viridis`, `Turbo` and `NamedColorMap::Viridis` (:181-188) and change `for block in blocks` (:87) to `for block in blocks.iter().skip(1)`; `cargo test --locked --bench lookup_table_sample` exits nonzero from an assertion message naming `Grayscale`, and exits 0 on the same copy without the second edit. Derived at the basis, not run: the copy exits 0 with the second edit, because every assertion on the two maps passes. For `direct` the removed sum is 2.75e-2 (emulated). For `table_256` the first block's inputs, at most 7/1023, select entries 0 to 2 of the 256 (7 x 255 / 1023 = 1.745), each at most 2/255, so the removed sum is at most 8 x 2/255 = 0.0627 (derived from the entry law in `colormaps.md:101-107`, not emulated); the unmutated difference is at most (gamma_1023 + gamma_135) x 512 = 0.0353 under the model of `reduction_order_bound` (1,023 sequential additions, 128 lane and 7 combining additions, sum about 512), so the mutated difference is at most 0.0627 + 0.0353 = 0.098, below 0.12489.
- Wrong fixes (emulated, not run): the bound lowered to 0.02 rejects the mutant (2.75e-2) and accepts the unmutated difference (1.83e-4), but no analysis gives 0.02, so it is a tuned tolerance and does not satisfy the item; a check of `partial.is_finite()` accepts the mutant (partial sum 511.97).
- Next: add a unit-weight comparison: reducing the constant 1.0 over the same inputs sums integers up to 1,024 (below 2^24), which binary32 adds exactly in any order, so the two reductions must be equal with no tolerance (emulated: 1024 and 1024 unmutated, 1024 and 1016 with the block skipped).
- Class: `[verification]` `[patch]`. basis: 93cb73759690ac808371dc37a0057052bc93d958.

<a id="IRIS-011"></a>
## IRIS-011 — Replace `Normalized::from_u8` with a `From` impl
- Status: todo; priority: tightening; milestone: M-contract-verification; needs: none in iris (cross-repo: ritk).
- Outcome: the byte-to-unit-interval conversion uses the std conversion lattice and no public identifier carries a scalar-type suffix.
- Scope: `src/color/normalized.rs` (`from_u8` at :68, doctest :64-65), `docs/book/colormaps.md:35,52`, `tests/color_laws.rs:24,28,99`.
- Oracle: `impl From<u8> for Normalized` exists, `from_u8` is gone with no alias, every in-repo site is converted, and `byte_coordinates_cover_the_uniform_unit_grid_exactly` passes bit for bit (`n = value / 255` unchanged; no `TryFrom`).
- Co-evolution: ritk `99be8f8c2ba9` calls `Normalized::from_u8` at 8 sites (7 in `ritk-snap`, 1 in `ritk-vtk` at `domain/mapper.rs:186`) and cites it in `docs/adr/0011-iris-visualization-provider.md:33`; `CFDrs`, metis and kwavers call none. No ritk board file names it. The removal breaks 0.1.x, which 0.2.0 admits; a ritk migration item lands after this one.
- Class: `[arch]` `[major]` (public item removal). basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

<a id="IRIS-004"></a>
## IRIS-004 — Kwavers color-law consolidation
- Status: todo; priority: tightening; milestone: M-contract-verification; needs: none.
- Outcome: kwavers volume-render transfer functions come from Iris, so each shared color law has one owner.
- Scope: kwavers `crates/kwavers-analysis/src/visualization/renderer/volume.rs` and its `ColorScheme` match; `NamedColorMap` already provides Grayscale, Plasma, Viridis, Inferno, Magma and Turbo.
- Non-goals: Kwavers GPU mechanics, domain interpretation, plot-series extraction.
- Oracle: `kwavers-analysis` builds its transfer-function tables from Iris `LookupTable`, and `git grep -n "fn [a-z]*_colormap" -- crates/kwavers-analysis/src` matches nothing at kwavers' default-branch commit. Fails at the basis.
- Gap: the earlier `done` status did not hold. At kwavers `eb91da65678b`, `volume.rs:151-241` defines six local `*_colormap()` tables (match at :131-137), `visualization/` imports nothing from `iris`, and `git log -S inferno_colormap -- crates/kwavers-analysis/src` lists only the crate-extraction commit `a101ef2fdd`. Iris is used only under `plotting/`.
- Next: a kwavers member item; no kwavers board file names this work.
- Class: `[arch]` `[minor]`. basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

<a id="IRIS-002"></a>
## IRIS-002 — Remove CFDrs's local heatmap color law
- Status: todo; priority: tightening; milestone: M-contract-verification; needs: none.
- Outcome: CFDrs heatmap fills take their color from an Iris `ColorMap`, so no consumer carries a local color formula.
- Scope: CFDrs `crates/cfd-schematics/src/heatmap/{palette.rs,svg.rs,tests.rs}`; an additive Iris map if no `NamedColorMap` reproduces the law.
- Gap: at CFDrs `b76f00a72132`, `palette.rs:1-7` defines `cancer_cav_color` (linear #FFD700 to #CC0000), called at `svg.rs:158`; `analysis_field/color.rs:3` already uses `NamedColorMap`. Searching non-example, non-test sources for `* 255` and `as u8` finds only `palette.rs:4-5`.
- Oracle: `git grep -n cancer_cav_color -- crates` matches nothing at CFDrs' default-branch commit. Fails at the basis (7 matches).
- Class: `[arch]` `[minor]`. basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

<a id="IRIS-029"></a>
## IRIS-029 — Prefix the `uniform_palette` bench's expect message with `invariant:`
- Status: todo; priority: tightening; milestone: M-contract-verification; needs: none.
- Outcome: every `expect` in `benches/` states the invariant that makes its failure unreachable, as `benches/lookup_table_sample.rs:72` and `benches/uniform_palette.rs:13` do.
- Scope: `benches/uniform_palette.rs:31`. Filed for consistency with the sibling benches. One check of the conformance scan: `git grep -n -i -E 'expect\(|invariant' scripts/atlas-conformance.py` at atlas `6c1b720414659bba7913805e167f54da1ba43aa5` finds only a comment (line 432).
- Oracle: `git grep -n -E '\.expect\(' <rev> -- benches | grep -v -E '\.expect\("invariant:'` prints nothing, and `git grep -n -E '\.unwrap\(\)' <rev> -- benches` prints nothing. At the basis the first prints `benches/uniform_palette.rs:31` and the second prints nothing (run). Tried on scratch copies: `invariant: the reversed 12-bit index over 4096 lies in [0, 1)` passes both; `.unwrap()` passes the first and prints line 31 from the second; `invariant: failed to build the coordinate` passes both and is excluded only by the reading clause that the message states the invariant, not the failure.
- Next: replace the message with the invariant (`i` below 4096, so the reversed 12-bit index over 4096 lies in [0, 1)).
- Class: `[tightening]` `[patch]`. basis: 93cb73759690ac808371dc37a0057052bc93d958.

<a id="IRIS-003"></a>
## IRIS-003 — Crates.io release automation
- Status: blocked; priority: verification; milestone: M-1.0; needs: none.
- Outcome: publish `iris-viz` from GitHub Releases without a long-lived registry
  token in repository secrets.
- Non-goals: version changes, additional packages, or consumer dependency
  updates.
- Blocker: trusted-publishing-only is a registry setting only the owner can enable. Re-open trigger: the owner reports it enabled, or the API in the oracle shows it.
- Gap (crates.io API, read this session): 0.1.1 to 0.1.4 carry `trustpub_data` (github, `ryancinsight/iris`); 0.1.0 carries none; `trustpub_only` is `false`. Unverified: whether a publisher is registered now.
- Oracle: `GET https://crates.io/api/v1/crates/iris-viz` returns `trustpub_only: true`. Fails at the basis.
- Risk/class: `[patch]` release infrastructure.
- basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

<a id="IRIS-024"></a>
## IRIS-024 — Confirm the lookup-table timing under controlled conditions
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: the direction and order of magnitude in `docs/verification/lookup-table-sample.md` are confirmed or corrected by a controlled or load-invariant measurement.
- Scope: `benches/lookup_table_sample.rs`, `docs/verification/lookup-table-sample.md`, `docs/book/colormaps.md`.
- Non-goals: optimizing a map; changing the bench cases without recording the change.
- Gap: the records are two sets of three runs on a contended host (59% to 78% sampled once before the first set; 29% to 100% sampled during the second, set medians 36% to 75%), no core isolation or priority change; they support direction and order of magnitude only and carry no noise bound.
- Oracle: either (a) runs under core affinity with lowered contender priority, or a host bench lease, with load sampled during every run and a noise bound derived from a control independent of the judged runs, replace the record's observations; or (b) instruction counts for the same 15 cases are recorded. Fails at the basis: the record holds neither.
- Next: run (a) on a quiet host window with the bench's fifteen original cases unchanged, sampling load during each run.
- Class: `[verification]` `[patch]`. basis: 545d17c95270fc8745af8074bdaa91339bf4bcfe.

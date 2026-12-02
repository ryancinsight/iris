# Backlog

[Atlas v1 dependency backlog and release checklist](docs/atlas-v1-handoffs.md)


<a id="iris-stable-qualification"></a>
## IRIS-STABLE-QUALIFICATION — iris stable-release qualification [patch] — todo
- priority: verification; milestone: M-contract-verification; basis: `a902e959ed89`.
- Outcome: Qualify the field-view and color-map contracts used by renderers. Follow the [release scope](docs/adr/0003-release-scope-1-0.md) and [milestone exits](backlog/milestones.md). Planning targets for `iris-viz` are 0.1.5, then 0.2.0, then 1.0.0. Verification alone can advance the current version.
- Representative manifest `iris-viz 0.1.4`. Target 1.0.0.
- [ ] [patch] Replay the zero-cardinality ScalarFieldView regression and its nonempty controls. Check the output length and the rejection of inconsistent shapes.
- [ ] [patch] Verify the named map reference values, then measure direct evaluation against LookupTable at the resolutions in IRIS-015. Attach the reference colors and benchmark intervals.
- [ ] [major] Reconcile the consumer table with actual renderer calls and verify a clean iris-viz consumer. Close the documentation and registry gates under ADR 0003.
- [ ] [patch] **0.1.5.** Permute zero and nonzero extents in a field view. Check empty cardinality where any extent is zero, and check that a nonempty shape rejects a mismatched buffer. [Source and baseline](gap_audit.md#incremental-release-baseline).
- [ ] [minor] **0.2.0.** Pass the field through a real renderer. Compare palette endpoints and quantization transitions to the public color contract and verify the returned extent and buffer length.
- [ ] [major] **1.0.0-beta.1 → 1.0.0-rc.1 → 1.0.0.** Freeze the supported surface at beta. An external visualization caller reproduces the field-view and palette results with the supported feature set. Repeat the applicable exits on the exact RC before stable promotion. Attach exact-revision evidence for the local exits and this member’s [Atlas qualification criteria](https://github.com/ryancinsight/atlas/blob/17b0124a7548ad81e817284afc5cb115c1d1bc78/docs/parity/repositories.json).

<a id="IRIS-023"></a>
## IRIS-023 — Release iris-viz 0.1.5
- Status: blocked; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: `iris-viz` 0.1.5, the planned version of the closed M-correctness block, is published, with its tag and a `CHANGELOG.md` heading.
- Closing commit fadf56b5d6f921dd4d42aeb70756b9bd4a13e959: the five M-correctness exit commands passed in an export of it, run outside the Atlas overlay.
- Blocker: release authority. Re-open trigger: the user's explicit release authority. A version is authorized only while the derivation still gives 0.1.5 at the release commit's first parent.
- Gap (read this session): crates.io `max_version` is 0.1.4. `CHANGELOG.md` heading "Unreleased" sits below 0.1.3 and holds the 0.1.2 entry (`78c4781` is in `crate-iris-viz-v0.1.2`). Source commits since `crate-iris-viz-v0.1.4`: `087ee38`, `5c13d8d` and the `Cargo.toml` comment edit of `1cdc2a1`. The SemVer gate has not been run for them.
- Release coupling: the release commit that bumps `[package].version` also sets the registry example in `docs/book/stack_position.md:63` and `Cargo.toml:6` to it; `tools/check_registry_version.py` fails `verify` otherwise.
- Oracle: `GET https://crates.io/api/v1/crates/iris-viz` returns `max_version` 0.1.5 and `git tag -l crate-iris-viz-v0.1.5` lists the tag. Fails at the basis.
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

<a id="IRIS-011"></a>
## IRIS-011 — Replace `Normalized::from_u8` with a `From` impl
- Status: todo; priority: tightening; milestone: M-contract-verification; needs: none in iris (cross-repo: ritk).
- Outcome: the byte-to-unit-interval conversion uses the std conversion lattice and no public identifier carries a scalar-type suffix.
- Scope: `src/color/normalized.rs` (`from_u8` at :68, doctest :64-65), `docs/book/colormaps.md:35,52`, `tests/color_laws.rs:24,28,99`.
- Oracle: `impl From<u8> for Normalized` exists, `from_u8` is gone with no alias, every in-repo site is converted, and `byte_coordinates_cover_the_uniform_unit_grid_exactly` passes bit for bit (`n = value / 255` unchanged; no `TryFrom`).
- Co-evolution: ritk `99be8f8c2ba9` calls `Normalized::from_u8` at 8 sites (7 in `ritk-snap`, 1 in `ritk-vtk` at `domain/mapper.rs:186`) and cites it in `docs/adr/0011-iris-visualization-provider.md:33`; `CFDrs`, metis and kwavers call none. No ritk board file names it. The removal breaks 0.1.x, which 0.2.0 admits; a ritk migration item lands after this one.
- Class: `[arch]` `[major]` (public item removal). basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

<a id="IRIS-015"></a>
## IRIS-015 — Measure the lookup-table fast path
- Status: todo; priority: tightening; milestone: M-contract-verification; needs: none.
- Outcome: the premise behind `LookupTable` (a cached nearest-entry lookup beats direct map evaluation) is measured.
- Scope: criterion bench `lookup_table_sample` comparing `LookupTable::<M, N>::sample` with `M::sample` for `Grayscale`, `BlueRed`, `Viridis`, `Turbo` and `NamedColorMap` at two or three resolutions; a committed wall-clock budget.
- Non-goals: optimizing a map before a profile names its bound.
- Oracle: `cargo test --locked --bench lookup_table_sample` passes inside the test budget; the committed baseline records median and confidence interval per case with the machine class in the header.
- Gap: iris has no `benches/` directory; `README.md:28` claims allocation-free lookup tables with no timing behind it.
- Class: `[perf]` `[patch]`. basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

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

<a id="IRIS-020"></a>
## IRIS-020 — Re-point ladder and ADR 0003 ids that resolve to nothing
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: every `IRIS-nnn` in `backlog/milestones.md` and ADR 0003 names a board heading or a commit with its `Item:` trailer.
- Scope: `backlog/milestones.md:5`, `docs/adr/0003-release-scope-1-0.md:11-12`; moving an exit check needs an ADR 0003 revision note and a judge verdict.
- Gap: IRIS-006 is delivered and has no board heading; `git log --all --grep='^Item: IRIS-006'` lists none (IRIS-010, 014 and 016 have 2, 1 and 5).
- Oracle: for each id in those files, a heading `<a id="IRIS-nnn">` exists at the default-branch commit or `git log --all --grep="^Item: IRIS-nnn"` is nonempty. Fails for IRIS-006.
- Class: `[docs]` `[patch]`. basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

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

<a id="IRIS-007"></a>
## IRIS-007 — Prove `NamedColorMap::ALL` covers every variant
- Status: todo; priority: verification; milestone: M-contract-verification; needs: none.
- Outcome: adding a `NamedColorMap` variant without adding it to `ALL` fails to
  compile or fails a test, so the exhaustive-grid law test cannot silently skip
  a map.
- Scope: `src/color/map/named.rs` (the `named_color_maps!` macro and `all_contains_each_variant_once`).
- Non-goals: changing the stable display order of `ALL` or the
  `#[non_exhaustive]` attribute.
- Gap (read, not run): `ALL` is `[Self; 14]` built from `display_order` (:39-41); the test sizes `seen` by `ALL.len()` and iterates only `ALL` (:116-130), so a variant missing from `ALL` is never seen.
- Oracle: append a variant after `BlueRed` (discriminant 14) and leave `display_order` unchanged; `cargo nextest run --locked --all-features` fails. It passes today.
- Class: `[verification]` `[patch]`. basis: 6ac18225deb0af1631fa1a5f76cc360b5a6c6b6b.

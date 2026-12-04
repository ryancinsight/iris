# iris Atlas v1 release handoffs

Atlas audited [`972854f1`](https://github.com/ryancinsight/iris/commit/972854f110ff2e2260f4f7d7bf465a851327a652) on 2026-12-02. Default [`e05f3cc9`](https://github.com/ryancinsight/iris/commit/e05f3cc983df2d605706008027ba28211e4e019b) is a separate candidate (Merge pull request #112 from ryancinsight/docs/iris-022-close-m-correctness). Compare its manifest changes before moving Atlas. Start with **0.2.x after the audited 0.1.4 pin** and choose exact package candidate numbers through the local release plan.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **Independent entry**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F16**. Check zero-size and strided fields, then real frame/readback with Metis, RITK orientation and Electra board/PSD coordinate probes.

## Release checklist

Next local patch target: `iris-viz 0.1.5`.

- [x] [patch] Verify bitwise palette equivalence at knot neighbors and across the unit interval, measure full-color writes, and record control-data size. [Verification](../gap_audit.md#uniform-rgb-palette-sampling).

- [ ] Select the next local patch or an existing artifact for evidence-only work. Record the source, resolved crate graph and acceptance target for field views, color mapping, physical cursor and units.
- [ ] Close the required incoming gates for the selected crate and run the normal product path. Record native target/device, independent oracle and clean consumer evidence where required.
- [ ] Close the named outgoing handoffs. Record the reviewed artifact or Git revision, consumer lock, enabled feature and acceptance output. Repeat when a dependency or support claim changes.
- [ ] Close the next local minor gate with the compatible provider adoption and publish rehearsal where applicable. Record an individual row for each additional patch sprint and use the local release ledger for the package version.
- [ ] At beta freeze the supported crate, file, binding or application contracts. At RC rerun required consumer and platform paths against the exact release artifacts. Promote the stable line when its local and Atlas handoff exits pass.

## Atlas sprint checkpoints

Use these integration sprint numbers when recording cross-repo evidence. Add the actual local package version, exact revision and target in the same record. The member’s release ladder determines which local patch or minor carries each change.

| Atlas sprint | Deliverable or consumer proof |
| --- | --- |
| [v0.1.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v01x--establish-the-scope-exact-baseline-and-owners) | Check Atlas pin vs local release branch and record any source or manifest drift. |
| [v0.5.6](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v05x--release-the-contracts-currently-holding-downstream-products) | Qualify Iris coordinates, field stride/order and unit readback in Metis, RITK and Electra (F16). |
| [v0.7.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v07x--qualify-cross-product-interoperability-and-distribution) | Dry-run the exact publishable package closure or rebuild the declared Git source from an external checkout. |
| [v0.9.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Compare the supported public API and file compatibility against the local release baseline. |
| [v0.9.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Install the declared artifacts independently and retain consumer feature, version and source evidence. |

## Crates at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`iris-viz`](https://github.com/ryancinsight/iris/blob/972854f110ff2e2260f4f7d7bf465a851327a652/Cargo.toml) | 0.1.4 | publish permitted by manifest | — |

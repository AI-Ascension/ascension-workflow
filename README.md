<!-- showcase:banner:start -->
<p align="center">
  <img src="docs/images/banner.png" alt="ascension-workflow by AI Ascension" width="100%">
</p>
<!-- showcase:banner:end -->

<!-- showcase:nav:start -->
**AI Ascension** · [All repositories](https://github.com/AI-Ascension) · [Docs](docs/) · [Contributing](https://github.com/AI-Ascension/.github/blob/main/CONTRIBUTING.md) · [Security](https://github.com/AI-Ascension/.github/blob/main/SECURITY.md)
<!-- showcase:nav:end -->

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/AI-Ascension/.github/main/profile/assets/banner-dark.svg">
  <img alt="AI-Ascension — Inspect how AI requests to a game get fenced, one Rust contract at a time. Bounded runtime host trace confirmed. Deterministic tests: confirmed." src="https://raw.githubusercontent.com/AI-Ascension/.github/main/profile/assets/banner-light.svg" width="100%">
</picture>

# Ascension Workflow

## About

This repository is the Phase 1 delivery surface for the STS2 workflow package.
It owns first-party workflow definitions, capability manifests, pinned contract
artifacts, conformance inputs and process evidence.

The authoritative compiler, runtime, management server, protected effect boundary
and durable store are in `AI-Ascension/sts2-harness`. The gateway
(`AI-Ascension/sts2-gateway`) remains the game-instance authority.

## Findings

The catalog in `workflows/sts2/` has 13 definitions: 11 strict and 2 dynamic.
They cover the campaign, setup, combat, map, reward, shop, event, rest, selection,
recovery and terminal stages.

The synthetic Rust conformance driver invokes the built `sts2-workflow` binary
over authenticated loopback. It validates every definition, checks
required-capability rejection, and runs one durable workflow through status,
events, pause, resume, step, a service restart, offline replay and a redacted
export.

The catalog, conformance driver and evidence ledgers are in place. The conformance
run uses synthetic fixtures against a locally built harness binary. The live
executor, provider, native game, release and deployment gates remain unverified,
and nothing here is live.

## Method

The Rust process driver starts the built `sts2-workflow` binary on a loopback
address, with a synthetic token and a synthetic capability manifest. It validates
the definitions, checks required-capability rejection, and exercises a durable
run/status/events path. The [conformance instructions](conformance/README.md)
describe its inputs and scope.

The CI workflow in `.github/workflows/ci.yml` runs on pull requests and on pushes
to `main`. It runs the checks below, builds the pinned harness candidate, and runs
the driver against it. It also builds a second pinned harness commit, listed in
`integration/served-live-source-lock.json`, and runs `served-live-conformance-driver`
to compare its served production contracts with `conformance/serve-workflow-v1/`.

Run these commands from the repository root. The shell checks need `bash`, `jq`,
`sha256sum` and `awk`. The Rust tests need the pinned 1.97.1 toolchain, which CI
installs with `rustup toolchain install 1.97.1 --profile minimal --no-self-update`.

```text
bash tools/verify-ci-inputs.sh
bash tools/verify-ci-inputs.test.sh
bash tools/verify-evidence.sh
bash tools/verify-evidence.test.sh
cargo +1.97.1 test --locked --manifest-path tools/conformance-driver/Cargo.toml
cargo +1.97.1 test --locked --manifest-path tools/recorded-run-driver/Cargo.toml
```

## Data and Sources

- [catalog documentation](docs/catalog/README.md)
- [conformance instructions](conformance/README.md)
- [recorded-run integration suite](conformance/recorded-run.md) and
  [compatibility matrix](integration/recorded-run-matrix.md) (formal admission pending)
- [workflow-v1 contract artifact](contract-artifact/workflow-v1/manifest.json)
- [Studio acceptance matrix](docs/evidence/studio-acceptance-matrix-20260913.json) and
  [current source lock](integration/source-lock-20260913.json)
- [execution report](docs/evidence/EXECUTION_REPORT.md)
- [resume instructions](docs/operations/RESUME.md)

The current harness candidate is locally integrated and tested. Its exact commit
and base are recorded in [the candidate lock](integration/candidate-lock.json). It
is draft pull request #52 in `AI-Ascension/sts2-harness`, not merged to that
repository's `main` branch.

The gateway authority work and the MCP server mapping are separate tested
candidates, recorded in the same lock. They are draft pull request #36 in
`AI-Ascension/sts2-gateway` and draft pull request #37 in
`AI-Ascension/sts2-mcp-server`. Neither is merged to its `main` branch.

All fixtures are synthetic and carry provenance. They contain no credentials,
private prompts, raw provider output, proprietary game data or saves.

## Reproduce

Build the harness candidate from a checkout of `AI-Ascension/sts2-harness` at
commit `6e0272511997165ebba337a15d22f73acd36a4c4`, the commit recorded in
[the candidate lock](integration/candidate-lock.json). In that checkout, run:

```text
cargo +1.97.1 build --locked --bin sts2-workflow
```

Then run the conformance driver from this repository, with the path to that binary:

```text
cargo +1.97.1 run --locked --manifest-path tools/conformance-driver/Cargo.toml \
  --bin ascension-conformance-driver -- \
  --binary /path/to/sts2-harness/target/debug/sts2-workflow \
  --catalog workflows/sts2 \
  --capabilities catalog/capabilities/synthetic-full.json \
  --missing-capabilities catalog/capabilities/synthetic-missing-map.json \
  --negative workflows/sts2/map.strict.json
```

A passing run ends with `conformance: PASS`. The [conformance instructions](conformance/README.md)
describe the inputs and scope.

## Limits

- Native game compatibility, live provider use, merge, release, deployment and
  installation were not performed.
- The first native delegation preflight, `docs/evidence/native-preflight.json`,
  found that D1 could not spawn D2, so D3 was never attempted. The rerun in
  `docs/evidence/native-preflight-20260913.json` resolved that blocker (B-001) and
  records a hierarchy-compliant result. The rerun is not an independent review:
  the D3/G6 review (B-005) has not been performed.
- The archive under `prompts/phase1/` is retained as inert provenance.

## License

MIT licensed. This project does not distribute game files or grant rights to
them. AI-Ascension is an independent project. It is not affiliated with or
endorsed by Mega Crit or Valve.

<!-- showcase:credit:start -->
<!-- generated-by: github-showcase-skill v=1.0.0 std=ct-std-v1 -->
<p align="center"><sub>README styled with <a href="https://github.com/CompleteTech-Skills/github-showcase-skill">github-showcase-skill</a> by CompleteTech LLC · <a href="https://github.com/CompleteTech-Skills/github-showcase-skill#quick-start">Get the skill</a></sub></p>
<!-- showcase:credit:end -->

<!-- showcase:footer:start -->
<p align="center">
  <a href="https://www.complete.tech">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/CompleteTech-Skills/github-showcase-skill/main/assets/brand/logo-dark.png">
      <img src="https://raw.githubusercontent.com/CompleteTech-Skills/github-showcase-skill/main/assets/brand/logo.png" alt="CompleteTech LLC" width="200">
    </picture>
  </a>
  <br>
  Built by <a href="https://www.complete.tech">CompleteTech LLC</a> · Innovation at Every Integration
</p>
<!-- showcase:footer:end -->

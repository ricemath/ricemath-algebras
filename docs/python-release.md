# Python release of pyrmathalgebras

The workflow `.github/workflows/wheels.yml` builds the wheels of `pyrmathalgebras` and, on a
`py-v*` tag, publishes them to PyPI. Python releases in lockstep with the crate and the public
repository. The Python version follows the crate version: `version` in `python/pyproject.toml` is
the same as `version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the
crate, and its tag is `py-v0.1.1`. The gate fails when the two versions differ
(`tools/check_versions.py`). The Rust tag `v*` (for example `v0.1.1`) does not start this workflow.

## Before the first release: the trusted publisher

The publish job uses PyPI trusted publishing (OpenID Connect). It has no token and no secret.
The owner must register the trusted publisher on PyPI first, with these fields:

| Field             | Value                            |
|-------------------|----------------------------------|
| PyPI project      | `pyrmathalgebras`                   |
| Owner             | `ricemath`                       |
| Repository        | `ricemath-algebras-rust`         |
| Workflow name     | `wheels.yml`                     |
| Environment name  | `pypi`                           |

Make the GitHub environment `pypi` in the repository `ricemath/ricemath-algebras-rust` too.
Without the trusted publisher, the publish job fails.

## How to cut a release

1. Set `version` in `python/pyproject.toml` to the new version `X.Y.Z`. Merge the change.
2. Push the tag `py-vX.Y.Z` on that commit: `git tag py-vX.Y.Z` and `git push origin py-vX.Y.Z`.
3. The job `wheels` builds and tests a wheel for each platform.
4. The job `publish` starts only on a `py-v*` tag, after `wheels`. It downloads all `wheels-*`
   artifacts into `dist`, stops with an error if the `python/pyproject.toml` version is not the
   tag without `py-v`, and then uploads `dist` to PyPI.

A run started by hand (`workflow_dispatch`) builds the wheels only. It publishes nothing.

The factory cannot run the workflow. The gate (`tools/gate.sh`) runs
`tools/check_wheels_workflow.py`, which checks the trigger, the job order, the `id-token`
permission, the version check and the commit pins of `wheels.yml`.
It also fails when a workflow file names a macOS runner that GitHub retired.

<h1 align="center">Gap - Release Diff Viewer on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Gap - package version diff, release comparison, dependency changes, changelog audit</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Gap on Windows, reference page banner" width="100%"></p>

<h2 align="center">Download and Install</h2>

<p align="center">
  <a href="https://antonaraujo28.github.io/gap/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Gap

Gap is a Windows desktop tool from GapDev that compares two releases of a software package and reports exactly which dependencies changed, which were added or removed, and why. It is built for developers auditing version bumps before upgrading.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| Network | Not required for local diffs | Required for registry lookups |
| Storage | 200 MB free | 1 GB free for cached manifests |
| Package formats | npm, PyPI, NuGet lockfiles | Same, plus Cargo and Maven manifests |

## Recipes

### Recipe 1: Diff two npm package versions

Compare a package you depend on before bumping it.

1. Open Gap and click **File > New Comparison**.
2. In the **Left** pane, paste `react@17.0.2` and set the source to npm registry.
3. In the **Right** pane, paste `react@18.2.0` and set the same source.
4. Click **Run Diff** and review the **Dependencies** tab for added, removed, and version-bumped entries.

**Gotcha:** Peer dependency ranges are shown as text ranges, not resolved versions, so a `^` bump may look unchanged when the installed resolution differs.

### Recipe 2: Load two local lockfiles

Audit a bump between two branches without hitting the network.

1. Click **File > Open Lockfiles**.
2. Choose `package-lock.json` from your release branch as the left file.
3. Choose the same file from your main branch as the right file.
4. Click **Compare** and filter the tree with the **Changed only** checkbox.
​
**Gotcha:** Lockfile format must match (both lockfileVersion 2 or both 3), or Gap refuses to pair them and shows a format warning.

### Recipe 3: Export a dependency change report

Share the diff with a reviewer who does not have Gap installed.

1. Run any comparison to completion.
2. Click **Report > Export** in the results toolbar.
3. Pick **Markdown** or **CSV** and choose an output folder.
4. Confirm the scope checkboxes for added, removed, and bumped packages.

**Gotcha:** CSV export flattens nested dependency trees, so deeply nested transitive packages lose their parent path in that format only.

### Recipe 4: Explain why a dependency changed

Trace a bump back to the release note or changelog entry that caused it.

1. In the results tree, select any bumped dependency row.
2. Open the **Why** panel on the right side.
3. Click a linked upstream release in the panel.
4. Read the matched changelog lines highlighted by Gap.

**Gotcha:** The Why panel relies on changelog text matching, so packages that publish only commit lists may return no explanation.

### Recipe 5: Compare Python wheels across versions

Check what a library bump pulls in on PyPI.

1. Click **File > New Comparison** and set source to PyPI.
2. Enter `django==4.1.13` on the left and `django==5.0.6` on the right.
3. Click **Run Diff**.
4. Expand the **Extras** section to see optional dependency groups.

**Gotcha:** Environment markers such as `sys_platform` are listed as-is, so a marker-gated dependency may appear for platforms you do not target.

### Recipe 6: Pin a diff as a saved baseline

Reuse the same left version across many future comparisons.

1. Open any comparison and click **Baseline > Save Left Side**.
2. Name the baseline and confirm.
3. In future comparisons, pick the baseline from the **Left** source dropdown.
4. Run the diff against any new version on the right.

**Gotcha:** Saved baselines store the resolved manifest snapshot, so they do not refresh if the registry re-tags that version later.

## FAQ

### Does Gap need network access to compare two local lockfiles?

No. Local lockfile comparisons run entirely offline. Network access is only used when you pull manifests from npm, PyPI, NuGet, Cargo, or Maven sources.

### Which file formats can Gap read as a manifest?

Gap reads `package-lock.json`, `poetry.lock`, `requirements.txt`, `packages.lock.json`, `Cargo.lock`, and `pom.xml`. Unsupported formats are rejected at load time with a listed reason.

### Can I compare more than two versions at once?

No. Gap is built around a left and right pair. To compare three versions, run two diffs and use the saved baseline feature to reuse the middle version.

### What does the Why panel actually match against?

It matches changed dependency names and version strings against upstream changelog and release note text pulled from the package source, then highlights the lines that contain those tokens.

## Notes

Gap is a product of GapDev. npm, PyPI, NuGet, Cargo, Maven, React, and Django are trademarks of their respective owners. Package metadata and changelog text are fetched from the public registries and repositories named by each source.

<!-- m:ebc141c639 -->

# Licenses

| Material | License | Notes |
|---|---|---|
| Runtime code | [MPL-2.0](MPL-2.0.txt) | OSI-approved. Distributed modifications of covered files must remain under MPL. A game using Everframe is **not** required to publish its code. |
| Documentation | CC BY 4.0 | Official text: <https://creativecommons.org/licenses/by/4.0/legalcode>. Still to be added to this folder. |
| Original examples and assets | CC0-1.0 or CC BY 4.0 | State the specific license per asset. Text still to be added. |
| Brand and logo | Separate trademark policy | Pending; depends on name validation. |

## Rules

- Every source file carries an SPDX header: `// SPDX-License-Identifier: MPL-2.0`.
- Adopting [REUSE](https://reuse.software/) is recommended to verify licenses automatically.
- Before publishing, review the licenses of **all** dependencies (e.g. with `cargo-deny`) and the rights to every asset.
- No assets without documented provenance and license.

## To do

- [ ] Add CC BY 4.0 and CC0 texts to this folder.
- [ ] Configure `cargo-deny` with an allowed-license list.
- [ ] Legally validate the name and define the trademark policy.
- [ ] Decide DCO vs. CLA (recommendation: DCO, see [CONTRIBUTING](../CONTRIBUTING.md)).

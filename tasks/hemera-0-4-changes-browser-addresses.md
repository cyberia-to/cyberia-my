---
tags: cyberia, task, finding
alias: hemera 0.4 changes browser addresses
kind: task
status: open
found: 2026-12-31, in four-georegions (cyberia-my#48)
serves: cyberia.my
lane: irreversible
---

# with hemera 0.4 a browser's neuron gets another address

## what is wrong

The default branches of hemera and mudra moved to hemera 0.4 on 2026-12-23. This repository takes both by path, so a build from origin now derives another address from the same seed. `tests/domain_compat.rs`, `existing_browser_envelope_retains_identity_signature_and_storage_names`, guards exactly that and is red on `main` (d13b3a0b) without any change:

    left: "cyber1zcjjyn73ufh6m345v7eqt35s8k29r3gn07rped"
    right: "cyber1uj73l0ym4akga7mdc5qn7c4ytr8l2vlwxwkwed"

A visitor who holds `cyberia_seed` in the browser would come back under a new address after the next deploy. Whether signals stored under the old address still verify was not tested: the test stops at the address.

It also holds pull requests. After the red test the combine builds the site on the phase-1 stand, whose hemera is 0.4.0 and whose mudra still asks `cyber-hemera = "^0.3"`; that does not compile, no preview is made and the pull request is `blocked`. cyberia-my#48, a data refresh, stands on it.

## how anyone sees it

`cargo test --test domain_compat` with hemera (75550a72) and mudra (d0933449) at their default branches. With hemera 0.3.1 it is green, which is why a machine with older checkouts does not show it.

## what closes it

The owner chooses, since these are people's identities:

- the new addresses are accepted: the fixture `tests/fixtures/domain-v1.json` is made again for 0.4, and what happens to a stored seed and its old signals is written down; or
- the old addresses are kept: cyberia.my derives existing seeds with hemera 0.3.

The fixture must not be made again only to turn the test green. The pins of the phase-1 stand are the open third step of soft3 `tasks/t1-hemera-0.4-tier.md`.

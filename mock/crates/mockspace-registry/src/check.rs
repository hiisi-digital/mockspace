//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

//! What a registry is held to, as one call.
//!
//! Each check is a function of its own in this crate, and which of them run and in what order is
//! decided here and nowhere else, so two tools that keep a
//! registry agree on what a passing one is by calling this and not by listing the checks alike.
//! Printing a finding and counting it against a run are the caller's: every finding blocks every run.

use crate::{Closed, Kinds, Refusal, Registry, RegistryEnv, RegistryFinding, TextView};

/// What [`check`] found, in the order it is reported.
pub struct Check {
    /// What the rows and the declarations are held to. Each blocks every run.
    pub findings:   Vec<RegistryFinding>,
    /// Keys of the config that nothing reads, so the declaration they sit in does less than it
    /// says. Advisory unless the caller's project says otherwise: an inert key does not stop the
    /// registry from being correct.
    pub inert_keys: Vec<RegistryFinding>,
}

impl Check {
    /// Every finding that is not advisory.
    pub fn blocking(&self) -> impl Iterator<Item = &RegistryFinding> {
        self.findings.iter()
    }
}

/// Holds `registry` to everything a registry is held to: the refusals of its declarations, of
/// its sources and rows and of the rules over the whole set, and, over `view`, its text, the
/// citations and the references to rows.
///
/// `cycles` is what resolving the rows reported, which only the caller that resolved them has.
/// `config_text` is the text of the project's config, for the keys nothing reads; a caller that
/// could not read the file passes none and says so itself.
pub fn check(
    env: &dyn RegistryEnv,
    registry: &Registry<Closed>,
    view: &TextView,
    cycles: &[RegistryFinding],
    config_text: Option<&str>,
) -> Check {
    let (kinds, refused) = Kinds::from_layers(&env.declarations());
    let mut findings = cycles.to_vec();
    findings.extend(crate::validate_provenance(
        env.repo_root(),
        env.roots(),
        env.frozen_roots(),
        view,
        &kinds,
    ));
    // The declarations, then the data. A kind a check of its declaration refuses is not in the
    // table, so its rows are refused as of no declared kind and nothing else is suppressed.
    let (inert, refused): (Vec<Refusal>, Vec<Refusal>) = refused
        .into_iter()
        .partition(|r| matches!(r, Refusal::UnknownKey { .. }));
    findings.extend(refused.iter().map(finding_of));
    findings.extend(
        kinds
            .root_collisions(env.roots().keys().map(String::as_str))
            .iter()
            .map(finding_of),
    );
    findings.extend(crate::validate(registry));
    let resolver = crate::Resolver::for_env(registry, env);
    findings.extend(resolver.refusals().iter().map(finding_of));
    findings.extend(crate::rowref::row_reference_shapes(view, &kinds));
    // The rows as they were gathered, never `view`, which a generation run hands over with the
    // placeholders of its fields already written: a reference read there would be read after the
    // renderer put something, or nothing, in its place.
    let gathered = TextView::of(registry);
    findings.extend(
        crate::References::new(&resolver, &gathered, env.roots())
            .in_rows(&kinds, &crate::unresolved::from_disk),
    );

    let mut inert_keys: Vec<RegistryFinding> = inert.iter().map(finding_of).collect();
    inert_keys.extend(
        config_text
            .map(crate::config_unknown_keys)
            .unwrap_or_default(),
    );
    Check {
        findings,
        inert_keys,
    }
}

/// A refusal of the declarations or the registry, as the finding of its kind. It gates every run.
pub(crate) fn finding_of(r: &Refusal) -> RegistryFinding {
    RegistryFinding {
        kind:    r.kind(),
        message: r.detail(),
        source:  r.place().map(|p| std::path::PathBuf::from(p.file())),
        line:    r.place().map(|p| p.line()),
    }
}

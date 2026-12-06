//--------------------------------------------------------------------------------------------------
// Copyright (c) 2026                   orgrinrt                 ort@hiisi.digital
// SPDX-License-Identifier: MPL-2.0     https://mozilla.org/MPL/2.0        contact@hiisi.digital
//--------------------------------------------------------------------------------------------------

use super::resolved::{Found, table_cells};
use super::*;
use crate::resolver::{Resolver, Target};

/// What an expression is resolved against: the resolver, which answers what a reference to a row
/// names, the rows as text, whose values a page shows, and where the project and its documents
/// stand.
pub(crate) struct Ctx<'a> {
    pub(crate) resolver: &'a Resolver<'a>,
    pub(crate) view:     &'a TextView,
    roots:               &'a BTreeMap<String, String>,
    folded:              BTreeSet<String>,
    repo_root:           &'a Path,
    docs_dir:            &'a Path,
    cfg:                 &'a dyn RegistryEnv,
}

impl<'a> Ctx<'a> {
    pub(crate) fn new(
        resolver: &'a Resolver<'a>,
        view: &'a TextView,
        roots: &'a BTreeMap<String, String>,
        repo_root: &'a Path,
        docs_dir: &'a Path,
        cfg: &'a dyn RegistryEnv,
    ) -> Self {
        Ctx {
            resolver,
            view,
            roots,
            folded: crate::unresolved::folded_roots(roots),
            repo_root,
            docs_dir,
            cfg,
        }
    }

    /// The id a placeholder's expression names, when it is a reference to a row.
    fn row_path(&self, expr: &str) -> Option<String> {
        crate::unresolved::row_path(expr, &self.folded)
    }
}

/// Resolve every `{{ ... }}` reference in a rendered document, against `pages`.
///
/// One pass over one syntax: row references, field references, whole-table embeds, and file
/// citations are all placeholder expressions distinguished by their shape. The placeholders are
/// those [`crate::placeholders`] reads, the one reader the gates read through too, and a reference
/// to a row is presented as the resolver answers it.
///
/// An expression that resolves to nothing is left exactly as written, braces
/// and all, so the validator reports it and the reader sees an obvious
/// unresolved reference rather than a plausible-looking wrong one.
pub fn resolve_all(
    text: &str,
    pages: &Pages<'_>,
    roots: &BTreeMap<String, String>,
    repo_root: &Path,
    docs_dir: &Path,
    cfg: &dyn RegistryEnv,
) -> String {
    let _scope = crate::refpath::cache_scope();
    // One pass. Data is resolved bottom-up before any document renders, so a
    // reference inside a row's field is already inlined by the time a table
    // carrying it expands, and re-running over the output would only find
    // references a document wrote about itself.
    let ctx = Ctx::new(
        pages.resolver(),
        pages.view(),
        roots,
        repo_root,
        docs_dir,
        cfg,
    );
    resolve_once(text, &ctx)
}

/// `text` with each placeholder read rewritten at its own bytes, each line that dropped one tidied.
fn resolve_once(text: &str, ctx: &Ctx<'_>) -> String {
    let found = crate::placeholders(text);
    let mut next = found.iter().peekable();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let start = at;
        at += line.len();
        let body = line.strip_suffix('\n').unwrap_or(line);
        let end = start + body.strip_suffix('\r').unwrap_or(body).len();
        if i > 0 {
            out.push('\n');
        }
        let (mut rewritten, mut from, mut dropped) = (String::new(), start, false);
        while let Some(p) = next.next_if(|p| p.span.end <= end) {
            rewritten.push_str(&text[from .. p.span.start]);
            match resolve_expr(p.expr, ctx) {
                Some(rep) => {
                    dropped |= rep.is_empty();
                    rewritten.push_str(&rep);
                },
                None => rewritten.push_str(p.whole(text)),
            }
            from = p.span.end;
        }
        rewritten.push_str(&text[from .. end]);
        if dropped {
            rewritten = tidy_after_drop(&rewritten);
        }
        out.push_str(&rewritten);
    }
    if text.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// Clean up what dropping a reference left behind.
///
/// A citation is usually the whole of a parenthetical, or the tail of one. When
/// it renders as nothing, the punctuation that framed it is still there, and a
/// document reading "the split becomes structural ()." is worse than one that
/// never carried the citation. Only lines that actually dropped something are
/// touched, so ordinary prose containing empty parentheses is left alone.
fn tidy_after_drop(line: &str) -> String {
    let mut s = line.to_string();
    // Collapse first, so a parenthetical left holding only the whitespace
    // between several dropped citations reads as empty.
    while s.contains("  ") {
        s = s.replace("  ", " ");
    }
    s = regex_lite_replace(&s, "( )", "()");
    // A parenthetical emptied entirely, including one holding only separators
    // left by several dropped citations.
    s = regex_lite_replace(&s, " ()", "");
    s = regex_lite_replace(&s, "()", "");
    // Separators orphaned by a drop inside a parenthetical that kept something.
    s = regex_lite_replace(&s, "(, ", "(");
    s = regex_lite_replace(&s, ", )", ")");
    s = regex_lite_replace(&s, " ,", ",");
    // A drop that was not inside parentheses leaves the space before the
    // sentence's own punctuation.
    for mark in [".", ";", ":"] {
        s = regex_lite_replace(&s, &format!(" {mark}"), mark);
    }
    while s.contains("  ") {
        s = s.replace("  ", " ");
    }
    s.trim_end().to_string()
}

/// Replace every occurrence, without a regex dependency.
fn regex_lite_replace(s: &str, from: &str, to: &str) -> String {
    let mut out = s.to_string();
    while out.contains(from) {
        out = out.replace(from, to);
    }
    out
}

/// Resolve `crates::<name>` to a link to that crate's generated document, which the project
/// answers: the registry holds no crates of its own.
fn resolve_crate_ref(name: &str, cfg: &dyn RegistryEnv, docs_dir: &Path) -> Option<String> {
    cfg.crate_link(name, docs_dir)
}

/// Split `<expr>.verb(arg).verb()` into the expression and its verbs.
///
/// Returns `None` when there is no chain, which is the common case, so the
/// ordinary path is untouched.
///
/// The scan respects parentheses, so a call in the base expression is not cut
/// at the first dot inside it: `pathof(crates::store).dir()` splits after the
/// call. And a chain only starts where a dot is followed by an identifier and
/// an opening parenthesis, so a field holding `seam.toml` is left alone. That
/// second rule is what keeps this from eating ordinary values.
pub(crate) fn split_methods(expr: &str) -> Option<(String, Vec<String>)> {
    let chars: Vec<char> = expr.chars().collect();
    let mut depth = 0usize;
    let mut split_at = None;
    for (i, c) in chars.iter().enumerate() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            '.' if depth == 0 && looks_like_call(&chars[i + 1 ..]) => {
                split_at = Some(i);
                break;
            },
            _ => {},
        }
    }
    let at = split_at?;
    let base = expr[.. chars[.. at].iter().map(|c| c.len_utf8()).sum::<usize>()]
        .trim()
        .to_string();
    if base.is_empty() {
        return None;
    }
    let rest: String = chars[at + 1 ..].iter().collect();
    let verbs = split_calls(&rest)?;
    if verbs.is_empty() {
        return None;
    }
    Some((base, verbs))
}

/// Whether what follows a dot is `identifier(`.
fn looks_like_call(rest: &[char]) -> bool {
    let mut i = 0;
    while i < rest.len() && (rest[i].is_ascii_alphanumeric() || rest[i] == '_') {
        i += 1;
    }
    i > 0 && rest.get(i) == Some(&'(')
}

/// Split `verb(arg).verb()` into its calls, respecting nesting in arguments.
fn split_calls(s: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' => {
                depth += 1;
                cur.push(c);
            },
            ')' => {
                depth = depth.saturating_sub(1);
                cur.push(c);
                if depth == 0 {
                    out.push(cur.trim().to_string());
                    cur.clear();
                }
            },
            '.' if depth == 0 => {},
            _ => cur.push(c),
        }
    }
    // Trailing text outside any call means the chain was malformed, and a
    // malformed chain is reported rather than half-applied.
    if !cur.trim().is_empty() {
        return None;
    }
    Some(out)
}

/// Narrow what an expression resolved to.
///
/// The methods are the query language, and every one of them is valid in a
/// template too: a filtered table renders as a markdown table exactly as the
/// unfiltered one does. That is the point of resolving to a value rather than
/// to a string. A query worked out at a prompt pastes into a document.
///
/// An unknown method is an error rather than a pass-through: a silently ignored
/// method reads as working, and the contract is that a reference which does not
/// resolve is reported.
fn apply_methods(value: Found, methods: &[String]) -> Option<Found> {
    let mut v = value;
    for m in methods {
        let (name, arg) = match m.split_once('(') {
            Some((n, a)) => (n.trim(), a.trim_end_matches(')').trim()),
            None => (m.trim(), ""),
        };
        v = match (name, &v) {
            // Table verbs.
            (
                "where",
                Found::Table {
                    namespace,
                    columns,
                    rows,
                },
            ) => {
                let (field, want, exact) = parse_predicate(arg)?;
                let col = columns.iter().position(|c| *c == field)?;
                let kept: Vec<Vec<String>> = rows
                    .iter()
                    .filter(|r| {
                        let cell = r.get(col).map(String::as_str).unwrap_or("");
                        if exact { cell == want } else { cell.contains(&want) }
                    })
                    .cloned()
                    .collect();
                Found::Table {
                    namespace: namespace.clone(),
                    columns:   columns.clone(),
                    rows:      kept,
                }
            },
            (
                "select",
                Found::Table {
                    namespace,
                    columns,
                    rows,
                },
            ) => {
                let wanted: Vec<&str> = arg
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                let idx: Vec<usize> = wanted
                    .iter()
                    .map(|w| columns.iter().position(|c| c == w))
                    .collect::<Option<Vec<_>>>()?;
                Found::Table {
                    namespace: namespace.clone(),
                    columns:   wanted.iter().map(|w| w.to_string()).collect(),
                    rows:      rows
                        .iter()
                        .map(|r| idx.iter().map(|i| r[*i].clone()).collect())
                        .collect(),
                }
            },
            (
                "count",
                Found::Table {
                    rows,
                    ..
                },
            ) => Found::Count(rows.len()),
            // A single row of a table stays a table, so it keeps its column
            // headings and composes with the same verbs the whole table takes.
            (
                "first",
                Found::Table {
                    namespace,
                    columns,
                    rows,
                },
            ) => {
                Found::Table {
                    namespace: namespace.clone(),
                    columns:   columns.clone(),
                    rows:      rows.first().cloned().into_iter().collect(),
                }
            },
            (
                "last",
                Found::Table {
                    namespace,
                    columns,
                    rows,
                },
            ) => {
                Found::Table {
                    namespace: namespace.clone(),
                    columns:   columns.clone(),
                    rows:      rows.last().cloned().into_iter().collect(),
                }
            },

            // Path verbs, on whatever the value reads as.
            ("dir", _) => {
                Found::Path(
                    v.as_scalar()
                        .rsplit_once('/')
                        .map(|(d, _)| d.to_string())
                        .unwrap_or_default(),
                )
            },
            ("filename", _) => {
                let s = v.as_scalar();
                Found::Path(s.rsplit_once('/').map(|(_, f)| f.to_string()).unwrap_or(s))
            },
            ("stem", _) => {
                let s = v.as_scalar();
                let f = s.rsplit_once('/').map(|(_, f)| f.to_string()).unwrap_or(s);
                Found::Path(
                    f.rsplit_once('.')
                        .map(|(st, _)| st.to_string())
                        .unwrap_or(f),
                )
            },
            ("ext", _) => {
                Found::Path(
                    v.as_scalar()
                        .rsplit_once('.')
                        .map(|(_, e)| e.to_string())
                        .unwrap_or_default(),
                )
            },

            // List verbs.
            ("first", _) => {
                Found::Field(
                    crate::refpath::list(&v.as_scalar())
                        .next()
                        .unwrap_or("")
                        .to_string(),
                )
            },
            ("last", _) => {
                Found::Field(
                    crate::refpath::list(&v.as_scalar())
                        .last()
                        .unwrap_or("")
                        .to_string(),
                )
            },
            ("count", _) => Found::Count(crate::refpath::list(&v.as_scalar()).count()),
            _ => return None,
        };
    }
    Some(v)
}

/// `field=value` for an exact match, `field~value` for a substring.
///
/// Two operators rather than one because both questions are common: which rows
/// name exactly this crate, and which rows mention it at all.
fn parse_predicate(arg: &str) -> Option<(String, String, bool)> {
    if let Some((f, v)) = arg.split_once('~') {
        return Some((f.trim().to_string(), v.trim().to_string(), false));
    }
    let (f, v) = arg.split_once('=')?;
    Some((f.trim().to_string(), v.trim().to_string(), true))
}

/// The row the resolver answers for `expr`, when `expr` names one and it answers a row.
fn row_named<'a>(expr: &str, ctx: &Ctx<'a>) -> Option<crate::RowRef<'a>> {
    let path = ctx.row_path(expr)?;
    match ctx.resolver.resolve(&Origin::Own, &path) {
        Ok(Target::Row(row)) => Some(row),
        _ => None,
    }
}

/// Where the named thing is declared: the file to open to change it.
fn resolve_pathof(expr: &str, ctx: &Ctx<'_>) -> Option<String> {
    let parts = crate::names(expr).unwrap_or_default();
    if parts.first() == Some(&CRATE_ROOT) && parts.len() == 2 {
        return ctx
            .cfg
            .crate_dir(parts[1])
            .map(|dir| rel_to_repo(&dir, ctx.repo_root));
    }
    if ctx.row_path(expr).is_some() {
        let row = row_named(expr, ctx)?;
        return Some(rel_to_repo(Path::new(row.place().file()), ctx.repo_root));
    }

    // A citation names a file, and that file is where the thing is.
    let r = FileRef::parse(expr)?;
    if ctx.cfg.internal_roots().contains(&r.root) {
        return Some(String::new());
    }
    let rel = ctx.cfg.roots().get(&r.root)?;
    match r.locate(&ctx.repo_root.join(rel)) {
        Location::Found(target) => Some(rel_to_repo(&target, ctx.repo_root)),
        _ => None,
    }
}

/// What the named row rests on: its provenance, resolved as citations.
///
/// Each entry goes through ordinary citation resolution, so an internal root
/// drops here too rather than leaking through a second door.
fn resolve_sourcesof(expr: &str, ctx: &Ctx<'_>) -> Option<String> {
    let row = row_named(expr, ctx)?;
    let text = crate::pages::text_of(row, ctx.view);
    let raw = text.fields.get("provenance")?;
    let rendered: Vec<String> = crate::refpath::list(raw)
        .filter_map(|c| resolve_expr(c, ctx))
        .filter(|r| !r.is_empty())
        .collect();
    Some(rendered.join(", "))
}

/// What references the named row, resolved as links to the referring rows: the rows the resolver
/// answers for `refsto`, each once, in the order of their ids.
///
/// This is the direction most questions are asked in. A field typed `slot`
/// lets a row say which slot it answers; `refsto(slot::display)` is how a
/// reader finds out whether anything answers that slot at all, and an empty
/// result is the finding rather than an absence of one. A row that does not exist is no row with
/// no referrers, and answers nothing.
fn resolve_refsto(expr: &str, ctx: &Ctx<'_>) -> Option<Vec<String>> {
    let path = ctx.row_path(expr)?;
    let Ok(Target::Citing(rows)) = ctx
        .resolver
        .resolve(&Origin::Own, &format!("refsto({path})"))
    else {
        return None;
    };
    let citing: BTreeSet<String> = rows
        .iter()
        .filter(|c| *c.row.id().origin() == Origin::Own)
        .map(|c| format!("{}::{}", c.row.id().kind(), c.row.id().key()))
        .collect();
    Some(citing.iter().filter_map(|q| resolve_expr(q, ctx)).collect())
}

/// A path as the repository sees it, which is how a document should name one.
fn rel_to_repo(path: &Path, repo_root: &Path) -> String {
    path.strip_prefix(repo_root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

pub(crate) fn resolve_expr(expr: &str, ctx: &Ctx<'_>) -> Option<String> {
    found(expr, ctx).map(|r| r.to_markdown())
}

/// A namespace's whole table, as a value.
fn table_of(ns: &Kind, reg: &TextView) -> Found {
    let (columns, rows) = table_cells(ns, reg);
    Found::Table {
        namespace: ns.name.clone(),
        columns,
        rows,
    }
}

/// What an expression resolves to, before anything decides how to show it.
///
/// A reference to a row is asked of the resolver and presented as it answers; this decides
/// nothing about a row itself. The rest is a crate, a whole table or a citation by path.
pub(crate) fn found(expr: &str, ctx: &Ctx<'_>) -> Option<Found> {
    // A postfix chain narrows whatever the expression resolved to:
    // `pathof(crates::store).dir()`. Split off first, so the base expression is
    // resolved by the ordinary path and the methods only ever see a string.
    if let Some((base, methods)) = split_methods(expr) {
        return apply_methods(found(&base, ctx)?, &methods);
    }

    // `pathof(x)` is where x is DECLARED: the file to open to change it. `sourcesof(x)` is what x
    // RESTS ON: its provenance, plural, because a claim usually has several sources.
    if let Some(inner) = crate::operation(expr, "pathof") {
        return resolve_pathof(inner, ctx).map(Found::Path);
    }
    if let Some(inner) = crate::operation(expr, "refsto") {
        return resolve_refsto(inner, ctx).map(Found::List);
    }
    if let Some(inner) = crate::operation(expr, "sourcesof") {
        let joined = resolve_sourcesof(inner, ctx)?;
        return Some(Found::List(
            joined
                .split(", ")
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect(),
        ));
    }

    let parts = crate::names(expr).unwrap_or_default();
    if parts.first() == Some(&CRATE_ROOT) && parts.len() == 2 {
        // A crate reference. Checked like any other: a crate that does not
        // exist is reported rather than linked into nothing.
        return resolve_crate_ref(parts[1], ctx.cfg, ctx.docs_dir).map(|link| {
            Found::Citation {
                // The crate as the project spells it, which the reference does not: it names the
                // crate in the standard's character set, so `my_crate` shows as `my-crate`.
                text: link
                    .strip_prefix('[')
                    .and_then(|l| l.split_once("]("))
                    .map_or_else(|| parts[1].to_string(), |(shown, _)| shown.to_string()),
                link: link
                    .rsplit_once('(')
                    .and_then(|(_, l)| l.strip_suffix(')'))
                    .map(str::to_string),
            }
        });
    }

    if let Some(path) = ctx.row_path(expr) {
        return crate::pages::answer(&path, ctx);
    }

    // A namespace alone renders its whole table, `task` or `reg::task`.
    let kinds = ctx.resolver.registry().kinds();
    match parts.as_slice() {
        [ns] | [REGISTRY_ROOT, ns] => {
            if let Some(kind) = kinds.get(ns) {
                return Some(table_of(kind, ctx.view));
            }
        },
        _ => {},
    }

    // Otherwise a file citation.
    let r = FileRef::parse(expr)?;

    // A citation into an internal root renders as nothing. The reference stays
    // in the source, where it is checked and greppable and is the provenance
    // record; it does not reach a reader who cannot open what it names.
    //
    // Empty rather than absent, so the parenthetical it may sit in is left for
    // `resolve_all` to tidy: a citation that was the only thing in its
    // parentheses would otherwise leave `()` behind.
    if ctx.cfg.internal_roots().contains(&r.root) {
        return Some(Found::Hidden);
    }

    // A root that does not render as a link becomes prose. The citation still
    // appears, because a generated document is also read internally and the
    // provenance is the point; what does not appear is the path, which is the
    // only part that leaks.
    if let Some(label) = ctx.cfg.prose_roots().get(&r.root) {
        let path = r.path_text();
        return Some(Found::Citation {
            text: match r.anchor() {
                Anchor::Heading(h) => format!("{label}, {path} ({h})"),
                Anchor::Lines(lo, hi) if lo == hi => format!("{label}, {path} line {lo}"),
                Anchor::Lines(lo, hi) => format!("{label}, {path} lines {lo} to {hi}"),
            },
            link: None,
        });
    }

    let rel = ctx.roots.get(&r.root)?;
    let Location::Found(target) = r.locate(&ctx.repo_root.join(rel)) else {
        return None;
    };
    let link = relative_from(ctx.docs_dir, &target);
    let shown = format!("{}/{}", r.root, r.path_text());
    Some(match r.anchor() {
        // The link carries the slug a forge gives the heading it found, so the anchor a reader
        // follows is the one the forge has, and a heading the file does not hold resolves to
        // nothing rather than to a link that lands at the top.
        Anchor::Heading(h) => {
            let (_, forge) = heading_in(&target, &h)?;
            Found::Citation {
                text: format!("{shown}#{forge}"),
                link: Some(format!("{link}#{forge}")),
            }
        },
        Anchor::Lines(lo, hi) if lo == hi => {
            Found::Citation {
                text: format!("{shown}:{lo}"),
                link: Some(format!("{link}#L{lo}")),
            }
        },
        Anchor::Lines(lo, hi) => {
            Found::Citation {
                text: format!("{shown}:{lo}-{hi}"),
                link: Some(format!("{link}#L{lo}-L{hi}")),
            }
        },
    })
}

/// Resolve every reference held inside registry data, bottom-up, and give the pages every document
/// is rendered against.
///
/// Data stores templates and never resolved values, so a row's field may cite
/// another row's field. Resolving depth-first from the leaves means a chain of
/// any length settles in one traversal, where re-running a whole-document pass
/// a fixed number of times silently caps how deep a chain may go. The rows a row is resolved after
/// are those the resolver answers for its placeholders.
///
/// The graph is acyclic in every sane registry, but nothing enforces that: two
/// rows can reference each other, and such a graph has no leaves to start from.
/// That case is detected and named rather than assumed away, because the
/// alternative is a document that ships with unexplained placeholders and no
/// clue which rows caused it.
pub fn resolve_data<'r>(
    registry: &'r Registry<Closed>,
    roots: &BTreeMap<String, String>,
    repo_root: &Path,
    docs_dir: &Path,
    cfg: &dyn RegistryEnv,
) -> (Pages<'r>, Vec<RegistryFinding>) {
    let resolver = Resolver::for_env(registry, cfg);
    let text = TextView::of(registry);
    let mut walk = Walk {
        reg:      &text,
        done:     BTreeMap::new(),
        findings: Vec::new(),
        // The view a row resolves against: the namespace index, and the rows it cites, put in
        // and taken out for each row, so no copy of the index is made per row.
        view:     text.index_only(),
    };
    let base = Ctx::new(&resolver, &text, roots, repo_root, docs_dir, cfg);
    for id in text.ids() {
        walk.row(id, &base, &mut Vec::new());
    }
    let Walk {
        done,
        findings,
        ..
    } = walk;
    let mut out = text.clone();
    for (id, fields) in done {
        out.set_fields(&id, fields);
    }
    (Pages::new(resolver, out), findings)
}

/// The walk of `resolve_data`: what is settled, what it found, and the view a row resolves against.
struct Walk<'a> {
    reg:      &'a TextView,
    done:     BTreeMap<String, BTreeMap<String, String>>,
    findings: Vec<RegistryFinding>,
    view:     TextView,
}

impl Walk<'_> {
    /// The rows the placeholders of `row`'s fields answer, as `kind::key`, each once.
    fn deps(row: &TextRow, ctx: &Ctx<'_>) -> BTreeSet<String> {
        let own = |r: crate::RowRef<'_>| {
            (*r.id().origin() == Origin::Own)
                .then(|| format!("{}::{}", r.id().kind(), r.id().key()))
        };
        row.fields
            .values()
            .flat_map(|v| {
                crate::placeholders(v)
                    .into_iter()
                    .map(|p| p.expr.to_string())
            })
            .filter_map(|expr| ctx.row_path(&expr))
            .filter_map(|path| {
                match ctx.resolver.resolve(&Origin::Own, &path) {
                    Ok(Target::Row(r) | Target::Field(r, _)) => own(r),
                    Err(crate::resolver::Miss::NoField {
                        row: id,
                        ..
                    }) if *id.origin() == Origin::Own => {
                        Some(format!("{}::{}", id.kind(), id.key()))
                    },
                    _ => None,
                }
            })
            .collect()
    }

    fn row(&mut self, id: &str, base: &Ctx<'_>, path: &mut Vec<String>) {
        if self.done.contains_key(id) {
            return;
        }
        let reg = self.reg;
        if path.iter().any(|p| p == id) {
            // Name the whole cycle, not just the row we happened to re-enter: the
            // fix is to break the loop somewhere, and that needs all of it visible.
            let start = path.iter().position(|p| p == id).unwrap_or(0);
            let mut cycle: Vec<String> = path[start ..].to_vec();
            cycle.push(id.to_string());
            self.findings.push(RegistryFinding {
                kind: "reference-cycle",
                message: format!(
                    "these rows reference each other in a loop and cannot be resolved: {}. Break the loop by inlining one side.",
                    cycle.join(" -> ")
                ),
                source: reg.get(id).map(|r| r.source.clone()),
                line: reg.get(id).map(|r| r.line),
            });
            return;
        }
        let Some(row) = reg.get(id) else { return };
        let deps = Self::deps(row, base);

        // Resolve everything this row depends on first, so by the time its own
        // fields are rewritten the values they cite are final.
        path.push(id.to_string());
        for dep in &deps {
            self.row(dep, base, path);
        }
        path.pop();

        // Only the rows this one actually cites need to be settled, so the shared view holds
        // those and nothing else. The recursion above is finished with the view before this
        // row fills it, and nothing below recurses, so one view serves every row in turn.
        self.view.clear_rows();
        for dep in deps {
            if let Some(v) = reg.get(&dep) {
                let mut r = v.clone();
                if let Some(f) = self.done.get(&dep) {
                    r.fields = f.clone();
                }
                self.view.lend_row(dep, r);
            }
        }
        let ctx = Ctx::new(
            base.resolver,
            &self.view,
            base.roots,
            base.repo_root,
            base.docs_dir,
            base.cfg,
        );
        let fields = row
            .fields
            .iter()
            .map(|(k, v)| (k.clone(), resolve_once(v, &ctx)))
            .collect();
        self.done.insert(id.to_string(), fields);
    }
}

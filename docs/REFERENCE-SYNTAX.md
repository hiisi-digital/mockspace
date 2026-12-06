# Reference syntax

One syntax for every reference a mockspace project makes, resolved when
documents are generated.

## The form

`{{ root::selector... }}` in any `*.md.tmpl`.

What stands between the braces is a path of steps joined by `::`, with no space beside a separator
(`foo::bar::baz`). A step is a name, a line number (`12`), or a span of lines (`3..9`). A name is
lowercase letters, digits and underscores, and opens on a letter. The syntax is named letkajenkka
and read by the crate of that name, through the `refpath` module of `mockspace-registry`; what it
fixes is the shape and the character set, and mockspace fixes what the roots, namespaces and fields
mean and folds its own names into that character set where it resolves.

| Written | Refers to | Renders as |
|---|---|---|
| `{{ reg::spike::foo }}` | a registry row | its slug, as plain text |
| `{{ reg::spike::foo::question }}` | one field of a row | that field's value |
| `{{ reg::spike }}` | a whole namespace | its table, inline |
| `{{ seed::design::844 }}` | a place in a file | a line link |

The registry writes no page into the docs directory. A namespace is read, validated and
queried, and a table of it is written wherever a template asks for one with
`{{ reg::spike }}`, in that template's own document. A row
reference has no document to link to, so it renders as the row's slug. A page an
earlier version wrote is removed by the sweep of `docs/`. Row text is checked on every run, whether
or not anything renders it, for references that resolve to nothing.

The braces are required, and they are not ceremony. They make a reference
something the author states rather than something the renderer guesses from a
pattern. Without them, a project with a root named `core` would silently link
`core::mem::12`, and prose about code would be rewritten by accident.

References inside code fences are never touched: an identifier in a fence is
far more likely to be an example than a reference. A fence is three or more
backticks or three or more tildes, and it ends at a line of the same character at
least as long.

An expression that resolves to nothing is left exactly as written, braces and
all, and reported. A reader sees an obviously unresolved reference rather than
a plausible-looking wrong one.

Provenance fields in registry data need no braces. The field is already
declared to hold references, so there is nothing to disambiguate.

## Identity: slugs, not numbers

A row is `namespace::slug`, where the slug is snake_case and unique within its
namespace: `vocab::xpbd`, `spike::actuator_fit_converges`.

Slugs rather than numbers because a number carries no meaning, and an
identifier carrying no meaning has to be *managed*: never reused, never
renumbered, never reordered, since any of those silently repoints every
reference to it. A slug needs none of that discipline. It says what it refers
to, it survives reordering, and it stays readable in prose.

A row's whole identity is that pair, its key path. The files a registry is
written in are no part of it: any number of `*.toml` files, under any names and
in any directories under `registry/`, make one registry, and splitting,
merging, renaming or moving a file changes nothing a reader, a check or a
rendered document sees, except `pathof`, whose answer is that file. A namespace
lists its rows by key path rather than by the order of the files holding them,
and a grouped table orders its groups by the group value, with rows that have
no group value last under a heading of their own. A file and line in a report is
only a place to look.

A row's key is a path of one or more names joined `::`, written whole in `id`:
`id = "engine::allowed"`. A one-name key is a path of one. Each source is gathered
under an origin its caller names, and the same key under two origins is two rows.
One id read twice, by one reader or two, is refused as `duplicate-id`, naming
every place.

Within a namespace, a key may not be a proper prefix of another: `engine` and
`engine::allowed` together are refused as `id-is-a-branch`. That is what gives a
selector one reading: after the namespace, at most one leading run of names is a
key, and the names after it select a field, so
`reg::ticket::engine::allowed::status` reads one way.

A namespace's `path` names fields, joined `::` as a key is (`path = "area"`), that
each hold one row of a namespace. A key's leading names fold into those fields in
order, each taking the leading names that are a key of its target, and the last
name is the leaf. A key with no such reading, or more than one, is refused as
`unfoldable-id`. The folded fields are never written: one written on the row is
refused as `folded-field-written`.

## Spaces

A registry is of one space, and may read others into it. Each space has a name: its
own is the config's `project_name`, and a space read into it goes by the name it is
read under. That name is the space's row for itself, and `{{ other }}` written in a
space that reads `other` names that space.

A reference into another space starts with that space's name: `other::note::time`.
A space read by another names only itself that way, never the space reading it or a
third, so nothing it writes reaches up or across. A space may not be named like a
namespace or a root, since the first name of a reference would then read two ways,
and two spaces may not share a name.

A reference with no space's name in front is a plain id, and it means the space it is
written in. A space's own references therefore mean the same whether it is read alone
or read by another, and a plain id written in a space read by another never names a
row of the space reading it. There is no setting for it.

## Roots

`reg` is the registry. `mock` is the mock directory and `live` is the
repository, both builtin, so `{{ mock::design::12 }}` works with no
configuration.

Anything project-specific is declared, because not every project has one:

```toml
[ref.roots.seed]
path = "mock/research/seed"
```

A root is a table rather than a bare string so it can gain options later
without breaking projects that already declared one.

The root name is load-bearing. A repository commonly holds several files of one
name (its own `IDENTITY.md` and a corpus containing another), and a bare
`IDENTITY.md:46` silently resolves to whichever the reader assumed. Roots
resolve from the repository root, so one row can cite design material, live
documents, and shipping code side by side, and the root name says which kind
each is. Where several apply, list them in precedence order: the first is the
one to follow, the rest are context.

## Declaring a namespace

A reference resolves only into a namespace some project declared, so the
declaration is part of this syntax rather than a separate subject.

```toml
[[registry.namespace]]
key = "spike"
title = "Spikes"
description = "A focused implementation that answers a question."

[[registry.namespace.field]]
name = "question"
type = "string"
required = true
description = "The question the spike answers, in one line."
```

A namespace is declared as `[[registry.namespace]]` in the config, its fields as
`[[registry.namespace.field]]` under it. The two namespaces mockspace ships,
`vocab` and `reference`, are declared in the same text, as a layer below the
config: a project's declaration of `vocab` adds to the shipped one, key by key,
rather than replacing it.

The keys of a namespace are `key`, `title`, `description`, `value_field`,
`group_by`, `console_direct` (its rows may be committed without the full gate),
`path` (below, under Identity) and `field`. The keys of a field are `name`, `type`,
`required`, `description`, `visibility`, `values`, `min` and `max`. Any other key
is reported as `unknown-config-key`, naming the namespace, the field and the key,
and passed over. Every key but `key` and `name` may be left out.

Where a tool hands over more layers than the config, they fold, the lower first.
Two declarations of one `key` in one layer are refused. Across layers, a key
holding one value takes the higher layer's value, `values` takes the higher's items
after the lower's, and fields are appended, two fields of one `name` meeting key by
key. Fields keep the order they first appear in. A layer adds and replaces; it does
not take a field or a namespace out, and it does not narrow a closed set.

A field's `type` is one of `string`, `integer`, `boolean`, `date`, `time`,
`datetime`, `span`, **`ref` for a field that holds citations and links to rows of
any namespace**, or **the name of a namespace, for a field that holds rows of it**,
and each also as a list, written with `[]`: `string[]`, `ref[]`, `spike[]`. There
is no float type. A type naming neither one of these nor a declared namespace is
reported.

Four types hold a moment or a length of time, each held only when valid: `date` as
`2026-10-28`, a date of the calendar, so `2026-02-31` is refused; `time` as
`18:49:00` with a fraction of a second where wanted; `datetime` as a date and a
time joined by `T` or a space, with an offset (`Z`, `+02:00`) where the moment is
fixed; and `span` as an ISO 8601 duration with at least one part, `P3D` or
`PT1H30M`. A moment may be written as a bare TOML date and time or as a string in
the same form.

A field may also say which values it takes. `values` lists a closed set, written
as strings and held in the field's own type, so a value outside it is refused. On
an `integer`, and on each member of an `integer[]`, `min` and `max` give its
range, each optional; with `values` beside them, both hold. `values` holds each
member of a list the same way. Each of these is reported at the declaration where
it cannot hold: a bound on any other type, a `min` above its `max`, and a listed
value that does not read as its field's type. An editor drawing the registry reads
the same keys: a closed set is a choice, whatever its type, and an integer with a
range and no closed set a slider.

`id` is no field name: it is a row's key, and a namespace declaring a field `id`
is refused.

A field's value may be written as an expression: a whole value in one `{{ }}`,
in a field of any type, `string` included, is an expression of this syntax. It is
refused as `malformed-expression` when it does not parse, held unresolved, and
resolved later to the field's type. In a `string` field, braces among other text
are templating, as in any text. A list takes an array whose members may each be
an expression, or one expression for the whole list.

```toml
[[registry.namespace.field]]
name = "priority"
type = "integer"
min = 1
max = 5
description = "How soon, from 1, now, to 5, whenever."
```

**Name the field whatever the subject calls it.** Reference validation was once
keyed on the literal name `provenance`, which checked one field for one consumer
and silently ignored every other reference-bearing field a project declared. A
project may now declare several, called `rests_on`, `supersedes`, `evidenced_by`
or anything else, and each is validated because its type says what it is.

### A field that holds rows

Declare the field's type as the namespace it points into. The singular form holds
one, the `[]` form holds several.

```toml
[[registry.namespace.field]]
name = "slot"
type = "slot"
description = "The slot this answers."

[[registry.namespace.field]]
name = "supersedes"
type = "ruling[]"
description = "Rulings this one replaces."
```

```toml
[[answer]]
id = "niri"
slot = "display"          # a bare slug, never "slot::display"
```

**The value is a bare slug.** The type already names the namespace, and writing it
again in every value is a second place for the two to disagree; a qualified value
is refused rather than accepted as a second spelling, because one thing written two
ways has to be normalised everywhere it is read and the normalisations drift.

A slug naming no row is reported, with the nearest existing slug named where there
is a near one, so a typo and a genuinely absent row do not read alike. It also keeps
its reference form wherever it is rendered, rather than vanishing, so the
unresolved-token check reports it a second time in the generated document.

A namespace whose key is also a builtin type name is refused at the declaration. A
field declaring that type would mean the builtin, silently, and nothing could ever
reference the namespace.

**A namespace declaring `value_field` cannot be referenced this way**, and that is
refused at the declaration too. A reference into such a namespace renders that
field's text rather than the slug, which is right for a constant stated once and
wrong for a relation: the reference exists to name a row, and the text arrives in a
table cell after the cell's own escaping has run, so a value carrying a pipe ends
the column early.

**A reference to a row gives its slug as plain text**, in a table cell and in a
`{{ ns::slug }}` in prose alike, because the registry writes no page for it to link to.

### One field for a relation

A relation between rows goes in one field typed `ref[]`, whichever namespace the
other row is in. An item of it is one of two shapes that cannot be mistaken for each
other: a citation has a root, a path and an anchor, so three segments or more
(`research::dir::file::heading`), and a link to a row has two, a declared namespace
and a slug.

```toml
[[registry.namespace.field]]
name = "related"
type = "ref[]"
description = "Every row this one relates to, written as namespace::slug."
```

```toml
[[answer]]
id = "niri"
related = ["slot::display", "ruling::wayland_first", "research::notes::niri::tiling"]
```

The first segment of a link is checked against the declared namespaces, and a slug
naming no row is reported as `unresolved-reference`, a slug that is not a slug as
`malformed-row-reference`. Both block every run, the commit gate, the push gate and
a plain run alike, so a row that is deleted or renamed while anything still cites it
fails the commit that does it. A placeholder naming no row is the same finding,
wherever it is written: in a field of a row, in a template, in a markdown document
under the mock directory, or in a page under `docs/` that the engine did not write,
this one among them. Every run reads every template and every document, from the
files git tracks and the files the data refs hold; an untracked or an ignored file
is not read. A tracked link to a file git tracks in the tree is read as that file;
a tracked link to anything else is reported as not read. The text is read from the
working tree, so a commit or a push is judged by the files as they stand there. A
file the run should read and cannot, one missing from the working tree or not UTF-8
in its path or its text, is reported as `references-not-read` and blocks every run
as well.

Three things are left unread, in a template and a document alike, and the renderer
leaves them as written on the page: a fenced block whose fence stands at the left
margin, a code span that opens and closes on one line, and a placeholder whose
opening braces follow a backslash that no other backslash escapes. Nothing else is:
a fence in a blockquote or a list item, an indented code block and a code span over
two lines are read, so an example there is escaped or moved to the margin. A fence
that never closes leaves nothing unread. A placeholder that is no reference under
the letkajenkka standard, one in the spelling before it among them, is
`unresolved-reference` in a template, a string field and a document, and in an item
of a `ref` field it is `malformed-provenance`; each names `cargo mock migrate
references-to-letkajenkka`, which rewrites them into the standard's spelling.

A root cannot carry the name of a
namespace (`namespace-root-collision`), so a two-segment item is a link exactly when
it names one. In a table cell a link gives the row's slug as plain text, as any
reference to a row does.

**A field per target namespace is the wrong shape.** A schema with a field for each
namespace a row can relate to is a list of places a relation could be written, and a
relation written in two of them says the same thing twice. The link is written once,
on one row; the other end is derived, by `refsto` and by `cargo mock links
<namespace>::<slug>`, which lists both ends of a row's links with the field each one
is written in.

### Asking what points at a row

`{{ refsto(x) }}` is the inverse, derived from the typed fields and from the links
held in `ref` fields rather than stored, so there is no second list to keep in step.
A row states what it points at; what points at it is computed.

This is the direction most questions are asked in. Where a namespace enumerates
what a project must answer, `refsto` over one of its rows is how a reader finds out
whether anything answers it, and **an empty result is the finding** rather than an
absence of one. A row that does not exist does not resolve at all, so a typo cannot
read as a gap.

`key` is the array-of-tables name, singular, and it is the first selector
segment of every reference into the namespace. A file holding `[[spike]]` rows
is read as spike rows wherever it sits, so a project files by
subject rather than by kind and the registry stays queryable by kind.

**A row's identity is its slug**, under the `id` key, snake_case and unique
within its namespace. Slugs rather than numbers because a number carries no
meaning and an identifier carrying no meaning has to be managed: never reused,
never renumbered, never reordered, since any of those silently repoints every
reference to it.

**There is no `prefix`.** An earlier design derived an identifier pattern from a
per-namespace prefix, so a row was `SPK-042`. That is gone: a key is a path of
names, and a project still declaring `prefix` has it reported as an unknown key
and passed over.

The older document describing the prefixed form is
`docs/research/202607181700_registry-of-terms-design.md`. It is kept as the
record of how this was reasoned, and it is superseded on **two** points.

**Identity**, by this section: a row is a slug, not a prefixed number.

**How a reference is recognised**, by the form at the top of this document. That
design specifies pattern-scanning, where "a bare `SPK-042` becomes a link". This
one requires braces, and says why: without them a project with a root named
`core` would silently rewrite prose about `core::mem::12`.

No claim is made here about the rest of it.

## Anchors: prefer headings to line numbers

`{{ seed::design::the_four_lanes }}` cites a heading. `{{ seed::design::844 }}`
cites a line, and `{{ seed::design::844..860 }}` a span of lines.

Prefer the heading, because **line numbers fail silently**. An edit anywhere
above a cited line shifts it, the citation still resolves, and it now points at
different content. The check passes and the answer is wrong, which is the worst
failure shape there is. The only case that fails loudly is a line past the end
of the file, and that is the case that matters least.

A heading fails loudly instead. Rename it and the citation stops resolving,
which is a report rather than a lie. A heading is named by the slug a forge gives
it, folded into the one character set (`-` becomes `_`), so `The four lanes` is
`the_four_lanes`, and the link rendered for it carries the forge's own slug,
`the-four-lanes`, so the anchor a reader clicks is the one the link produces. A
heading that opens on a digit is led by `t`, as any such name is: `2026 plan` is
`t2026_plan`.

Line citations are honest in exactly one situation: a root whose contents do not
move. Declare that:

```toml
[ref.roots.seed]
path = "mock/research/seed"
frozen = true
```

A line citation into a root not declared frozen is reported. Freezing a root is
a claim that its files are settled, and it is what turns a line citation from a
hazard into a fact.

## Paths

A citation's path may have any depth, and it ends in an anchor, a line, a span of
lines or a heading: `{{ mock::crates::numeric::design::12 }}` needs no root of its own.

The syntax has one parser for every reference. A
name is never written with an uppercase letter, a hyphen, a dot or an extension: the
host folds its own naming into that set. `{{ mock::design::12 }}` finds
`DESIGN.md.tmpl` without the author tracking whether a document is a template here and
rendered output there, and `my_crate` is the directory `my-crate`. The one exception is
the root of a path of two names or more, which may be written as it was declared: a
namespace named after its directory, `ikiuni-renderer`, is reached as
`ikiuni-renderer::a_row`. Every name after the root, and a slug on its own, keeps the
set. Exactly one match
resolves; several is an error rather than a guess, because the author meant one of
them and picking silently would point the citation somewhere they did not choose.

Where two files of one directory differ only after the first dot of their names, the
extension is named as a shape on the step naming the file, folded as a name is and each
further dot an underscore (letkajenkka `SPEC.md` 9.1):
`{{ panel::probes::unblock_value<out>::22 }}` reaches `unblock_value.out` beside
`unblock_value.sh`, and `changelist<doc_lock_md>` reaches `changelist.doc.lock.md`
beside `changelist.src.md`. The extension is written only there: one named on a file
the name alone reaches is refused, and so is a shape on any other step, so a file keeps
one spelling. The finding for an ambiguous citation lists the spelling of each file it
reaches. A file with no extension, `run` beside `run.sh`, has no spelling while the
other shares its stem, so one of the two is renamed; `run<sh>` still reaches the
other. Files whose names differ before the first dot, by case or a hyphen, or that lie
in two directories folding to one path, have no spelling whatever extension is named,
and one is renamed or removed.

A file or directory
whose name cannot fold, because it opens on an underscore or holds a dot, a space or
another character outside the set, cannot be cited. Two headings of one file that fold
to one name are no anchor, for the same reason.

A name may not open on a digit, so the host leads one that does with `t`: the research
file `202611011713_renderer-roadmap.md` is `research::t202611011713_renderer_roadmap`.
It is cited by its whole stamped name, never by the slug after the stamp, which a
second file with the same slug would make ambiguous. A file or directory of its own
named `t` and a twelve-digit stamp would answer the same citation, so the lint
`a-name-takes-no-led-stamp` refuses one.

The spelling before this syntax (uppercase, extensions, `::#heading`, spaces around
the separator) is refused, and the refusal names the migration that rewrites it:
`cargo mock migrate references-to-letkajenkka [--dry-run]`. It rewrites a reference
only where the new spelling resolves to the file and line the old one did, naming an
extension where two files differ by nothing else, and lists the rest. The same
migration folds each preset shorthand of `extends` in the `[lints.<name>]` tables of
`lints.toml`, `mock/lints.toml` and `mockspace.toml` into this syntax's names
(`stack-lints::no-heap` becomes `stack_lints::no_heap`), and it reads a registry kept
on a ref through the registry's own stores and writes it back to that ref, never into
the tree.

## What the syntax leaves to mockspace

An operation is a name and one query in parentheses. `refsto` is reserved by the
syntax, and `pathof` and `sourcesof` are mockspace's own, each taking one query:
`{{ pathof(mock::design::12) }}`. The postfix
chain after a finished operation, `{{ pathof(crates::store).dir() }}`, is mockspace's too
and is no part of the syntax, which has no step after an operation. `refsto(<id>)`
answers the rows citing a row, through every field a namespace declares as a
reference, each with the field it cites in. The syntax also has sets (`{a, b}`),
wildcards (`*`, `**`) and constraints (`<name>`); a reference here is a plain path of
names, so each of those is refused where a row or a citation is expected.

## What is checked

The same validator runs over registry data and over prose, so a citation cannot
rot in one and pass in the other.

Reported: a reference to a row nothing declares; a field a row does not carry;
a slug declared twice in one namespace, which no per-file schema can catch
because each file is valid alone; a citation that does not parse; a root nobody
declared; a citation matching several files; and one whose line is past the end
of its file. A row reference naming no row, or written qualified rather than as a
bare slug. A field type naming neither a builtin nor a namespace, and a namespace
whose key shadows a builtin type.

Every check of a row is the reader's, and every value is typed in one place. A
file that cannot be read is `unreadable-source`, and a top-level key that is no
array of tables is `not-rows`. A row of a namespace nobody declared is
`undeclared-kind`, naming the nearest declared one; a row with no `id` is
`missing-id`, and one whose key is no path of names `malformed-key`. A field the
namespace does not declare is `undeclared-field`, a field written twice
`duplicate-field`, a value of another type `wrong-type`, a required field left out
`missing-field`, a value outside a closed set `value-not-in-set`, one outside its
range `value-out-of-bounds`, and an expression that does not parse
`malformed-expression`. Over the whole set: `duplicate-id`, `id-is-a-branch`,
`unfoldable-id` and `folded-field-written`. A row refused for one field is
reported and kept out; the other rows of its file stand.

The spaces a registry reads are checked too, and each refusal is a finding: a space
with no name is `unnamed-space`, one named like a namespace or a root
`space-named-like-a-kind` or `space-named-like-a-root`, and two under one name
`space-named-twice`.

A field written as one whole expression is answered on request with a value of the
field's type: an answer of another type is `answer-of-wrong-type`, one that answers
nothing `unresolved-expression`, a field whose answer leads back to itself
`expression-cycle`, and an answer is held to the field's bounds and closed set as a
written value is. Those refusals go to whoever asked for the answers. No check asks
yet, so none of them is reported, and nothing resolves an expression when the
registry is loaded.

The JSON Schema generated from the declarations is what an editor reads, for
completion and for marking a value as it is typed. It gates nothing.

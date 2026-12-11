//! The cold check of `registry-cold` in its parts, each a function of what the part before it
//! gave, so an arm makes the inputs of its part in the untimed setup and times the part alone.
//!
//! The parts are the config and the stores it declares, the files read, the text carried into
//! rows, the rows gathered and typed, the registry closed, the view of its text, and the check.
//! What the loader keeps of its own besides (the scan of each file's headers, the map of the
//! bytes, the drop of what a part gave) is in none of them.

use mockspace_registry::{
    Carried,
    Carrier,
    Check,
    Closed,
    Env,
    Gathering,
    Kinds,
    Origin,
    Registry,
    RegistryEnv,
    RegistryStores,
    Table,
    TextView,
    check,
};

use crate::World;

/// The project's config read, the kinds it declares, and the stores of its registry.
pub struct Config {
    pub env:    Env,
    pub kinds:  Kinds,
    pub stores: RegistryStores,
}

/// The config part: the file read and its declarations folded into kinds.
pub fn config(w: &World) -> Config {
    let env = Env::from_dir(&w.mock_dir).expect("the world's config reads");
    let kinds = Kinds::from_layers(&env.declarations()).0;
    let stores = env.registry_stores().expect("the world's stores");
    Config {
        env,
        kinds,
        stores,
    }
}

/// The reading part: every file of the registry listed and read, each with its path under the root.
pub fn read(stores: &RegistryStores) -> Vec<(String, Vec<u8>)> {
    stores
        .files()
        .expect("the world's files")
        .into_iter()
        .filter_map(|rel| {
            let bytes = stores.read(&rel).expect("a file of the world")?;
            Some((rel, bytes))
        })
        .collect()
}

/// The parsing part: each file's text carried into raw rows, under the place the loader gives it.
pub fn parse(stores: &RegistryStores, files: &[(String, Vec<u8>)]) -> Vec<Carried> {
    files
        .iter()
        .map(|(rel, bytes)| Table.read(&stores.source_of(rel).to_string_lossy(), bytes))
        .collect()
}

/// The gathering part: each carried read, as the loader hands it over, typed against the kinds and
/// gathered. The registry it gives is not yet closed.
pub fn gather(kinds: &Kinds, carried: &[Carried]) -> Registry<Gathering> {
    let mut reg = Registry::new(kinds.clone());
    for c in carried {
        reg.gather_carried(&Origin::Own, c.clone());
    }
    reg
}

/// The closing part: the rules over the whole set.
pub fn close(reg: Registry<Gathering>) -> Registry<Closed> {
    reg.close()
}

/// The listing of every source of the registry, the listing a load begins with: each file of the
/// stores found once, in the order the load reads them.
pub fn sources(stores: &RegistryStores) -> Vec<String> {
    stores.files().expect("the world's sources")
}

/// 1 where every file of the world is a source, once, in the order the walk has always met them,
/// and each is a table file.
pub fn whole_sources(w: &World, sources: &[String]) -> u64 {
    let mut sorted = sources.to_vec();
    sorted.sort_by(|a, b| a.split('/').cmp(b.split('/')));
    sorted.dedup();
    u64::from(
        sources.len() == w.files
            && sorted == sources
            && sources.iter().all(|s| s.ends_with(".toml")),
    )
}

/// The view part: the text of every row, as the check and the citations read it.
pub fn view(reg: &Registry<Closed>) -> TextView {
    TextView::of(reg)
}

/// The check part, over what the parts before it gave.
pub fn checked(c: &Config, reg: &Registry<Closed>, view: &TextView, w: &World) -> Check {
    check(&c.env, reg, view, &[], Some(&w.config))
}

/// What the parts before the check give, made in the untimed setup.
pub struct Closing {
    pub config: Config,
    pub reg:    Registry<Closed>,
}

/// The registry of the world closed, by the parts in their order.
pub fn closed(w: &World) -> Closing {
    let config = config(w);
    let carried = parse(&config.stores, &read(&config.stores));
    let reg = close(gather(&config.kinds, &carried));
    Closing {
        config,
        reg,
    }
}

/// 1 where the registry holds every row of the world and refused nothing.
pub fn whole(w: &World, reg: &Registry<Closed>) -> u64 {
    u64::from(reg.rows().count() == w.rows && reg.refusals().is_empty())
}

/// 1 where the files read are every file of the world and every byte of it.
pub fn whole_read(w: &World, files: &[(String, Vec<u8>)]) -> u64 {
    let bytes: usize = files.iter().map(|(_, b)| b.len()).sum();
    u64::from(files.len() == w.files && bytes == w.bytes)
}

/// 1 where the carried reads hold every row of the world and refused nothing.
pub fn whole_carried(w: &World, carried: &[Carried]) -> u64 {
    let rows: usize = carried.iter().map(|c| c.rows.len()).sum();
    u64::from(rows == w.rows && carried.iter().all(|c| c.refusals.is_empty()))
}

/// 1 where the kinds hold the world's first and last kind and the stores list every file.
pub fn whole_config(w: &World, c: &Config) -> u64 {
    let has = |name: &str| c.kinds.iter().any(|k| k.name == name);
    let last = format!("k{}", crate::kinds_at(w.rows) - 1);
    u64::from(has("k0") && has(&last) && c.stores.files().is_ok_and(|f| f.len() == w.files))
}

/// Whether the check finds what it is there to find: a row that breaks a rule of its kind, in a
/// registry of one row, gives a finding. A check that gave nothing for every registry fails it.
pub fn check_finds(w: &World) -> bool {
    let c = config(w);
    let mut reg = Registry::new(c.kinds.clone());
    reg.gather(
        &Origin::Own,
        &Table,
        "bad.toml",
        b"[[k0]]\nid = \"bad\"\nn = 7\nwhen = \"not a date\"\n",
    );
    let reg = reg.close();
    let view = view(&reg);
    !checked(&c, &reg, &view, w).findings.is_empty()
}

//! The parts a kept form of the registry index is weighed by, over the world of `registry-cold`:
//! the read and the parse a kept entry could stand in for, the decode of one source's record in
//! each candidate encoding, and the cost of each candidate key of a source.
//!
//! Every part is a function of what the untimed setup made, so an arm times the part alone. Each
//! arm's output is 1 only where its part gave the whole of what it should, checked against an
//! answer made another way, so a part that gives a wrong answer fails validation.

use std::path::Path;
use std::process::Command;

use mockspace_registry::{Carried, RawRow, RegistryStores};
use registry_cold_world::World;
use registry_cold_world::parts::{config, parse, read};
pub use registry_cold_world::world;
use serde::{Deserialize, Serialize};
use sha2::Digest as _;

/// One source's record as the index keeps it: the raw rows its carrier read.
#[derive(Serialize, Deserialize)]
struct RowsRecord {
    rows: Vec<RawRow>,
}

/// What the setup of every arm makes: the stores, every file with its bytes, and their carried
/// reads.
pub struct Ready {
    pub stores:  RegistryStores,
    pub files:   Vec<(String, Vec<u8>)>,
    pub carried: Vec<Carried>,
}

/// The world of point `n` read and carried, in the untimed setup.
pub fn ready(n: usize) -> (&'static World, Ready) {
    let w = world(n);
    let c = config(w);
    let files = read(&c.stores);
    let carried = parse(&c.stores, &files);
    (w, Ready {
        stores: c.stores,
        files,
        carried,
    })
}

/// The read part: every file listed and read, as a load from nothing reads it.
pub fn read_all(r: &Ready) -> Vec<(String, Vec<u8>)> {
    read(&r.stores)
}

/// The parse part: every file's text carried into raw rows.
pub fn parse_all(r: &Ready) -> Vec<Carried> {
    parse(&r.stores, &r.files)
}

/// 1 where the files read are every file of the world, byte for byte.
pub fn whole_files(w: &World, files: &[(String, Vec<u8>)]) -> u64 {
    let bytes: usize = files.iter().map(|(_, b)| b.len()).sum();
    u64::from(files.len() == w.files && bytes == w.bytes)
}

/// 1 where the carried reads hold every row of the world and refused nothing.
pub fn whole_carried(w: &World, carried: &[Carried]) -> u64 {
    let rows: usize = carried.iter().map(|c| c.rows.len()).sum();
    u64::from(rows == w.rows && carried.iter().all(|c| c.refusals.is_empty()))
}

fn record(c: &Carried) -> RowsRecord {
    RowsRecord {
        rows: c.rows.clone(),
    }
}

/// Every source's record encoded as the index writes it, through `toml_edit`.
pub fn encode_toml(r: &Ready) -> Vec<String> {
    r.carried
        .iter()
        .map(|c| toml_edit::ser::to_string(&record(c)).expect("a record encodes"))
        .collect()
}

/// Every source's record encoded as JSON.
pub fn encode_json(r: &Ready) -> Vec<String> {
    r.carried
        .iter()
        .map(|c| serde_json::to_string(&record(c)).expect("a record encodes"))
        .collect()
}

/// Every source's record encoded by postcard, as bytes.
pub fn encode_postcard(r: &Ready) -> Vec<Vec<u8>> {
    r.carried
        .iter()
        .map(|c| postcard::to_allocvec(&record(c)).expect("a record encodes"))
        .collect()
}

/// The decode of every record kept through `toml_edit`.
pub fn decode_toml(records: &[String]) -> Vec<Vec<RawRow>> {
    records
        .iter()
        .map(|t| {
            toml_edit::de::from_str::<RowsRecord>(t)
                .expect("a record decodes")
                .rows
        })
        .collect()
}

/// The decode of every record kept as JSON.
pub fn decode_json(records: &[String]) -> Vec<Vec<RawRow>> {
    records
        .iter()
        .map(|t| {
            serde_json::from_str::<RowsRecord>(t)
                .expect("a record decodes")
                .rows
        })
        .collect()
}

/// The decode of every record kept by postcard.
pub fn decode_postcard(records: &[Vec<u8>]) -> Vec<Vec<RawRow>> {
    records
        .iter()
        .map(|b| {
            postcard::from_bytes::<RowsRecord>(b)
                .expect("a record decodes")
                .rows
        })
        .collect()
}

/// 1 where the decoded records are the carried reads, row for row and in order.
pub fn decoded_whole(r: &Ready, decoded: &[Vec<RawRow>]) -> u64 {
    u64::from(
        decoded.len() == r.carried.len()
            && decoded.iter().zip(&r.carried).all(|(d, c)| *d == c.rows),
    )
}

/// The blob id git gives each file's bytes, computed here: `blob <length>`, a zero byte and the
/// bytes, hashed by SHA-1 with the collision detection git applies.
pub fn key_git_blob(r: &Ready) -> Vec<[u8; 20]> {
    r.files
        .iter()
        .map(|(_, bytes)| {
            let mut h = sha1_checked::Sha1::new();
            h.update(format!("blob {}\0", bytes.len()).as_bytes());
            h.update(bytes);
            h.finalize().into()
        })
        .collect()
}

/// The SHA-256 of each file's bytes, framed by its length, as the store of saved verdicts digests.
pub fn key_sha256(r: &Ready) -> Vec<[u8; 32]> {
    r.files
        .iter()
        .map(|(_, bytes)| {
            let mut h = sha2::Sha256::new();
            h.update((bytes.len() as u64).to_le_bytes());
            h.update(bytes);
            h.finalize().into()
        })
        .collect()
}

/// What the filesystem says of each file without its bytes: its length and its modification time
/// in nanoseconds, as a key checked by the file's state on the disk would read it.
pub fn key_stat(r: &Ready) -> Vec<(u64, u128)> {
    r.files
        .iter()
        .map(|(rel, _)| {
            let meta = std::fs::symlink_metadata(r.stores.source_of(rel)).expect("a file states");
            let at = meta
                .modified()
                .expect("a modification time")
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            (meta.len(), at)
        })
        .collect()
}

fn git(dir: &Path, args: &[&str]) -> Vec<u8> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env_remove("GIT_DIR")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
    out.stdout
}

/// The tree the world's staged files make, written in the setup: what a mounted ref's commit names.
pub fn tree_of(w: &World) -> String {
    String::from_utf8(git(&w.repo, &["write-tree"]))
        .expect("a tree id")
        .trim()
        .to_string()
}

/// The blob id of every file a tree names, by one listing of the tree, as a store over a commit
/// learns each file's key without reading a byte: path and id of every blob under the registry.
pub fn key_tree(w: &World, tree: &str) -> Vec<(String, String)> {
    let out = git(&w.repo, &[
        "ls-tree",
        "-r",
        "-z",
        tree,
        "--",
        "mock/registry",
    ]);
    out.split(|b| *b == 0)
        .filter(|e| !e.is_empty())
        .filter_map(|e| {
            let e = std::str::from_utf8(e).ok()?;
            let (meta, path) = e.split_once('\t')?;
            let id = meta.split(' ').nth(2)?;
            Some((path.to_string(), id.to_string()))
        })
        .collect()
}

/// The blob id git gives the first file of the world, asked of git, so a key arm is checked
/// against git's own answer and not its own.
pub fn git_id_of_first(w: &World, r: &Ready) -> String {
    let rel = &r.files[0].0;
    let path = r.stores.source_of(rel);
    String::from_utf8(git(&w.repo, &[
        "hash-object",
        "--",
        &path.to_string_lossy(),
    ]))
    .expect("an id")
    .trim()
    .to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 1 where every file has a blob id, all differ, and the first is the id git gives that file.
pub fn whole_git_blob(w: &World, r: &Ready, ids: &[[u8; 20]], git_first: &str) -> u64 {
    let distinct: std::collections::BTreeSet<_> = ids.iter().collect();
    u64::from(ids.len() == w.files && distinct.len() == ids.len() && hex(&ids[0]) == git_first)
        & u64::from(!r.files.is_empty())
}

/// 1 where every file has a digest and all differ.
pub fn whole_sha256(w: &World, ids: &[[u8; 32]]) -> u64 {
    let distinct: std::collections::BTreeSet<_> = ids.iter().collect();
    u64::from(ids.len() == w.files && distinct.len() == ids.len())
}

/// 1 where every file was stated and the lengths sum to the world's bytes.
pub fn whole_stat(w: &World, stats: &[(u64, u128)]) -> u64 {
    let bytes: u64 = stats.iter().map(|(len, _)| *len).sum();
    u64::from(stats.len() == w.files && bytes == w.bytes as u64 && stats.iter().all(|s| s.1 > 0))
}

/// 1 where the tree names every file of the world and the first file's id is git's id of it.
pub fn whole_tree(w: &World, r: &Ready, ids: &[(String, String)], git_first: &str) -> u64 {
    let first = format!("mock/registry/{}", r.files[0].0);
    u64::from(
        ids.len() == w.files
            && ids
                .iter()
                .any(|(path, id)| *path == first && id == git_first),
    )
}

//! The two carriers of the sketch, as fixtures that write their own form.

use crate::carrier::{Header, Table, toml_of};
use crate::contract::{CarrierFixture, Spec};

fn body(s: &Spec) -> String {
    let mut out = String::new();
    if let Some(k) = &s.key {
        out.push_str(&format!("id = {}\n", toml_of(&crate::Raw::Str(k.clone()))));
    }
    for (k, v) in &s.fields {
        out.push_str(&format!("{k} = {}\n", toml_of(v)));
    }
    out
}

impl CarrierFixture for Table {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        rows.iter()
            .map(|s| format!("[[{}]]\n{}\n", s.kind, body(s)))
            .collect::<String>()
            .into_bytes()
    }

    fn unreadable(&self) -> Vec<u8> {
        b"[[every]\nid = \"a\"\n".to_vec()
    }
}

impl CarrierFixture for Header {
    fn write(&self, rows: &[Spec]) -> Vec<u8> {
        let [s] = rows else { panic!("a header carries one row") };
        format!(
            "+++\n[{}]\n{}+++\n\nThe body, which no carrier reads.\n",
            s.kind,
            body(s)
        )
        .into_bytes()
    }

    fn unreadable(&self) -> Vec<u8> {
        b"+++\n[every\n+++\n".to_vec()
    }
}

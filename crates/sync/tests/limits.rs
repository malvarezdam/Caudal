//! Los textos se recortan al límite de la base antes de guardarse, para que el
//! servidor nunca rechace una fila y la sincronización no se detenga.

use caudal_sync::memory::MemoryStore;
use caudal_sync::{MAX_TEXT_CHARS, Repository, Row, Table};
use pollster::block_on;
use serde_json::{Value, json};
use uuid::Uuid;

fn repo() -> Repository<MemoryStore> {
    block_on(Repository::open(
        MemoryStore::default(),
        Uuid::from_u128(1),
        || 1_000,
        || 1,
    ))
    .unwrap()
}

fn row(id: u128, name: &str) -> Row {
    json!({"id": Uuid::from_u128(id).to_string(), "name": name, "color": null})
        .as_object()
        .unwrap()
        .clone()
}

fn chars(value: &Value) -> usize {
    value.as_str().unwrap().chars().count()
}

#[test]
fn recorta_textos_largos_al_guardar() {
    let repo = repo();
    // "é" ocupa dos bytes: el límite cuenta caracteres, como `char_length` en Postgres.
    let long = "é".repeat(MAX_TEXT_CHARS + 10);
    let record = block_on(repo.save(Table::Tags, row(10, &long))).unwrap();
    assert_eq!(chars(&record.row["name"]), MAX_TEXT_CHARS);
    assert_eq!(record.row["color"], Value::Null);

    let generated = block_on(repo.save_generated(Table::Tags, row(11, &long)))
        .unwrap()
        .unwrap();
    assert_eq!(chars(&generated.row["name"]), MAX_TEXT_CHARS);
}

#[test]
fn no_toca_textos_dentro_del_limite() {
    let repo = repo();
    let exact = "a".repeat(MAX_TEXT_CHARS);
    let record = block_on(repo.save(Table::Tags, row(20, &exact))).unwrap();
    assert_eq!(record.row["name"], Value::String(exact));

    let record = block_on(repo.save(Table::Tags, row(21, "Café"))).unwrap();
    assert_eq!(record.row["name"], Value::String("Café".into()));
}

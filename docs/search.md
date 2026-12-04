# Deterministic search

The Rust core searches indexed preferred names, synonyms/trade names, external identifiers, InChIKeys, gene symbols, and gene identifiers. SQLite FTS5 narrows candidates; the application then applies Unicode normalization (lowercasing and removal of combining accents) and confirms that the normalized field value begins with the full query. Results do not match a word that occurs only in the middle of a field.

The current seed includes the Anvisa DCB name `quetiapina` as a Portuguese (`pt-BR`) synonym for CHEMBL716. Its source record, DCB ID and language remain in the local database; the cross-language mapping is a reviewed name mapping and is not structure-derived. See the [Anvisa source review](sources/anvisa-dcb.md). Other Portuguese names are not inferred or translated automatically.

Empty queries, control characters, input longer than 200 Unicode characters, and input with no searchable characters return typed errors. A valid query with no matches returns an empty list. At most 50 results are returned.

## Ordering

| Rank | Match |
|---:|---|
| 0 | Exact external identifier or gene identifier |
| 1 | Exact gene symbol |
| 2 | Exact preferred name |
| 3 | Exact synonym or trade name |
| 4 | Identifier prefix |
| 5 | Gene symbol prefix |
| 6 | Preferred name prefix |
| 7 | Synonym prefix |

Within each rank, normalized display name, entity type (compound before target), and source ID break ties. Each result states the field, matched text, match kind, and rank that explain its position. Multiple entities with the same name remain separate results.

Rust DTOs derive the TypeScript bindings using `ts-rs`; generated types live in `app/src/lib/types/`. Regenerate them with:

```powershell
cargo test --manifest-path crates/openpharma-core/Cargo.toml
```

Search indexes are maintained by database triggers and initialized from existing records during schema migration 5.

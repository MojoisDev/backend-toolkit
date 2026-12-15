//! Parse `CREATE TABLE` statements and diff two schemas.
use std::collections::BTreeMap;

/// table name -> (column name -> column type)
pub type Schema = BTreeMap<String, BTreeMap<String, String>>;

/// Parse the simple `CREATE TABLE name ( col type, ... );` form, one column per line.
pub fn parse(sql: &str) -> Schema {
    let mut schema = Schema::new();
    let mut current: Option<String> = None;
    for raw in sql.lines() {
        let line = raw.trim();
        let lower = line.to_lowercase();
        if let Some(rest) = lower.strip_prefix("create table ") {
            let name = rest
                .trim_end_matches('(')
                .trim()
                .trim_matches('"')
                .to_string();
            schema.entry(name.clone()).or_default();
            current = Some(name);
        } else if line.starts_with(')') {
            current = None;
        } else if let Some(table) = &current {
            let line = line.trim_end_matches(',');
            if let Some((col, ty)) = line.split_once(char::is_whitespace) {
                let col = col.trim_matches('"').to_lowercase();
                if !matches!(
                    col.as_str(),
                    "primary" | "unique" | "constraint" | "foreign" | "check"
                ) {
                    schema
                        .get_mut(table)
                        .unwrap()
                        .insert(col, ty.trim().to_lowercase());
                }
            }
        }
    }
    schema
}

/// One line per change, in a stable order.
pub fn diff(old: &Schema, new: &Schema) -> Vec<String> {
    let mut out = Vec::new();
    for t in new.keys().filter(|t| !old.contains_key(*t)) {
        out.push(format!("+ table {t}"));
    }
    for t in old.keys().filter(|t| !new.contains_key(*t)) {
        out.push(format!("- table {t}"));
    }
    for (t, new_cols) in new {
        let Some(old_cols) = old.get(t) else { continue };
        for (c, ty) in new_cols {
            match old_cols.get(c) {
                None => out.push(format!("+ column {t}.{c} {ty}")),
                Some(old_ty) if old_ty != ty => {
                    out.push(format!("~ column {t}.{c} {old_ty} -> {ty}"))
                }
                _ => {}
            }
        }
        for c in old_cols.keys().filter(|c| !new_cols.contains_key(*c)) {
            out.push(format!("- column {t}.{c}"));
        }
    }
    out
}

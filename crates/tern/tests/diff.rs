use tern::{diff, parse};

const OLD: &str =
    "CREATE TABLE users (\n  id bigint,\n  email text\n);\nCREATE TABLE legacy (\n  id int\n);";
const NEW: &str = "CREATE TABLE users (\n  id bigint,\n  email citext,\n  created_at timestamptz\n);\nCREATE TABLE orders (\n  id bigint\n);";

#[test]
fn reports_added_removed_and_changed() {
    let d = diff(&parse(OLD), &parse(NEW));
    assert_eq!(
        d,
        vec![
            "+ table orders",
            "- table legacy",
            "+ column users.created_at timestamptz",
            "~ column users.email text -> citext",
        ]
    );
}

#[test]
fn identical_schemas_have_no_changes() {
    assert!(diff(&parse(OLD), &parse(OLD)).is_empty());
}

#[test]
fn ignores_constraint_lines() {
    let s = parse("CREATE TABLE t (\n  id int,\n  PRIMARY KEY (id)\n);");
    assert_eq!(s["t"].len(), 1);
}

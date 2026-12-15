# backend-toolkit

Small open-source tools, released weekly. One Cargo workspace, one crate per tool.

| Tool | What it does |
| --- | --- |
| [`tern`](crates/tern) | Diffs two SQL schema files and prints what changed. |

## Try tern

```sh
cargo run -p tern -- diff old.sql new.sql
```

Output, one line per change; exit code 1 when the schemas differ:

```
+ table orders
- table legacy
+ column users.created_at timestamptz
~ column users.email text -> citext
```

## Adding a tool

`cargo new crates/<name>`, add a row above, and tag releases as `<name>-vX.Y.Z` (see [RELEASING.md](RELEASING.md)).

## Licence

MIT

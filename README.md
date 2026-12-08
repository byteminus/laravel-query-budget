# Laravel Query Budget

Measure how many successful SQL queries a Laravel Rust test runs in a particular
operation. Set a maximum to catch regressions such as an N+1 query loop. Failures
report counts by database connection and Rust call site. The package stores no
SQL text or binding values.

## Install

Add a dev dependency in `Cargo.toml`:

```toml
[dev-dependencies]
byteminus-laravel-query-budget = { git = "https://github.com/byteminus/laravel-query-budget", tag = "v1.0.1" }
```

The default feature enables SQLite. For PostgreSQL or MySQL, set
`default-features = false` and set `features` to `["postgres"]` or `["mysql"]`
respectively. Laravel Rust 0.2 needs at least one database driver enabled.

Register `QueryBudgetProvider` in your test app's `with_providers` callback, then
wrap the operation you want to measure:

```rust
use byteminus_laravel_query_budget::{QueryBudgetProvider, capture};
use laravel::testing::prelude::*;

fn test_app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(QueryBudgetProvider);
        })
        .create()
}

#[laravel::test(app = test_app)]
async fn simple_read_stays_within_budget() -> laravel::Result<()> {
    let (value, report) = capture(async {
        laravel::db::query!("SELECT 7").scalar::<i64>().await
    }).await;

    assert_eq!(value?, Some(7));
    report.assert_at_most(1);
    Ok(())
}
```

The test application needs a configured database connection. See the integration
tests for a standalone in-memory SQLite setup. Calls before capture starts,
failed queries, and native SQLx queries are outside this measurement. Successful
transaction-control statements count. Nested captures count their own queries
exclusively, and detached Tokio tasks are outside the originating capture.

Run `cargo test --all-targets` to verify the SQLite integration.

MIT license. A Byteminus community package.


See the package documentation for Laravel Rust integration. This release documents compatibility with the Laravel Rust 0.2 API.

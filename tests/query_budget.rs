use byteminus_laravel_query_budget::{QueryBudgetProvider, capture};
use laravel::config::database::ConnectionConfig;
use laravel::testing::prelude::*;

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            config.database.default = "budget".into();
            config
                .database
                .connections
                .insert("budget".into(), ConnectionConfig::new("sqlite::memory:"));
        })
        .with_providers(|providers| {
            providers.add(QueryBudgetProvider);
        })
        .create()
}

async fn query() -> laravel::Result<Option<i64>> {
    laravel::db::query!("SELECT 7").scalar::<i64>().await
}

#[laravel::test(app = create)]
async fn captures_framework_queries_and_returns_the_result() -> laravel::Result<()> {
    query().await?;
    let (result, report) = capture(async {
        query().await?;
        query().await
    })
    .await;

    assert_eq!(result?, Some(7));
    assert_eq!(report.total(), 2);
    let (source, count) = report.by_source().first_key_value().unwrap();
    assert_eq!(source.connection, "budget");
    assert_eq!(*count, 2);
    report.assert_at_most(2);
    Ok(())
}

#[laravel::test(app = create)]
async fn nested_scopes_do_not_double_count() -> laravel::Result<()> {
    let (result, outer) = capture(async {
        let (value, inner) = capture(query()).await;
        value?;
        assert_eq!(inner.total(), 1);
        query().await
    })
    .await;
    result?;
    assert_eq!(outer.total(), 1);
    Ok(())
}

#[laravel::test(app = create)]
#[should_panic(expected = "query budget exceeded: observed 1 with a maximum of 0")]
async fn exceeded_budget_explains_the_count() {
    let (result, report) = capture(query()).await;
    assert_eq!(result.unwrap(), Some(7));
    report.assert_at_most(0);
}

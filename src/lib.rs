//! Scoped SQL query budgets for Laravel Rust tests.
#![forbid(unsafe_code)]

use laravel::container::Container;
use laravel::foundation::ServiceProvider;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::panic::Location;

tokio::task_local! {
    static QUERIES: RefCell<QueryReport>;
}

/// Installs the query observer once per application through Laravel's provider lifecycle.
pub struct QueryBudgetProvider;

impl ServiceProvider for QueryBudgetProvider {
    async fn boot(&self, _: &Container) -> laravel::Result<()> {
        laravel::db::listen(|info| {
            let _ = QUERIES.try_with(|report| {
                let mut report = report.borrow_mut();
                let source = Source {
                    connection: info.connection.clone(),
                    location: info.location,
                };
                report.total += 1;
                *report.by_source.entry(source).or_default() += 1;
            });
        });
        Ok(())
    }
}

/// A call site and Laravel connection that accounted for one or more queries.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Source {
    pub connection: String,
    pub location: &'static Location<'static>,
}

/// Counts only. Raw query text and bindings are never retained.
#[derive(Debug, Default)]
pub struct QueryReport {
    total: usize,
    by_source: BTreeMap<Source, usize>,
}

impl QueryReport {
    pub fn total(&self) -> usize {
        self.total
    }

    pub fn by_source(&self) -> &BTreeMap<Source, usize> {
        &self.by_source
    }

    /// Fails the calling test if the total exceeds its inclusive limit.
    #[track_caller]
    pub fn assert_at_most(&self, limit: usize) {
        assert!(
            self.total <= limit,
            "query budget exceeded: observed {} with a maximum of {limit}; counts by call site: {:#?}",
            self.total,
            self.by_source
        );
    }
}

/// Counts successful queries in the current task while the supplied future runs.
/// An inner capture owns its queries exclusively. Child tasks are separate scopes.
pub async fn capture<F: Future>(operation: F) -> (F::Output, QueryReport) {
    QUERIES
        .scope(RefCell::new(QueryReport::default()), async {
            let result = operation.await;
            let report = QUERIES.with(|queries| queries.take());
            (result, report)
        })
        .await
}

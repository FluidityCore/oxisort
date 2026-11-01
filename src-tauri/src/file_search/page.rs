//! A bounded, synchronous page from the same search the UI streams.

use std::sync::atomic::AtomicBool;

use oxisort_core::SearchLayout;

use super::{Filters, Root, SearchHit, SearchOptions, SearchSummary, build_matcher, search};
use crate::error::CommandError;

pub struct SearchPage {
    pub hits: Vec<SearchHit>,
    pub summary: SearchSummary,
    pub next_offset: Option<usize>,
}

/// Searches up to the engine's hit limit, returning only the requested page.
pub fn search_page(
    roots: &[Root],
    options: &SearchOptions,
    layout: &SearchLayout,
    offset: usize,
    limit: usize,
) -> Result<SearchPage, CommandError> {
    let matcher = build_matcher(options)?;
    let filters = Filters::new(options, layout);
    let mut hits = Vec::new();
    let summary = search(
        roots,
        &matcher,
        &filters,
        &AtomicBool::new(false),
        &mut |batch| {
            hits.extend(batch);
            true
        },
    );
    let total = hits.len();
    let hits: Vec<_> = hits.into_iter().skip(offset).take(limit).collect();
    let next = offset.saturating_add(hits.len());
    Ok(SearchPage {
        hits,
        summary,
        next_offset: (next < total).then_some(next),
    })
}

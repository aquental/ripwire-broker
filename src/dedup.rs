//! Removes repeated symbols, bodies, tests and limitations (RF-06). Entries must already be
//! in priority order: the first occurrence wins.

use crate::normalize::Entry;
use std::collections::HashSet;

/// A repeated entry goes. An item that is new but whose body already went out stays, without
/// its body: two different symbols may well share one (`fn default() -> Self { Self::new() }`),
/// and RF-06 forbids repeating the body, not naming the second symbol.
pub fn dedup(entries: Vec<Entry>) -> Vec<Entry> {
    let mut seen: HashSet<String> = HashSet::new();
    // Named code symbols occupy a line against later anonymous or documentation entries, but
    // not against another named code symbol on that line (D-205 PA-1).
    let mut occupied_locs: HashSet<String> = HashSet::new();
    entries
        .into_iter()
        .filter_map(|mut e| {
            let (identity, body, loc, named_code) = keys(&e);
            if identity.iter().any(|k| seen.contains(k)) {
                return None;
            }
            if !named_code
                && loc
                    .as_ref()
                    .is_some_and(|k| seen.contains(k) || occupied_locs.contains(k))
            {
                return None;
            }
            seen.extend(identity);
            if let Some(loc) = loc {
                if named_code {
                    occupied_locs.insert(loc);
                } else {
                    seen.insert(loc);
                }
            }
            if let (Some(body), Entry::Item(_, i)) = (body, &mut e)
                && !seen.insert(body)
            {
                i.content = None;
            }
            Some(e)
        })
        .collect()
}

/// What makes an entry the same as another, its body's key when it has one, the line it
/// occupies, and whether that line is claimed only against anonymous or documentation entries.
fn keys(e: &Entry) -> (Vec<String>, Option<String>, Option<String>, bool) {
    match e {
        Entry::Item(_, i) => {
            let named_code = i.kind == "symbol" && i.symbol.is_some();
            let k = match &i.symbol {
                Some(sym) => vec![format!("sym:{}::{sym}", i.path)],
                None => vec![format!("file:{}:{:?}", i.path, i.line)],
            };
            let loc = i.line.map(|line| format!("loc:{}:{line}", i.path));
            let body = i
                .content
                .as_ref()
                .map(|c| format!("body:{}", c.untrusted_repository_data.trim()));
            (k, body, loc, named_code)
        }
        Entry::Test(_, t) => (vec![format!("test:{}", t.path)], None, None, false),
        // The message is part of a risk: two regressions of one symbol are two risks.
        Entry::Risk(_, r) => (
            vec![format!(
                "risk:{}:{:?}:{:?}:{}",
                r.kind, r.path, r.symbol, r.message
            )],
            None,
            None,
            false,
        ),
        Entry::Limitation(l) => (
            vec![format!("lim:{}:{}", l.kind, l.detail)],
            None,
            None,
            false,
        ),
    }
}

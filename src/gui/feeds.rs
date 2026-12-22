//! Retain just the two lists of the last source. Covers use the existing texture cache.
use super::{SearchResult, SuggestKind};
use std::time::{Duration, Instant};

const MAX_AGE: Duration = Duration::from_secs(5 * 60);

#[derive(Default)]
pub(super) struct Feeds {
    source: String,
    popular: Feed,
    latest: Feed,
    serial: u64,
}

#[derive(Default)]
pub(super) struct Feed {
    pub items: Vec<SearchResult>,
    pub error: Option<String>,
    pub page: usize,
    pub has_more: bool,
    pub pending: Option<u64>,
    fetched: Option<Instant>,
}

impl Feeds {
    pub fn loading(&self) -> bool {
        self.popular.pending.is_some() || self.latest.pending.is_some()
    }

    pub fn list(&mut self, kind: SuggestKind) -> &mut Feed {
        match kind {
            SuggestKind::Popular => &mut self.popular,
            SuggestKind::Latest => &mut self.latest,
        }
    }

    pub fn begin(
        &mut self,
        source: &str,
        kind: SuggestKind,
        page: usize,
        refresh: bool,
        now: Instant,
    ) -> Option<u64> {
        if self.source != source {
            self.source = source.to_owned();
            self.popular = Feed::default();
            self.latest = Feed::default();
        }
        let list = self.list(kind);
        if list.pending.is_some()
            || (page == 1
                && !refresh
                && list
                    .fetched
                    .is_some_and(|t| now.duration_since(t) < MAX_AGE))
        {
            return None;
        }
        self.serial += 1;
        let serial = self.serial;
        let list = self.list(kind);
        list.pending = Some(serial);
        list.error = None;
        Some(serial)
    }

    pub fn complete(
        &mut self,
        kind: SuggestKind,
        generation: u64,
        page: usize,
        script: bool,
        result: Result<Vec<SearchResult>, String>,
        now: Instant,
    ) {
        let list = self.list(kind);
        if list.pending != Some(generation) {
            return;
        }
        list.pending = None;
        match result {
            Ok(items) => {
                if page == 1 {
                    list.has_more = !items.is_empty() && !script;
                    list.items = items;
                    list.fetched = Some(now);
                } else {
                    let before = list.items.len();
                    for item in items {
                        if !list.items.iter().any(|known| known.url == item.url) {
                            list.items.push(item);
                        }
                    }
                    list.has_more = list.items.len() > before;
                }
                list.page = page;
            }
            Err(message) => {
                // Keep the last good page on screen. Retry the failed page, including page one.
                list.error = Some(message);
                list.has_more = false;
                list.page = page - 1;
                if page == 1 {
                    list.fetched = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SuggestKind::{Latest, Popular};
    fn results(url: &str) -> Result<Vec<SearchResult>, String> {
        Ok(vec![SearchResult {
            url: url.into(),
            title: url.into(),
            thumbnail: String::new(),
            author: String::new(),
        }])
    }

    #[test]
    fn alternating_tabs_reuses_pending_and_completed_requests() {
        let mut feeds = Feeds::default();
        let now = Instant::now();
        let a = feeds.begin("A", Popular, 1, false, now).unwrap();
        let b = feeds.begin("A", Latest, 1, false, now).unwrap();
        assert!(feeds.begin("A", Popular, 1, false, now).is_none());
        feeds.complete(Latest, b, 1, false, results("new"), now);
        feeds.complete(Popular, a, 1, false, results("top"), now);
        for kind in [Latest, Popular, Latest, Popular] {
            assert!(feeds
                .begin("A", kind, 1, false, now + Duration::from_secs(299))
                .is_none());
        }
        assert_eq!(feeds.list(Popular).items[0].url, "top");
        assert_eq!(feeds.list(Latest).items[0].url, "new");
        assert!(feeds.begin("A", Popular, 1, true, now).is_some());
        assert!(feeds.begin("A", Latest, 1, false, now + MAX_AGE).is_some());
    }

    #[test]
    fn wrong_source_and_failed_responses_do_not_poison_cache() {
        let mut feeds = Feeds::default();
        let t = Instant::now();
        let a = feeds.begin("A", Popular, 1, false, t).unwrap();
        let b = feeds.begin("B", Popular, 1, false, t).unwrap();
        feeds.complete(Popular, a, 1, false, results("wrong"), t);
        assert_eq!(feeds.list(Popular).pending, Some(b));
        feeds.complete(Popular, b, 1, false, Err("offline".into()), t);
        let c = feeds.begin("B", Popular, 1, false, t).unwrap();
        feeds.complete(Popular, c, 1, false, results("right"), t);
        let d = feeds.begin("B", Popular, 2, false, t).unwrap();
        feeds.complete(Popular, d, 2, false, results("right"), t);
        assert!(!feeds.list(Popular).has_more);
        assert_eq!(feeds.list(Popular).items.len(), 1);
        assert_eq!(feeds.list(Popular).items[0].url, "right");
    }
}

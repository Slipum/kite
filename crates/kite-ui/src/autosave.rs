use std::time::{Duration, Instant};

/// How long a change waits before autosave writes it.
pub const DELAY: Duration = Duration::from_secs(1);

/// Decides whether it is time to autosave a tab.
///
/// `since` remembers when the tab first became dirty. A clean tab resets it;
/// a dirty one is due once it has been dirty for [`DELAY`].
pub fn is_due(dirty: bool, since: &mut Option<Instant>, now: Instant) -> bool {
    if !dirty {
        *since = None;
        return false;
    }
    let started = *since.get_or_insert(now);
    now.duration_since(started) >= DELAY
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clean_tab_is_never_due_and_resets_the_timer() {
        let now = Instant::now();
        let mut since = Some(now);
        assert!(!is_due(false, &mut since, now + DELAY * 5));
        assert!(since.is_none());
    }

    #[test]
    fn a_tab_that_just_became_dirty_waits() {
        let now = Instant::now();
        let mut since = None;
        assert!(!is_due(true, &mut since, now));
        assert_eq!(since, Some(now));
    }

    #[test]
    fn a_tab_is_due_after_the_delay() {
        let now = Instant::now();
        let mut since = Some(now);
        assert!(!is_due(
            true,
            &mut since,
            (now + DELAY).checked_sub(Duration::from_millis(1)).unwrap()
        ));
        assert!(is_due(true, &mut since, now + DELAY));
    }

    #[test]
    fn the_timer_keeps_its_start_while_the_tab_stays_dirty() {
        let now = Instant::now();
        let mut since = None;
        is_due(true, &mut since, now);
        is_due(true, &mut since, now + Duration::from_millis(500));
        assert_eq!(since, Some(now));
    }
}

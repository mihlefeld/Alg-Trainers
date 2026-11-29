use crate::models::RecapProgress;
use serde_json::Value;
use std::collections::BTreeSet;

pub const MIN_SELECTED_ALGS: usize = 11;
pub const MIN_COMPLETED_ALGS: usize = 3;

pub fn save_enabled(settings: &Value) -> bool {
    settings
        .get("saveRecapProgress")
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

pub fn completed(progress: &RecapProgress) -> usize {
    progress
        .selected
        .len()
        .saturating_sub(progress.remaining.len() + 1)
}

pub fn is_eligible(progress: &RecapProgress) -> bool {
    progress.selected.len() >= MIN_SELECTED_ALGS && completed(progress) >= MIN_COMPLETED_ALGS
}

pub fn is_valid_for_selection(progress: &RecapProgress, selected: &[String]) -> bool {
    if selected.is_empty() || progress.current_case.is_empty() {
        return false;
    }
    let expected = selected.iter().cloned().collect::<BTreeSet<_>>();
    let selected_snapshot = progress.selected.iter().cloned().collect::<BTreeSet<_>>();
    let queue = std::iter::once(progress.current_case.clone())
        .chain(progress.remaining.iter().cloned())
        .collect::<BTreeSet<_>>();
    expected == selected_snapshot
        && selected_snapshot.len() == progress.selected.len()
        && queue.len() == progress.remaining.len() + 1
        && queue.is_subset(&expected)
}

pub fn same_selection(left: &[String], right: &[String]) -> bool {
    left.iter().cloned().collect::<BTreeSet<_>>() == right.iter().cloned().collect::<BTreeSet<_>>()
}

pub fn resume_progress(
    stored: Option<RecapProgress>,
    selected: &[String],
    settings: &Value,
) -> Option<RecapProgress> {
    stored.filter(|progress| {
        save_enabled(settings)
            && is_eligible(progress)
            && is_valid_for_selection(progress, selected)
    })
}

pub fn paused_progress(
    stored: Option<RecapProgress>,
    selected: &[String],
) -> Option<RecapProgress> {
    stored.filter(|progress| is_valid_for_selection(progress, selected))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn progress(completed: usize, total: usize) -> RecapProgress {
        let selected = (0..total)
            .map(|index| index.to_string())
            .collect::<Vec<_>>();
        RecapProgress {
            current_case: selected[completed].clone(),
            remaining: selected[completed + 1..].to_vec(),
            selected,
        }
    }

    #[test]
    fn recap_requires_three_completions_and_more_than_ten_selected() {
        assert!(is_eligible(&progress(3, 11)));
        assert!(!is_eligible(&progress(2, 11)));
        assert!(!is_eligible(&progress(3, 10)));
    }

    #[test]
    fn recap_resumes_only_for_the_same_selection() {
        let saved = progress(3, 11);
        assert!(resume_progress(Some(saved.clone()), &saved.selected, &json!({})).is_some());

        let mut changed = saved.selected.clone();
        changed.pop();
        assert!(resume_progress(Some(saved), &changed, &json!({})).is_none());
    }

    #[test]
    fn recap_resume_respects_setting() {
        let saved = progress(3, 11);
        assert!(resume_progress(
            Some(saved),
            &(0..11).map(|index| index.to_string()).collect::<Vec<_>>(),
            &json!({"saveRecapProgress": false})
        )
        .is_none());
    }
}

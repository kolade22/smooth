//! When the battery is worth mentioning.

const LOW: u8 = 20;
const FULL_ENOUGH: u8 = 80;
/// How far the level has to move back before the same thing is said again.
const SLACK: u8 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    Low,
    Charged,
}

/// What to say now, if anything. `said` remembers the last alert, so that each is given once.
pub fn alert(said: &mut Option<Alert>, percent: u8, plugged: bool) -> Option<Alert> {
    let over = match *said {
        Some(Alert::Low) => plugged || percent >= LOW + SLACK,
        Some(Alert::Charged) => !plugged || percent <= FULL_ENOUGH - SLACK,
        None => false,
    };
    if over {
        *said = None;
    }
    let due = match plugged {
        false if percent <= LOW => Alert::Low,
        true if percent >= FULL_ENOUGH => Alert::Charged,
        _ => return None,
    };
    (said.replace(due) != Some(due)).then_some(due)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_alert_is_given_once() {
        let mut said = None;
        assert_eq!(alert(&mut said, 21, false), None);
        assert_eq!(alert(&mut said, 20, false), Some(Alert::Low));
        assert_eq!(alert(&mut said, 19, false), None);
        // A level that wavers does not repeat it.
        assert_eq!(alert(&mut said, 21, false), None);
        assert_eq!(alert(&mut said, 20, false), None);
        assert_eq!(alert(&mut said, 20, true), None);
        assert_eq!(alert(&mut said, 80, true), Some(Alert::Charged));
        assert_eq!(alert(&mut said, 100, true), None);
        assert_eq!(alert(&mut said, 20, false), Some(Alert::Low));
    }
}

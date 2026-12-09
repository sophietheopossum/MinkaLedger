//! How well what is typed into a search matches a text, for the window's
//! two searches: the account picker's (`kit::pickers::ranked`) and the
//! rules' (`rules::model::items`). Each ranks what it finds in tiers of its
//! own, made of these, best first, and keeps within a tier the order it
//! was given ([`ranked`]): a row moves between keystrokes only when its
//! tier changes.
//!
//! What is typed is looked for without case, with the spaces around it
//! left out, and as one string, a space in it included ("car t"). A word
//! starts where a text starts and after any character that is not a letter
//! or a digit: "card" starts a word of "Credit card" and of "(card)", and
//! is only inside "Discard" (Sophie's pick, 9/12/2026: what matches still
//! matches, and what matches better comes first).

/// What is searched for: what was typed, in lower case, without the
/// spaces around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query(String);

/// How a text has the query in it, best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Found {
    /// The text is the query.
    Whole,
    /// The text starts with it.
    Start,
    /// A word of the text, after its first, starts with it.
    Word,
    /// It is inside a word, and starts none.
    Inside,
}

impl Found {
    /// Whether a word of the text starts with the query, its first or
    /// another.
    pub fn starts_a_word(self) -> bool {
        self <= Found::Word
    }
}

impl Query {
    pub fn new(typed: &str) -> Query {
        Query(typed.trim().to_lowercase())
    }

    /// Whether nothing is searched for: nothing typed, or spaces only.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How `text` has the query in it, or none when it has not; none for
    /// a query of nothing.
    pub fn found_in(&self, text: &str) -> Option<Found> {
        let query = self.0.as_str();
        if query.is_empty() {
            return None;
        }
        let text = text.to_lowercase();
        if text == query {
            return Some(Found::Whole);
        }
        if text.starts_with(query) {
            return Some(Found::Start);
        }
        let mut inside = false;
        for (at, _) in text.char_indices().skip(1) {
            if text[at..].starts_with(query) {
                if text[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|before| !before.is_alphanumeric())
                {
                    return Some(Found::Word);
                }
                inside = true;
            }
        }
        inside.then_some(Found::Inside)
    }
}

/// What `tier` keeps of `items`, best first: those it puts in tier 0,
/// then those in tier 1, and so on, each tier in the order the items were
/// given. An item it puts in none is left out.
pub fn ranked<T>(items: impl IntoIterator<Item = T>, tier: impl Fn(&T) -> Option<usize>) -> Vec<T> {
    let mut found: Vec<(usize, T)> = items
        .into_iter()
        .filter_map(|item| tier(&item).map(|at| (at, item)))
        .collect();
    // A stable sort: within a tier, the order given.
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_is_the_text_starts_it_starts_a_word_of_it_or_is_inside_one() {
        let q = Query::new("  CARD ");
        assert_eq!(q, Query::new("card"));
        assert_eq!(q.found_in("Card"), Some(Found::Whole));
        assert_eq!(q.found_in("Cardiff"), Some(Found::Start));
        assert_eq!(q.found_in("Credit card"), Some(Found::Word));
        // After any character that is not a letter or a digit.
        for text in ["Visa (card)", "bus-card", "x.card", "Joint/card", "a_card"] {
            assert_eq!(q.found_in(text), Some(Found::Word), "{text}");
        }
        assert_eq!(q.found_in("Discard"), Some(Found::Inside));
        assert_eq!(q.found_in("2card"), Some(Found::Inside));
        // A word that starts it later beats where it is inside first.
        assert_eq!(q.found_in("Discard card"), Some(Found::Word));
        assert_eq!(q.found_in("Cash"), None);
        // One string, a space in it included.
        let car_t = Query::new("car t");
        assert_eq!(car_t.found_in("Car tax"), Some(Found::Start));
        assert_eq!(car_t.found_in("My car tax"), Some(Found::Word));
        assert_eq!(car_t.found_in("Car insurance tax"), None);
        // Letters beyond ASCII are letters.
        assert_eq!(Query::new("fe").found_in("Café"), None);
        assert_eq!(Query::new("é").found_in("Café"), Some(Found::Inside));
        assert_eq!(Query::new("abroad").found_in("Cafés abroad"), Some(Found::Word));
        // Nothing typed is found nowhere: the searches show everything then.
        assert!(Query::new("   ").is_empty());
        assert_eq!(Query::new("").found_in("Card"), None);
        assert!(Found::Word.starts_a_word() && !Found::Inside.starts_a_word());
    }

    #[test]
    fn ranked_keeps_the_order_given_within_a_tier() {
        let items = ["b1", "a1", "c", "b2", "a2"];
        let tier = |item: &&str| match item.as_bytes()[0] {
            b'a' => Some(0),
            b'b' => Some(1),
            _ => None,
        };
        assert_eq!(ranked(items, tier), ["a1", "a2", "b1", "b2"]);
        assert!(ranked(Vec::<&str>::new(), tier).is_empty());
    }
}

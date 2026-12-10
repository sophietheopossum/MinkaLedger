//! The rules panel: what it makes of `series.review` (`model`), read from
//! what a throwaway book answers through `minka_ledger::Book`, and the
//! panel itself in a window with no GPU over such a book, which writes
//! down what it is asked, and over the fake core process.

use super::model::*;
use super::*;
use crate::core::tests::{
    Scratch, book as named_book, fake_program, holding, quoted, scratch, scripted,
};
use crate::core::{Core, answered_by};
use crate::frame::tests::{NONE, Open, Throwaway, token};
use crate::frame::{HEIGHT, WIDTH, root};
use crate::kit::focus::has_the_keys;
use crate::kit::messages::Said;
use crate::kit::tip::card_at;
use crate::model::rank::Query;
use crate::model::reply::{Group, Review};
use crate::model::tests::scales as scales_of;
use crate::shot::{MoreRules, more_rules_in};
use crate::state::tests::{Asked, asked_for, heard_all};
use crate::theme::{GROUND, LINE, RED, install};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use minka_ipc::fake::until;
use serde_json::{Value, json};

/// The day the tests are as of.
pub(crate) fn today() -> NaiveDate {
    day(2026, 12, 5)
}

pub(crate) fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("EUR", 2)])
}

/// A throwaway book, seeded as the pictures' is, with the rules the rules
/// pictures add ([`more_rules_in`]), written straight to the book.
pub(crate) fn booked(name: &str) -> (Throwaway, MoreRules) {
    let t = Throwaway::seeded(name);
    let made = more_rules_in(
        &mut |method: &str, params: Value| {
            t.book
                .borrow_mut()
                .call(method, params)
                .map_err(|e| e.message)
        },
        today(),
    )
    .unwrap();
    (t, made)
}

/// What `t` answers to `series.review` as of 5/12/2026.
pub(crate) fn review_of(t: &Throwaway) -> Value {
    t.call(reply::REVIEW, json!({ "as_of": "2026-12-05" }))
}

/// The same, read.
pub(crate) fn read(t: &Throwaway) -> Review {
    reply::review(&review_of(t)).unwrap()
}

/// The book's own rule named `name`.
pub(crate) fn rule<'a>(review: &'a Review, name: &str) -> &'a Rule {
    review
        .rules
        .iter()
        .find(|rule| rule.description == name)
        .unwrap_or_else(|| panic!("no rule {name}"))
}

/// The keys of `items`, in their order.
fn keys(items: &[Item]) -> Vec<String> {
    items.iter().map(|item| item.key().to_owned()).collect()
}

/// The names of the rules among `items`, in their order.
fn names(items: &[Item]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Rule(row) => Some(row.rule.description.clone()),
            _ => None,
        })
        .collect()
}

// ---- the reader and the list, over what a book answers ----

#[test]
fn the_reader_reads_what_a_book_answers_to_series_review() {
    let (t, made) = booked("rules-reader");
    let review = read(&t);
    assert_eq!(review.as_of, today());
    // Of the book's own: the rent, the chain, the phone and the salary
    // run or have yet to start, and the gym has ended; one what-if cancels
    // the rent, the other replaces it.
    let groups: Vec<(&str, Group)> = review
        .rules
        .iter()
        .map(|rule| (rule.description.as_str(), rule.group))
        .collect();
    assert_eq!(groups.len(), 5, "{groups:?}");
    for (name, group) in [
        ("Rent", Group::NotStarted),
        ("Card top-up", Group::NotStarted),
        ("Phone", Group::Running),
        ("Salary", Group::Running),
        ("Gym", Group::Ended),
    ] {
        assert!(groups.contains(&(name, group)), "{name}: {groups:?}");
    }
    let phone = rule(&review, "Phone");
    assert_eq!(phone.parts.len(), 2);
    assert_eq!(phone.parts[0].ids, [phone.lineage_id]);
    assert_eq!(phone.parts[0].amounts, [2_500]);
    assert_eq!(phone.parts[1].dtstart, day(2027, 3, 20));
    assert_eq!(phone.current.dtstart, day(2027, 3, 20));
    assert_ne!(
        phone.current.ids,
        [phone.lineage_id],
        "the newest part is a series of its own"
    );
    assert_eq!(phone.current.hops[0].amount_minor, Some(3_000));
    assert_eq!(phone.direction, Direction::Out);
    assert!(phone.two_leg);
    assert_eq!(phone.currency.as_deref(), Some("GBP"));
    assert_eq!(phone.recorded.count, 2);
    assert_eq!(
        phone.recorded.last.as_ref().map(|last| last.occurrence_on),
        Some(day(2026, 11, 20))
    );
    let adjusted: Vec<(NaiveDate, &str)> = phone
        .overrides
        .iter()
        .map(|o| (o.occurrence_on, o.action.as_str()))
        .collect();
    assert_eq!(
        adjusted,
        [(day(2027, 1, 20), "skip"), (day(2027, 2, 20), "amend")]
    );
    assert_eq!(phone.overrides[1].amounts, [Some(2_800)]);
    assert_eq!(phone.overrides[1].description.as_deref(), Some("roaming"));
    assert_eq!(phone.next[0].value_on, day(2026, 12, 20));
    let salary = rule(&review, "Salary");
    assert_eq!(salary.direction, Direction::In);
    assert_eq!(
        salary
            .due
            .iter()
            .map(|slot| slot.value_on)
            .collect::<Vec<_>>(),
        [day(2026, 12, 4)]
    );
    assert_eq!(salary.current.weekend_rule, "before");
    assert_eq!(
        (salary.next_12m.count, salary.next_12m.monthly_minor),
        (13, -270_833)
    );
    let gym = rule(&review, "Gym");
    assert_eq!(gym.current.until_on, Some(day(2026, 10, 5)));
    assert_eq!(gym.recorded.count, 3);
    assert!(gym.next.is_empty());
    let top_up = rule(&review, "Card top-up");
    assert_eq!(top_up.chain_len, Some(2));
    assert_eq!(top_up.current.hops.len(), 2);
    let rent = rule(&review, "Rent");
    assert_eq!(rent.lineage_id, made.rent);
    assert_eq!(rent.parts.len(), 2);
    assert_eq!(
        rent.cancelled_in
            .iter()
            .map(|c| c.scenario.as_str())
            .collect::<Vec<_>>(),
        ["Live with family"]
    );
    // The what-ifs: the cheaper rent in its own, and the cancel.
    let what_ifs: Vec<(&str, usize, usize)> = review
        .what_if
        .iter()
        .map(|w| (w.name.as_str(), w.rules.len(), w.cancels.len()))
        .collect();
    assert_eq!(
        what_ifs,
        [("A cheaper flat", 1, 0), ("Live with family", 0, 1)]
    );
    let cheaper = &review.what_if[0].rules[0];
    assert_eq!(cheaper.description, "Cheaper rent");
    assert_eq!(cheaper.scenario.as_deref(), Some("A cheaper flat"));
    assert_eq!(
        cheaper
            .replaces
            .as_ref()
            .and_then(|r| r.description.as_deref()),
        Some("Rent")
    );
    assert_eq!(review.what_if[1].cancels[0].target, "Rent");
    // The card's minimum payment and its interest.
    assert_eq!(review.card_rules.len(), 1);
    let card = &review.card_rules[0];
    assert_eq!(
        (
            card.account.as_str(),
            card.from_account.as_str(),
            card.amount_kind.as_str()
        ),
        ("Card", "Current", "pct_of_statement")
    );
    assert_eq!(
        (card.pct.as_deref(), card.floor_minor),
        (Some("3"), Some(2_500))
    );
    assert_eq!(card.due_offset_days, Some(25));
    assert_eq!(review.interest_rules.len(), 1);
    let interest = &review.interest_rules[0];
    assert_eq!(
        (interest.account.as_str(), interest.counter_account.as_str()),
        ("Card", "Card interest")
    );
    assert!(interest.grace_period);
    assert_eq!(
        interest
            .rate_in_force
            .as_ref()
            .and_then(|r| r.quoted.as_deref()),
        Some("24.9")
    );
    // Before its first statement, no rate is in force: a warning.
    let early = reply::review(&t.call(reply::REVIEW, json!({ "as_of": "2026-11-01" }))).unwrap();
    assert_eq!(early.interest_rules[0].rate_in_force, None);
    assert_eq!(
        early.interest_rules[0].warning.as_deref(),
        Some("no rate in force on 1/11/2026: the forecast leaves it out")
    );
    // The totals the chips count.
    let totals = review.totals;
    assert_eq!(
        (totals.running, totals.not_started, totals.ended),
        (2, 2, 1)
    );
    assert_eq!((totals.what_if, totals.cancels), (1, 1));
    assert_eq!((totals.changed, totals.no_end), (2, 4));
    assert_eq!((totals.card_rules, totals.interest_rules), (1, 1));
    assert_eq!(
        review
            .monthly
            .iter()
            .map(|m| m.currency.as_str())
            .collect::<Vec<_>>(),
        ["GBP"]
    );
}

#[test]
fn an_answer_that_is_not_a_review_does_not_read() {
    let (t, _) = booked("rules-unread");
    assert!(reply::review(&json!([])).is_err());
    let mut answer = review_of(&t);
    answer["rules"][0]["group"] = json!("paused");
    assert!(reply::review(&answer).is_err(), "a group it does not know");
    let mut answer = review_of(&t);
    answer["totals"] = json!(null);
    assert!(reply::review(&answer).is_err());
}

#[test]
fn each_filter_counts_what_the_book_says_and_none_before_it_answers() {
    // :253-259, :435.
    let (t, _) = booked("rules-counts");
    let review = read(&t);
    let labels: Vec<String> = Filter::ALL
        .iter()
        .map(|filter| filter.label(Some(&review.totals)))
        .collect();
    assert_eq!(
        labels,
        ["all", "no end date 4", "changed 2", "ended 1", "what-if 2"]
    );
    let before: Vec<String> = Filter::ALL
        .iter()
        .map(|filter| filter.label(None))
        .collect();
    assert_eq!(
        before,
        ["all", "no end date 0", "changed 0", "ended 0", "what-if 0"]
    );
    // The counts are the book's, and are what each filter then shows.
    let shown = |filter: Filter| {
        let items = items(&review, filter, "", false, &scales());
        names(&items).len() as i64
            + items
                .iter()
                .filter(|item| matches!(item, Item::Cancel { .. }))
                .count() as i64
    };
    for filter in [
        Filter::NoEnd,
        Filter::Changed,
        Filter::Ended,
        Filter::WhatIf,
    ] {
        assert_eq!(
            Some(shown(filter)),
            filter.count(&review.totals),
            "{filter:?}"
        );
    }
}

#[test]
fn the_list_is_grouped_and_ordered_as_the_qmls_and_ended_rules_fold() {
    // :262-302.
    let (t, _) = booked("rules-items");
    let review = read(&t);
    let all = items(&review, Filter::All, "", false, &scales());
    let lineage = |name: &str| rule(&review, name).lineage_id;
    let (flat, family) = (review.what_if[0].scenario_id, review.what_if[1].scenario_id);
    let cancel = review.what_if[1].cancels[0].id;
    let cheaper = review.what_if[0].rules[0].lineage_id;
    let card = review.card_rules[0].id;
    let interest = review.interest_rules[0].id;
    let live: Vec<String> = review
        .rules
        .iter()
        .filter(|rule| rule.group != Group::Ended)
        .map(|rule| format!("r{}", rule.lineage_id))
        .collect();
    let mut expected = vec!["h-live".to_owned()];
    expected.extend(live.clone());
    expected.extend([
        "h-ended".to_owned(),
        format!("h-w{flat}"),
        format!("w{cheaper}"),
        format!("h-w{family}"),
        format!("c{cancel}"),
        "h-card".to_owned(),
        format!("p{card}"),
        format!("i{interest}"),
    ]);
    assert_eq!(keys(&all), expected);
    assert!(matches!(
        &all[0],
        Item::Header { text, .. } if text == "RUNNING AND NOT YET STARTED · 4"
    ));
    let ended = all.iter().find(|item| item.key() == "h-ended").unwrap();
    assert!(matches!(
        ended,
        Item::Header { text, toggles: Some(false), .. } if text == "ENDED · 1"
    ));
    // Opened, the gym shows under it.
    let open = items(&review, Filter::All, "", true, &scales());
    let at = keys(&open).iter().position(|key| key == "h-ended").unwrap();
    assert_eq!(keys(&open)[at + 1], format!("r{}", lineage("Gym")));
    assert!(matches!(
        &open[at],
        Item::Header { text, toggles: Some(true), .. } if text == "ENDED · 1"
    ));
    // "ended" alone: no header for the rest, and its own neither folds nor
    // has an arrow.
    let only = items(&review, Filter::Ended, "", false, &scales());
    assert_eq!(
        keys(&only),
        ["h-ended".to_owned(), format!("r{}", lineage("Gym"))]
    );
    assert!(matches!(
        &only[0],
        Item::Header { text, toggles: None, .. } if text == "ENDED · 1"
    ));
    // The what-ifs alone, purple headers and all.
    let what_if = items(&review, Filter::WhatIf, "", false, &scales());
    assert_eq!(
        keys(&what_if),
        [
            format!("h-w{flat}"),
            format!("w{cheaper}"),
            format!("h-w{family}"),
            format!("c{cancel}"),
        ]
    );
    assert!(matches!(
        &what_if[0],
        Item::Header { text, what_if: true, .. } if text == "WHAT-IF · A cheaper flat"
    ));
    assert!(matches!(
        &what_if[3],
        Item::Cancel { text, .. } if text == "− cancels Rent · undone by deleting the what-if"
            || text.starts_with("− cancels Rent · ")
    ));
}

#[test]
fn a_search_finds_a_rule_by_its_name_its_schedule_and_its_accounts() {
    // :237-252.
    let (t, _) = booked("rules-search");
    let review = read(&t);
    let found =
        |filter: Filter, search: &str| names(&items(&review, filter, search, true, &scales()));
    assert_eq!(found(Filter::All, "  PHONE "), ["Phone"]);
    // By an account it visits.
    let mut groceries = found(Filter::All, "groceries");
    groceries.sort();
    assert_eq!(groceries, ["Gym", "Phone"]);
    // By its rule, and by part of a name, which "rent" is of every rule
    // that visits Current, as in the QML; within each group, the rent
    // first, whose name it is (Sophie's pick, 9/12/2026).
    assert_eq!(found(Filter::All, "bymonthday=15"), ["Card top-up"]);
    assert_eq!(found(Filter::All, "cheaper"), ["Cheaper rent"]);
    assert_eq!(
        found(Filter::All, "rent"),
        [
            "Rent",
            "Card top-up",
            "Phone",
            "Salary",
            "Gym",
            "Cheaper rent"
        ]
    );
    // Under a filter, only what the filter shows.
    assert_eq!(found(Filter::Changed, "rent"), ["Rent", "Phone"]);
    assert_eq!(found(Filter::NoEnd, "gym"), [""; 0]);
    assert_eq!(found(Filter::All, "nothing like it"), [""; 0]);
    // What a what-if cancels shows whatever is searched for, as in the QML.
    let cancels = items(&review, Filter::All, "nothing like it", false, &scales())
        .into_iter()
        .filter(|item| matches!(item, Item::Cancel { .. }))
        .count();
    assert_eq!(cancels, 1);
}

#[test]
fn what_a_search_finds_is_ranked_by_how_well_it_matches_in_the_lists_order_within_a_tier() {
    // Sophie's pick, 9/12/2026: what matches still matches; the name
    // first, then the accounts, then the schedule, then the query inside
    // a word.
    let (t, _) = booked("rules-ranked");
    let id = |name: &str| {
        t.call("account.list", json!({}))
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == name)
            .and_then(|a| a["id"].as_i64())
    };
    t.call(
        "account.create",
        json!({ "name": "Car fund", "kind": "asset", "currency": "GBP" }),
    );
    let (current, groceries, fund) = (id("Current"), id("Groceries"), id("Car fund"));
    let made = |name: &str, rrule: &str, to: Option<i64>| {
        t.call(
            "series.create",
            json!({
                "description": name, "rrule": rrule, "dtstart": "2027-03-15",
                "postings": [
                    { "account_id": current, "amount_minor": -1_000, "role": "primary" },
                    { "account_id": to, "amount_minor": 1_000, "role": "balancing" },
                ],
            }),
        );
    };
    made("Scar removal", "FREQ=MONTHLY;BYMONTHDAY=15", groceries);
    made("Old car loan", "FREQ=MONTHLY;BYMONTHDAY=15", groceries);
    made("Top-up", "FREQ=MONTHLY;BYMONTHDAY=15", fund);
    made("Car tax", "FREQ=YEARLY", groceries);
    let review = read(&t);
    let tier = |name: &str, typed: &str| found(rule(&review, name), &Query::new(typed));
    // The name is it or starts with it; a later word of it does; an
    // account it visits does; a word of its schedule does; inside a word.
    assert_eq!(tier("Car tax", "car"), Some(0));
    assert_eq!(tier("Card top-up", "car"), Some(0));
    assert_eq!(tier("Old car loan", "car"), Some(1));
    assert_eq!(tier("Top-up", "car"), Some(2));
    assert_eq!(tier("Scar removal", "car"), Some(4));
    assert_eq!(tier("Phone", "car"), None);
    assert_eq!(tier("Car tax", "  CAR "), Some(0));
    assert_eq!(tier("Car tax", "yearly"), Some(3));
    assert_eq!(tier("Card top-up", "15"), Some(3));
    assert_eq!(tier("Phone", "groc"), Some(2));
    assert_eq!(tier("Phone", "rent"), Some(4));
    // One string, a space in it included; and across the name and the
    // schedule, as the QML found it.
    assert_eq!(tier("Car tax", "car t"), Some(0));
    assert_eq!(tier("Card top-up", "car t"), None);
    assert_eq!(tier("Car tax", "tax yearly"), Some(4));
    // In the list, where all it finds is the book's own and has not
    // ended: each tier in the list's own order.
    let listed = names(&items(&review, Filter::All, "", true, &scales()));
    let mut ranked: Vec<String> = listed
        .iter()
        .filter(|name| review.rules.iter().any(|rule| rule.description == **name))
        .filter(|name| tier(name, "car").is_some())
        .cloned()
        .collect();
    assert!(ranked.iter().all(|name| rule(&review, name).group != Group::Ended));
    ranked.sort_by_key(|name| tier(name, "car"));
    let found = names(&items(&review, Filter::All, "car", true, &scales()));
    assert_eq!(found, ranked);
    assert_eq!(found[2..], ["Old car loan", "Top-up", "Scar removal"]);
}

#[test]
fn a_rules_row_says_what_the_qmls_said() {
    // :572-718, in the window's d/M/yyyy.
    let (t, _) = booked("rules-row");
    let review = read(&t);
    let row = |name: &str| rule_row(rule(&review, name), "r", today(), &scales());
    let phone = row("Phone");
    assert_eq!(phone.badges, "changes 20/3/2027: 25.00 → 30.00");
    assert!(!phone.custom);
    assert!(
        phone.schedule.starts_with("Current → Groceries  ·  "),
        "{}",
        phone.schedule
    );
    assert!(
        phone.schedule.ends_with("  ·  since 20/10/2026"),
        "{}",
        phone.schedule
    );
    assert!(
        phone.history.starts_with("next 20/12/2026 · 20/2 · 20/3")
            && phone
                .history
                .ends_with("  ·  2 recorded, last 20/11/2026  ·  2 adjustments ahead"),
        "{}",
        phone.history
    );
    assert_eq!(phone.amount, "30.00 GBP");
    assert_eq!(phone.end, "no end date");
    assert_eq!(phone.end_tone, EndTone::NoEnd);
    assert_eq!(
        phone.before_next, None,
        "the day before its next is before its newest part"
    );
    let salary = row("Salary");
    assert_eq!(salary.warning, "due 4/12/2026");
    assert!(
        salary.schedule.contains("  ·  weekends: move earlier  ·  "),
        "{}",
        salary.schedule
    );
    assert_eq!(salary.before_next, Some(day(2027, 1, 4)));
    // What the book says it comes to a month: thirteen payments in its
    // next twelve months, the one due and twelve more.
    assert_eq!(salary.monthly.as_deref(), Some("≈ +2708.33/mo"));
    let gym = row("Gym");
    assert_eq!(
        (gym.end.as_str(), gym.end_tone),
        ("ended 5/10/2026", EndTone::Ended)
    );
    assert_eq!(gym.monthly, None);
    let top_up = row("Card top-up");
    assert!(
        top_up.badges.starts_with("2 legs  ·  "),
        "{}",
        top_up.badges
    );
    assert!(
        top_up
            .schedule
            .starts_with("Current → 100.00 → Savings → 99.50 → Card"),
        "{}",
        top_up.schedule
    );
    let rent = row("Rent");
    assert!(
        rent.badges
            .starts_with("starts 1/1/2027  ·  changes 1/4/2027: 900.00 → 950.00")
            && rent.badges.ends_with("cancelled in “Live with family”"),
        "{}",
        rent.badges
    );
    // The head.
    assert_eq!(
        summary(&review.totals),
        "2 running · 2 not started · 1 ended · 1 what-if · 2 card or loan rules"
    );
    assert!(
        monthly_line(&review.monthly, &scales())
            .ends_with(" GBP a month, planned over the next 12 months"),
        "{}",
        monthly_line(&review.monthly, &scales())
    );
}

#[test]
fn the_card_says_everything_about_a_rule_with_parts_adjustments_and_payments() {
    // :806-848, untrimmed.
    let (t, _) = booked("rules-card");
    let review = read(&t);
    let phone = rule(&review, "Phone");
    let lines = tip_lines(phone, &scales());
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts[0], "Phone");
    assert_eq!(lines[0].tone, Tone::Text);
    assert!(
        texts[1].starts_with("FREQ=MONTHLY;BYMONTHDAY=20   ("),
        "{}",
        texts[1]
    );
    assert_eq!(
        texts[2],
        format!(
            "rule {} · series {}, {}",
            phone.lineage_id, phone.lineage_id, phone.current.ids[0]
        )
    );
    assert_eq!((texts[3], lines[3].tone), ("PARTS", Tone::Muted));
    assert!(
        texts[4].starts_with("20/10/2026 → 19/3/2027  ·  25.00  ·  ")
            && texts[4].ends_with("  ·  Current → Groceries  ·  2 recorded"),
        "{}",
        texts[4]
    );
    assert!(
        texts[5].starts_with("20/3/2027 → no end  ·  30.00  ·  "),
        "{}",
        texts[5]
    );
    assert!(
        texts[6].starts_with("next: 20/12/2026 25.00   20/2/2027 28.00 (own amount)"),
        "{}",
        texts[6]
    );
    assert!(
        texts[7].starts_with("next 12 months: 11 payments, −"),
        "{}",
        texts[7]
    );
    let at = texts
        .iter()
        .position(|text| *text == "ADJUSTMENTS AHEAD")
        .unwrap();
    assert_eq!(texts[at + 1], "20/1/2027  skipped");
    assert_eq!(texts[at + 2], "20/2/2027  amended  28.00  “roaming”");
    assert_eq!(
        texts[at + 3],
        "recorded: 2, last 20/11/2026 paid 20/11/2026 25.00"
    );
    assert_eq!(texts.len(), at + 4, "{texts:#?}");
    // The rent: the what-if that cancels it, purple.
    let rent = tip_lines(rule(&review, "Rent"), &scales());
    let last = rent.last().unwrap();
    assert_eq!(
        (last.text.as_str(), last.tone),
        ("cancelled in what-if “Live with family”", Tone::WhatIf)
    );
}

#[test]
fn ending_sends_the_newest_parts_id_the_day_and_today_and_says_what_was_done() {
    // :338-360.
    let (t, _) = booked("rules-end-params");
    let review = read(&t);
    let phone = rule(&review, "Phone");
    let newest = phone.current.ids[0];
    assert_eq!(
        end_params(phone, Some(day(2027, 6, 30)), today()),
        Some(json!({ "id": newest, "until_on": "2027-06-30", "as_of": "2026-12-05" }))
    );
    assert_eq!(
        end_params(phone, None, today()),
        Some(json!({ "id": newest, "as_of": "2026-12-05" }))
    );
    assert_eq!(
        ended_note("Phone", Some(day(2027, 6, 30))),
        "Phone: ends 30/6/2027 — nothing is paid after that"
    );
    assert_eq!(ended_note("Phone", None), "Phone: no end date");
    // The rule a series is of, by any of its parts' ids, or none.
    assert_eq!(
        find_rule(&review, newest).map(|rule| rule.description),
        Some("Phone".to_owned())
    );
    let cheaper = review.what_if[0].rules[0].current.ids[0];
    assert_eq!(
        find_rule(&review, cheaper).map(|rule| rule.description),
        Some("Cheaper rent".to_owned())
    );
    assert_eq!(find_rule(&review, 9_999), None);
}

#[test]
fn the_card_is_placed_by_the_pointer_and_kept_inside_the_panel() {
    // :780-781, :327-334.
    let room = (800.0, 500.0);
    let card_at = |at, size| card_at(at, CARD_HANG, size, room);
    assert_eq!(card_at((100.0, 100.0), (300.0, 120.0)), (114.0, 118.0));
    // Kept 4 inside the right, and 4 inside the left when it is wider than
    // the room.
    assert_eq!(card_at((700.0, 100.0), (300.0, 120.0)), (496.0, 118.0));
    assert_eq!(card_at((10.0, 100.0), (900.0, 120.0)), (4.0, 118.0));
    // Above the pointer near the foot, and 4 inside the top.
    assert_eq!(card_at((100.0, 400.0), (300.0, 120.0)), (114.0, 268.0));
    assert_eq!(card_at((100.0, 400.0), (300.0, 600.0)), (114.0, 4.0));
}

// ---- in a window, over a throwaway book ----

/// The window, taller than its first size so every row shows, over a
/// throwaway book with the rules pictures' rules, as of 5/12/2026, which
/// writes down what it is asked.
pub(crate) struct Booked {
    pub(crate) o: Open,
    pub(crate) t: Throwaway,
    pub(crate) asked: Asked,
    pub(crate) made: MoreRules,
}

/// How high the window is.
pub(crate) const TALL: i32 = HEIGHT + 400;

impl Booked {
    pub(crate) fn new(name: &str, panel: Panel) -> Booked {
        Booked::high(name, panel, TALL)
    }

    /// The same, `height` high.
    pub(crate) fn high(name: &str, panel: Panel, height: i32) -> Booked {
        let (t, made) = booked(name);
        let asked = Asked::default();
        let (kept, answering) = (asked.clone(), t.book.clone());
        let mut o = Open::built(1.0, WIDTH, height, move || {
            install();
            let state = AppState::new(Some(named_book()), today());
            state.attach(Core::local(state.core, move |method, params| {
                kept.borrow_mut().push((method.to_owned(), params.clone()));
                answered_by(&mut answering.borrow_mut(), method, params)
            }));
            state.follow_book();
            state.open(panel);
            (state, root(state))
        });
        o.sync();
        Booked { o, t, asked, made }
    }

    /// The lineage of the book's own rule named `name`, as the book has
    /// it now.
    pub(crate) fn lineage(&self, name: &str) -> i64 {
        rule(&read(&self.t), name).lineage_id
    }

    pub(crate) fn r(&self) -> Rules {
        self.o.state.rules
    }

    /// What was asked of `method`, and forgets it.
    pub(crate) fn taken(&self, method: &str) -> Vec<Value> {
        let asked = asked_for(&self.asked, method);
        self.asked.borrow_mut().retain(|(asked, _)| asked != method);
        asked
    }

    /// Where `label` is on the row of the rule named `name`: the first that
    /// shows at or under the name.
    pub(crate) fn on_the_row(&mut self, name: &str, label: &str) -> RectI {
        let named = self.o.text(name);
        self.o
            .texts()
            .into_iter()
            .filter(|(text, rect)| text == label && rect.y >= named.y)
            .map(|(_, rect)| rect)
            .min_by_key(|rect| rect.y)
            .unwrap_or_else(|| panic!("no {label:?} on the row of {name}"))
    }

    /// Presses `label` on the row of the rule named `name`.
    pub(crate) fn press(&mut self, name: &str, label: &str) {
        let at = self.on_the_row(name, label);
        self.o.click(at);
        self.o.sync();
    }

    /// `text` typed into the end chooser's day, emptied first.
    fn day_typed(&mut self, text: &str) {
        let r = self.r();
        r.end_on.set(String::new());
        r.inputs.end.focus();
        self.o.sync();
        self.o.type_in(text);
    }

    /// How many end choosers show.
    fn choosers(&mut self) -> usize {
        self.o
            .texts()
            .iter()
            .filter(|(text, _)| text == LAST_PAYMENT)
            .count()
    }
}

#[test]
fn the_rules_are_asked_as_of_today_as_the_tab_shows_and_after_each_write() {
    // :52-56, :74-92.
    let mut b = Booked::new("rules-asked", Panel::Overview);
    assert_eq!(b.taken(reply::REVIEW), [Value::Null; 0], "not while hidden");
    b.o.click_on("recurring");
    assert_eq!(b.taken(reply::REVIEW), [json!({ "as_of": "2026-12-05" })]);
    assert!(b.o.says("RECURRING PAYMENTS"));
    assert!(b.o.says("2 running · 2 not started · 1 ended · 1 what-if · 2 card or loan rules"));
    // A write anywhere while it shows asks again; once it is left, not.
    b.o.state.write(
        "account.create",
        json!({ "name": "Elsewhere", "kind": "asset", "currency": "GBP" }),
        |_| {},
    );
    b.o.sync();
    assert_eq!(b.taken(reply::REVIEW), [json!({ "as_of": "2026-12-05" })]);
    b.o.click_on("overview");
    b.o.state.write(
        "account.create",
        json!({ "name": "Further", "kind": "asset", "currency": "GBP" }),
        |_| {},
    );
    b.o.sync();
    assert_eq!(b.taken(reply::REVIEW), [Value::Null; 0]);
    // The date turning while it shows asks as of the new day.
    b.o.click_on("recurring");
    b.taken(reply::REVIEW);
    b.o.state.today.set(day(2026, 12, 6));
    b.o.sync();
    assert!(
        b.taken(reply::REVIEW)
            .contains(&json!({ "as_of": "2026-12-06" }))
    );
}

#[test]
fn the_chips_choose_what_shows_and_the_search_narrows_it() {
    let mut b = Booked::new("rules-chips", Panel::Rules);
    let r = b.r();
    for label in ["all", "no end date 4", "changed 2", "ended 1", "what-if 2"] {
        assert!(b.o.says(label), "{label}");
    }
    assert!(b.o.says("Phone") && b.o.says("Card top-up") && !b.o.says("Gym"));
    b.o.click_on("changed 2");
    assert_eq!(r.filter.get_untracked(), Filter::Changed);
    assert!(b.o.says("Phone") && b.o.says("Rent") && !b.o.says("Salary"));
    b.o.click_on("ended 1");
    assert!(b.o.says("Gym") && !b.o.says("Phone"));
    b.o.click_on("all");
    // The ended rules fold and open under their header.
    b.o.click_on("ENDED · 1");
    assert!(b.o.says("Gym"));
    b.o.click_on("ENDED · 1");
    assert!(!b.o.says("Gym"));
    // A search.
    r.inputs.search.focus();
    b.o.sync();
    b.o.type_in("groc");
    assert_eq!(r.search.get_untracked(), "groc");
    assert!(b.o.says("Phone") && !b.o.says("Salary") && !b.o.says("Card top-up"));
    // Ranked: the rent's row above those paid from Current.
    r.search.set(String::new());
    b.o.sync();
    b.o.type_in("rent");
    let y = |b: &mut Booked, name: &str| b.o.text(name).y;
    let rows = ["Rent", "Card top-up", "Phone", "Salary"].map(|name| y(&mut b, name));
    assert!(rows.windows(2).all(|pair| pair[0] < pair[1]), "{rows:?}");
}

#[test]
fn end_opens_one_chooser_at_a_time_and_ends_the_rule_on_the_day_typed() {
    // :720-770, :338-360.
    let mut b = Booked::new("rules-end", Panel::Rules);
    let r = b.r();
    let phone = read(&b.t);
    let newest = rule(&phone, "Phone").current.ids[0];
    b.taken(reply::REVIEW);
    b.press("Salary", END);
    assert_eq!(b.choosers(), 1);
    assert!(b.o.says("before the next payment (4/1/2027)"));
    assert_eq!(
        r.end_on.get_untracked(),
        "5/12/2026",
        "today, for a rule with no end"
    );
    // The phone's: the salary's closes. Its day before its next is before
    // its newest part, so it offers no "before the next payment".
    b.press("Phone", END);
    assert_eq!(b.choosers(), 1);
    assert_eq!(r.ending.get_untracked(), Some(b.lineage("Phone")));
    assert!(!b.o.says("before the next payment (4/1/2027)"));
    assert!(b.o.says(&close_icon()));
    b.day_typed("30/6/2027");
    b.o.click_on(END_ON);
    assert_eq!(
        b.taken(END_METHOD),
        [json!({ "id": newest, "until_on": "2027-06-30", "as_of": "2026-12-05" })]
    );
    assert_eq!(r.ending.get_untracked(), None);
    assert!(b.o.says("Phone: ends 30/6/2027 — nothing is paid after that"));
    assert_eq!(b.taken(reply::REVIEW).len(), 1, "asked again");
    assert_eq!(
        read(&b.t)
            .rules
            .iter()
            .find(|rule| rule.description == "Phone")
            .unwrap()
            .current
            .until_on,
        Some(day(2027, 6, 30))
    );
    // Its end shows, and "no end" takes it away again.
    assert!(b.o.says("ends 30/6/2027"));
    b.press("Phone", END);
    assert_eq!(r.end_on.get_untracked(), "30/6/2027", "the day it ends");
    b.o.click_on(NO_END);
    assert_eq!(
        b.taken(END_METHOD),
        [json!({ "id": newest, "as_of": "2026-12-05" })]
    );
    b.o.snackbars_go();
    // The salary's, before its next payment; by Enter in the day for the
    // gym, whose end it moves.
    b.press("Salary", END);
    b.o.click_on("before the next payment (4/1/2027)");
    assert_eq!(b.taken(END_METHOD)[0]["until_on"], json!("2027-01-04"));
    b.o.snackbars_go();
    b.o.click_on("ENDED · 1");
    b.press("Gym", END);
    b.day_typed("5/9/2026");
    b.o.key(NamedKey::Enter, NONE);
    assert_eq!(b.taken(END_METHOD)[0]["until_on"], json!("2026-09-05"));
}

/// The glyph of md3e's close icon, which shows in the place of "end"
/// while its chooser is open.
fn close_icon() -> String {
    anti_webui_md3e::icons::CLOSE.ch.to_string()
}

/// The box filled `hex` that the text at `rect` lies in, as a button's
/// does under its label, in a frame at rest.
fn box_under(o: &mut Open, rect: RectI, hex: u32) -> Option<RectI> {
    let scene = o.settled();
    crate::frame::tests::quads(&scene)
        .into_iter()
        .find(|q| {
            q.background == token(hex)
                && q.rect.x <= rect.x
                && q.rect.y <= rect.y
                && q.rect.x + q.rect.width >= rect.x + rect.width
                && q.rect.y + q.rect.height >= rect.y + rect.height
        })
        .map(|q| q.rect)
}

/// The node of the window that has the keys, as assistive technology
/// sees it.
fn focused() -> Option<anti_webui::core::access::AccessNode> {
    let tree = anti_webui::core::access::snapshot();
    tree.focus.and_then(|id| tree.get(id).cloned())
}

#[test]
fn while_its_chooser_is_open_end_is_md3es_close_icon_in_the_chosen_colours() {
    // Sophie's pick, 9/12/2026, where the QML read "×" (:706).
    use anti_webui::core::access::{Checked, Role, snapshot};
    let mut b = Booked::new("rules-close", Panel::Rules);
    let r = b.r();
    let icon = close_icon();
    assert!(!b.o.says(&icon));
    let end = b.on_the_row("Salary", END);
    let at_rest = box_under(&mut b.o, end, LINE).expect("end is md3e's tonal toggle");
    b.press("Salary", END);
    assert_eq!(r.ending.get_untracked(), Some(b.made.salary));
    // In its place, as high as it, the close icon: `ground` on `red`.
    assert!(!b.o.says("×"));
    let at = b.o.text(&icon);
    let open = box_under(&mut b.o, at, RED).expect("the close icon is filled red");
    assert_eq!(b.o.drawn_in(at), token(GROUND));
    assert_eq!((open.width, open.height), (28, 28));
    assert_eq!((open.x, open.height), (at_rest.x, at_rest.height));
    // Called "close", and on, for assistive technology.
    let close = snapshot()
        .find(Role::ToggleButton, CLOSE_END)
        .cloned()
        .expect("a toggle called close");
    assert_eq!(close.checked, Some(Checked::True));
    // A click on it closes the chooser, and "end" is back.
    b.o.click(at);
    b.o.sync();
    assert_eq!(r.ending.get_untracked(), None);
    assert!(!b.o.says(&icon));
    assert_eq!(b.on_the_row("Salary", END), end);
}

#[test]
fn the_keys_go_from_end_to_the_close_icon_and_back() {
    let mut b = Booked::new("rules-close-keys", Panel::Rules);
    let r = b.r();
    // A press gives "end" the keys; once the chooser opens, the close icon
    // has them, and Space closes it again.
    b.press("Salary", END);
    let close = focused().expect("something has the keys");
    assert_eq!(close.label.as_deref(), Some(CLOSE_END));
    b.o.key(NamedKey::Space, NONE);
    assert_eq!(r.ending.get_untracked(), None);
    let end = b.on_the_row("Salary", END);
    let back = focused().expect("something has the keys");
    assert_ne!(back.label.as_deref(), Some(CLOSE_END));
    assert!(
        back.bounds.x <= end.x as f32 && back.bounds.y <= end.y as f32,
        "{back:?} {end:?}"
    );
    // Space opens it again from "end", and Escape closes it, the keys
    // going back to "end".
    b.o.key(NamedKey::Space, NONE);
    assert_eq!(r.ending.get_untracked(), Some(b.made.salary));
    assert_eq!(focused().and_then(|n| n.label).as_deref(), Some(CLOSE_END));
    b.o.key(NamedKey::Escape, NONE);
    assert_eq!(r.ending.get_untracked(), None);
    assert_eq!(focused().map(|n| n.bounds), Some(back.bounds));
}

#[test]
fn a_half_typed_day_is_never_sent_and_never_as_no_end() {
    // :336-337: the QML sent a day it could not read as no end at all.
    let mut b = Booked::new("rules-half", Panel::Rules);
    let r = b.r();
    b.press("Salary", END);
    for half in ["", "30/6/20", "30/6", "31/2/2027", "soon"] {
        // Enter in the day, which has the keys, and a press on "end on
        // that date", which is off.
        b.day_typed(half);
        assert!(has_the_keys(r.inputs.end));
        b.o.key(NamedKey::Enter, NONE);
        assert_eq!(b.taken(END_METHOD), [Value::Null; 0], "{half:?}");
        b.o.click_on(END_ON);
        assert_eq!(b.taken(END_METHOD), [Value::Null; 0], "{half:?}");
        assert_eq!(r.ending.get_untracked(), Some(b.made.salary), "{half:?}");
    }
}

#[test]
fn while_a_chooser_is_open_no_rows_click_opens_the_editor_and_escape_closes_it() {
    // :583-585, and the editor in place of the list.
    let mut b = Booked::new("rules-rows", Panel::Rules);
    let r = b.r();
    b.press("Salary", END);
    b.o.click_on("Phone");
    assert_eq!(r.editor.get_untracked(), None);
    b.o.key(NamedKey::Escape, NONE);
    assert_eq!(r.ending.get_untracked(), None);
    // With none open, a click on a row opens the editor on its rule, and
    // "edit" does too; Cancel and Escape go back to the list as it was.
    r.filter.set(Filter::Changed);
    r.search.set("ph".into());
    b.o.sync();
    b.o.click_on("Phone");
    let opened = r.editor.get_untracked().unwrap();
    assert_eq!(
        (opened.rule.description.as_str(), opened.from),
        ("Phone", None)
    );
    assert_eq!(b.o.state.panel.get_untracked(), Panel::Rules);
    assert!(!b.o.says("RECURRING PAYMENTS"));
    assert!(b.o.says("Cancel"));
    b.o.click_on("Cancel");
    assert_eq!(r.editor.get_untracked(), None);
    assert_eq!(
        (r.filter.get_untracked(), r.search.get_untracked()),
        (Filter::Changed, "ph".to_owned())
    );
    assert!(b.o.says("RECURRING PAYMENTS") && b.o.says("Phone"));
    b.press("Phone", EDIT);
    assert!(r.editor.get_untracked().is_some());
    b.o.key(NamedKey::Escape, NONE);
    assert_eq!(r.editor.get_untracked(), None);
    assert!(b.o.says("Phone"));
}

#[test]
fn a_refusal_is_said_in_amber_and_the_chooser_stays() {
    // :343-347, :451-459.
    let mut b = Booked::new("rules-refused", Panel::Rules);
    let r = b.r();
    b.press("Rent", END);
    b.day_typed("1/3/2027");
    b.o.key(NamedKey::Enter, NONE);
    let said = r.said.get_untracked().unwrap();
    assert_eq!(
        said,
        Said::error(
            "Rent changes on 1/4/2027: end it on or after that day, or undo the change first"
        )
    );
    assert_eq!(r.ending.get_untracked(), Some(b.made.rent));
    let line = b.o.in_the_panel(&said.text);
    assert_eq!(b.o.drawn_in(line), token(WARN_AMBER));
}

#[test]
fn the_card_follows_the_pointer_over_a_rule_and_not_while_a_chooser_is_open() {
    let mut b = Booked::new("rules-hover", Panel::Rules);
    let r = b.r();
    let at = b.o.text("Phone");
    b.o.point_at(at);
    assert_eq!(
        r.hovered.get_untracked(),
        Some(format!("r{}", b.lineage("Phone")))
    );
    assert!(b.o.says("PARTS") && b.o.says("ADJUSTMENTS AHEAD"));
    assert!(b.o.says("20/2/2027  amended  28.00  “roaming”"));
    b.o.point_away();
    assert!(!b.o.says("PARTS"));
    b.press("Salary", END);
    let at = b.o.text("Phone");
    b.o.point_at(at);
    assert!(!b.o.says("PARTS"));
}

#[test]
fn a_rule_asked_from_upcoming_opens_in_the_editor_from_its_day_or_is_said_gone() {
    // :94-128, shell.qml:158-172.
    let mut b = Booked::new("rules-asked-rule", Panel::Overview);
    let (state, r, phone) = (b.o.state, b.r(), b.lineage("Phone"));
    let revision = state.core.revision.get_untracked();
    state.asked_rule.set(Some(RuleAsked {
        series_id: phone,
        occurrence_on: day(2027, 1, 20),
        revision,
    }));
    state.open(Panel::Rules);
    b.o.sync();
    let opened = r.editor.get_untracked().expect("the editor is open");
    assert_eq!(
        (opened.rule.description.as_str(), opened.from),
        ("Phone", Some(day(2027, 1, 20)))
    );
    assert_eq!(r.pending.get_untracked(), None);
    // A day of the terms before the latest change: the change starts on
    // the first of the current terms (RuleEditor.qml:176-184).
    assert_eq!(r.form.mode.get_untracked(), editor::model::Mode::From);
    assert_eq!(r.form.from.get_untracked(), "20/3/2027");
    assert!(b.o.says("EDIT RECURRING PAYMENT") && b.o.says("Cancel"));
    // Gone from the book.
    b.o.click_on("Cancel");
    b.o.click_on("overview");
    let revision = state.core.revision.get_untracked();
    state.asked_rule.set(Some(RuleAsked {
        series_id: 9_999,
        occurrence_on: day(2027, 1, 20),
        revision,
    }));
    state.open(Panel::Rules);
    b.o.sync();
    assert_eq!(r.editor.get_untracked(), None);
    assert_eq!(r.said.get_untracked(), Some(Said::error(GONE)));
    let line = b.o.in_the_panel(GONE);
    assert_eq!(b.o.drawn_in(line), token(WARN_AMBER));
    // Asked before the book was last written to: let go, never opened.
    b.o.click_on("overview");
    state.asked_rule.set(Some(RuleAsked {
        series_id: phone,
        occurrence_on: day(2027, 1, 20),
        revision,
    }));
    state.write(
        "account.create",
        json!({ "name": "Elsewhere", "kind": "asset", "currency": "GBP" }),
        |_| {},
    );
    state.open(Panel::Rules);
    b.o.sync();
    assert_eq!(r.editor.get_untracked(), None);
    assert_eq!(r.pending.get_untracked(), None);
}

// ---- over the fake core process ----

/// The window over the fake core process `program`, on the rules, with
/// what the book of [`booked`] answers to `series.review` given by hand,
/// for the fake answers none, and the salary's end chooser open.
fn over_the_fake(program: std::process::Command) -> Open {
    let (t, made) = booked("rules-fake-book");
    let answer = review_of(&t);
    let mut o = Open::over_the_fake(program, Panel::Rules);
    let (state, r) = (o.state, o.state.rules);
    heard_all(state);
    r.review.set(Some(answer));
    o.sync();
    let end = end_on_the_row(&mut o, "Salary");
    o.click(end);
    o.sync();
    assert_eq!(r.ending.get_untracked(), Some(made.salary));
    o
}

#[test]
fn two_quick_presses_make_one_write() {
    // The fake core, whose answers come only when this thread lets them in.
    let scratch: Scratch = scratch("rules-twice");
    let mut o = over_the_fake(fake_program(&scratch));
    let (state, r) = (o.state, o.state.rules);
    let before = o.text("before the next payment (4/1/2027)");
    o.click(before);
    assert!(r.saving.get_untracked());
    o.click(before);
    r.inputs.end.focus();
    o.sync();
    o.key(NamedKey::Enter, NONE);
    let saving = o.text(SAVING);
    o.click(saving);
    heard_all(state);
    assert_eq!(scratch.methods(|m| m == END_METHOD).len(), 1);
}

#[test]
fn when_the_core_stops_mid_write_the_status_line_says_to_check() {
    let scratch: Scratch = scratch("rules-stopped");
    let mut o = over_the_fake(holding(&scratch, "series.end"));
    let (state, r) = (o.state, o.state.rules);
    o.click_on(END_ON);
    assert!(r.saving.get_untracked());
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !r.saving.get_untracked()
    });
    assert_eq!(
        r.said.get_untracked(),
        Some(Said::error(Write::Change.stopped()))
    );
    let line = o.in_the_panel(Write::Change.stopped());
    assert_eq!(o.drawn_in(line), token(WARN_AMBER));
}

/// Where "end", or the close icon in its place, is on the row of the rule
/// named `name`.
fn end_on_the_row(o: &mut Open, name: &str) -> RectI {
    let named = o.text(name);
    let icon = close_icon();
    o.texts()
        .into_iter()
        .filter(|(text, rect)| (text == END || *text == icon) && rect.y >= named.y)
        .map(|(_, rect)| rect)
        .min_by_key(|rect| rect.y)
        .unwrap_or_else(|| panic!("no end on the row of {name}"))
}

#[test]
fn an_end_answered_once_another_chooser_is_open_leaves_that_one_open() {
    // The QML closed whichever chooser was open then (:355).
    let (t, _) = booked("rules-end-later-book");
    let phone = rule(&read(&t), "Phone").lineage_id;
    let scratch: Scratch = scratch("rules-end-later");
    let arms = format!(
        r#"        series.review) answer "$line" {} ;;
        series.end) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
        quoted(&review_of(&t))
    );
    let mut o = Open::over_the_fake(scripted(&scratch, &arms), Panel::Rules);
    let (state, r) = (o.state, o.state.rules);
    heard_all(state);
    o.sync();
    let salarys = end_on_the_row(&mut o, "Salary");
    o.click(salarys);
    o.sync();
    o.click_on("before the next payment (4/1/2027)");
    assert!(r.saving.get_untracked());
    let phones = end_on_the_row(&mut o, "Phone");
    o.click(phones);
    o.sync();
    assert_eq!(r.ending.get_untracked(), Some(phone));
    assert!(!o.says(WAITING), "its own end is no other panel's write");
    state.request("release", json!({}), |_| {});
    heard_all(state);
    o.sync();
    assert_eq!(r.ending.get_untracked(), Some(phone));
    assert!(o.says("Salary: ends 4/1/2027 — nothing is paid after that"));
}

/// Where "edit" is on the row of the rule named `name`.
fn edit_on_the_row(o: &mut Open, name: &str) -> RectI {
    let named = o.text(name);
    o.texts()
        .into_iter()
        .filter(|(text, rect)| text == EDIT && rect.y >= named.y)
        .map(|(_, rect)| rect)
        .min_by_key(|rect| rect.y)
        .unwrap_or_else(|| panic!("no edit on the row of {name}"))
}

#[test]
fn a_rule_row_asked_for_before_the_last_write_opens_nothing_and_ends_nothing() {
    // Her rule for UPCOMING's rows (7/12/2026), in the rules: a write sent
    // before lands while the salary's chooser is open, and the rules asked
    // again are held. Until they come the rows are of the book as it was,
    // whose ids may be other rules' by then.
    let (t, made) = booked("rules-stale-book");
    let review = review_of(&t);
    let scratch: Scratch = scratch("rules-stale");
    let arms = format!(
        r#"        series.review) if [ -z "$seen" ]; then seen=1; answer "$line" {review}; else asked=$line; fi ;;
        anything) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;
        again) answer "$asked" {review}; answer "$line" '[]' ;;"#,
        review = quoted(&review)
    );
    let mut o = Open::over_the_fake(scripted(&scratch, &arms), Panel::Rules);
    let (state, r) = (o.state, o.state.rules);
    heard_all(state);
    o.sync();
    assert!(untrack(|| rows_are_current(state)));
    let salarys = end_on_the_row(&mut o, "Salary");
    o.click(salarys);
    o.sync();
    assert_eq!(r.ending.get_untracked(), Some(made.salary));
    state.write("anything", json!({}), |_| {});
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(reply::REVIEW).len(), 2);
    assert!(!untrack(|| rows_are_current(state)));
    assert!(!o.says(WAITING), "no write is in flight");
    // The chooser's buttons and Enter in its day send nothing.
    o.click_on("before the next payment (4/1/2027)");
    o.click_on(END_ON);
    r.inputs.end.focus();
    o.sync();
    o.key(NamedKey::Enter, NONE);
    heard_all(state);
    assert!(scratch.asked(END_METHOD).is_empty());
    // "edit" opens no editor; with the chooser closed, neither does a click
    // on a row, and "end" opens no chooser.
    let edit = edit_on_the_row(&mut o, "Phone");
    o.click(edit);
    o.sync();
    assert_eq!(r.editor.get_untracked(), None);
    close_chooser(state);
    o.sync();
    o.click_on("Phone");
    assert_eq!(r.editor.get_untracked(), None);
    let phones = end_on_the_row(&mut o, "Phone");
    o.click(phones);
    o.sync();
    assert_eq!(r.ending.get_untracked(), None);
    // The rules asked again come: each acts again.
    state.request("again", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert!(untrack(|| rows_are_current(state)));
    let edit = edit_on_the_row(&mut o, "Phone");
    o.click(edit);
    o.sync();
    assert!(r.editor.get_untracked().is_some());
    r.editor.set(None);
    o.sync();
    let salarys = end_on_the_row(&mut o, "Salary");
    o.click(salarys);
    o.sync();
    o.click_on("before the next payment (4/1/2027)");
    heard_all(state);
    assert_eq!(scratch.asked(END_METHOD).len(), 1);
}

#[test]
fn while_a_write_another_panel_sent_is_in_flight_a_rule_row_opens_nothing_and_ends_nothing() {
    // The reviewer's third probe (10/12/2026): the salary's chooser open,
    // and a write another panel sent still unanswered. The rules shown are
    // the book's as it is, but the core would do that write before an end
    // sent now.
    let (t, made) = booked("rules-behind-book");
    let review = review_of(&t);
    let scratch: Scratch = scratch("rules-behind");
    let arms = format!(
        r#"        series.review) answer "$line" {review} ;;
        anything) held=$line ;;
        release) answer "$held" '{{}}'; answer "$line" '[]' ;;"#,
        review = quoted(&review)
    );
    let mut o = Open::over_the_fake(scripted(&scratch, &arms), Panel::Rules);
    let (state, r) = (o.state, o.state.rules);
    heard_all(state);
    o.sync();
    let salarys = end_on_the_row(&mut o, "Salary");
    o.click(salarys);
    o.sync();
    assert_eq!(r.ending.get_untracked(), Some(made.salary));
    state.write("anything", json!({}), |_| {});
    o.sync();
    assert!(untrack(|| rows_are_current(state)), "nothing answered yet");
    assert!(!untrack(|| rows_open(state)));
    // The status line says why, faint.
    let line = o.in_the_panel(WAITING);
    assert_eq!(o.drawn_in(line), token(TEXT_FAINT));
    // The chooser's buttons and Enter in its day send nothing.
    o.click_on("before the next payment (4/1/2027)");
    o.click_on(END_ON);
    r.inputs.end.focus();
    o.sync();
    o.key(NamedKey::Enter, NONE);
    heard_all(state);
    assert!(scratch.asked(END_METHOD).is_empty());
    // "edit" opens no editor; with the chooser closed, neither does a click
    // on a row, and "end" opens no chooser.
    let edit = edit_on_the_row(&mut o, "Phone");
    o.click(edit);
    o.sync();
    assert_eq!(r.editor.get_untracked(), None);
    close_chooser(state);
    o.sync();
    o.click_on("Phone");
    assert_eq!(r.editor.get_untracked(), None);
    let phones = end_on_the_row(&mut o, "Phone");
    o.click(phones);
    o.sync();
    assert_eq!(r.ending.get_untracked(), None);
    // Answered: the rules are asked again, and once they come each acts.
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(scratch.asked(reply::REVIEW).len(), 2);
    assert!(untrack(|| rows_open(state)));
    assert!(!o.says(WAITING));
    let edit = edit_on_the_row(&mut o, "Phone");
    o.click(edit);
    o.sync();
    assert!(r.editor.get_untracked().is_some());
    r.editor.set(None);
    o.sync();
    let salarys = end_on_the_row(&mut o, "Salary");
    o.click(salarys);
    o.sync();
    o.click_on("before the next payment (4/1/2027)");
    heard_all(state);
    assert_eq!(scratch.asked(END_METHOD).len(), 1);
}

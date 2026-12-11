//! The payments' editor: what it makes of a payment and of what is typed
//! (`model`), and the editor itself in a window with no GPU over a
//! throwaway book, which writes down what it is asked, and over the fake
//! core process.

use super::model::*;
use super::*;
use crate::core::Failed;
use crate::core::tests::{Scratch, quoted};
use crate::frame::tests::{CTRL, NONE, Open, Throwaway, token};
use crate::kit::buttons::SAVING;
use crate::kit::focus::give_the_keys;
use crate::kit::messages::{Said, Write};
use crate::kit::money::{Amount, SWAP};
use crate::model::Scales;
use crate::model::reply::Posting;
use crate::model::tests::scales as scales_of;
use crate::payments::model::{KEPT_NOTE, Pane};
use crate::payments::{close_pane, open_pane};
use crate::payments::tests::{Over, account, booked, every, id_of, like_a_book};
use crate::shot::MorePayments;
use crate::state::Panel;
use crate::state::tests::heard_all;
use crate::theme::{TEXT_FAINT, WARN_AMBER};
use crate::today::tests::day;
use anti_webui::core::channel::pump;
use anti_webui::core::geometry::RectI;
use anti_webui_md3e::icons;
use minka_ipc::fake::until;
use serde_json::Value;

// ---- what the editor makes of a payment and of what is typed ----

fn scales() -> Scales {
    scales_of(&[("GBP", 2), ("EUR", 2), ("JPY", 0)])
}

fn leg(account_id: i64, account: &str, kind: &str, currency: &str, amount_minor: i64) -> Posting {
    Posting {
        account_id,
        account: account.into(),
        kind: kind.into(),
        currency: currency.into(),
        amount_minor,
    }
}

fn open(account_id: i64, name: &str, kind: &str, currency: &str) -> Balance {
    Balance {
        account_id,
        name: name.into(),
        kind: kind.into(),
        currency: currency.into(),
        balance_minor: 0,
    }
}

/// Current, Groceries and Rent in GBP, the travel card in EUR, and a yen
/// account.
fn accounts() -> Vec<Balance> {
    vec![
        open(1, "Current", "asset", "GBP"),
        open(2, "Groceries", "expense", "GBP"),
        open(3, "Rent", "expense", "GBP"),
        open(4, "Travel card", "asset", "EUR"),
        open(5, "Yen", "asset", "JPY"),
    ]
}

fn txn(postings: Vec<Posting>) -> Txn {
    Txn {
        id: 7,
        occurred_on: day(2026, 12, 2),
        description: "Cheese shop".into(),
        payee: None,
        source: "manual".into(),
        links: 0,
        postings,
    }
}

/// 9.30 from Current to Groceries.
fn plain_legs() -> Vec<Posting> {
    vec![
        leg(1, "Current", "asset", "GBP", -930),
        leg(2, "Groceries", "expense", "GBP", 930),
    ]
}

/// 100.00 from Current converted to 117.12 on the travel card, with the
/// conversion's own legs.
fn converted_legs() -> Vec<Posting> {
    vec![
        leg(1, "Current", "asset", "GBP", -10_000),
        leg(90, "Conversion GBP", "conversion", "GBP", 10_000),
        leg(91, "Conversion EUR", "conversion", "EUR", -11_712),
        leg(4, "Travel card", "asset", "EUR", 11_712),
    ]
}

/// A split: 30.00 from Current, 10.00 of it to Groceries and 20.00 to
/// Rent.
fn split_legs() -> Vec<Posting> {
    vec![
        leg(1, "Current", "asset", "GBP", -3_000),
        leg(2, "Groceries", "expense", "GBP", 1_000),
        leg(3, "Rent", "expense", "GBP", 2_000),
    ]
}

/// The payment of [`plain_legs`] as the editor opens on it.
fn typed() -> Typed {
    Typed {
        date: "2/12/2026".into(),
        amount: "9.30".into(),
        description: "Cheese shop".into(),
        from: Some(1),
        to: Some(2),
        arrives: "9.30".into(),
        from_untaken: false,
        to_untaken: false,
    }
}

fn checked(shape: &Shape, typed: &Typed) -> Checked {
    check(7, shape, typed, &accounts(), &scales())
}

#[test]
fn a_payment_is_of_the_forms_shape_with_one_leg_out_and_one_in_besides_a_conversions() {
    // :268-273.
    let plain = plain_legs();
    assert_eq!(
        Shape::of(&plain),
        Shape::Plain {
            from: plain[0].clone(),
            to: plain[1].clone()
        }
    );
    let converted = converted_legs();
    assert_eq!(
        Shape::of(&converted),
        Shape::Plain {
            from: converted[0].clone(),
            to: converted[3].clone()
        }
    );
    assert_eq!(Shape::of(&split_legs()), Shape::Legs(3));
    assert_eq!(Shape::of(&plain[..1]), Shape::Legs(1));
    let both_out = vec![
        leg(1, "Current", "asset", "GBP", -930),
        leg(2, "Groceries", "expense", "GBP", -930),
    ];
    assert_eq!(Shape::of(&both_out), Shape::Legs(2));
}

#[test]
fn the_fields_are_filled_from_the_row_each_amount_at_its_currencys_scale() {
    // :257-286.
    let filled = prefill(&txn(plain_legs()), &scales());
    assert_eq!(
        filled,
        Prefilled {
            date: "2/12/2026".into(),
            description: "Cheese shop".into(),
            from: Some(1),
            to: Some(2),
            amount: "9.30".into(),
            arrives: "9.30".into(),
        }
    );
    let to_yen = vec![
        leg(1, "Current", "asset", "GBP", -10_000),
        leg(90, "Conversion GBP", "conversion", "GBP", 10_000),
        leg(92, "Conversion JPY", "conversion", "JPY", -19_000),
        leg(5, "Yen", "asset", "JPY", 19_000),
    ];
    let filled = prefill(&txn(to_yen), &scales());
    assert_eq!((filled.amount.as_str(), filled.arrives.as_str()), ("100.00", "19000"));
    assert_eq!((filled.from, filled.to), (Some(1), Some(5)));
    let filled = prefill(&txn(split_legs()), &scales());
    assert_eq!(
        (filled.from, filled.to, filled.amount.as_str(), filled.arrives.as_str()),
        (None, None, "", "")
    );
}

#[test]
fn what_txn_update_is_sent_for_each_shape() {
    // :366-383. One currency: the legs restated as postings, the words
    // with the spaces round them left out, the date as the core takes one.
    let plain = Shape::of(&plain_legs());
    let changed = Typed {
        date: "29/11/2026".into(),
        amount: "12.5".into(),
        description: "  Fromagerie ".into(),
        to: Some(3),
        ..typed()
    };
    assert_eq!(
        checked(&plain, &changed).params,
        Some(json!({
            "id": 7, "occurred_on": "2026-11-29", "description": "Fromagerie",
            "postings": [
                { "account_id": 1, "amount_minor": -1_250 },
                { "account_id": 3, "amount_minor": 1_250 },
            ],
        }))
    );
    // A date typed as the core writes one is taken too.
    let iso = Typed {
        date: "2026-12-02".into(),
        ..typed()
    };
    assert_eq!(checked(&plain, &iso).params.unwrap()["occurred_on"], "2026-12-02");
    // Two currencies: the two amounts, as a conversion, whatever it was.
    let across = Typed {
        to: Some(4),
        arrives: "10.90".into(),
        ..typed()
    };
    let c = checked(&plain, &across);
    assert!(c.cross);
    assert_eq!(
        c.params,
        Some(json!({
            "id": 7, "occurred_on": "2026-12-02", "description": "Cheese shop",
            "conversion": {
                "from_account": 1, "from_minor": 930, "to_account": 4, "to_minor": 1_090,
            },
        }))
    );
    assert_eq!(c.implied_rate.as_deref(), Some("1 GBP = 1.1720 EUR"));
    // Another shape: the date and the words alone, whatever the other
    // fields hold.
    let split = Shape::of(&split_legs());
    let words = Typed {
        description: "Split ".into(),
        amount: "0".into(),
        from: None,
        to: None,
        ..typed()
    };
    let c = checked(&split, &words);
    assert_eq!(
        c.params,
        Some(json!({ "id": 7, "occurred_on": "2026-12-02", "description": "Split" }))
    );
    assert_eq!((c.cross, c.differ, c.from_currency), (false, None, None));
}

#[test]
fn save_may_be_pressed_only_when_every_part_is_there_case_by_case() {
    // :239-245.
    let plain = Shape::of(&plain_legs());
    assert!(checked(&plain, &typed()).params.is_some());
    let refused: Vec<(&str, Typed)> = vec![
        ("no amount", Typed { amount: "".into(), ..typed() }),
        ("zero", Typed { amount: "0".into(), ..typed() }),
        ("zero at the scale", Typed { amount: "0.00".into(), ..typed() }),
        ("below zero", Typed { amount: "-5".into(), ..typed() }),
        ("not an amount", Typed { amount: "abc".into(), ..typed() }),
        ("past the scale", Typed { amount: "9.301".into(), ..typed() }),
        ("no FROM", Typed { from: None, ..typed() }),
        ("no TO", Typed { to: None, ..typed() }),
        ("FROM is TO", Typed { to: Some(1), ..typed() }),
        ("a search in FROM", Typed { from_untaken: true, ..typed() }),
        ("a search in TO", Typed { to_untaken: true, ..typed() }),
        ("no date", Typed { date: "".into(), ..typed() }),
        ("not a date", Typed { date: "31/2/2026".into(), ..typed() }),
        ("only spaces", Typed { description: "   ".into(), ..typed() }),
        ("nothing arrives", Typed { to: Some(4), arrives: "".into(), ..typed() }),
        ("zero arrives", Typed { to: Some(4), arrives: "0".into(), ..typed() }),
    ];
    for (why, typed) in &refused {
        assert_eq!(checked(&plain, typed).params, None, "{why}");
    }
    // FROM and TO the same is said; nothing else is.
    let same = checked(&plain, &Typed { to: Some(1), ..typed() });
    assert_eq!(same.differ, Some(crate::kit::route::DIFFER));
    assert_eq!(checked(&plain, &Typed { to: None, ..typed() }).differ, None);
    // A currency currency.list has not said the scale of: nothing is sent,
    // for "9.30" would be read at 2 places.
    let unsaid = scales_of(&[("GBP", 2)]);
    let across = Typed {
        to: Some(4),
        arrives: "10.90".into(),
        ..typed()
    };
    assert_eq!(check(7, &plain, &across, &accounts(), &unsaid).params, None);
    // For another shape only the date and the words count.
    let split = Shape::of(&split_legs());
    for (why, typed) in &refused[..11] {
        assert!(checked(&split, typed).params.is_some(), "{why}");
    }
    for (why, typed) in &refused[11..14] {
        assert_eq!(checked(&split, typed).params, None, "{why}");
    }
}

#[test]
fn an_amount_is_read_at_the_scale_of_the_account_it_leaves_and_what_arrives_at_tos() {
    // :318-364.
    let shape = Shape::of(&plain_legs());
    let from_yen = Typed {
        from: Some(5),
        amount: "1500".into(),
        arrives: "9.30".into(),
        ..typed()
    };
    let c = checked(&shape, &from_yen);
    assert_eq!(c.amount, Amount::Ready(1_500));
    assert_eq!(c.from_currency.as_deref(), Some("JPY"));
    assert!(c.cross);
    assert_eq!(c.params.unwrap()["conversion"]["from_minor"], 1_500);
    // At GBP's scale the same text is 1500.00.
    let c = checked(&shape, &Typed { amount: "1500".into(), ..typed() });
    assert_eq!(c.amount, Amount::Ready(150_000));
    // Yen have no places.
    let c = checked(&shape, &Typed { amount: "15.5".into(), ..from_yen.clone() });
    assert_eq!(c.amount.ready(), None);
    // What arrives at the yen account is read at its scale.
    let to_yen = Typed {
        to: Some(5),
        arrives: "19000".into(),
        ..typed()
    };
    assert_eq!(checked(&shape, &to_yen).arrives, Amount::Ready(19_000));
    // The words the kit says under a refused amount.
    let c = checked(&shape, &Typed { amount: "-5".into(), ..typed() });
    assert!(c.amount.refusal().is_some());
    let c = checked(&shape, &Typed { to: Some(4), arrives: "0".into(), ..typed() });
    assert!(c.arrives.refusal().is_some());
}

#[test]
fn a_hidden_account_of_the_payment_is_offered_after_the_open_ones() {
    let shape = Shape::of(&plain_legs());
    let open_only = vec![open(1, "Current", "asset", "GBP")];
    let offered = accounts_offered(&shape, &open_only);
    assert_eq!(
        offered.iter().map(|a| (a.account_id, a.name.as_str())).collect::<Vec<_>>(),
        [(1, "Current"), (2, "Groceries")]
    );
    assert_eq!(offered[1].currency, "GBP");
    // Nothing is added for another shape, or when both are open.
    assert_eq!(accounts_offered(&Shape::Legs(3), &open_only).len(), 1);
    assert_eq!(accounts_offered(&shape, &accounts()).len(), accounts().len());
}

#[test]
fn what_the_editor_says_is_the_qmls() {
    assert_eq!(
        split_note(3),
        "This payment has 3 legs of its own, so only its date and description can be changed \
         here."
    );
    // :942-947.
    let tail = " If it was recorded from a recurring payment, that occurrence returns to the \
                forecast.";
    let head = "Click Delete again to confirm. Cannot be undone.";
    assert_eq!(armed_line(0), format!("{head}{tail}"));
    assert_eq!(armed_line(1), format!("{head} Breaks the chain here (1 link).{tail}"));
    assert_eq!(armed_line(2), format!("{head} Breaks the chain here (2 links).{tail}"));
    assert_eq!(saved_words("Fromagerie"), "Fromagerie: saved");
    assert_eq!(deleted_words("Cheese shop"), "Cheese shop: deleted");
}

// ---- the editor in a window over a throwaway book ----

/// The window over a throwaway book with the register's payments
/// (`payments::tests::booked`), the editor open on the payment described
/// as `description`.
fn editing(name: &str, description: &str) -> (Over, MorePayments, i64) {
    let (t, made) = booked(name);
    let id = id_of(&t, description);
    let mut w = Over::new(t, Panel::Payments);
    open_pane(w.state(), Pane::Edit(id));
    w.o.sync();
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(id)));
    (w, made, id)
}

/// Payment `id` as the book has it now.
fn stored(t: &Throwaway, id: i64) -> Option<Txn> {
    every(t).into_iter().find(|txn| txn.id == id)
}

/// Its legs but a conversion's own, as (account, amount), by account.
fn real_legs(txn: &Txn) -> Vec<(i64, i64)> {
    let mut legs: Vec<(i64, i64)> = txn
        .postings
        .iter()
        .filter(|leg| leg.kind != "conversion")
        .map(|leg| (leg.account_id, leg.amount_minor))
        .collect();
    legs.sort();
    legs
}

/// `text` typed into `input` over all it holds, `held`.
fn retype(w: &mut Over, input: NodeRef, held: Signal<String>, text: &str) {
    give_the_keys(input, held);
    w.o.sync();
    w.o.type_in(text);
}

#[test]
fn the_editor_opens_filled_from_the_row_its_pencil_is_on() {
    let (t, made) = booked("editor-opens");
    let (current, groceries) = (account(&t, "Current"), account(&t, "Groceries"));
    let mut w = Over::high(t, Panel::Payments, crate::payments::tests::TALL);
    let pencil = icons::CREATE.ch.to_string();
    let at = crate::payments::tests::on_the_row(&mut w.o, "Cheese shop", &pencil);
    w.o.click(at);
    w.o.sync();
    let e = w.p().edit;
    assert_eq!(e.date.get_untracked(), "2/12/2026");
    assert_eq!(e.amount.get_untracked(), "9.30");
    assert_eq!(e.description.get_untracked(), "Cheese shop");
    assert_eq!((e.from.get_untracked(), e.to.get_untracked()), (Some(current), Some(groceries)));
    assert!(w.o.says(&crate::payments::pane::edit_title(made.cheese)));
    assert!(w.o.says("amount (GBP)"));
    assert!(!w.o.says(ENTER_ARRIVED), "one currency: nothing arrives");
    assert!(!w.o.says(&armed_line(0)));
    // Nothing is asked of the core to fill it.
    assert!(w.taken(reply::UPDATE).is_empty());
    // Another payment opened in its place fills it from that row.
    open_pane(w.state(), Pane::Edit(made.butcher));
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "14.75");
    assert_eq!(e.description.get_untracked(), "Butcher");
}

#[test]
fn amounts_filled_before_the_scales_were_known_are_filled_again_once_they_are() {
    let (t, made) = booked("editor-scales");
    let currencies = t.call("currency.list", json!({}));
    let mut w = Over::new(t, Panel::Payments);
    let (state, e) = (w.state(), w.p().edit);
    // Before currency.list has answered every currency is read at 2
    // places.
    state.loaded.update(|loaded| loaded.currencies = None);
    open_pane(state, Pane::Edit(made.cheese));
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "9.30");
    // It answers that GBP has 3: the amount is what the book has, 930
    // thousandths, and not 9.300.
    let mut three = currencies.clone();
    for currency in three.as_array_mut().unwrap() {
        if currency["code"] == "GBP" {
            currency["minor_digits"] = json!(3);
        }
    }
    let answered =
        |answer: serde_json::Value| state.loaded.update(|loaded| loaded.currencies = Some(answer));
    answered(three.clone());
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "0.930");
    // An amount typed in is left as it is.
    answered(currencies);
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "9.30");
    retype(&mut w, e.inputs.amount, e.amount, "12.50");
    answered(three);
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "12.50");
}

#[test]
fn refilled_fills_again_only_what_was_not_typed_in() {
    let before = scales_of(&[("GBP", 2), ("EUR", 2)]);
    let now = scales_of(&[("GBP", 3), ("EUR", 2)]);
    let txn = txn(converted_legs());
    let filled = prefill(&txn, &before);
    let both = (filled.amount.as_str(), filled.arrives.as_str());
    let (amount, arrives) = refilled(&txn, both, &before, &now);
    assert_eq!(amount, Some(prefill(&txn, &now).amount));
    assert_eq!(arrives, None, "EUR's scale is the same");
    assert_eq!(refilled(&txn, ("1.00", both.1), &before, &now), (None, None));
    assert_eq!(refilled(&txn, both, &before, &before), (None, None));
}

#[test]
fn a_payment_saved_sends_its_legs_restated_and_the_book_has_them() {
    let (mut w, _, cheese) = editing("editor-plain", "Cheese shop");
    let (current, rent) = (account(&w.t, "Current"), account(&w.t, "Rent"));
    let e = w.p().edit;
    e.date.set("29/11/2026".into());
    e.description.set("  Fromagerie ".into());
    e.to.set(Some(rent));
    w.o.sync();
    retype(&mut w, e.inputs.amount, e.amount, "12.5");
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": cheese, "occurred_on": "2026-11-29", "description": "Fromagerie",
            "postings": [
                { "account_id": current, "amount_minor": -1_250 },
                { "account_id": rent, "amount_minor": 1_250 },
            ],
        })]
    );
    let now = stored(&w.t, cheese).unwrap();
    assert_eq!(now.description, "Fromagerie");
    assert_eq!(now.occurred_on, day(2026, 11, 29));
    assert_eq!(real_legs(&now), [(current, -1_250), (rent, 1_250)]);
    // The pane closes and a snackbar says what was saved, as the book has
    // it.
    assert_eq!(w.p().pane.get_untracked(), None);
    assert!(w.o.says("Fromagerie: saved"));
}

#[test]
fn across_two_currencies_what_arrives_is_asked_and_sent_as_a_conversion() {
    let (mut w, made, travel_card) = editing("editor-fx", "To the travel card");
    let current = account(&w.t, "Current");
    let e = w.p().edit;
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), ("100.00".into(), "117.12".into()));
    assert!(w.o.says("arrives as (EUR)"));
    assert!(w.o.says("1 GBP = 1.1712 EUR"));
    assert!(w.o.says(TWO_AMOUNTS));
    retype(&mut w, e.inputs.arrives, e.arrives, "120");
    // Enter in what arrives saves.
    w.o.key(NamedKey::Enter, NONE);
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": travel_card, "occurred_on": "2026-11-30", "description": "To the travel card",
            "conversion": {
                "from_account": current, "from_minor": 10_000,
                "to_account": made.travel, "to_minor": 12_000,
            },
        })]
    );
    let now = stored(&w.t, travel_card).unwrap();
    assert_eq!(real_legs(&now), [(current, -10_000), (made.travel, 12_000)]);
    // A conversion keeps what arrived while TO is taken away and chosen
    // again: in two currencies before and after.
    open_pane(w.state(), Pane::Edit(travel_card));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "120.00");
    e.to.set(None);
    w.o.sync();
    e.to.set(Some(made.travel));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "120.00");
}

#[test]
fn a_payment_that_becomes_a_conversion_has_what_arrives_emptied_until_it_is_typed() {
    // Her answer (10/12/2026): the cheese shop, 9.30 from Current to
    // Groceries, sent to the travel card in euros instead. The QML kept
    // what arrived at Groceries (:283), a rate of 1.
    let (mut w, made, cheese) = editing("editor-becomes-fx", "Cheese shop");
    let current = account(&w.t, "Current");
    let e = w.p().edit;
    assert_eq!(e.arrives.get_untracked(), "9.30");
    e.to.set(Some(made.travel));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "");
    assert!(w.o.says("arrives as (EUR)"));
    // No rate: what to do in its place, faint.
    let enter = w.o.text(ENTER_ARRIVED);
    assert_eq!(w.o.drawn_in(enter), token(TEXT_FAINT));
    assert!(!w.o.says("1 GBP = 1.0000 EUR"));
    assert_eq!(e.amount.get_untracked(), "9.30", "FROM's currency is the same");
    // Save is off, and Enter and Ctrl+Enter send nothing.
    assert!(every_way_to_save(&mut w).is_empty());
    retype(&mut w, e.inputs.arrives, e.arrives, "10.80");
    assert!(w.o.says("1 GBP = 1.1613 EUR"));
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": cheese, "occurred_on": "2026-12-02", "description": "Cheese shop",
            "conversion": {
                "from_account": current, "from_minor": 930,
                "to_account": made.travel, "to_minor": 1_080,
            },
        })]
    );
    let now = stored(&w.t, cheese).unwrap();
    assert_eq!(real_legs(&now), [(current, -930), (made.travel, 1_080)]);
}

#[test]
fn a_money_field_is_emptied_only_as_its_currency_changes() {
    // Known in one currency and now in another: emptied. The same, or
    // nothing known on either side: kept.
    assert!(empties(Some("GBP"), Some("EUR")));
    assert!(empties(Some("EUR"), Some("GBP")), "and back again");
    for (known, now) in [
        (Some("GBP"), Some("GBP")),
        (None, Some("EUR")),
        (Some("GBP"), None),
        (None, None),
    ] {
        assert!(!empties(known, now), "{known:?} {now:?}");
    }
    // What is known: each side's currency while its account is chosen, and
    // what was known while none is.
    let shape = Shape::of(&txn(converted_legs()).postings);
    let chosen = |ends| Currencies::chosen(&shape, ends, &accounts());
    let pair = |from: &str, to: &str| Currencies {
        from: Some(from.into()),
        to: Some(to.into()),
    };
    let (none, gbp_eur) = (Currencies::default(), pair("GBP", "EUR"));
    assert_eq!(none.then(chosen((Some(1), Some(4)))), gbp_eur);
    assert_eq!(gbp_eur.then(chosen((Some(1), None))), gbp_eur);
    assert_eq!(gbp_eur.then(chosen((None, Some(5)))), pair("GBP", "JPY"));
    assert_eq!(none.then(chosen((None, None))), none);
    assert_eq!(gbp_eur.then(chosen((Some(4), Some(1)))), pair("EUR", "GBP"));
    // An account not offered is none chosen.
    assert_eq!(chosen((Some(99), Some(4))), Currencies { from: None, to: Some("EUR".into()) });
    // What `check` says of the currencies is what is chosen, a search in a
    // field included: its account keeps its currency until another is
    // taken.
    let c = check(7, &shape, &Typed { from: Some(1), to: Some(4), to_untaken: true, ..typed() }, &accounts(), &scales());
    assert_eq!((c.from_currency, c.to_currency), (gbp_eur.from.clone(), gbp_eur.to.clone()));
    // Another shape chooses neither, and leaves what was known.
    let split = Shape::of(&split_legs());
    assert_eq!(Currencies::chosen(&split, (Some(1), Some(4)), &accounts()), none);
    assert_eq!(gbp_eur.then(Currencies::chosen(&split, (Some(1), Some(4)), &accounts())), gbp_eur);
}

#[test]
fn what_arrives_takes_the_amount_as_from_makes_a_payment_in_one_currency_a_conversion() {
    let pair = |from: &str, to: &str| Currencies {
        from: Some(from.into()),
        to: Some(to.into()),
    };
    let (s, emptied_) = (scales(), Some(String::new()));
    // In pounds, and FROM now in euros: the amount is emptied, and what
    // arrives takes it as typed.
    let (gbp, eur_gbp) = (pair("GBP", "GBP"), pair("EUR", "GBP"));
    assert_eq!(emptied(&gbp, &eur_gbp, "12.00", &s), (emptied_.clone(), Some("12.00".into())));
    assert_eq!(emptied(&gbp, &eur_gbp, "1,200.5", &s).1, Some("1,200.5".into()));
    // An amount that reads as none at that currency's scale empties both.
    for typed in ["", "  ", "0", "-3.00", "12.345", "twelve"] {
        assert_eq!(emptied(&gbp, &eur_gbp, typed, &s), (emptied_.clone(), emptied_.clone()), "{typed:?}");
    }
    let (jpy, gbp_jpy) = (pair("JPY", "JPY"), pair("GBP", "JPY"));
    assert_eq!(emptied(&jpy, &gbp_jpy, "1200", &s).1, Some("1200".into()));
    assert_eq!(emptied(&jpy, &gbp_jpy, "12.50", &s).1, emptied_);
    // A conversion already: what arrives was shown, and is kept.
    assert_eq!(emptied(&pair("GBP", "EUR"), &pair("JPY", "EUR"), "12.00", &s), (emptied_.clone(), None));
    // TO's change empties what arrives, whatever FROM does.
    assert_eq!(emptied(&gbp, &pair("GBP", "EUR"), "12.00", &s), (None, emptied_.clone()));
    assert_eq!(emptied(&gbp, &pair("EUR", "EUR"), "12.00", &s), (emptied_.clone(), emptied_.clone()));
    // No currency changes: neither is set.
    assert_eq!(emptied(&gbp, &gbp, "12.00", &s), (None, None));
    assert_eq!(emptied(&Currencies::default(), &eur_gbp, "12.00", &s), (None, None));
}

#[test]
fn the_field_to_fill_is_named_in_the_rates_place() {
    let (ready, refused) = (Amount::Ready(930), Amount::Refused(SWAP.into()));
    assert_eq!(to_enter(&Amount::Blank, &ready), ENTER_LEFT);
    assert_eq!(to_enter(&refused, &ready), ENTER_LEFT);
    assert_eq!(to_enter(&ready, &Amount::Blank), ENTER_ARRIVED);
    assert_eq!(to_enter(&Amount::Blank, &Amount::Unready), ENTER_BOTH);
    assert_eq!(
        [ENTER_LEFT, ENTER_ARRIVED, ENTER_BOTH],
        ["enter what left", "enter what arrived", "enter both amounts"]
    );
}

/// Save, Enter in the amount and in what arrives, and Ctrl+Enter in FROM:
/// what they sent, taken.
fn every_way_to_save(w: &mut Over) -> Vec<Value> {
    let e = w.p().edit;
    w.o.click_on("Save");
    for input in [e.inputs.amount, e.inputs.arrives] {
        input.focus();
        w.o.sync();
        w.o.key(NamedKey::Enter, NONE);
    }
    e.inputs.from.focus();
    w.o.sync();
    w.o.key(NamedKey::Enter, CTRL);
    w.taken(reply::UPDATE)
}

/// A new account named `name`, an asset in `currency`, in the throwaway
/// book: its id.
fn opened_in(t: &Throwaway, name: &str, currency: &str) -> i64 {
    let made = t.call(
        "account.create",
        json!({ "name": name, "kind": "asset", "currency": currency }),
    );
    made["id"].as_i64().unwrap()
}

#[test]
fn a_conversion_whose_to_changes_currency_has_what_arrives_emptied() {
    // The reviewer's case (10/12/2026): 100.00 GBP that arrived as 117.12
    // EUR on the travel card, sent to an account in dollars instead. Kept,
    // 117.12 would be sent as dollars, at 1 GBP = 1.1712 USD.
    let (t, _) = booked("editor-third-currency");
    let dollars = opened_in(&t, "Dollars", "USD");
    let (current, travel_card) = (account(&t, "Current"), id_of(&t, "To the travel card"));
    let mut w = Over::new(t, Panel::Payments);
    open_pane(w.state(), Pane::Edit(travel_card));
    w.o.sync();
    let e = w.p().edit;
    assert_eq!(e.arrives.get_untracked(), "117.12");
    e.to.set(Some(dollars));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "");
    assert_eq!(e.amount.get_untracked(), "100.00", "FROM's currency is the same");
    assert!(w.o.says("arrives as (USD)"));
    assert!(w.o.says(ENTER_ARRIVED) && !w.o.says("1 GBP = 1.1712 USD"));
    assert!(every_way_to_save(&mut w).is_empty());
    retype(&mut w, e.inputs.arrives, e.arrives, "125.40");
    assert!(w.o.says("1 GBP = 1.2540 USD"));
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": travel_card, "occurred_on": "2026-11-30", "description": "To the travel card",
            "conversion": {
                "from_account": current, "from_minor": 10_000,
                "to_account": dollars, "to_minor": 12_540,
            },
        })]
    );
}

#[test]
fn a_money_field_whose_currency_stays_keeps_what_it_holds_whatever_its_account() {
    let (t, made) = booked("editor-same-currency");
    let euros = opened_in(&t, "Euro savings", "EUR");
    let (rent, savings) = (account(&t, "Rent"), account(&t, "Savings"));
    let travel_card = id_of(&t, "To the travel card");
    let mut w = Over::new(t, Panel::Payments);
    let e = w.p().edit;
    // The cheese shop, to Rent and from Savings: pounds all the same.
    open_pane(w.state(), Pane::Edit(made.cheese));
    w.o.sync();
    e.to.set(Some(rent));
    w.o.sync();
    e.from.set(Some(savings));
    w.o.sync();
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), ("9.30".into(), "9.30".into()));
    // The payment to the travel card, to another account in euros.
    open_pane(w.state(), Pane::Edit(travel_card));
    w.o.sync();
    e.to.set(Some(euros));
    w.o.sync();
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), ("100.00".into(), "117.12".into()));
    assert!(w.o.says("1 GBP = 1.1712 EUR"));
    w.o.click_on("Save");
    let sent = w.taken(reply::UPDATE);
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0]["conversion"],
        json!({
            "from_account": account(&w.t, "Current"), "from_minor": 10_000,
            "to_account": euros, "to_minor": 11_712,
        })
    );
}

#[test]
fn a_payment_whose_from_changes_currency_has_its_amount_emptied_and_keeps_what_arrived() {
    // The cheese shop paid from the travel card in euros: 9.30 was pounds
    // that left Current, and is still what arrived at Groceries, in
    // pounds.
    let (mut w, made, cheese) = editing("editor-from-euros", "Cheese shop");
    let groceries = account(&w.t, "Groceries");
    let e = w.p().edit;
    e.from.set(Some(made.travel));
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "");
    assert_eq!(e.arrives.get_untracked(), "9.30");
    assert!(w.o.says("amount (EUR)") && w.o.says("arrives as (GBP)"));
    // No rate while the amount is empty: in its place, faint, the field to
    // fill.
    let enter = w.o.text(ENTER_LEFT);
    assert_eq!(w.o.drawn_in(enter), token(TEXT_FAINT));
    assert!(!w.o.says(ENTER_ARRIVED));
    assert!(every_way_to_save(&mut w).is_empty());
    retype(&mut w, e.inputs.amount, e.amount, "10.80");
    assert!(w.o.says("1 EUR = 0.8611 GBP"));
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": cheese, "occurred_on": "2026-12-02", "description": "Cheese shop",
            "conversion": {
                "from_account": made.travel, "from_minor": 1_080,
                "to_account": groceries, "to_minor": 930,
            },
        })]
    );
}

#[test]
fn an_amount_typed_in_one_currency_is_what_arrives_once_from_makes_it_a_conversion() {
    // The cheese shop's 9.30 corrected to 12.00 while all of it was
    // pounds, then paid from the travel card in euros: what arrived at
    // Groceries is the 12.00, where the hidden field still held the 9.30 it
    // was filled with.
    let (mut w, made, cheese) = editing("editor-typed-arrives", "Cheese shop");
    let groceries = account(&w.t, "Groceries");
    let e = w.p().edit;
    retype(&mut w, e.inputs.amount, e.amount, "12.00");
    w.o.sync();
    e.from.set(Some(made.travel));
    w.o.sync();
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), (String::new(), "12.00".into()));
    assert!(w.o.says("amount (EUR)") && w.o.says("arrives as (GBP)"));
    let enter = w.o.text(ENTER_LEFT);
    assert_eq!(w.o.drawn_in(enter), token(TEXT_FAINT));
    assert!(every_way_to_save(&mut w).is_empty());
    retype(&mut w, e.inputs.amount, e.amount, "13.90");
    assert!(w.o.says("1 EUR = 0.8633 GBP"));
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": cheese, "occurred_on": "2026-12-02", "description": "Cheese shop",
            "conversion": {
                "from_account": made.travel, "from_minor": 1_390,
                "to_account": groceries, "to_minor": 1_200,
            },
        })]
    );
}

#[test]
fn a_conversion_made_one_currency_by_from_and_a_conversion_again_has_what_left_arrive() {
    // The payment to the travel card, 100.00 pounds that arrived as 117.12
    // euros, paid from euros instead: one currency, and the hidden field
    // still holds 117.12. 50.00 typed, then from pounds again: what arrived
    // is the 50.00 euros that left.
    let (t, made) = booked("editor-one-and-back");
    let euros = opened_in(&t, "Euro savings", "EUR");
    let (current, travel_card) = (account(&t, "Current"), id_of(&t, "To the travel card"));
    let mut w = Over::new(t, Panel::Payments);
    open_pane(w.state(), Pane::Edit(travel_card));
    w.o.sync();
    let e = w.p().edit;
    e.from.set(Some(euros));
    w.o.sync();
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), (String::new(), "117.12".into()));
    assert!(!w.o.says("arrives as (EUR)"), "one currency: nothing arrives");
    retype(&mut w, e.inputs.amount, e.amount, "50.00");
    e.from.set(Some(current));
    w.o.sync();
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), (String::new(), "50.00".into()));
    assert!(w.o.says(ENTER_LEFT));
    retype(&mut w, e.inputs.amount, e.amount, "42.00");
    assert!(w.o.says("1 GBP = 1.1905 EUR"));
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": travel_card, "occurred_on": "2026-11-30", "description": "To the travel card",
            "conversion": {
                "from_account": current, "from_minor": 4_200,
                "to_account": made.travel, "to_minor": 5_000,
            },
        })]
    );
}

#[test]
fn an_amount_that_reads_as_none_leaves_what_arrives_empty_too_and_both_are_named() {
    let (mut w, made, _) = editing("editor-none-arrives", "Cheese shop");
    let e = w.p().edit;
    retype(&mut w, e.inputs.amount, e.amount, "0");
    e.from.set(Some(made.travel));
    w.o.sync();
    assert_eq!((e.amount.get_untracked(), e.arrives.get_untracked()), (String::new(), String::new()));
    let enter = w.o.text(ENTER_BOTH);
    assert_eq!(w.o.drawn_in(enter), token(TEXT_FAINT));
    retype(&mut w, e.inputs.amount, e.amount, "10.80");
    assert!(w.o.says(ENTER_ARRIVED) && !w.o.says(ENTER_BOTH));
    assert!(every_way_to_save(&mut w).is_empty());
}

#[test]
fn each_change_of_currency_empties_to_another_and_back_again() {
    let (mut w, made, cheese) = editing("editor-and-back", "Cheese shop");
    let (current, groceries) = (account(&w.t, "Current"), account(&w.t, "Groceries"));
    let e = w.p().edit;
    // TO taken away and chosen in euros: what arrives is emptied, and
    // typed.
    e.to.set(None);
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "9.30", "nothing chosen changes nothing");
    e.to.set(Some(made.travel));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "");
    retype(&mut w, e.inputs.arrives, e.arrives, "10.80");
    // Back to pounds: emptied again, for 10.80 was euros.
    e.to.set(Some(groceries));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "");
    assert_eq!(e.amount.get_untracked(), "9.30");
    // And to euros a third time, over what the field held then.
    e.arrives.set("9.30".into());
    w.o.sync();
    e.to.set(Some(made.travel));
    w.o.sync();
    assert_eq!(e.arrives.get_untracked(), "");
    e.to.set(Some(groceries));
    w.o.sync();
    // FROM the same: to euros and back, the amount emptied each time.
    e.from.set(Some(made.travel));
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "");
    retype(&mut w, e.inputs.amount, e.amount, "10.80");
    e.from.set(Some(current));
    w.o.sync();
    assert_eq!(e.amount.get_untracked(), "");
    assert!(every_way_to_save(&mut w).is_empty());
    // In one currency nothing more is asked: the amount typed, Save sends
    // it as both legs.
    retype(&mut w, e.inputs.amount, e.amount, "9.30");
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({
            "id": cheese, "occurred_on": "2026-12-02", "description": "Cheese shop",
            "postings": [
                { "account_id": current, "amount_minor": -930 },
                { "account_id": groceries, "amount_minor": 930 },
            ],
        })]
    );
}

#[test]
fn a_payment_of_more_legs_has_only_its_date_and_words_changed() {
    let (t, _) = booked("editor-legs");
    let (current, groceries, rent) = (account(&t, "Current"), account(&t, "Groceries"), account(&t, "Rent"));
    let made = t.call(
        "txn.create",
        json!({
            "occurred_on": "2026-12-03", "description": "Split",
            "postings": [
                { "account_id": current, "amount_minor": -3_000 },
                { "account_id": groceries, "amount_minor": 1_000 },
                { "account_id": rent, "amount_minor": 2_000 },
            ],
        }),
    );
    let split = made["id"].as_i64().unwrap();
    let mut w = Over::new(t, Panel::Payments);
    open_pane(w.state(), Pane::Edit(split));
    w.o.sync();
    assert!(w.o.says(&split_note(3)));
    assert!(!w.o.says("amount (GBP)") && !w.o.says(FROM) && !w.o.says(TO));
    let e = w.p().edit;
    e.description.set("Split three ways".into());
    e.date.set("2026-12-04".into());
    w.o.sync();
    w.o.click_on("Save");
    assert_eq!(
        w.taken(reply::UPDATE),
        [json!({ "id": split, "occurred_on": "2026-12-04", "description": "Split three ways" })]
    );
    let now = stored(&w.t, split).unwrap();
    assert_eq!(now.description, "Split three ways");
    let mut legs = vec![(current, -3_000), (groceries, 1_000), (rent, 2_000)];
    legs.sort();
    assert_eq!(real_legs(&now), legs);
}

#[test]
fn enter_in_a_field_and_ctrl_enter_anywhere_in_the_pane_save() {
    // :794, :805, :814.
    let (mut w, made, cheese) = editing("editor-enter", "Cheese shop");
    let e = w.p().edit;
    // In the amount.
    retype(&mut w, e.inputs.amount, e.amount, "15");
    w.o.key(NamedKey::Enter, NONE);
    let sent = w.taken(reply::UPDATE);
    assert_eq!((sent.len(), sent[0]["id"].as_i64()), (1, Some(cheese)));
    assert_eq!(sent[0]["postings"][1]["amount_minor"], 1_500);
    // In the date.
    open_pane(w.state(), Pane::Edit(made.butcher));
    w.o.sync();
    e.inputs.date.focus();
    w.o.sync();
    w.o.key(NamedKey::Enter, NONE);
    assert_eq!(w.taken(reply::UPDATE).len(), 1);
    // Ctrl+Enter in FROM, which takes nothing.
    open_pane(w.state(), Pane::Edit(made.butcher));
    w.o.sync();
    e.inputs.from.focus();
    w.o.sync();
    w.o.key(NamedKey::Enter, CTRL);
    let sent = w.taken(reply::UPDATE);
    assert_eq!((sent.len(), sent[0]["id"].as_i64()), (1, Some(made.butcher)));
}

#[test]
fn nothing_is_saved_with_an_amount_of_zero_not_read_or_from_and_to_the_same() {
    let (mut w, _, _) = editing("editor-never", "Cheese shop");
    let e = w.p().edit;
    let try_every_way = |w: &mut Over| {
        w.o.click_on("Save");
        e.inputs.amount.focus();
        w.o.sync();
        w.o.key(NamedKey::Enter, NONE);
        w.o.key(NamedKey::Enter, CTRL);
    };
    for amount in ["0", "0.00", "", "abc", "-5"] {
        retype(&mut w, e.inputs.amount, e.amount, amount);
        try_every_way(&mut w);
        assert!(w.taken(reply::UPDATE).is_empty(), "{amount:?}");
    }
    // What is wrong is said under the field once it is entered.
    retype(&mut w, e.inputs.amount, e.amount, "-5");
    w.o.key(NamedKey::Enter, NONE);
    assert!(w.o.says(crate::kit::money::SWAP));
    // FROM and TO the same, which is said beside the buttons.
    retype(&mut w, e.inputs.amount, e.amount, "9.30");
    e.to.set(e.from.get_untracked());
    w.o.sync();
    try_every_way(&mut w);
    assert!(w.taken(reply::UPDATE).is_empty());
    let differ = w.o.text(crate::kit::route::DIFFER);
    assert_eq!(w.o.drawn_in(differ), token(WARN_AMBER));
    assert_eq!(w.p().pane.get_untracked().map(|pane| pane.id()), Some(e.held.get_untracked().unwrap().id));
}

#[test]
fn delete_needs_a_second_press_and_is_disarmed_by_closing_saving_and_another_pane() {
    // :912-954.
    let (mut w, made, paid_off) = editing("editor-delete", "Card paid off");
    let e = w.p().edit;
    w.o.click_on(DELETE);
    assert!(e.armed.get_untracked());
    assert!(w.taken(DELETE_METHOD).is_empty());
    let said = w.o.text(&armed_line(1));
    assert_eq!(w.o.drawn_in(said), token(WARN_AMBER));
    assert!(w.o.says(DELETE_ARMED) && !w.o.says(DELETE));
    // Cancel disarms it, and closes: disarmed as it closes, not only as it
    // opens again.
    w.o.click_on(CANCEL);
    assert_eq!(w.p().pane.get_untracked(), None);
    assert!(!e.armed.get_untracked());
    open_pane(w.state(), Pane::Edit(paid_off));
    w.o.sync();
    assert!(!e.armed.get_untracked() && w.o.says(DELETE));
    // So does another payment, and the thread.
    for other in [Pane::Edit(made.cheese), Pane::Thread(paid_off)] {
        open_pane(w.state(), Pane::Edit(paid_off));
        w.o.sync();
        w.o.click_on(DELETE);
        assert!(e.armed.get_untracked());
        open_pane(w.state(), other);
        w.o.sync();
        assert!(!e.armed.get_untracked(), "{other:?}");
    }
    // And Save, here refused: the payment was deleted behind the editor's
    // back. The refusal is said on the status line, and the editor stays.
    open_pane(w.state(), Pane::Edit(made.cheese));
    w.o.sync();
    w.o.click_on(DELETE);
    w.t.call(DELETE_METHOD, json!({ "id": made.cheese }));
    let refused = w
        .t
        .book
        .borrow_mut()
        .call(reply::UPDATE, json!({ "id": made.cheese, "description": "Cheese shop" }))
        .unwrap_err();
    w.o.click_on("Save");
    assert!(!e.armed.get_untracked());
    assert_eq!(w.taken(reply::UPDATE).len(), 1);
    let words = Failed::Refused {
        code: String::new(),
        message: refused.message,
    }
    .to_string();
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(words.clone())));
    // On the status line, at the panel's foot, and in the header too.
    let line = w.o.in_the_panel(&words);
    assert_eq!(w.o.drawn_in(line), token(WARN_AMBER));
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    // Pressed twice, it deletes: the pane closes, and a snackbar says so.
    open_pane(w.state(), Pane::Edit(made.butcher));
    w.o.sync();
    w.o.click_on(DELETE);
    w.o.click_on(DELETE_ARMED);
    assert_eq!(w.taken(DELETE_METHOD), [json!({ "id": made.butcher })]);
    assert!(stored(&w.t, made.butcher).is_none());
    assert_eq!(w.p().pane.get_untracked(), None);
    assert!(w.o.says("Butcher: deleted"));
    assert_eq!(w.p().said.get_untracked(), None, "a write that went through says nothing");
}

#[test]
fn a_new_date_that_would_turn_a_link_round_is_said_in_the_windows_words_and_not_kept() {
    // Sophie's answer, 11/12/2026. The card paid off on 25/11/2026 is
    // linked from the money from savings that day: dated the day before,
    // the link would run backwards.
    let (mut w, _, paid_off) = editing("editor-redate", "Card paid off");
    let from_savings = id_of(&w.t, "From savings");
    let e = w.p().edit;
    e.date.set("24/11/2026".into());
    w.o.sync();
    w.o.click_on("Save");
    assert_eq!(w.taken(reply::UPDATE).len(), 1);
    assert_eq!(w.taken(reply::CHAIN), [json!({ "txn_id": paid_off })]);
    let words = format!(
        "#{from_savings} → #{paid_off} would run backwards: #{paid_off} would be dated \
         24/11/2026, before #{from_savings} on 25/11/2026; unlink them first"
    );
    assert_eq!(w.p().said.get_untracked(), Some(Said::error(words.clone())));
    // The header does not say it as well, in the core's words.
    assert_eq!(w.state().core.error.get_untracked(), "");
    // Where its first glyph is: the list's rows cut off at its foot start
    // in the rest of the line's box.
    let line = w.o.in_the_panel(&words);
    assert_eq!(w.o.drawn_in(RectI { width: 4, ..line }), token(WARN_AMBER));
    // The payment keeps its date, and the editor stays with what was typed.
    assert_eq!(stored(&w.t, paid_off).unwrap().occurred_on, day(2026, 11, 25));
    assert_eq!(w.p().pane.get_untracked(), Some(Pane::Edit(paid_off)));
    assert_eq!(e.date.get_untracked(), "24/11/2026");
    // The same day as the payment it comes from is forward: saved.
    e.date.set("25/11/2026".into());
    e.description.set("Card paid off in full".into());
    w.o.sync();
    w.o.click_on("Save");
    let now = stored(&w.t, paid_off).unwrap();
    assert_eq!((now.occurred_on, now.description.as_str()), (day(2026, 11, 25), "Card paid off in full"));
    assert_eq!(w.p().said.get_untracked(), None);
    // Any other refusal of the same write is the header's as well, as a
    // write's is: the payment deleted from the book behind the window's back.
    open_pane(w.state(), Pane::Edit(paid_off));
    w.o.sync();
    w.t.call("txn.delete", json!({ "id": paid_off }));
    e.description.set("Card paid off at last".into());
    w.o.sync();
    w.o.click_on("Save");
    let refused = w.p().said.get_untracked().expect("the refusal is said");
    assert!(!refused.text.is_empty());
    assert_eq!(w.state().core.error.get_untracked(), refused.text);
}

#[test]
fn a_refusal_for_a_link_turned_round_says_nothing_once_the_editor_has_left_the_payment() {
    // The chain is held until it is let go, after the editor has moved on.
    let (mut o, scratch, t, made) = like_a_book("editor-redate-late", |t, made| {
        let chain = t.call(reply::CHAIN, json!({ "txn_id": made.paid_off }));
        format!(
            r#"        txn.update) printf '{{"id":%s,"error":{{"code":"backwards_link","message":"the link would run backwards"}}}}\n' "$(id_of "$line")" ;;
        link.chain) held=$line ;;
        release) answer "$held" {}; answer "$line" '[]' ;;"#,
            quoted(&chain)
        )
    });
    let (state, p) = (o.state, o.state.payments);
    let (from_savings, paid_off) = (id_of(&t, "From savings"), made.paid_off);
    let saved_on_the_day_before = |o: &mut Open, chains: usize| {
        p.edit.date.set("24/11/2026".into());
        o.sync();
        o.click_on("Save");
        heard_all(state);
        assert_eq!(scratch.asked(reply::CHAIN).len(), chains);
    };
    let released = |o: &mut Open| {
        state.request("release", json!({}), |_| {});
        heard_all(state);
        heard_all(state);
        o.sync();
    };
    // On the payment still as the chain answers: the link is named.
    open_pane(state, Pane::Edit(paid_off));
    o.sync();
    saved_on_the_day_before(&mut o, 1);
    released(&mut o);
    let words = format!(
        "#{from_savings} → #{paid_off} would run backwards: #{paid_off} would be dated \
         24/11/2026, before #{from_savings} on 25/11/2026; unlink them first"
    );
    assert_eq!(p.said.get_untracked(), Some(Said::error(words.clone())));
    // Another payment opened before it answers: nothing is said.
    saved_on_the_day_before(&mut o, 2);
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    released(&mut o);
    assert_eq!(p.said.get_untracked(), None);
    // Nor once the editor is closed.
    open_pane(state, Pane::Edit(paid_off));
    o.sync();
    saved_on_the_day_before(&mut o, 3);
    close_pane(state);
    o.sync();
    released(&mut o);
    assert_eq!(p.said.get_untracked(), None);
    assert!(!o.says(&words));
}

#[test]
fn a_payment_saved_out_of_the_search_is_kept_where_it_was() {
    let (mut w, made, _) = editing("editor-kept", "Cheese shop");
    w.search_for("shop");
    assert_eq!(w.shown()[1], made.cheese);
    let e = w.p().edit;
    e.description.set("Fromagerie".into());
    w.o.sync();
    w.o.click_on("Save");
    assert_eq!(w.taken(reply::UPDATE).len(), 1);
    assert!(!w.listed().contains(&made.cheese));
    assert_eq!(w.shown()[1], made.cheese);
    assert!(w.o.says(KEPT_NOTE));
    assert_eq!(w.p().pane.get_untracked(), None);
}

// ---- over the fake core process ----

/// The window over the fake core, answering as a throwaway book with the
/// register's payments does, and each other method as `arms` say.
fn over_the_fake(name: &str, arms: &str) -> (Open, Scratch, MorePayments) {
    let (o, scratch, _, made) = like_a_book(name, |_, _| arms.to_owned());
    (o, scratch, made)
}

#[test]
fn a_save_pressed_again_while_it_is_in_flight_is_one_write_and_a_core_that_stops_is_said() {
    let arms = r#"        txn.update|txn.delete) held=$line ;;"#;
    let (mut o, scratch, made) = over_the_fake("editor-once", arms);
    let (state, p) = (o.state, o.state.payments);
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    p.edit.description.set("Fromagerie".into());
    o.sync();
    o.click_on("Save");
    heard_all(state);
    o.sync();
    assert!(p.saving.get_untracked());
    // "Link N" says it too while the write is in flight.
    o.click_beside(CANCEL, SAVING);
    p.edit.inputs.amount.focus();
    o.sync();
    o.key(NamedKey::Enter, NONE);
    o.key(NamedKey::Enter, CTRL);
    o.click_on(DELETE);
    // Cancel closes nothing while the write is in flight.
    o.click_on(CANCEL);
    heard_all(state);
    assert_eq!(scratch.asked(reply::UPDATE).len(), 1);
    assert!(scratch.asked(DELETE_METHOD).is_empty());
    assert!(!p.edit.armed.get_untracked());
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    // The core stops before it answers: the kit's words, and the editor
    // as it was, to try again.
    state.request("die", json!({}), |_| {});
    until("the core is gone", || {
        pump();
        !p.saving.get_untracked()
    });
    o.sync();
    assert_eq!(p.said.get_untracked(), Some(Said::error(Write::Change.stopped())));
    assert!(o.says(Write::Change.stopped()));
    assert_eq!(p.pane.get_untracked(), Some(Pane::Edit(made.cheese)));
    assert_eq!(p.edit.description.get_untracked(), "Fromagerie");
    // The write the exit answered is no longer in flight, and nothing holds
    // the editor; nor does one that is not sent, after it.
    assert_eq!(state.core.writing.get_untracked(), 0);
    assert!(!untrack(|| p.held()));
    o.click_on("Save");
    let not_sent = Write::Change.failed(&Failed::NotRunning);
    assert_eq!(p.said.get_untracked(), Some(Said::error(not_sent)));
    assert_eq!(state.core.writing.get_untracked(), 0);
    assert!(!untrack(|| p.held()));
}

#[test]
fn a_delete_pressed_again_while_it_is_in_flight_deletes_once() {
    let arms = r#"        txn.delete) held=$line ;;
        release) answer "$held" '{"deleted":0}'; answer "$line" '[]' ;;"#;
    let (mut o, scratch, made) = over_the_fake("editor-delete-once", arms);
    let (state, p) = (o.state, o.state.payments);
    open_pane(state, Pane::Edit(made.cheese));
    o.sync();
    o.click_on(DELETE);
    o.click_on(DELETE_ARMED);
    heard_all(state);
    o.sync();
    assert!(p.saving.get_untracked());
    // Disarmed as it acted, and off while its write is in flight.
    o.click_on(DELETE);
    assert!(!p.edit.armed.get_untracked());
    heard_all(state);
    assert_eq!(scratch.asked(DELETE_METHOD), [json!({ "id": made.cheese })]);
    state.request("release", json!({}), |_| {});
    heard_all(state);
    heard_all(state);
    o.sync();
    assert_eq!(p.pane.get_untracked(), None);
    assert!(o.says("Cheese shop: deleted"));
    assert_eq!(scratch.asked(DELETE_METHOD).len(), 1);
}

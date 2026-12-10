//! The money field: an amount typed in monospace, read by the core's own
//! rule at the scale of its currency, and what each form makes of it
//! ([`MoneyRule`]).
//!
//! The QML asked the core what a typed amount means, `money.parse`, at
//! every keystroke (modules/EntryForm.qml:191-215, and the same in every
//! form that takes an amount), so that the rule is the core's alone
//! (EntryForm.qml:18-20). Here the rule is that same function,
//! `minka_ledger::money::parse_minor`, called in this process: no round
//! trip, and no answer for a keystroke that comes in after the next one's.
//! Its refusals are the core's words, as the QML showed them.
//!
//! The amount is read again whenever the text or the scale changes
//! ([`reading`]), so a field whose currency follows a chosen account reads
//! what is typed at the new scale. The QML did that for a chain's stops and
//! for the payments' editor (EntryForm.qml:141-148,
//! PaymentsPanel.qml:362-364), and not for the entry form's own amount,
//! which kept what it had read at the scale before.
//!
//! One rule more than the core's: a comma. The core passes over a comma as
//! it does over a space, so "1,50" is read as 150.00, although its comment
//! says such an amount is refused (src/money.rs:112-115, :123-138). Here a
//! comma has to separate thousands: one to three digits before the first,
//! three after each, and none after the point. An amount with any other
//! comma is refused, in [`COMMA`]'s words, rather than read as something
//! else.
//!
//! What is refused shows as the QML's `Field.invalid` did, in the field's
//! error colours (modules/Field.qml:25, :36), and the words are under the
//! field, where md3e's field says what is wrong with what is typed: the
//! QML put them in the form's status line. They show once what is typed is
//! entered, by Enter or by leaving the field, and typing puts them away
//! again until the next time, as md3e's date field says that what is typed
//! is no date (`TextFieldStyle::complaint_once_entered`; her pick,
//! 7/12/2026): "1," on the way to "1,234.50" says nothing. Every refusal
//! waits so, the comma's, the forms' and the core's. The amount is refused
//! all the while, so a form's button that reads it stays off, and what the
//! field holds before anything is typed in it is said at once.

use crate::model::Scales;
use crate::theme::{FIELD_W, MONO_FAMILY};
use anti_webui::prelude::*;
use anti_webui_md3e::components::{TextFieldStyle, outlined_text_field};
use minka_ledger::money::{Minor, MoneyError, parse_minor};

/// What the forms that send money one way say of an amount below zero
/// (modules/EntryForm.qml:212, modules/PaymentsPanel.qml:335).
pub const SWAP: &str = "an amount is always positive — swap from and to to send it the other way";
/// What the rest say of one below zero, or of zero (EntryForm.qml:138,
/// :233; modules/SeriesForm.qml:117; modules/RuleEditor.qml:220;
/// PaymentsPanel.qml:356).
pub const POSITIVE: &str = "an amount is always positive";
/// What is said of a comma that does not separate thousands.
pub const COMMA: &str =
    "a comma only separates thousands, as in 1,234.50 — the decimals come after a point";

/// How an amount that is read is signed for the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// As it is typed.
    AsTyped,
    /// Its size: a minus sign typed is dropped, for a form that keeps the
    /// direction itself (`Math.abs`, SeriesForm.qml:192,
    /// modules/OccurrenceEditor.qml:87, RuleEditor.qml:218).
    Size,
    /// Below zero, whatever is typed: a liability's opening balance is what
    /// is owed on it (`-Math.abs`, shell.qml:686-688,
    /// modules/AccountAdmin.qml:100).
    Owed,
}

/// What a form makes of an amount of zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zero {
    /// It is an amount like any other.
    Taken,
    /// It is not refused and nothing is said of it, but the form may not
    /// use it: its button stays off (EntryForm.qml:210-212).
    Unready,
    /// It is refused, in these words.
    Refused(&'static str),
}

/// What a form makes of what is typed, once the core's rule has read it:
/// how it is signed, whether an amount below zero is refused and in which
/// words, and what zero is. Each form's is one of the constants below, with
/// the QML's lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoneyRule {
    pub sign: Sign,
    /// What is said of an amount below zero once it is signed, which is
    /// then refused; with none it is taken.
    pub negative: Option<&'static str>,
    pub zero: Zero,
}

/// The amount of a payment to record (EntryForm.qml:191-215).
pub const PAYMENT: MoneyRule = MoneyRule {
    sign: Sign::AsTyped,
    negative: Some(SWAP),
    zero: Zero::Unready,
};
/// What arrives across a conversion (`validateTo`, EntryForm.qml:217-236).
pub const ARRIVING: MoneyRule = MoneyRule {
    sign: Sign::AsTyped,
    negative: Some(POSITIVE),
    zero: Zero::Unready,
};
/// What a chain's stop sends on (EntryForm.qml:122-140,
/// SeriesForm.qml:102-120), and what arrives in a payment edited
/// (PaymentsPanel.qml:341-358): zero is refused too.
pub const LEG: MoneyRule = MoneyRule {
    sign: Sign::AsTyped,
    negative: Some(POSITIVE),
    zero: Zero::Refused(POSITIVE),
};
/// The amount of a payment edited (`validateEditAmount`,
/// PaymentsPanel.qml:318-339): zero is refused in the same words as below
/// zero.
pub const PAYMENT_EDIT: MoneyRule = MoneyRule {
    sign: Sign::AsTyped,
    negative: Some(SWAP),
    zero: Zero::Refused(SWAP),
};
/// A new recurring payment's amount (SeriesForm.qml:180-198).
pub const SERIES: MoneyRule = MoneyRule {
    sign: Sign::Size,
    negative: None,
    zero: Zero::Unready,
};
/// One occurrence's amount (OccurrenceEditor.qml:78-95), which may be zero.
pub const OCCURRENCE: MoneyRule = MoneyRule {
    sign: Sign::Size,
    negative: None,
    zero: Zero::Taken,
};
/// A rule's amounts in its editor (`parsedAmount`, RuleEditor.qml:210-225).
pub const RULE: MoneyRule = MoneyRule {
    sign: Sign::Size,
    negative: None,
    zero: Zero::Refused(POSITIVE),
};
/// An account's opening balance (shell.qml:676-690, AccountAdmin.qml:80-101).
pub const OPENING: MoneyRule = MoneyRule {
    sign: Sign::AsTyped,
    negative: None,
    zero: Zero::Taken,
};
/// The same for a liability, whose opening balance is what is owed.
pub const OWED: MoneyRule = MoneyRule {
    sign: Sign::Owed,
    negative: None,
    zero: Zero::Taken,
};

/// What is typed comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Amount {
    /// Nothing, or only spaces. What that means is the form's: not ready
    /// for a payment's amount (EntryForm.qml:192-196), the leg before's for
    /// a stop (EntryForm.qml:123-128), no opening balance for an account
    /// (AccountAdmin.qml:91-94).
    Blank,
    /// An amount the form may use, in minor units, signed as its rule says.
    Ready(Minor),
    /// Zero, where the form's rule leaves its button off and says nothing.
    Unready,
    /// Refused: the field is in its error colours, and says these words.
    Refused(String),
}

impl Amount {
    /// The amount, in minor units, once the form may use it.
    pub fn ready(&self) -> Option<Minor> {
        match self {
            Amount::Ready(minor) => Some(*minor),
            _ => None,
        }
    }

    /// The words it is refused in, if it is.
    pub fn refusal(&self) -> Option<&str> {
        match self {
            Amount::Refused(words) => Some(words),
            _ => None,
        }
    }
}

/// What `text` comes to at a currency of `digits` decimal places, under
/// `rule`: read by the core's rule, with the comma's ([`COMMA`]), then
/// signed and checked as the form's rule says.
pub fn amount(text: &str, digits: u32, rule: MoneyRule) -> Amount {
    if text.trim().is_empty() {
        return Amount::Blank;
    }
    let typed = match parse_minor(text, digits) {
        Ok(minor) => minor,
        Err(e) => return Amount::Refused(e.to_string()),
    };
    if !commas_separate_thousands(text) {
        return Amount::Refused(COMMA.to_owned());
    }
    // The one amount with no size in an i64 is its least, and as typed it
    // is refused too: the core turns an amount about, an opening balance
    // for its other leg (src/lib.rs:534), where it would wrap.
    let signed = match rule.sign {
        Sign::AsTyped => typed.checked_neg().map(|_| typed),
        Sign::Size => typed.checked_abs(),
        Sign::Owed => typed.checked_abs().map(|size| -size),
    };
    let Some(minor) = signed else {
        return Amount::Refused(MoneyError::Overflow(text.to_owned()).to_string());
    };
    match (minor.signum(), rule.negative, rule.zero) {
        (-1, Some(words), _) => Amount::Refused(words.to_owned()),
        (0, _, Zero::Unready) => Amount::Unready,
        (0, _, Zero::Refused(words)) => Amount::Refused(words.to_owned()),
        _ => Amount::Ready(minor),
    }
}

/// Whether every comma in `text` separates thousands: in the whole part,
/// with one to three digits before the first and exactly three after each.
/// Only the digits, the commas and the point are looked at, since the
/// core's rule passes over the rest of what it takes, a symbol, a space or
/// the parentheses of an amount below zero. For a text the core's rule has
/// read, so with one point at most.
fn commas_separate_thousands(text: &str) -> bool {
    if !text.contains(',') {
        return true;
    }
    let kept: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
        .collect();
    let whole = match kept.split_once('.') {
        Some((_, fraction)) if fraction.contains(',') => return false,
        Some((whole, _)) => whole,
        None => kept.as_str(),
    };
    let mut groups = whole.split(',');
    let first = groups.next().unwrap_or_default();
    (1..=3).contains(&first.len()) && groups.all(|group| group.len() == 3)
}

/// What `text` comes to, read again whenever it or the scale changes:
/// `digits` is the scale of the currency it is in, which may follow an
/// account that is chosen.
pub fn reading(
    text: Signal<String>,
    digits: impl Fn() -> u32 + 'static,
    rule: MoneyRule,
) -> Memo<Amount> {
    memo(move || {
        let digits = digits();
        text.with(|text| amount(text, digits, rule))
    })
}

/// A money field: an md3e outlined text field bound to `text`, in
/// monospace (`Field.numeric`, modules/Field.qml:48-49), in its error
/// colours while `read` is refused, with the words under it then and with
/// nothing under it otherwise, once what is typed is entered: not while it
/// is typed. `style` says the rest: its label, say, "amount (GBP)". As wide
/// as an md3e field unless `.w(..)` says otherwise.
pub fn money_field(text: Signal<String>, read: Memo<Amount>, style: TextFieldStyle) -> Div {
    outlined_text_field(
        text,
        style
            .font_family(MONO_FAMILY)
            .complaint_once_entered(move || read.with(|read| read.refusal().map(str::to_owned))),
    )
}

/// A money field whose label is what `label` gives, as it changes: "amount
/// (GBP)", say, which follows the account chosen. md3e's field takes its
/// label as it is built, so this one is built again when the label
/// changes, with the style `style` makes of the new label; what is typed is
/// `text`'s, and stays. As wide as an md3e field unless `.w(..)` says
/// otherwise.
pub fn labelled_money_field(
    text: Signal<String>,
    read: Memo<Amount>,
    label: impl Fn() -> String + 'static,
    style: impl Fn(String) -> TextFieldStyle + 'static,
) -> Div {
    let label = memo(label);
    div().flex_none().w(FIELD_W).child(dyn_view(move || {
        let label = label.get();
        untrack(|| money_field(text, read, style(label)).w_full())
    }))
}

/// "amount (GBP)", or "amount" while nothing says which currency
/// (modules/EntryForm.qml:356, :427, :502).
pub fn labelled(word: &str, currency: Option<&str>) -> String {
    match currency {
        Some(code) => format!("{word} ({code})"),
        None => word.to_owned(),
    }
}

/// What is said across two currencies before both amounts are in
/// (modules/EntryForm.qml:517-519, modules/PaymentsPanel.qml:861). The
/// payment form's QML went on ", or fetch a starting point", for its "use
/// today's rate" button, which is not here (Sophie's pick, 7/12/2026):
/// what arrived is typed.
pub const ENTER_ARRIVED: &str = "enter what arrived";

/// The currencies a payment leaves and reaches, FROM's and TO's while each
/// is chosen, with the currencies' scales: what the payment form and the
/// payments' editor read their amounts at (`entry`, `payments::editor`).
#[derive(Clone, Copy)]
pub struct Ends<'a> {
    pub from: &'a Option<String>,
    pub to: &'a Option<String>,
    pub scales: &'a Scales,
}

impl Ends<'_> {
    /// The places an amount leaving is read at, and one arriving: a
    /// currency not chosen yet at 2, as the QML's `Money.digits("")` did
    /// (services/Money.qml:44-47).
    pub fn leaving_digits(&self) -> u32 {
        self.digits(self.from)
    }

    pub fn arriving_digits(&self) -> u32 {
        self.digits(self.to)
    }

    fn digits(&self, code: &Option<String>) -> u32 {
        self.scales.digits(code.as_deref().unwrap_or_default())
    }

    /// Both are chosen and they differ: what arrives is asked for.
    pub fn differ(&self) -> bool {
        self.from.is_some() && self.to.is_some() && self.from != self.to
    }

    /// currency.list has said the scale of each that is chosen: an amount
    /// is sent only at a scale said (`Scales::known`).
    pub fn scaled(&self) -> bool {
        [self.from, self.to]
            .into_iter()
            .flatten()
            .all(|code| self.scales.known(code).is_some())
    }

    /// The rate `from` leaving and `to` arriving, in minor units, make
    /// ([`implied_rate`]).
    pub fn rate(&self, from: Minor, to: Minor) -> Option<String> {
        let code = |code: &Option<String>| code.clone().unwrap_or_default();
        implied_rate(
            (from, self.leaving_digits(), &code(self.from)),
            (to, self.arriving_digits(), &code(self.to)),
        )
    }
}

/// "1 GBP = 1.1712 EUR": how many of the second currency one of the first
/// is, to four places, from what left and what arrived, each in its minor
/// units with its scale and its code. Shown, and never stored
/// (`impliedRate`, EntryForm.qml:263-273; `editRate`,
/// PaymentsPanel.qml:246-253). None when nothing left.
pub fn implied_rate(
    (from, from_digits, from_code): (Minor, u32, &str),
    (to, to_digits, to_code): (Minor, u32, &str),
) -> Option<String> {
    let whole = |minor: Minor, digits: u32| minor.unsigned_abs() as f64 / 10f64.powi(digits as i32);
    let (from, to) = (whole(from, from_digits), whole(to, to_digits));
    (from != 0.0).then(|| format!("1 {from_code} = {} {to_code}", four_places(to / from)))
}

/// `x`, at or above zero, to four places as JavaScript's `toFixed(4)`
/// writes it (EntryForm.qml:272, PaymentsPanel.qml:252): the nearest, and
/// of two as near the one above, where Rust's `{:.4}` takes the even one.
/// The two differ only for a double exactly half way, which is an odd
/// number of 32nds: 33/32, 1.03125, is 1.0313 there and would be 1.0312
/// here.
fn four_places(x: f64) -> String {
    let in_32nds = x * 32.0;
    if in_32nds.fract() == 0.0 && in_32nds % 2.0 == 1.0 {
        // An odd number n of 32nds below 2^53, so exact: x·10⁴ is n·312.5,
        // a half, and the whole number above it is 625·n / 2 rounded up.
        let above = (in_32nds as u64 * 625).div_ceil(2);
        return format!("{}.{:04}", above / 10_000, above % 10_000);
    }
    format!("{x:.4}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rule that takes everything as typed, to see what the core's rule
    /// and the comma's read.
    const PLAIN: MoneyRule = OPENING;

    #[test]
    fn an_amount_is_read_at_its_currencys_scale() {
        // Pounds, yen, a Gulf dinar and bitcoin: 2, 0, 3 and 8 places
        // (services/Money.qml:7-12).
        assert_eq!(amount("12.34", 2, PLAIN), Amount::Ready(1234));
        assert_eq!(amount("12", 2, PLAIN), Amount::Ready(1200));
        assert_eq!(amount("1000", 0, PLAIN), Amount::Ready(1000));
        assert_eq!(amount("1.5", 3, PLAIN), Amount::Ready(1500));
        assert_eq!(amount("0.00000001", 8, PLAIN), Amount::Ready(1));
        // What the core takes besides: a symbol, spaces, a thousands
        // separator, an accounting negative.
        assert_eq!(amount(" £1,234.56 ", 2, PLAIN), Amount::Ready(123_456));
        assert_eq!(amount("(12.34)", 2, PLAIN), Amount::Ready(-1234));
        assert_eq!(amount("1\u{a0}234.56", 2, PLAIN), Amount::Ready(123_456));
        // Too many places for the scale is refused in the core's words,
        // never rounded.
        assert_eq!(
            amount("1.005", 2, PLAIN),
            Amount::Refused("3 decimal places but the currency allows 2".into())
        );
        assert_eq!(
            amount("12.5", 0, PLAIN),
            Amount::Refused("1 decimal places but the currency allows 0".into())
        );
        assert_eq!(
            amount("lots", 2, PLAIN),
            Amount::Refused("not a number: \"lots\"".into())
        );
        // Nothing typed is the form's to decide.
        for blank in ["", "   ", "\t"] {
            assert_eq!(amount(blank, 2, PLAIN), Amount::Blank, "{blank:?}");
            assert_eq!(amount(blank, 2, PAYMENT), Amount::Blank, "{blank:?}");
        }
    }

    #[test]
    fn a_comma_has_to_separate_thousands() {
        // The QML's misreading: the core reads "1,50" as 150.00.
        assert_eq!(parse_minor("1,50", 2), Ok(15_000));
        for refused in [
            "1,50",
            "1,5",
            "12,3456",
            "1234,567",
            ",500",
            "1,,000",
            "1,000,00",
            "1.000,50",
            "1,000.5,0",
            "£1,50",
            "(1,50)",
            "1, 50",
            "1 234,56",
            "1,50 ",
            "0,99",
        ] {
            let read = amount(refused, 2, PLAIN);
            // Refused, and never read as a number: in the comma's words, or
            // in the core's where its own rule refuses it first.
            assert!(read.refusal().is_some(), "{refused:?}: {read:?}");
            if parse_minor(refused, 2).is_ok() {
                assert_eq!(read, Amount::Refused(COMMA.into()), "{refused:?}");
            }
        }
        // At any scale: "1,50" is no amount of yen either.
        assert_eq!(amount("1,50", 0, PLAIN), Amount::Refused(COMMA.into()));
        // Thousands separated, with or without the decimals.
        for (taken, minor) in [
            ("1,000", 100_000),
            ("1,234.50", 123_450),
            ("12,345,678.90", 1_234_567_890),
            ("999,999", 99_999_900),
            ("£1,000", 100_000),
            ("(1,000.01)", -100_001),
            ("-1,000", -100_000),
            ("1000", 100_000),
        ] {
            assert_eq!(amount(taken, 2, PLAIN), Amount::Ready(minor), "{taken:?}");
        }
    }

    #[test]
    fn each_form_signs_an_amount_and_says_what_it_refuses_as_the_qml_did() {
        let each = |rule: MoneyRule| ["5", "-5", "0", "-0"].map(|typed| amount(typed, 2, rule));
        let ready = Amount::Ready;
        let refused = |words: &str| Amount::Refused(words.into());
        // A payment: below zero refused with the swap words, zero quietly
        // not ready (EntryForm.qml:208-213).
        assert_eq!(
            each(PAYMENT),
            [ready(500), refused(SWAP), Amount::Unready, Amount::Unready]
        );
        assert_eq!(
            each(ARRIVING),
            [
                ready(500),
                refused(POSITIVE),
                Amount::Unready,
                Amount::Unready
            ]
        );
        assert_eq!(
            each(LEG),
            [
                ready(500),
                refused(POSITIVE),
                refused(POSITIVE),
                refused(POSITIVE)
            ]
        );
        assert_eq!(
            each(PAYMENT_EDIT),
            [ready(500), refused(SWAP), refused(SWAP), refused(SWAP)]
        );
        // The size of what is typed, the sign being the form's.
        assert_eq!(
            each(SERIES),
            [ready(500), ready(500), Amount::Unready, Amount::Unready]
        );
        assert_eq!(
            each(OCCURRENCE),
            [ready(500), ready(500), ready(0), ready(0)]
        );
        assert_eq!(
            each(RULE),
            [ready(500), ready(500), refused(POSITIVE), refused(POSITIVE)]
        );
        // An opening balance as typed; a liability's is what is owed.
        assert_eq!(each(OPENING), [ready(500), ready(-500), ready(0), ready(0)]);
        assert_eq!(each(OWED), [ready(-500), ready(-500), ready(0), ready(0)]);
        // The least i64 has no size, and the core would turn an opening of
        // it about: refused, not wrapped, by every rule. The one above it
        // is an amount like any other.
        let least = i64::MIN.to_string();
        assert_eq!(
            amount(&(i64::MIN + 1).to_string(), 0, OPENING),
            Amount::Ready(i64::MIN + 1)
        );
        for rule in [OPENING, SERIES, OWED] {
            assert_eq!(
                amount(&least, 0, rule),
                Amount::Refused(format!("amount out of range: {least:?}"))
            );
        }
    }
}

//! What the currencies panel makes of what is typed in it and of what the
//! book has (modules/CurrencyPanel.qml): the code read as it is typed and
//! what is said of it, the scale a code the ISO table knows has, what "Add
//! currency" sends, which of the book's currencies can go, and the words
//! of each. Nothing here draws or asks the core.
//!
//! The scale is the whole of it (CurrencyPanel.qml:7-15): it divides every
//! amount ever recorded in that currency, so a wrong one is a silent error
//! of a hundred times, and it cannot be guessed. A code the table knows
//! brings its own, and only a code it does not know asks for one.

use crate::kit::buttons::SAVING;
use crate::model::reply::Currency;
use serde_json::{Value, json};

/// The methods the panel calls (CurrencyPanel.qml:72, :88, :104).
pub const LIST: &str = "currency.list";
pub const CREATE: &str = "currency.create";
pub const DELETE: &str = "currency.delete";

/// ISO 4217's minor units for the codes the QML could state with
/// confidence, each with its name: anything else takes the way of a code
/// the table does not know rather than being guessed at
/// (CurrencyPanel.qml:33-58, exactly those entries). No currency of 18
/// decimal places is here: amounts are whole numbers of minor units in an
/// i64, and the core takes no more than 8 (:14-15).
pub const ISO_4217: [(&str, &str, u32); 44] = [
    ("USD", "US Dollar", 2),
    ("EUR", "Euro", 2),
    ("GBP", "Pound Sterling", 2),
    ("JPY", "Yen", 0),
    ("CHF", "Swiss Franc", 2),
    ("SEK", "Swedish Krona", 2),
    ("NOK", "Norwegian Krone", 2),
    ("DKK", "Danish Krone", 2),
    ("AUD", "Australian Dollar", 2),
    ("CAD", "Canadian Dollar", 2),
    ("NZD", "New Zealand Dollar", 2),
    ("PLN", "Zloty", 2),
    ("CZK", "Czech Koruna", 2),
    ("HUF", "Forint", 2),
    ("RON", "Romanian Leu", 2),
    ("BGN", "Bulgarian Lev", 2),
    ("TRY", "Turkish Lira", 2),
    ("ILS", "New Israeli Sheqel", 2),
    ("ZAR", "Rand", 2),
    ("MXN", "Mexican Peso", 2),
    ("BRL", "Brazilian Real", 2),
    ("INR", "Indian Rupee", 2),
    ("CNY", "Yuan Renminbi", 2),
    ("HKD", "Hong Kong Dollar", 2),
    ("SGD", "Singapore Dollar", 2),
    ("MYR", "Malaysian Ringgit", 2),
    ("THB", "Baht", 2),
    ("PHP", "Philippine Peso", 2),
    ("IDR", "Rupiah", 2),
    ("AED", "UAE Dirham", 2),
    ("SAR", "Saudi Riyal", 2),
    ("UAH", "Hryvnia", 2),
    ("KRW", "Won", 0),
    ("ISK", "Iceland Krona", 0),
    ("CLP", "Chilean Peso", 0),
    ("VND", "Dong", 0),
    ("BHD", "Bahraini Dinar", 3),
    ("IQD", "Iraqi Dinar", 3),
    ("JOD", "Jordanian Dinar", 3),
    ("KWD", "Kuwaiti Dinar", 3),
    ("LYD", "Libyan Dinar", 3),
    ("OMR", "Rial Omani", 3),
    ("TND", "Tunisian Dinar", 3),
    ("BTC", "Bitcoin", 8),
];

/// The decimal places a code the table does not know can be given, as its
/// chips offer them (:194), and the one chosen at first (:30). The core
/// takes 0 to 8 (src/lib.rs, "currency.create").
pub const DIGITS: [u32; 6] = [0, 2, 3, 4, 6, 8];
pub const FIRST_DIGITS: u32 = 2;

/// What the fields are called and hint at (:146-147, :179-180), and what
/// is over the decimal places' chips (:186) and the book's currencies
/// (:230).
pub const CODE_LABEL: &str = "code";
pub const CODE_HINT: &str = "CHF";
pub const NAME_LABEL: &str = "name";
pub const DIGITS_LABEL: &str = "decimal places";
pub const IN_THIS_BOOK: &str = "IN THIS BOOK";

/// The code typed, as it is checked and sent: without the spaces at its
/// ends, in capitals (:75).
pub fn code_of(typed: &str) -> String {
    typed.trim().to_uppercase()
}

/// Whether `code` is a code at all: three letters, A to Z (:76).
pub fn is_a_code(code: &str) -> bool {
    code.len() == 3 && code.bytes().all(|b| b.is_ascii_uppercase())
}

/// The name and the scale the table gives `code`, if it knows it
/// (:77-78).
pub fn known(code: &str) -> Option<(&'static str, u32)> {
    ISO_4217
        .iter()
        .find(|(known, _, _)| *known == code)
        .map(|&(_, name, digits)| (name, digits))
}

/// What is said of the code typed, beside it (:152-169).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Not three letters (:153).
    NotACode,
    /// A code the book has already (:79, :154).
    InTheBook,
    /// A code the table knows, with its name and scale (:155, :163-164).
    Known { name: &'static str, digits: u32 },
    /// Three letters the table does not know: a name and a scale are asked
    /// for (:156, :172-206).
    Unknown,
}

impl Verdict {
    /// The words beside the code (:153-156).
    pub fn words(self) -> &'static str {
        match self {
            Verdict::NotACode => "three letters",
            Verdict::InTheBook => "already in this book",
            Verdict::Known { name, .. } => name,
            Verdict::Unknown => "not a code I know — say how many decimal places",
        }
    }

    /// Their colour: `warnAmber` for a code the book has, `okGreen` for one
    /// the table knows, `textFaint` otherwise (:157-158).
    pub fn colour(self) -> u32 {
        match self {
            Verdict::InTheBook => crate::theme::WARN_AMBER,
            Verdict::Known { .. } => crate::theme::OK_GREEN,
            _ => crate::theme::TEXT_FAINT,
        }
    }

    /// The line under them for a code the table knows (:162-168).
    pub fn scale_line(self) -> Option<String> {
        match self {
            Verdict::Known { digits, .. } => Some(format!("{digits} decimal places (ISO 4217)")),
            _ => None,
        }
    }

    /// Whether a name and decimal places are asked for (:174).
    pub fn asks(self) -> bool {
        self == Verdict::Unknown
    }

    /// Whether "Add currency" is on, while no write is in flight (:212-213).
    pub fn may_add(self) -> bool {
        matches!(self, Verdict::Known { .. } | Verdict::Unknown)
    }
}

/// What is said of `code`, against the codes the book has, `codes`, in that
/// order: a code the book has is said so, whether the table knows it or not
/// (:153-156).
pub fn verdict(code: &str, codes: &[String]) -> Verdict {
    if !is_a_code(code) {
        Verdict::NotACode
    } else if codes.iter().any(|had| had == code) {
        Verdict::InTheBook
    } else if let Some((name, digits)) = known(code) {
        Verdict::Known { name, digits }
    } else {
        Verdict::Unknown
    }
}

/// What "Add currency" sends for `code`, which `verdict` was said of: the
/// table's name and scale for a code it knows; for one it does not, the
/// name typed, without the spaces at its ends, or the code where none is,
/// and the decimal places chosen (:81-89). None while it cannot be added.
pub fn create_params(code: &str, verdict: Verdict, name: &str, digits: u32) -> Option<Value> {
    let (name, digits) = match verdict {
        Verdict::Known { name, digits } => (name.to_owned(), digits),
        Verdict::Unknown => {
            let name = name.trim();
            (if name.is_empty() { code } else { name }.to_owned(), digits)
        }
        Verdict::NotACode | Verdict::InTheBook => return None,
    };
    Some(json!({ "code": code, "minor_digits": digits, "name": name }))
}

/// What "Add currency" says, and while its write is in flight (:211).
pub fn add_label(saving: bool) -> &'static str {
    if saving { SAVING } else { "Add currency" }
}

/// What the snackbar says once the core has made it, from what it answered,
/// or from what was sent where the answer does not say (:92).
pub fn added(answer: &Value, sent: &Value) -> String {
    let said = |name: &str| answer.get(name).filter(|v| !v.is_null()).unwrap_or(&sent[name]);
    let text = |name: &str| said(name).as_str().unwrap_or_default().to_owned();
    format!(
        "{} added — {}, {} decimal places",
        text("code"),
        text("name"),
        said("minor_digits")
    )
}

/// Whether a currency of the book can go, and so has its ×: none of its
/// accounts and payments, and not the book's display currency. A control
/// that could only ever be refused is worse than none (:243-247). The core
/// refuses some of the rest too, for a recurring payment, a rate or an
/// import profile in it (src/lib.rs, "currency.delete").
pub fn removable(currency: &Currency) -> bool {
    currency.accounts == 0 && currency.postings == 0 && !currency.is_display
}

/// A currency's chip: its code and, on every chip, its scale, which is
/// what silently ruins a book and what nobody thinks to check
/// (:258-273).
pub fn chip_label(currency: &Currency) -> String {
    format!("{} {}dp", currency.code, currency.minor_digits)
}

/// What a currency that cannot go is used as, after its scale: the
/// display currency, or how many accounts it has (:274-282).
pub fn used_as(currency: &Currency) -> Option<String> {
    if removable(currency) {
        None
    } else if currency.is_display {
        Some("display".to_owned())
    } else {
        Some(format!("{} acct", currency.accounts))
    }
}

/// What the snackbar says once the core has removed one (:106).
pub fn removed(code: &str) -> String {
    format!("{code} removed")
}

/// What removing `code` sends (:104).
pub fn delete_params(code: &str) -> Value {
    json!({ "code": code })
}

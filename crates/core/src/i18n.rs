//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Locale {
    #[default]
    En = 0,
    Es = 1,
    Pl = 2,
}

static LOCALE: AtomicU8 = AtomicU8::new(Locale::En as u8);

pub fn set_locale(l: Locale) {
    LOCALE.store(l as u8, Ordering::Relaxed);
}
pub fn locale() -> Locale {
    match LOCALE.load(Ordering::Relaxed) {
        1 => Locale::Es,
        2 => Locale::Pl,
        _ => Locale::En,
    }
}
pub fn set_polish(on: bool) {
    set_locale(if on { Locale::Pl } else { Locale::En });
}
pub fn polish() -> bool {
    locale() == Locale::Pl
}
pub fn spanish() -> bool {
    locale() == Locale::Es
}
pub fn lang_code() -> &'static str {
    match locale() {
        Locale::Es => "es",
        Locale::Pl => "pl",
        Locale::En => "en",
    }
}

fn table_pl() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}
fn table_es() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("es.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    match locale() {
        Locale::Es => table_es().get(en).copied().unwrap_or(en),
        Locale::Pl => table_pl().get(en).copied().unwrap_or(en),
        Locale::En => en,
    }
}
pub fn known(en: &str) -> bool {
    table_pl().contains_key(en) && table_es().contains_key(en)
}

fn es_plural(one: &str, many: &str) -> (&'static str, &'static str) {
    match (one, many) {
        ("file", "files") => ("archivo", "archivos"),
        ("window", "windows") => ("ventana", "ventanas"),
        ("item", "items") => ("elemento", "elementos"),
        ("character", "characters") => ("carácter", "caracteres"),
        ("day", "days") => ("día", "días"),
        ("agent waits for you", "agents wait for you") => ("agente te espera", "agentes te esperan"),
        ("agent at work", "agents at work") => ("agente trabajando", "agentes trabajando"),
        ("account with limits", "accounts with limits") => ("cuenta con límites", "cuentas con límites"),
        ("reset left to use", "resets left to use") => ("reinicio restante", "reinicios restantes"),
        _ => ("", ""),
    }
}

/// `n` of something, with Spanish and Polish plural forms.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    let word = match locale() {
        Locale::Pl => match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        },
        Locale::Es => {
            let (s, p) = es_plural(one, many);
            if !s.is_empty() {
                if n == 1 { s } else { p }
            } else if n == 1 {
                one
            } else {
                many
            }
        }
        Locale::En => {
            if n == 1 {
                one
            } else {
                many
            }
        }
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_ES: [&str; 12] = ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const MONTHS_ES_NOM: [&str; 12] = ["Enero", "Febrero", "Marzo", "Abril", "Mayo", "Junio", "Julio", "Agosto", "Septiembre", "Octubre", "Noviembre", "Diciembre"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];

const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_ES: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábado", "domingo"];
const SHORT_ES: [&str; 7] = ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];

pub fn weekday(w: usize) -> &'static str {
    match locale() {
        Locale::Es => DAYS_ES[w % 7],
        Locale::Pl => DAYS_PL[w % 7],
        Locale::En => DAYS[w % 7],
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    match locale() {
        Locale::Es => SHORT_ES[w % 7],
        Locale::Pl => SHORT_PL[w % 7],
        Locale::En => &DAYS[w % 7][..3],
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Es => MONTHS_ES_NOM[i],
        Locale::Pl => MONTHS_PL_NOM[i],
        Locale::En => MONTHS[i],
    }
}
/// Day names in Spanish/Polish are lowercase, except at the start of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `jueves, 24 de diciembre` / `czwartek, 24 grudnia`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    match locale() {
        Locale::Es => format!("{}, {} de {}", weekday(d.weekday()), d.d, MONTHS_ES[i]),
        Locale::Pl => format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i]),
        Locale::En => format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        set_locale(Locale::En);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_locale(Locale::Es);
        assert_eq!((f(1), f(2)), ("1 archivo".into(), "2 archivos".into()));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "jueves, 24 de diciembre");
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_polish(false);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
    }
}

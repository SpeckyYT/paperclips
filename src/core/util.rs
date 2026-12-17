use std::{fmt::Display, time::{Duration, Instant}};

use crate::{PaperClips, Ticks, business::Clips, core::Float};

pub fn floor_to(number: Float, power_of_ten: i32) -> Float {
    let factor = 10f64.powi(power_of_ten) as Float;
    (number / factor).floor() * factor
}
pub fn round_to(number: Float, power_of_ten: i32) -> Float {
    let factor = 10f64.powi(power_of_ten) as Float;
    (number / factor).round() * factor
}

pub fn time_cruncher(t: Duration) -> String {
    let secs = t.as_secs();
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;

    let mut string = String::with_capacity(16+1+5 + 2+1+7 + 2+1+7);

    if h > 0 {
        string.push_str(&h.to_string());
        string.push_str(" hour");
        if h != 1 { string.push('s'); }
        string.push(' ');
    }
    if m > 0 {
        string.push_str(&m.to_string());
        string.push_str(" minute");
        if m != 1 { string.push('s'); }
        string.push(' ');
    }
    if s > 0 || string.is_empty() {
        string.push_str(&s.to_string());
        string.push_str(" second");
        if s != 1 { string.push('s'); }
        string.push(' ');
    }

    string
}
pub const fn ticks_to_duration(ticks: Ticks) -> Duration {
    let seconds = (ticks / 100) as u64;
    let nanos = ((ticks % 100) * 10_000_000) as u32;
    Duration::new(seconds, nanos)
}
pub const fn ticks_to_secs_float(ticks: Ticks) -> Float {
    ticks as Float / 100.0
}
impl PaperClips {
    pub fn milestone_string(&mut self, milestone: impl Display) -> String {
        format!(
            "{} in {}",
            milestone,
            time_cruncher(ticks_to_duration(self.ticks)),
        )
    }
}

pub const fn powf(mut base: Float, mut exp: u32) -> Float {
    let mut result = 1.0;
    while exp > 0 {
        if exp % 2 == 1 {
            result *= base;
        }
        base *= base;
        exp /= 2;
    }
    result
}

pub fn number_cruncher(mut number: Clips, decimals: Option<u8>) -> String {
    let mut precision = decimals.unwrap_or(2);

    macro_rules! cruncher {
        ($($exp:literal => $name:literal)*) => {
            'a: {
                $(
                    let threshold = Clips::new(10).pow($exp);
                    if number >= threshold {
                        number /= threshold;
                        break 'a $name; 
                    }
                )*
                if number < Clips::new(1000) {
                    precision = 0;
                }
                ""
            }
        };
    }

    let suffix = cruncher! {
        51 => "sexdecillion"
        48 => "quindecillion"
        45 => "quattuordecillion"
        42 => "tredecillion"
        39 => "duodecillion"
        36 => "undecillion"
        33 => "decillion"
        30 => "nonillion"
        27 => "octillion"
        24 => "septillion"
        21 => "sextillion"
        18 => "quintillion"
        15 => "quadrillion"
        12 => "trillion"
        9 => "billion"
        6 => "million"
        3 => "thousand"
    };

    if suffix.is_empty() {
        format!("{:.prec$}", number, prec = precision as usize)
    } else {
        format!("{:.prec$} {}", number, suffix, prec = precision as usize)
    }
}

#[inline]
pub fn number_and_plural<T: Display + From<u8> + PartialEq>(quantity: T, (singular, plural): (&str, &str)) -> String {
    format!(
        "{quantity} {}",
        if quantity == T::from(1) {
            singular
        } else {
            plural
        }
    )
}

#[inline]
pub const fn ticks(duration: Duration, hertz: Duration) -> Ticks {
    duration.as_nanos().div_ceil(hertz.as_nanos()) as Ticks
}

#[inline]
pub const fn ticks_10ms(duration: Duration) -> Ticks {
    ticks(duration, Duration::from_millis(10))
}

const BLINK_INTERVAL: Ticks = 30;
const MAX_BLINK_DURATION: Ticks = BLINK_INTERVAL * 12;

/// Returns if the element should be enabled/normal
pub fn blink(instant: Instant) -> bool {
    let millis = instant.elapsed().as_millis();
    if millis > MAX_BLINK_DURATION as u128 {
        return true
    }
    millis / BLINK_INTERVAL as u128 % 2 == 1
}

#[macro_export]
macro_rules! u256 {
    ($value:literal) => {{
        const VALUE: $crate::business::Clips = $crate::business::Clips::const_from_str_prefixed(stringify!($value));
        VALUE
    }};
}

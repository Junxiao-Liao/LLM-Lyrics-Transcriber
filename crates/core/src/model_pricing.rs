use serde::{Deserialize, Serialize};

const NANO_USD_PER_USD: u64 = 1_000_000_000;
const NANO_USD_DECIMAL_PLACES: usize = 9;
const PER_TOKEN_TO_NANO_USD_PER_MILLION_EXPONENT: i32 = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct UsdPerMillionTokens {
    nano_usd: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelTokenPrices {
    pub input: Option<UsdPerMillionTokens>,
    pub output: Option<UsdPerMillionTokens>,
    pub audio_input: Option<UsdPerMillionTokens>,
}

impl UsdPerMillionTokens {
    pub fn from_usd_per_token(price_per_token: &str) -> Option<Self> {
        let normalized = price_per_token.trim().to_ascii_lowercase();
        let (mantissa, exponent) = normalized
            .split_once('e')
            .map(|(mantissa, exponent)| Some((mantissa, exponent.parse::<i32>().ok()?)))
            .unwrap_or(Some((normalized.as_str(), 0)))?;
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        let digits = format!("{whole}{fraction}");
        if digits.is_empty() || !digits.chars().all(|digit| digit.is_ascii_digit()) {
            return None;
        }
        let coefficient = digits.parse::<u128>().ok()?;
        let power_of_ten = exponent
            .checked_sub(i32::try_from(fraction.len()).ok()?)?
            .checked_add(PER_TOKEN_TO_NANO_USD_PER_MILLION_EXPONENT)?;
        let scale = 10u128.checked_pow(power_of_ten.unsigned_abs())?;
        let nano_usd = if power_of_ten >= 0 {
            coefficient.checked_mul(scale)?
        } else {
            coefficient.checked_add(scale / 2)? / scale
        };
        u64::try_from(nano_usd)
            .ok()
            .map(|nano_usd| Self { nano_usd })
    }

    pub fn is_free(self) -> bool {
        self.nano_usd == 0
    }
}

impl ModelTokenPrices {
    pub fn is_empty(&self) -> bool {
        self.known_prices().next().is_none()
    }

    pub fn is_free(&self) -> bool {
        !self.is_empty() && self.known_prices().all(UsdPerMillionTokens::is_free)
    }

    fn known_prices(&self) -> impl Iterator<Item = UsdPerMillionTokens> {
        [self.input, self.output, self.audio_input]
            .into_iter()
            .flatten()
    }
}

pub fn format_usd_per_million_tokens(price: UsdPerMillionTokens) -> String {
    let whole = price.nano_usd / NANO_USD_PER_USD;
    let fraction = format!(
        "{:0width$}",
        price.nano_usd % NANO_USD_PER_USD,
        width = NANO_USD_DECIMAL_PLACES
    );
    format!("${whole}.{:0<2}", fraction.trim_end_matches('0'))
}

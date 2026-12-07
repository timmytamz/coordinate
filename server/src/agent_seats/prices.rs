use super::model::{ModelChoice, ModelChoices, PaysWith, SeatName};
use crate::talk::model::{AiProvider, TokenUsage};

const READ_IN_A_TYPICAL_REPLY: f64 = 8_000.0;
const WRITTEN_IN_A_TYPICAL_REPLY: f64 = 500.0;
const MICRO_DOLLARS_IN_A_DOLLAR: f64 = 1_000_000.0;

struct Price {
    family: &'static str,
    model: &'static str,
    openrouter_model: &'static str,
    label: &'static str,
    blurb: &'static str,
    read: f64,
    written: f64,
}

const PRICES: [Price; 4] = [
    Price {
        family: "claude-haiku-5-5",
        model: "claude-haiku-5-5",
        openrouter_model: "anthropic/claude-haiku-5.5",
        label: "Haiku 5.5",
        blurb: "Cheapest, fine for short replies",
        read: 0.10,
        written: 0.50,
    },
    Price {
        family: "claude-sonnet-5-5",
        model: "claude-sonnet-5-5",
        openrouter_model: "anthropic/claude-sonnet-5.5",
        label: "Sonnet 5.5",
        blurb: "Good balance",
        read: 2.0,
        written: 10.0,
    },
    Price {
        family: "claude-opus-5-5",
        model: "claude-opus-5-5",
        openrouter_model: "anthropic/claude-opus-5.5",
        label: "Opus 5.5",
        blurb: "Strongest",
        read: 4.0,
        written: 20.0,
    },
    Price {
        family: "grok-4-3",
        model: "grok-4.3",
        openrouter_model: "x-ai/grok-4.3",
        label: "Grok 4.3",
        blurb: "Fast, good with tools",
        read: 1.25,
        written: 2.50,
    },
];
const UNKNOWN_MODEL: Price = Price {
    family: "",
    model: "",
    openrouter_model: "",
    label: "Other model",
    blurb: "Counted at the highest price we know",
    read: 4.0,
    written: 20.0,
};

fn family_of(model: &str) -> String {
    model
        .rsplit('/')
        .next()
        .unwrap_or(model)
        .to_lowercase()
        .replace('.', "-")
}

fn price_of(model: &str) -> &'static Price {
    let family = family_of(model);
    PRICES
        .iter()
        .find(|price| family == price.family)
        .unwrap_or(&UNKNOWN_MODEL)
}

pub fn cost_in_micro_dollars(model: &str, usage: TokenUsage) -> i64 {
    let price = price_of(model);
    (usage.read as f64 * price.read + usage.written as f64 * price.written).round() as i64
}

pub fn in_us_dollars(micro_dollars: i64) -> f64 {
    (micro_dollars as f64 / 100.0).round() / 10_000.0
}

pub fn in_micro_dollars(us_dollars: f64) -> i64 {
    (us_dollars * MICRO_DOLLARS_IN_A_DOLLAR).round() as i64
}

fn choice(price: &'static Price) -> ModelChoice {
    let per_reply = (READ_IN_A_TYPICAL_REPLY * price.read
        + WRITTEN_IN_A_TYPICAL_REPLY * price.written)
        / MICRO_DOLLARS_IN_A_DOLLAR;
    ModelChoice {
        model: price.model,
        openrouter_model: price.openrouter_model,
        label: price.label,
        blurb: price.blurb,
        us_dollars_per_million_read: price.read,
        us_dollars_per_million_written: price.written,
        us_dollars_per_reply: (per_reply * 10_000.0).round() / 10_000.0,
    }
}

pub fn model_choices() -> ModelChoices {
    ModelChoices {
        claude: PRICES[..3].iter().map(choice).collect(),
        grok: PRICES[3..].iter().map(choice).collect(),
    }
}

pub fn provider_for(seat: SeatName, pays_with: PaysWith) -> Option<AiProvider> {
    match (seat, pays_with) {
        (SeatName::Claude, PaysWith::Anthropic) => Some(AiProvider::Anthropic),
        (SeatName::Grok, PaysWith::Xai) => Some(AiProvider::Xai),
        (_, PaysWith::Openrouter | PaysWith::TalkOpenrouter) => Some(AiProvider::Openrouter),
        _ => None,
    }
}

pub fn default_model(seat: SeatName, provider: AiProvider) -> String {
    let family = match seat {
        SeatName::Claude => "claude-sonnet-5-5",
        SeatName::Grok => "grok-4.3",
    };
    match (seat, provider) {
        (SeatName::Claude, AiProvider::Openrouter) => "anthropic/claude-sonnet-5.5".into(),
        (SeatName::Grok, AiProvider::Openrouter) => "x-ai/grok-4.3".into(),
        _ => family.into(),
    }
}

pub fn agent_name(seat: SeatName) -> &'static str {
    match seat {
        SeatName::Claude => "Claude",
        SeatName::Grok => "Grok",
    }
}

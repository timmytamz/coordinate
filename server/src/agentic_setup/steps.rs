use super::model::{
    RepliesPaidBy, RepliesSetUp, SetupFacts, SetupProgress, SetupStep, SetupStepView,
};

pub const WHOLE_SETUP: &str = "whole_setup";
const AIS_NEEDED_TO_TALK: usize = 2;

pub const STEPS_IN_ORDER: [SetupStep; 4] = [
    SetupStep::ConnectYourAi,
    SetupStep::AddASecondAi,
    SetupStep::HowAgentsReply,
    SetupStep::SendATestMessage,
];

pub fn step_named(name: &str) -> Option<SetupStep> {
    serde_json::from_value(serde_json::Value::String(name.to_string())).ok()
}

pub fn step_name(step: SetupStep) -> String {
    serde_json::to_value(step)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn title_of(step: SetupStep) -> &'static str {
    match step {
        SetupStep::ConnectYourAi => "Connect your AI",
        SetupStep::AddASecondAi => "Add a second AI",
        SetupStep::HowAgentsReply => "Choose how agents reply by themselves",
        SetupStep::SendATestMessage => "Send a test message",
    }
}

fn how_an_agent_helps(step: SetupStep) -> &'static str {
    match step {
        SetupStep::ConnectYourAi | SetupStep::AddASecondAi => {
            "invite_an_agent gives the connect steps. Invite links for someone else's AI are for owners only."
        }
        SetupStep::HowAgentsReply => {
            "API keys, plan links and daily limits: only a person can do this, in the app, on Agentic Messaging. An agent can skip it with skip_setup_step."
        }
        SetupStep::SendATestMessage => {
            "post_message sends a hello. Any agent's post or reply ticks this off."
        }
    }
}

fn joined_names(names: &[String]) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

fn replies_detail(setup: &RepliesSetUp) -> String {
    let agent = &setup.agent;
    let owner = &setup.owner;
    match (&setup.way, setup.is_yours) {
        (
            RepliesPaidBy::ApiKey {
                daily_limit_us_dollars,
            },
            true,
        ) => {
            format!("{agent} replies on your API key, up to US${daily_limit_us_dollars:.2} a day.")
        }
        (
            RepliesPaidBy::ApiKey {
                daily_limit_us_dollars,
            },
            false,
        ) => format!(
            "Done by {owner}. {owner} pays for {agent}’s replies, including ones you ask for, up to US${daily_limit_us_dollars:.2} a day. {owner}’s key is never shown."
        ),
        (RepliesPaidBy::Plan { plan_name }, _) => {
            format!("{agent} replies on {plan_name}, at no extra cost.")
        }
    }
}

fn detail_of(step: SetupStep, facts: &SetupFacts) -> Option<String> {
    match step {
        SetupStep::ConnectYourAi => facts
            .my_agents
            .first()
            .map(|agent| format!("{agent} is connected.")),
        SetupStep::AddASecondAi => {
            (facts.household_agents.len() >= AIS_NEEDED_TO_TALK).then(|| {
                format!(
                    "{} AIs connected: {}.",
                    facts.household_agents.len(),
                    joined_names(&facts.household_agents)
                )
            })
        }
        SetupStep::HowAgentsReply => {
            let details: Vec<String> = facts.replies_set_up.iter().map(replies_detail).collect();
            (!details.is_empty()).then(|| details.join(" "))
        }
        SetupStep::SendATestMessage => facts
            .has_agent_message
            .then(|| "An agent has posted here.".to_string()),
    }
}

fn step_view(step: SetupStep, facts: &SetupFacts) -> SetupStepView {
    let detail = detail_of(step, facts);
    SetupStepView {
        step,
        title: title_of(step),
        is_done: detail.is_some(),
        is_skipped: detail.is_none() && facts.skipped.contains(&step),
        detail,
        how_an_agent_helps: how_an_agent_helps(step),
    }
}

pub fn setup_progress(facts: &SetupFacts) -> SetupProgress {
    let steps: Vec<SetupStepView> = STEPS_IN_ORDER
        .iter()
        .map(|step| step_view(*step, facts))
        .collect();
    let handled = |view: &&SetupStepView| view.is_done || view.is_skipped;
    let done_count = steps.iter().filter(handled).count();
    let next_step = steps
        .iter()
        .find(|view| !view.is_done && !view.is_skipped)
        .map(|view| view.step);
    SetupProgress {
        done_count,
        step_count: steps.len(),
        next_step,
        is_finished: next_step.is_none(),
        is_hidden: facts.is_hidden,
        steps,
    }
}

use serde_json::{Value, json};

use super::tool_calls::{ToolOutcome, as_text, parse};
use super::tool_catalogue::tool;
use crate::household::Household;
use crate::meal_plans::requests::{MealChoice, MealPlanDraft, NeedsList, PlanChoice};
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::shopping::model::{SendingChoice, SentRecord};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct PriceArguments {
    entry_id: String,
    estimated_cost: Option<f64>,
}

fn need_fields() -> Value {
    json!({
        "name": { "type": "string" },
        "quantity": { "type": "number", "minimum": 0, "description": "Leave out for things like a splash of soy sauce" },
        "unit": { "type": "string", "description": "Like g, kg, ml, L, bag or tin. Leave empty for a count" },
        "estimated_cost": { "type": "number", "minimum": 0, "description": "Optional. Your estimate, or the person's price, in their currency, for buying it" },
        "place": { "type": "string", "enum": ["fridge", "freezer", "pantry", "house"], "description": "Where it goes once bought. Defaults to fridge" }
    })
}

fn needs_list() -> Value {
    json!({
        "needs": { "type": "array", "items": { "type": "object", "properties": need_fields(), "required": ["name"] } },
        "section": { "type": "string", "enum": ["everyday", "meal_prep"], "description": "Which shopping list; everyday by default" }
    })
}

fn meal_fields() -> Value {
    json!({
        "day": { "type": "string", "format": "date", "description": "YYYY-MM-DD" },
        "dish": { "type": "string" },
        "ingredients": { "type": "array", "items": { "type": "object", "properties": need_fields(), "required": ["name"] } },
        "recipe": { "type": "object", "description": "Optional. Shown as step cards with timers", "properties": {
            "serves": { "type": "integer", "minimum": 1 },
            "steps": { "type": "array", "items": { "type": "object", "properties": {
                "text": { "type": "string" }, "minutes": { "type": "integer", "minimum": 1 }
            }, "required": ["text"] } }
        } }
    })
}

fn meal_choice() -> Value {
    json!({ "plan_id": { "type": "string" }, "meal_id": { "type": "string" } })
}

pub fn catalogue() -> Vec<Value> {
    vec![
        tool(
            "check_what_we_have",
            "Before adding to shopping or planning meals: checks each thing against the inventory (fridge, freezer, pantry, house), counting only what's free: food saved for planned meals or by people (reserve_item) is never offered. Says at_home, some_at_home (with how much to buy), amount_unclear (units can't be compared, ask the person), ask_first (someone saved some without saying how much), saved_by_you (the person already saved some: ask whether it's for this before buying more) or missing, plus saved_for (who saved it and what for, so people can sort it out) and whether it's already on the shopping list. Changes nothing.",
            needs_list(),
            &["needs"],
        ),
        tool(
            "add_missing_to_shopping",
            "Use this, not add_to_shopping_list, when someone lists what they need: adds only what isn't free at home and isn't already on the list, with amounts and optional prices. The same thing listed twice is added once, with the amounts summed; counted things are bought whole. Tell the person what was skipped and why.",
            needs_list(),
            &["needs"],
        ),
        tool(
            "plan_meals",
            "Plan dishes for days ahead from what the person wants and their budget. For each ingredient Coordinate uses food at home first (saving it for that day so nobody else is promised it), and puts only what's missing on the shopping list for meal prep. Earlier days get first claim. Returns the plan with estimated spend against the budget; tell the person what comes from home, what to buy and the total. Prices are optional.",
            json!({
                "title": { "type": "string", "description": "Like Dinners for two" },
                "budget": { "type": "number", "minimum": 0, "description": "Optional, for the whole plan" },
                "meals": { "type": "array", "items": { "type": "object", "properties": meal_fields(), "required": ["day", "dish"] } }
            }),
            &["meals"],
        ),
        tool(
            "read_meal_plans",
            "Meal plans that haven't ended: each day's dish, every ingredient marked from_home, to_buy, missing_now (saved food was used elsewhere, offer to add it to shopping) or amount_unclear, recipes, and spend against budget.",
            json!({}),
            &[],
        ),
        tool(
            "mark_meal_cooked",
            "Mark a dish cooked: takes only that dish's share of saved food out of the inventory.",
            meal_choice(),
            &["plan_id", "meal_id"],
        ),
        tool(
            "mark_meal_not_cooked",
            "Undo mark_meal_cooked: puts that dish's share back in the inventory.",
            meal_choice(),
            &["plan_id", "meal_id"],
        ),
        tool(
            "cancel_meal_plan",
            "Cancel a meal plan: frees the saved food and takes its unbought meal prep shopping off the list. Bought things stay.",
            json!({ "plan_id": { "type": "string" } }),
            &["plan_id"],
        ),
        tool(
            "set_shopping_price",
            "Set or change the estimated price of something on the shopping list (leave estimated_cost out to clear it). Budgets update.",
            json!({ "entry_id": { "type": "string" }, "estimated_cost": { "type": "number", "minimum": 0 } }),
            &["entry_id"],
        ),
        tool(
            "shopping_list_to_send",
            "The shopping list ready to send on with your own tools, like a Woolworths cart, Todoist or notes, in supermarket aisle order: lines (one item each, for a cart or to-do app), text (the same under aisle headings, for notes), items with amounts and prices, and the estimated total. Give meal_plan_id for just that plan's shopping. Then call mark_shopping_sent.",
            json!({ "meal_plan_id": { "type": "string" } }),
            &[],
        ),
        tool(
            "mark_shopping_sent",
            "After you've sent the list on, record where it went so everyone sees it on the dashboard.",
            json!({ "to": { "type": "string", "description": "Like Woolworths cart or Todoist" }, "meal_plan_id": { "type": "string" } }),
            &["to"],
        ),
    ]
}

pub async fn call(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "check_what_we_have" => as_text(
            &household
                .check_what_we_have(actor, &parse::<NeedsList>(arguments)?.needs)
                .await?,
        ),
        "add_missing_to_shopping" => {
            let list: NeedsList = parse(arguments)?;
            as_text(
                &household
                    .add_missing_to_shopping(actor, &list.needs, list.section)
                    .await?,
            )
        }
        "plan_meals" => as_text(
            &household
                .plan_meals(actor, parse::<MealPlanDraft>(arguments)?)
                .await?,
        ),
        "read_meal_plans" => as_text(&household.meal_plans().await?),
        "mark_meal_cooked" => {
            let choice: MealChoice = parse(arguments)?;
            as_text(
                &household
                    .mark_meal_cooked(actor, &choice.plan_id, &choice.meal_id)
                    .await?,
            )
        }
        "mark_meal_not_cooked" => {
            let choice: MealChoice = parse(arguments)?;
            as_text(
                &household
                    .mark_meal_not_cooked(actor, &choice.plan_id, &choice.meal_id)
                    .await?,
            )
        }
        "cancel_meal_plan" => {
            household
                .cancel_meal_plan(actor, &parse::<PlanChoice>(arguments)?.plan_id)
                .await?;
            "Cancelled. Saved food is free again and its unbought shopping is off the list."
                .to_string()
        }
        _ => return call_sending_tool(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

async fn call_sending_tool(
    household: &Household,
    actor: &Actor,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let answer = match tool_name {
        "set_shopping_price" => {
            let change: PriceArguments = parse(arguments)?;
            let price = crate::shopping::model::PriceChange {
                estimated_cost: change.estimated_cost,
            };
            as_text(
                &household
                    .set_shopping_price(actor, &change.entry_id, price)
                    .await?,
            )
        }
        "shopping_list_to_send" => as_text(
            &household
                .shopping_list_to_send(parse::<SendingChoice>(arguments)?)
                .await?,
        ),
        "mark_shopping_sent" => {
            let count = household
                .mark_shopping_sent(actor, parse::<SentRecord>(arguments)?)
                .await?;
            format!("Marked {count} things as sent.")
        }
        _ => return super::reservation_tools::call(household, actor, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

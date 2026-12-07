use serde_json::{Value, json};

use super::agent_context::AgentContext;
use super::arguments::{
    DeleteHouseholdArguments, JoinArguments, NameArguments, PersonArguments, StartArguments,
    WhoseAgent, WhoseAgentArguments,
};
use super::tool_calls::{ToolOutcome, as_text, parse};
use crate::agents::connecting::agent_invite;
use crate::households::management::require_owner;
use crate::households::model::HouseholdNaming;
use crate::http::public_address::{MCP_PATH, invite_path};
use crate::platform::errors::HouseholdResult;

pub async fn call_household_tool(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let household = &context.household;
    let actor = &context.actor;
    let answer = match tool_name {
        "household_overview" => as_text(&json!({
            "id": household.id(),
            "name": household.name().await?,
            "my_id": actor.member.id,
            "my_role": actor.member.role,
            "is_agentic_household": household.is_agentic().await?,
            "people": household.members().await?,
        })),
        "server_region_advice" => as_text(&context.coordinate.region_advice()),
        "make_join_code" => {
            require_owner(actor)?;
            as_text(
                &context
                    .coordinate
                    .make_new_join_code(household.id())
                    .await?,
            )
        }
        "invite_link" => {
            require_owner(actor)?;
            let link = context
                .coordinate
                .invite_link(household.id(), &actor.member.name)
                .await?;
            as_text(&json!({
                "token": link.token,
                "link_path": invite_path(&link.token),
                "expires_at": link.expires_at,
            }))
        }
        "invite_an_agent" => {
            let whose: WhoseAgentArguments = parse(arguments)?;
            let address_path = match whose.whose {
                WhoseAgent::Mine => MCP_PATH.to_string(),
                WhoseAgent::SomeoneElse => {
                    require_owner(actor)?;
                    let link = context
                        .coordinate
                        .invite_link(household.id(), &actor.member.name)
                        .await?;
                    invite_path(&link.token)
                }
            };
            as_text(&agent_invite(address_path, &household.name().await?))
        }
        "stop_invite_link" => {
            require_owner(actor)?;
            context.coordinate.stop_invite_link(household.id()).await?;
            "Stopped. The link no longer works.".to_string()
        }
        "rename_household" => {
            let naming: NameArguments = parse(arguments)?;
            household.rename(actor, &naming.name).await?;
            "Renamed.".to_string()
        }
        "remove_person" => {
            let person: PersonArguments = parse(arguments)?;
            household.remove_member(actor, &person.person_id).await?;
            "Removed. Their agent key no longer works.".to_string()
        }
        "make_owner" => {
            let person: PersonArguments = parse(arguments)?;
            household.make_owner(actor, &person.person_id).await?;
            "They're an owner now.".to_string()
        }
        "leave_household" => {
            household.leave(actor).await?;
            "You've left this household. This key no longer works.".to_string()
        }
        "delete_household" => {
            let confirmation: DeleteHouseholdArguments = parse(arguments)?;
            context
                .coordinate
                .delete_household(household, actor, &confirmation.confirm_name)
                .await?;
            "Deleted, with everything in it. This key no longer works.".to_string()
        }
        "read_event_log" => as_text(&household.event_log(actor).await?),
        _ => return call_account_tool(context, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

async fn call_account_tool(
    context: &AgentContext,
    tool_name: &str,
    arguments: Value,
) -> HouseholdResult<ToolOutcome> {
    let coordinate = &context.coordinate;
    let answer = match tool_name {
        "list_my_households" => {
            let account = coordinate.account_behind(&context.actor).await?;
            as_text(&coordinate.households_of(&account).await?)
        }
        "start_household" => {
            let account = coordinate.account_behind(&context.actor).await?;
            let starting: StartArguments = parse(arguments)?;
            let naming = HouseholdNaming {
                name: starting.name,
                is_agentic_household: starting.agentic_household,
            };
            let started = coordinate.start_household(&account, &naming).await?;
            let agent_key = coordinate
                .new_agent_key_in(&account, &started.household.id)
                .await?;
            as_text(&json!({
                "household": started.household,
                "is_agentic_household": started.is_agentic_household,
                "join_code": started.join_code,
                "join_code_expires_at": started.join_code_expires_at,
                "agent_key": agent_key,
            }))
        }
        "join_household" => {
            let account = coordinate.account_behind(&context.actor).await?;
            let joining: JoinArguments = parse(arguments)?;
            let joined = coordinate
                .join_household(&account, &joining.code, &context.network)
                .await?;
            let agent_key = coordinate
                .new_agent_key_in(&account, &joined.household.id)
                .await?;
            as_text(&json!({ "household": joined.household, "agent_key": agent_key }))
        }
        "replace_my_key" => as_text(&context.household.replace_key(&context.actor).await?),
        _ => return super::version_tools::call(context, tool_name, arguments).await,
    };
    Ok(ToolOutcome::Answer(answer))
}

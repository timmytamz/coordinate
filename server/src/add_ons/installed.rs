use std::sync::Arc;

use axum::Router;
use serde_json::Value;

use super::{AddOn, Change};
use crate::coordinate::Coordinate;
use crate::help::model::HelpSection;
use crate::mcp::agent_context::AgentContext;
use crate::mcp::tool_calls::ToolOutcome;
use crate::members::model::Actor;
use crate::platform::errors::HouseholdResult;
use crate::releases::release::ProductReleases;

#[derive(Clone, Default)]
pub struct AddOns(Vec<Arc<dyn AddOn>>);

impl AddOns {
    pub fn with(mut self, add_on: Arc<dyn AddOn>) -> AddOns {
        self.0.push(add_on);
        self
    }

    pub fn routes(&self) -> Router<Coordinate> {
        self.0.iter().fold(Router::new(), |routes, add_on| {
            routes.merge(add_on.routes())
        })
    }

    pub fn tools(&self) -> Vec<Value> {
        self.0.iter().flat_map(|add_on| add_on.tools()).collect()
    }

    pub fn releases(&self) -> Vec<ProductReleases> {
        self.0
            .iter()
            .filter_map(|add_on| add_on.releases())
            .collect()
    }

    pub fn help_sections(&self) -> Vec<HelpSection> {
        self.0
            .iter()
            .flat_map(|add_on| add_on.help_sections())
            .collect()
    }

    pub async fn call_tool(
        &self,
        context: &AgentContext,
        tool_name: &str,
        arguments: &Value,
    ) -> HouseholdResult<ToolOutcome> {
        for add_on in &self.0 {
            if let ToolOutcome::Answer(answer) =
                add_on.call_tool(context, tool_name, arguments).await?
            {
                return Ok(ToolOutcome::Answer(answer));
            }
        }
        Ok(ToolOutcome::UnknownTool)
    }

    pub async fn allow_change(
        &self,
        coordinate: &Coordinate,
        household_id: &str,
        actor: &Actor,
        change: Change<'_>,
    ) -> HouseholdResult<()> {
        for add_on in &self.0 {
            add_on
                .allow_change(coordinate, household_id, actor, change)
                .await?;
        }
        Ok(())
    }

    pub async fn household_started(
        &self,
        coordinate: &Coordinate,
        household_id: &str,
    ) -> HouseholdResult<()> {
        for add_on in &self.0 {
            add_on.household_started(coordinate, household_id).await?;
        }
        Ok(())
    }

    pub async fn household_closing(
        &self,
        coordinate: &Coordinate,
        household_id: &str,
    ) -> HouseholdResult<()> {
        for add_on in &self.0 {
            add_on.household_closing(coordinate, household_id).await?;
        }
        Ok(())
    }

    pub async fn account_deleting(
        &self,
        coordinate: &Coordinate,
        account_id: &str,
    ) -> HouseholdResult<()> {
        for add_on in &self.0 {
            add_on.account_deleting(coordinate, account_id).await?;
        }
        Ok(())
    }

    pub async fn household_deleted(
        &self,
        coordinate: &Coordinate,
        household_id: &str,
    ) -> HouseholdResult<()> {
        for add_on in &self.0 {
            add_on.household_deleted(coordinate, household_id).await?;
        }
        Ok(())
    }
}
